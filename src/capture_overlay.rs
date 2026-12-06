use std::ffi::c_void;
use std::mem::size_of;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleDC, CreateDIBSection, CreatePen, DeleteDC, DeleteObject,
    DrawTextW, EndPaint, GetDC, GetMonitorInfoW, GetTextExtentPoint32W, HBITMAP, HDC,
    InvalidateRect, LineTo, MONITORINFO, MONITOR_DEFAULTTONEAREST, MonitorFromPoint, MoveToEx,
    PAINTSTRUCT, PS_SOLID, ReleaseDC, SRCCOPY, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT, DIB_RGB_COLORS, DT_CENTER, DT_LEFT,
    DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, FW_NORMAL, FW_SEMIBOLD,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForSystem, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, ReleaseCapture, SetCapture, VK_CONTROL, VK_DOWN, VK_ESCAPE, VK_LEFT,
    VK_MENU, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetCursorPos, GetSystemMetrics,
    GetWindowLongPtrW, KillTimer, LoadCursorW, RegisterClassExW, SetCursor, SetForegroundWindow,
    SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow, CREATESTRUCTW, CS_DBLCLKS, CS_HREDRAW,
    CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, IDC_CROSS, IDC_HAND, IDC_NO, IDC_SIZEALL,
    IDC_SIZENESW, IDC_SIZENS, IDC_SIZENWSE, IDC_SIZEWE, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
    SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SWP_SHOWWINDOW, SW_HIDE, SW_SHOW,
    WM_CREATE, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT, WM_RBUTTONDOWN, WM_RBUTTONUP,
    WM_SETCURSOR, WM_SETTINGCHANGE, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER, WNDCLASSEXW,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::config::{
    persist_audio_toggles_only, persist_bar_positions_only, AppConfig, CaptureHotkeySlot,
    NormBarAnchor, PostCaptureTheme, SmartBorderStyle, SnipMode, WindowCornerBg,
};
use crate::fluent_gfx::{
    blur_rect_bgra, draw_colored_outer_glow, draw_dashed_rect_thick,
    draw_drag_grip_dots, draw_huawei_l_corners, draw_soft_shadow, draw_v_divider,
    draw_win11_crop_handles, fill_round_rect_aa, make_fluent_icon_font, make_fluent_text_font,
    FluentTheme, Rgba,
};
use crate::i18n::{Tr, UiLang};
use crate::snipping_bridge::{
    apply_freeform_polygon_mask, copy_bgra_to_clipboard, copy_text_to_clipboard, crop_bgra_region,
    next_permanent_png_path, process_multi_window_bgra, process_snapped_window_bgra,
    write_bgra_png_atomic, MultiWindowSliceSpec,
};
use crate::ui_gates::{
    compute_overlay_ui_gates, compute_top_bar_gates, ControlGate, OverlayGateInput, OverlayUiGates,
    TopBarGateInput,
};
use crate::win_integration::{
    spawn_background_mta_handoff, spawn_background_text_toast, MtaHandoffJob,
};
use crate::window_snap::{
    candidates_at_point, enumerate_snap_candidates, intersect_rect, SnapCandidate, SnapLayerKind,
};

const OVERLAY_CLASS_NAME: &str = "PitroySmartSnipOverlayWnd";
const DRAG_THRESHOLD_PX: i32 = 4;
const TIMER_GLOW_PULSE: usize = 801;
const TIMER_RECORD_SWITCH: usize = 802;
const TIMER_TOOLTIP_ANIM: usize = 803;
const TOOLTIP_INITIAL_DELAY_MS: u64 = 380;
const TOOLTIP_RESHOW_DELAY_MS: u64 = 95;
pub const WM_APP_OVERLAY_FINISHED: u32 = 0x8010;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeHandle {
    TopLeft,
    Top,
    TopRight,
    Left,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
    InsideMove,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayPhase {
    Hovering,
    DraggingTopBar,
    PendingPress,
    DraggingRect,
    DraggingFreeform,
    AdjustingSelection,
    DraggingPostBar,
    MovingOrResizing(ResizeHandle),
    HandingOff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TopBarBtnId {
    SegSnip,
    SegRecord,
    VideoFullScreen,
    ModeDropdown,
    ToggleAdjust,
    ColorPicker,
    TextExtractor,
    Close,
}

#[derive(Debug, Clone)]
struct TopBarBtnBox {
    id: TopBarBtnId,
    rect: RECT,
    gate: ControlGate,
}

#[derive(Debug, Clone)]
struct ModeMenuItemBox {
    mode: SnipMode,
    rect: RECT,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PostBarBtnId {
    OpenSnipOcr,
    FinishDefault,
    CopyOnly,
    SavePng,
    Reselect,
    Cancel,
    StartVideoRecord,
    ToggleSysAudio,
    ToggleMicAudio,
    SwitchToPhoto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PostBtnVisual {
    Win11IconBtn,
    Win11AudioToggle { active: bool },
    Win11AccentPill,
    Win11RecordStartPill,
    MacGhostText,
    MacFrostedPrimary,
    MacCircleClose,
    GnomeTrackCircle,
    GnomeBlueShutter,
    GnomeCircleClose,
    HuaweiSoftOcrChip,
    HuaweiCircleIcon,
    HuaweiSolidCapsule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TooltipAnchorId {
    TopBtn(usize),
    TopGrip,
    PostBtn(usize),
    PostGrip,
}

#[derive(Debug, Clone)]
struct TooltipVisualSpec {
    anchor: TooltipAnchorId,
    center_x: i32,
    top_y: i32,
    above_bar: bool,
    scale: f32,
    text: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct MultiWinItem {
    hwnd: isize,
    rect_local: RECT,
    dpi_scale: f32,
    corner_radius_px: f32,
}

#[derive(Debug, Clone)]
struct PostBarBtnBox {
    id: PostBarBtnId,
    rect: RECT,
    gate: ControlGate,
    visual: PostBtnVisual,
    glyph: &'static str,
    text: &'static str,
}

pub struct CaptureOutcome {
    pub status_line: String,
}

pub struct OverlayFinishReport {
    pub top_bar_anchor: Option<NormBarAnchor>,
    pub post_bar_anchor: Option<NormBarAnchor>,
    pub updated_theme: PostCaptureTheme,
    pub updated_audio_prefs: (bool, bool),
    pub start_video_rect_screen: Option<RECT>,
    pub outcome: Option<CaptureOutcome>,
}

struct DibBuffer {
    hbitmap: HBITMAP,
    pixels_ptr: *mut u8,
    width: i32,
    height: i32,
}

impl DibBuffer {
    unsafe fn new(hdc_ref: HDC, width: i32, height: i32) -> Result<Self, String> {
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let hbitmap = CreateDIBSection(hdc_ref, &bmi, DIB_RGB_COLORS, &mut bits, None, 0)
            .map_err(|e| format!("CreateDIBSection error: {}", e))?;
        if bits.is_null() {
            return Err("Null DIB pointer.".to_string());
        }
        Ok(Self {
            hbitmap,
            pixels_ptr: bits as *mut u8,
            width,
            height,
        })
    }

    fn as_slice(&self) -> &[u8] {
        let len = (self.width as usize) * (self.height as usize) * 4;
        unsafe { std::slice::from_raw_parts(self.pixels_ptr, len) }
    }

    fn as_mut_slice(&mut self) -> &mut [u8] {
        let len = (self.width as usize) * (self.height as usize) * 4;
        unsafe { std::slice::from_raw_parts_mut(self.pixels_ptr, len) }
    }
}

impl Drop for DibBuffer {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(self.hbitmap);
        }
    }
}

pub struct OverlaySession {
    pub hwnd: HWND,
    notify_hub_hwnd: HWND,
    pub config: AppConfig,
    pub snipping_tool_available: bool,
    lang: UiLang,
    theme: FluentTheme,
    vx: i32,
    vy: i32,
    vw: i32,
    vh: i32,
    active_mon_local: RECT,
    top_bar_scale: f32,
    post_bar_scale: f32,

    full_dib: DibBuffer,
    dim_dib: DibBuffer,
    back_dib: DibBuffer,
    candidates: Vec<SnapCandidate>,

    phase: OverlayPhase,
    active_mode: SnipMode,
    post_theme: PostCaptureTheme,
    mode_menu_open: bool,
    color_picker_active: bool,
    instant_ocr_mode: bool,

    cursor_local: POINT,
    press_local: POINT,
    last_drag_local: POINT,
    bar_drag_grab_offset: POINT,
    wheel_layer_offset: usize,

    hover_rect_local: Option<RECT>,
    hover_hwnd: isize,
    hover_title: String,
    hover_snap_meta: Option<(SnapLayerKind, f32, f32)>,
    selected_window_snap: Option<(RECT, f32, f32)>,
    multi_window_snaps: Vec<MultiWinItem>,
    selection_local: Option<RECT>,
    freeform_pts: Vec<POINT>,
    drag_start_sel: RECT,
    prev_dirty_box: RECT,
    last_painted_box: RECT,
    glow_phase: f32,

    top_bar_rect: RECT,
    top_grip_rect: RECT,
    top_seg_track_rect: RECT,
    top_buttons: Vec<TopBarBtnBox>,
    hovered_top_idx: Option<usize>,

    menu_rect: RECT,
    menu_items: Vec<ModeMenuItemBox>,
    hovered_menu_idx: Option<usize>,

    post_bar_rect: RECT,
    post_grip_rect: RECT,
    post_sub_track_rect: RECT,
    post_dim_rect: RECT,
    post_divider_x: i32,
    post_divider2_x: i32,
    post_buttons: Vec<PostBarBtnBox>,
    hovered_post_idx: Option<usize>,

    video_mode: bool,
    seg_anim_pos: f32,
    seg_anim_target: f32,

    tooltip_current_anchor: Option<TooltipAnchorId>,
    tooltip_active_spec: Option<TooltipVisualSpec>,
    tooltip_hover_start_ms: u64,
    tooltip_last_visible_ms: u64,
    tooltip_alpha: f32,

    closing: bool,
    auto_saved_path: Option<PathBuf>,
    pending_video_start_screen_rect: Option<RECT>,
    pub last_outcome: Option<CaptureOutcome>,
}

pub fn register_overlay_class() {
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        let cls_utf16: Vec<u16> = OVERLAY_CLASS_NAME
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(overlay_wnd_proc),
            hInstance: hinst.into(),
            lpszClassName: PCWSTR(cls_utf16.as_ptr()),
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc);
    }
}

impl OverlaySession {
    pub fn launch(
        notify_hub_hwnd: HWND,
        exclude_hwnds: &[HWND],
        mut config: AppConfig,
        snipping_tool_available: bool,
        override_slot: Option<CaptureHotkeySlot>,
    ) -> Result<HWND, String> {
        unsafe {
            if !config.remember_bar_positions {
                config.top_bar_anchor = None;
                config.post_bar_anchor = None;
            }
            let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1);
            let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1);

            let candidates = enumerate_snap_candidates(exclude_hwnds);

            let hdc_screen = GetDC(HWND::default());
            let hdc_mem = CreateCompatibleDC(hdc_screen);

            let full_dib = DibBuffer::new(hdc_screen, vw, vh)?;
            let old_obj = SelectObject(hdc_mem, full_dib.hbitmap);
            let _ = BitBlt(
                hdc_mem,
                0,
                0,
                vw,
                vh,
                hdc_screen,
                vx,
                vy,
                SRCCOPY | CAPTUREBLT,
            );
            SelectObject(hdc_mem, old_obj);

            let mut dim_dib = DibBuffer::new(hdc_screen, vw, vh)?;
            {
                let src = full_dib.as_slice();
                let dst = dim_dib.as_mut_slice();
                // Lớp phủ xám khói chuẩn Windows 11 (pha ~58% màn sương xám #36383E):
                // Giúp cả màn hình nền Trắng lẫn màn hình nền Đen (Dark Mode) đều hiện rõ lớp xám phủ mờ,
                // quét chuột tới đâu vùng đó sáng bừng độ tương phản 100% tới đó!
                for (d, s) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
                    d[0] = ((s[0] as u16 * 108 + 62 * 148) >> 8) as u8;
                    d[1] = ((s[1] as u16 * 108 + 56 * 148) >> 8) as u8;
                    d[2] = ((s[2] as u16 * 108 + 54 * 148) >> 8) as u8;
                    d[3] = 255;
                }
            }

            let back_dib = DibBuffer::new(hdc_screen, vw, vh)?;
            let _ = DeleteDC(hdc_mem);
            let _ = ReleaseDC(HWND::default(), hdc_screen);

            let mut cur_screen = POINT::default();
            let _ = GetCursorPos(&mut cur_screen);
            let (active_mon_local, init_scale) = query_monitor_local_and_scale(cur_screen, vx, vy, vw, vh);

            let cur_local = POINT {
                x: (cur_screen.x - vx).clamp(0, vw - 1),
                y: (cur_screen.y - vy).clamp(0, vh - 1),
            };

            let (initial_mode, initial_video) = match override_slot {
                Some(CaptureHotkeySlot::Smart) => (SnipMode::Smart, false),
                Some(CaptureHotkeySlot::Rectangle) => (SnipMode::Rectangle, false),
                Some(CaptureHotkeySlot::Window) => (SnipMode::Window, false),
                Some(CaptureHotkeySlot::FullScreen) => (SnipMode::FullScreen, false),
                Some(CaptureHotkeySlot::Freeform) => (SnipMode::Freeform, false),
                Some(CaptureHotkeySlot::Video) => (config.default_snip_mode, true),
                None => (config.default_snip_mode, false),
            };
            let initial_seg_pos = if initial_video { 1.0 } else { 0.0 };
            let initial_post_theme = config.post_capture_theme;
            let lang = config.ui_lang();
            let theme = FluentTheme::resolve(config.theme_mode);

            let mut session = Box::new(OverlaySession {
                hwnd: HWND::default(),
                notify_hub_hwnd,
                config,
                snipping_tool_available,
                lang,
                theme,
                vx,
                vy,
                vw,
                vh,
                active_mon_local,
                top_bar_scale: init_scale,
                post_bar_scale: init_scale,
                full_dib,
                dim_dib,
                back_dib,
                candidates,
                phase: OverlayPhase::Hovering,
                active_mode: initial_mode,
                post_theme: initial_post_theme,
                mode_menu_open: false,
                color_picker_active: false,
                instant_ocr_mode: false,
                cursor_local: cur_local,
                press_local: cur_local,
                last_drag_local: cur_local,
                bar_drag_grab_offset: POINT::default(),
                wheel_layer_offset: 0,
                hover_rect_local: None,
                hover_hwnd: 0,
                hover_title: String::new(),
                hover_snap_meta: None,
                selected_window_snap: None,
                multi_window_snaps: Vec::new(),
                selection_local: None,
                freeform_pts: Vec::new(),
                drag_start_sel: RECT::default(),
                prev_dirty_box: RECT {
                    left: 0,
                    top: 0,
                    right: vw,
                    bottom: vh,
                },
                last_painted_box: RECT {
                    left: 0,
                    top: 0,
                    right: vw,
                    bottom: vh,
                },
                glow_phase: 0.0,
                top_bar_rect: RECT::default(),
                top_grip_rect: RECT::default(),
                top_seg_track_rect: RECT::default(),
                top_buttons: Vec::new(),
                hovered_top_idx: None,
                menu_rect: RECT::default(),
                menu_items: Vec::new(),
                hovered_menu_idx: None,
                post_bar_rect: RECT::default(),
                post_grip_rect: RECT::default(),
                post_sub_track_rect: RECT::default(),
                post_dim_rect: RECT::default(),
                post_divider_x: 0,
                post_divider2_x: 0,
                post_buttons: Vec::new(),
                hovered_post_idx: None,
                video_mode: initial_video,
                seg_anim_pos: initial_seg_pos,
                seg_anim_target: initial_seg_pos,
                tooltip_current_anchor: None,
                tooltip_active_spec: None,
                tooltip_hover_start_ms: 0,
                tooltip_last_visible_ms: 0,
                tooltip_alpha: 0.0,
                closing: false,
                auto_saved_path: None,
                pending_video_start_screen_rect: None,
                last_outcome: None,
            });

            session.rebuild_top_bar_layout();
            session.refresh_hover_at_cursor();

            let hinst = GetModuleHandleW(None).unwrap_or_default();
            let cls_utf16: Vec<u16> = OVERLAY_CLASS_NAME
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let title_utf16: Vec<u16> = "SmartSnip Overlay"
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();

            let raw_ptr = Box::into_raw(session);
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                PCWSTR(cls_utf16.as_ptr()),
                PCWSTR(title_utf16.as_ptr()),
                WS_POPUP,
                vx,
                vy,
                vw,
                vh,
                None,
                None,
                hinst,
                Some(raw_ptr as *const c_void),
            )
            .map_err(|e| {
                let _ = Box::from_raw(raw_ptr);
                format!("CreateWindowExW Overlay error: {}", e)
            })?;

            let _ = SetWindowPos(hwnd, HWND_TOPMOST, vx, vy, vw, vh, SWP_SHOWWINDOW);
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);

            let sess_ref = &mut *(GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlaySession);
            if sess_ref.active_mode == SnipMode::FullScreen {
                sess_ref.selection_local = Some(sess_ref.active_mon_local);
                sess_ref.finish_selection_or_adjust();
            }

            Ok(hwnd)
        }
    }

    fn sync_cursor_monitor_dpi(&mut self) {
        let screen_pt = POINT {
            x: self.vx + self.cursor_local.x,
            y: self.vy + self.cursor_local.y,
        };
        let (mon_local, scale) =
            query_monitor_local_and_scale(screen_pt, self.vx, self.vy, self.vw, self.vh);
        if mon_local.left != self.active_mon_local.left
            || mon_local.top != self.active_mon_local.top
            || (scale - self.top_bar_scale).abs() > 0.01
        {
            self.active_mon_local = mon_local;
            self.top_bar_scale = scale;
            self.rebuild_top_bar_layout();
            self.invalidate_full();
        }
    }

    /// Bố cục Thanh Chụp Đỉnh Màn Hình kiểu Windows 11 (co giãn động theo đúng DPI của màn hình chứa con trỏ!).
    fn rebuild_top_bar_layout(&mut self) {
        let s = self.top_bar_scale;
        let sc = |px: i32| ((px as f32) * s).round() as i32;

        let gates = compute_top_bar_gates(TopBarGateInput {
            lang: self.lang,
            snipping_tool_available: self.snipping_tool_available,
            handoff_busy: self.phase == OverlayPhase::HandingOff,
            color_picker_active: self.color_picker_active,
            video_mode: self.video_mode,
        });

        let pad = sc(6);
        let btn_h = sc(36);
        let bar_h = btn_h + pad * 2;
        let grip_w = sc(16);

        let seg_btn_w = sc(38);
        let seg_gap = sc(2);
        let seg_track_w = seg_btn_w * 2 + seg_gap + sc(4);

        let div_margin = sc(6);
        let mode_btn_w = sc(52);
        let icon_btn_w = sc(38);
        let btn_gap = sc(4);

        let total_w = if self.video_mode {
            sc(4)
                + grip_w
                + sc(4)
                + seg_track_w
                + div_margin * 2
                + 1
                + icon_btn_w
                + div_margin * 2
                + 1
                + icon_btn_w
                + pad
        } else {
            sc(4)
                + grip_w
                + sc(4)
                + seg_track_w
                + div_margin * 2
                + 1
                + mode_btn_w
                + btn_gap
                + icon_btn_w
                + div_margin * 2
                + 1
                + icon_btn_w
                + btn_gap
                + icon_btn_w
                + div_margin * 2
                + 1
                + icon_btn_w
                + pad
        };

        let margin = sc(8);
        let min_x = self.active_mon_local.left + margin;
        let max_x = (self.active_mon_local.right - total_w - margin).max(min_x);
        let min_y = self.active_mon_local.top + margin;
        let max_y = (self.active_mon_local.bottom - bar_h - margin).max(min_y);

        let (bar_left, bar_top) = if let Some(anc) = self.config.top_bar_anchor {
            let (fx, fy) = anc.to_unit();
            (
                min_x + (((max_x - min_x) as f32) * fx).round() as i32,
                min_y + (((max_y - min_y) as f32) * fy).round() as i32,
            )
        } else {
            let mon_cx = (self.active_mon_local.left + self.active_mon_local.right) / 2;
            (
                (mon_cx - total_w / 2).clamp(min_x, max_x),
                (self.active_mon_local.top + sc(22)).clamp(min_y, max_y),
            )
        };

        self.top_bar_rect = RECT {
            left: bar_left,
            top: bar_top,
            right: bar_left + total_w,
            bottom: bar_top + bar_h,
        };

        let y0 = bar_top + pad;
        let y1 = y0 + btn_h;
        self.top_grip_rect = RECT {
            left: bar_left + sc(4),
            top: y0,
            right: bar_left + sc(4) + grip_w,
            bottom: y1,
        };
        let mut x = self.top_grip_rect.right + sc(4);

        self.top_seg_track_rect = RECT {
            left: x,
            top: y0,
            right: x + seg_track_w,
            bottom: y1,
        };

        self.top_buttons.clear();
        let snip_x = x + sc(2);
        self.top_buttons.push(TopBarBtnBox {
            id: TopBarBtnId::SegSnip,
            rect: RECT {
                left: snip_x,
                top: y0 + sc(1),
                right: snip_x + seg_btn_w,
                bottom: y1 - sc(1),
            },
            gate: gates.seg_snip,
        });
        let rec_x = snip_x + seg_btn_w + seg_gap;
        self.top_buttons.push(TopBarBtnBox {
            id: TopBarBtnId::SegRecord,
            rect: RECT {
                left: rec_x,
                top: y0 + sc(1),
                right: rec_x + seg_btn_w,
                bottom: y1 - sc(1),
            },
            gate: gates.seg_record,
        });

        x += seg_track_w + div_margin + 1 + div_margin;

        if self.video_mode {
            self.top_buttons.push(TopBarBtnBox {
                id: TopBarBtnId::VideoFullScreen,
                rect: RECT {
                    left: x,
                    top: y0,
                    right: x + icon_btn_w,
                    bottom: y1,
                },
                gate: gates.video_full_screen,
            });
            x += icon_btn_w + div_margin + 1 + div_margin;

            self.top_buttons.push(TopBarBtnBox {
                id: TopBarBtnId::Close,
                rect: RECT {
                    left: x,
                    top: y0,
                    right: x + icon_btn_w,
                    bottom: y1,
                },
                gate: gates.close_btn,
            });

            self.menu_rect = RECT::default();
            self.menu_items.clear();
            return;
        }

        let mode_rect = RECT {
            left: x,
            top: y0,
            right: x + mode_btn_w,
            bottom: y1,
        };
        self.top_buttons.push(TopBarBtnBox {
            id: TopBarBtnId::ModeDropdown,
            rect: mode_rect,
            gate: gates.mode_dropdown,
        });
        x += mode_btn_w + btn_gap;

        self.top_buttons.push(TopBarBtnBox {
            id: TopBarBtnId::ToggleAdjust,
            rect: RECT {
                left: x,
                top: y0,
                right: x + icon_btn_w,
                bottom: y1,
            },
            gate: gates.toggle_adjust,
        });
        x += icon_btn_w + div_margin + 1 + div_margin;

        self.top_buttons.push(TopBarBtnBox {
            id: TopBarBtnId::ColorPicker,
            rect: RECT {
                left: x,
                top: y0,
                right: x + icon_btn_w,
                bottom: y1,
            },
            gate: gates.color_picker,
        });
        x += icon_btn_w + btn_gap;

        self.top_buttons.push(TopBarBtnBox {
            id: TopBarBtnId::TextExtractor,
            rect: RECT {
                left: x,
                top: y0,
                right: x + icon_btn_w,
                bottom: y1,
            },
            gate: gates.text_extractor,
        });
        x += icon_btn_w + div_margin + 1 + div_margin;

        self.top_buttons.push(TopBarBtnBox {
            id: TopBarBtnId::Close,
            rect: RECT {
                left: x,
                top: y0,
                right: x + icon_btn_w,
                bottom: y1,
            },
            gate: gates.close_btn,
        });

        let menu_w = sc(168);
        let item_h = sc(38);
        let menu_pad = sc(5);
        let menu_h = menu_pad * 2 + item_h * (SnipMode::ALL.len() as i32);
        let menu_left = (mode_rect.left - sc(8)).clamp(sc(8), (self.vw - menu_w - sc(8)).max(sc(8)));
        let menu_top = bar_top + sc(2);

        self.menu_rect = RECT {
            left: menu_left,
            top: menu_top,
            right: menu_left + menu_w,
            bottom: menu_top + menu_h,
        };

        self.menu_items.clear();
        for (i, m) in SnipMode::ALL.iter().copied().enumerate() {
            let iy = menu_top + menu_pad + (i as i32) * item_h;
            self.menu_items.push(ModeMenuItemBox {
                mode: m,
                rect: RECT {
                    left: menu_left + menu_pad,
                    top: iy,
                    right: menu_left + menu_w - menu_pad,
                    bottom: iy + item_h,
                },
            });
        }
    }

    /// Dựng bố cục Thanh Hậu Kỳ theo đúng bộ Theme đang chọn (`macOS` · `LinuxGnome` · `HuaweiHarmony`)
    /// và theo đúng DPI của chiếc màn hình chứa vùng chụp!
    fn rebuild_post_bar_layout(&mut self) {
        self.post_buttons.clear();
        self.post_grip_rect = RECT::default();
        self.post_sub_track_rect = RECT::default();
        self.post_dim_rect = RECT::default();
        self.post_divider_x = 0;
        self.post_divider2_x = 0;

        if !matches!(
            self.phase,
            OverlayPhase::AdjustingSelection | OverlayPhase::DraggingPostBar
        ) {
            self.hovered_post_idx = None;
            return;
        }
        let sel = match self.selection_local {
            Some(r) if (r.right - r.left) >= 2 && (r.bottom - r.top) >= 2 => r,
            _ => return,
        };

        let center_screen = POINT {
            x: self.vx + (sel.left + sel.right) / 2,
            y: self.vy + (sel.top + sel.bottom) / 2,
        };
        let (sel_mon, mut s) =
            query_monitor_local_and_scale(center_screen, self.vx, self.vy, self.vw, self.vh);
        let mon_w = (sel_mon.right - sel_mon.left).max(640);
        // Nếu màn hình rất hẹp (<= 1152px logic), tự thu nhẹ hệ số thanh nút 10% để không bao giờ tràn mép
        if ((mon_w as f32) / s) < 1024.0 {
            s *= 0.9;
        }
        self.post_bar_scale = s;
        let sc = |px: i32| ((px as f32) * s).round() as i32;
        let grip_w = sc(16);

        let t = Tr(self.lang);
        let gates: OverlayUiGates = compute_overlay_ui_gates(OverlayGateInput {
            lang: self.lang,
            has_valid_selection: true,
            snipping_tool_available: self.snipping_tool_available,
            handoff_busy: false,
        });

        // Chế độ Quay màn hình (`video_mode`): Thanh chuẩn bị quay chuẩn Windows 11 kèm bật/tắt Tiếng máy & Mic!
        if self.video_mode {
            let pad_x = sc(6);
            let pad_y = sc(5);
            let btn_h = sc(34);
            let icon_w = sc(36);
            let bar_h = btn_h + pad_y * 2;
            let gap = sc(4);
            let div_gap = sc(6);
            let start_lbl = t.ov_btn_start();

            let even_w = ((sel.right - sel.left) & !1).max(64);
            let even_h = ((sel.bottom - sel.top) & !1).max(64);
            let dim_str = format!("{} × {}", even_w, even_h);
            let (start_pill_w, dim_w) = unsafe {
                let hdc = GetDC(self.hwnd);
                let f_txt = make_fluent_text_font(sc(13), FW_NORMAL.0 as i32);
                let old = SelectObject(hdc, f_txt);
                let sw = measure_text_px(hdc, start_lbl) + sc(38);
                let dw = measure_text_px(hdc, &dim_str) + sc(14);
                SelectObject(hdc, old);
                let _ = DeleteObject(f_txt);
                let _ = ReleaseDC(self.hwnd, hdc);
                (sw, dw)
            };

            let total_w = sc(4)
                + grip_w
                + sc(4)
                + start_pill_w
                + div_gap * 2
                + 1
                + dim_w
                + div_gap * 2
                + 1
                + icon_w * 4
                + gap * 3
                + div_gap
                + icon_w
                + pad_x;

            let is_fullscreen_sel = (sel.right - sel.left) >= (sel_mon.right - sel_mon.left - sc(8))
                && (sel.bottom - sel.top) >= (sel_mon.bottom - sel_mon.top - sc(8));

            let (bar_left, bar_top) = if is_fullscreen_sel && self.config.post_bar_anchor.is_none()
            {
                let mcx = (sel_mon.left + sel_mon.right) / 2;
                (
                    (mcx - total_w / 2).clamp(
                        sel_mon.left + sc(8),
                        (sel_mon.right - total_w - sc(8)).max(sel_mon.left + sc(8)),
                    ),
                    (self.top_bar_rect.bottom + sc(10)).clamp(
                        sel_mon.top + sc(8),
                        (sel_mon.bottom - bar_h - sc(8)).max(sel_mon.top + sc(8)),
                    ),
                )
            } else {
                self.place_post_bar_near_selection(&sel, &sel_mon, total_w, bar_h, sc(10))
            };

            self.post_bar_rect = RECT {
                left: bar_left,
                top: bar_top,
                right: bar_left + total_w,
                bottom: bar_top + bar_h,
            };

            let y0 = bar_top + pad_y;
            let y1 = y0 + btn_h;
            self.post_grip_rect = RECT {
                left: bar_left + sc(4),
                top: y0,
                right: bar_left + sc(4) + grip_w,
                bottom: y1,
            };
            let mut x = self.post_grip_rect.right + sc(4);

            self.post_buttons.push(PostBarBtnBox {
                id: PostBarBtnId::StartVideoRecord,
                rect: RECT {
                    left: x,
                    top: y0 + sc(1),
                    right: x + start_pill_w,
                    bottom: y1 - sc(1),
                },
                gate: ControlGate::open_highlighted(t.tip_start_video_enter()),
                visual: PostBtnVisual::Win11RecordStartPill,
                glyph: "",
                text: start_lbl,
            });
            x += start_pill_w + div_gap;
            self.post_divider_x = x;
            x += 1 + div_gap;

            self.post_dim_rect = RECT {
                left: x,
                top: bar_top,
                right: x + dim_w,
                bottom: bar_top + bar_h,
            };
            x += dim_w + div_gap;
            self.post_divider2_x = x;
            x += 1 + div_gap;

            let sys_on = self.config.record_system_audio;
            self.post_buttons.push(PostBarBtnBox {
                id: PostBarBtnId::ToggleSysAudio,
                rect: RECT {
                    left: x,
                    top: y0,
                    right: x + icon_w,
                    bottom: y1,
                },
                gate: ControlGate::open(t.tip_sys_audio_state(sys_on)),
                visual: PostBtnVisual::Win11AudioToggle { active: sys_on },
                glyph: if sys_on { "\u{E767}" } else { "\u{E74F}" },
                text: "",
            });
            x += icon_w + gap;

            let mic_on = self.config.record_mic_audio;
            self.post_buttons.push(PostBarBtnBox {
                id: PostBarBtnId::ToggleMicAudio,
                rect: RECT {
                    left: x,
                    top: y0,
                    right: x + icon_w,
                    bottom: y1,
                },
                gate: ControlGate::open(t.tip_mic_audio_state(mic_on)),
                visual: PostBtnVisual::Win11AudioToggle { active: mic_on },
                glyph: if mic_on { "\u{E720}" } else { "\u{F781}" },
                text: "",
            });
            x += icon_w + gap;

            self.post_buttons.push(PostBarBtnBox {
                id: PostBarBtnId::SwitchToPhoto,
                rect: RECT {
                    left: x,
                    top: y0,
                    right: x + icon_w,
                    bottom: y1,
                },
                gate: ControlGate::open(t.tip_switch_region_to_photo()),
                visual: PostBtnVisual::Win11IconBtn,
                glyph: "\u{E722}",
                text: "",
            });
            x += icon_w + gap;

            self.post_buttons.push(PostBarBtnBox {
                id: PostBarBtnId::Reselect,
                rect: RECT {
                    left: x,
                    top: y0,
                    right: x + icon_w,
                    bottom: y1,
                },
                gate: ControlGate::open(t.tip_reselect_video_area()),
                visual: PostBtnVisual::Win11IconBtn,
                glyph: "\u{E714}",
                text: "",
            });
            x += icon_w + div_gap;

            self.post_buttons.push(PostBarBtnBox {
                id: PostBarBtnId::Cancel,
                rect: RECT {
                    left: x,
                    top: y0,
                    right: x + icon_w,
                    bottom: y1,
                },
                gate: gates.act_cancel,
                visual: PostBtnVisual::Win11IconBtn,
                glyph: "\u{E711}",
                text: "",
            });
            self.update_hover_states();
            return;
        }

        match self.post_theme {
            PostCaptureTheme::Win11Fluent => {
                // Chuẩn Microsoft Fluent 2 `CommandBarFlyout`: đồng bộ 100% thiết kế với Thanh chụp đỉnh màn hình!
                let pad_x = sc(6);
                let pad_y = sc(5);
                let btn_h = sc(34);
                let icon_w = sc(36);
                let bar_h = btn_h + pad_y * 2;
                let gap = sc(4);
                let div_gap = sc(6);

                let snip_pill_w = unsafe {
                    let hdc = GetDC(self.hwnd);
                    let f_txt = make_fluent_text_font(sc(13), FW_NORMAL.0 as i32);
                    let old = SelectObject(hdc, f_txt);
                    let w = measure_text_px(hdc, "Snipping Tool") + sc(40);
                    SelectObject(hdc, old);
                    let _ = DeleteObject(f_txt);
                    let _ = ReleaseDC(self.hwnd, hdc);
                    w
                };

                let total_w = sc(4)
                    + grip_w
                    + sc(4)
                    + icon_w * 3
                    + gap * 2
                    + div_gap * 2
                    + 1
                    + snip_pill_w
                    + div_gap * 2
                    + 1
                    + icon_w
                    + pad_x;

                let (bar_left, bar_top) =
                    self.place_post_bar_near_selection(&sel, &sel_mon, total_w, bar_h, sc(10));
                self.post_bar_rect = RECT {
                    left: bar_left,
                    top: bar_top,
                    right: bar_left + total_w,
                    bottom: bar_top + bar_h,
                };

                let y0 = bar_top + pad_y;
                let y1 = y0 + btn_h;
                self.post_grip_rect = RECT {
                    left: bar_left + sc(4),
                    top: y0,
                    right: bar_left + sc(4) + grip_w,
                    bottom: y1,
                };
                let mut x = self.post_grip_rect.right + sc(4);

                for (id, gl, gate) in [
                    (PostBarBtnId::CopyOnly, "\u{E8C8}", gates.act_copy_only),
                    (PostBarBtnId::SavePng, "\u{E896}", gates.act_save_png),
                    (PostBarBtnId::Reselect, "\u{E722}", gates.act_reselect),
                ] {
                    self.post_buttons.push(PostBarBtnBox {
                        id,
                        rect: RECT {
                            left: x,
                            top: y0,
                            right: x + icon_w,
                            bottom: y1,
                        },
                        gate,
                        visual: PostBtnVisual::Win11IconBtn,
                        glyph: gl,
                        text: "",
                    });
                    x += icon_w + gap;
                }
                x = x - gap + div_gap;
                self.post_divider_x = x;
                x += 1 + div_gap;

                self.post_buttons.push(PostBarBtnBox {
                    id: PostBarBtnId::OpenSnipOcr,
                    rect: RECT {
                        left: x,
                        top: y0 + sc(1),
                        right: x + snip_pill_w,
                        bottom: y1 - sc(1),
                    },
                    gate: gates.act_open_snip_ocr,
                    visual: PostBtnVisual::Win11AccentPill,
                    glyph: "\u{F406}",
                    text: "Snipping Tool",
                });
                x += snip_pill_w + div_gap;
                self.post_divider2_x = x;
                x += 1 + div_gap;

                self.post_buttons.push(PostBarBtnBox {
                    id: PostBarBtnId::Cancel,
                    rect: RECT {
                        left: x,
                        top: y0,
                        right: x + icon_w,
                        bottom: y1,
                    },
                    gate: gates.act_cancel,
                    visual: PostBtnVisual::Win11IconBtn,
                    glyph: "\u{E711}",
                    text: "",
                });
            }

            PostCaptureTheme::MacOs => {
                let pad_x = sc(8);
                let pad_y = sc(6);
                let btn_h = sc(30);
                let bar_h = btn_h + pad_y * 2;
                let gap = sc(4);
                let div_gap = sc(7);
                let lbl_copy = t.ov_btn_copy();
                let lbl_save = t.ov_btn_save();
                let lbl_retake = t.ov_btn_retake();

                let (w_copy, w_save, w_redo, w_open) = unsafe {
                    let hdc = GetDC(self.hwnd);
                    let f_txt = make_fluent_text_font(sc(13), FW_NORMAL.0 as i32);
                    let old = SelectObject(hdc, f_txt);
                    let c = measure_text_px(hdc, lbl_copy) + sc(34);
                    let sv = measure_text_px(hdc, lbl_save) + sc(34);
                    let rd = measure_text_px(hdc, lbl_retake) + sc(34);
                    let op = measure_text_px(hdc, "Snipping Tool") + sc(38);
                    SelectObject(hdc, old);
                    let _ = DeleteObject(f_txt);
                    let _ = ReleaseDC(self.hwnd, hdc);
                    (c, sv, rd, op)
                };
                let close_d = sc(28);
                let total_w = sc(6)
                    + grip_w
                    + sc(4)
                    + w_copy
                    + gap
                    + w_save
                    + gap
                    + w_redo
                    + div_gap * 2
                    + 1
                    + w_open
                    + gap
                    + close_d
                    + pad_x;

                let (bar_left, bar_top) =
                    self.place_post_bar_near_selection(&sel, &sel_mon, total_w, bar_h, sc(12));
                self.post_bar_rect = RECT {
                    left: bar_left,
                    top: bar_top,
                    right: bar_left + total_w,
                    bottom: bar_top + bar_h,
                };

                let y0 = bar_top + pad_y;
                let y1 = y0 + btn_h;
                self.post_grip_rect = RECT {
                    left: bar_left + sc(6),
                    top: y0,
                    right: bar_left + sc(6) + grip_w,
                    bottom: y1,
                };
                let mut x = self.post_grip_rect.right + sc(4);

                self.post_buttons.push(PostBarBtnBox {
                    id: PostBarBtnId::CopyOnly,
                    rect: RECT {
                        left: x,
                        top: y0,
                        right: x + w_copy,
                        bottom: y1,
                    },
                    gate: gates.act_copy_only,
                    visual: PostBtnVisual::MacGhostText,
                    glyph: "\u{E8C8}",
                    text: lbl_copy,
                });
                x += w_copy + gap;

                self.post_buttons.push(PostBarBtnBox {
                    id: PostBarBtnId::SavePng,
                    rect: RECT {
                        left: x,
                        top: y0,
                        right: x + w_save,
                        bottom: y1,
                    },
                    gate: gates.act_save_png,
                    visual: PostBtnVisual::MacGhostText,
                    glyph: "\u{E896}",
                    text: lbl_save,
                });
                x += w_save + gap;

                self.post_buttons.push(PostBarBtnBox {
                    id: PostBarBtnId::Reselect,
                    rect: RECT {
                        left: x,
                        top: y0,
                        right: x + w_redo,
                        bottom: y1,
                    },
                    gate: gates.act_reselect,
                    visual: PostBtnVisual::MacGhostText,
                    glyph: "\u{E722}",
                    text: lbl_retake,
                });
                x += w_redo + div_gap;
                self.post_divider_x = x;
                x += 1 + div_gap;

                self.post_buttons.push(PostBarBtnBox {
                    id: PostBarBtnId::OpenSnipOcr,
                    rect: RECT {
                        left: x,
                        top: y0,
                        right: x + w_open,
                        bottom: y1,
                    },
                    gate: gates.act_open_snip_ocr,
                    visual: PostBtnVisual::MacFrostedPrimary,
                    glyph: "\u{F406}",
                    text: "Snipping Tool",
                });
                x += w_open + gap;

                let cy = (y0 + y1) / 2;
                self.post_buttons.push(PostBarBtnBox {
                    id: PostBarBtnId::Cancel,
                    rect: RECT {
                        left: x,
                        top: cy - close_d / 2,
                        right: x + close_d,
                        bottom: cy + close_d / 2,
                    },
                    gate: gates.act_cancel,
                    visual: PostBtnVisual::MacCircleClose,
                    glyph: "\u{E711}",
                    text: "",
                });
            }

            PostCaptureTheme::LinuxGnome => {
                let pad_x = sc(8);
                let bar_h = sc(44);
                let circle_d = sc(32);
                let shutter_d = sc(32);
                let close_d = sc(30);
                let gap = sc(4);
                let track_pad = sc(3);
                let track_w = track_pad * 2 + circle_d * 3 + gap * 2;

                let dim_str = format!("{}×{}", sel.right - sel.left, sel.bottom - sel.top);
                let dim_w = unsafe {
                    let hdc = GetDC(self.hwnd);
                    let f_txt = make_fluent_text_font(sc(12), FW_NORMAL.0 as i32);
                    let old = SelectObject(hdc, f_txt);
                    let dw = measure_text_px(hdc, &dim_str) + sc(18);
                    SelectObject(hdc, old);
                    let _ = DeleteObject(f_txt);
                    let _ = ReleaseDC(self.hwnd, hdc);
                    dw
                };

                let total_w = sc(8)
                    + grip_w
                    + sc(4)
                    + track_w
                    + dim_w
                    + shutter_d
                    + sc(6)
                    + close_d
                    + pad_x;
                let (bar_left, bar_top) =
                    self.place_post_bar_near_selection(&sel, &sel_mon, total_w, bar_h, sc(12));
                self.post_bar_rect = RECT {
                    left: bar_left,
                    top: bar_top,
                    right: bar_left + total_w,
                    bottom: bar_top + bar_h,
                };

                let cy = bar_top + bar_h / 2;
                self.post_grip_rect = RECT {
                    left: bar_left + sc(8),
                    top: bar_top + sc(8),
                    right: bar_left + sc(8) + grip_w,
                    bottom: bar_top + bar_h - sc(8),
                };
                let mut x = self.post_grip_rect.right + sc(4);

                let track_h = circle_d + track_pad * 2;
                self.post_sub_track_rect = RECT {
                    left: x,
                    top: cy - track_h / 2,
                    right: x + track_w,
                    bottom: cy + track_h / 2,
                };

                let mut tx = x + track_pad;
                for (id, gl, gate) in [
                    (PostBarBtnId::CopyOnly, "\u{E8C8}", gates.act_copy_only),
                    (PostBarBtnId::SavePng, "\u{E896}", gates.act_save_png),
                    (PostBarBtnId::Reselect, "\u{E722}", gates.act_reselect),
                ] {
                    self.post_buttons.push(PostBarBtnBox {
                        id,
                        rect: RECT {
                            left: tx,
                            top: cy - circle_d / 2,
                            right: tx + circle_d,
                            bottom: cy + circle_d / 2,
                        },
                        gate,
                        visual: PostBtnVisual::GnomeTrackCircle,
                        glyph: gl,
                        text: "",
                    });
                    tx += circle_d + gap;
                }
                x += track_w;

                self.post_dim_rect = RECT {
                    left: x,
                    top: bar_top,
                    right: x + dim_w,
                    bottom: bar_top + bar_h,
                };
                x += dim_w;

                self.post_buttons.push(PostBarBtnBox {
                    id: PostBarBtnId::OpenSnipOcr,
                    rect: RECT {
                        left: x,
                        top: cy - shutter_d / 2,
                        right: x + shutter_d,
                        bottom: cy + shutter_d / 2,
                    },
                    gate: gates.act_open_snip_ocr,
                    visual: PostBtnVisual::GnomeBlueShutter,
                    glyph: "\u{F406}",
                    text: "",
                });
                x += shutter_d + sc(6);

                self.post_buttons.push(PostBarBtnBox {
                    id: PostBarBtnId::Cancel,
                    rect: RECT {
                        left: x,
                        top: cy - close_d / 2,
                        right: x + close_d,
                        bottom: cy + close_d / 2,
                    },
                    gate: gates.act_cancel,
                    visual: PostBtnVisual::GnomeCircleClose,
                    glyph: "\u{E711}",
                    text: "",
                });
            }

            PostCaptureTheme::HuaweiHarmony => {
                let pad_x = sc(8);
                let bar_h = sc(42);
                let btn_h = sc(30);
                let icon_d = sc(32);
                let gap = sc(4);
                let div_gap = sc(6);
                let lbl_ocr = t.ov_btn_ocr();
                let lbl_done = t.ov_btn_done();

                let (ocr_w, done_w) = unsafe {
                    let hdc = GetDC(self.hwnd);
                    let f_txt = make_fluent_text_font(sc(13), FW_NORMAL.0 as i32);
                    let old = SelectObject(hdc, f_txt);
                    let ow = measure_text_px(hdc, lbl_ocr) + sc(36);
                    let dw = measure_text_px(hdc, lbl_done) + sc(26);
                    SelectObject(hdc, old);
                    let _ = DeleteObject(f_txt);
                    let _ = ReleaseDC(self.hwnd, hdc);
                    (ow, dw)
                };

                let total_w = sc(8)
                    + grip_w
                    + sc(4)
                    + ocr_w
                    + div_gap * 2
                    + 1
                    + icon_d * 4
                    + gap * 3
                    + sc(6)
                    + done_w
                    + pad_x;
                let (bar_left, bar_top) =
                    self.place_post_bar_near_selection(&sel, &sel_mon, total_w, bar_h, sc(12));
                self.post_bar_rect = RECT {
                    left: bar_left,
                    top: bar_top,
                    right: bar_left + total_w,
                    bottom: bar_top + bar_h,
                };

                let cy = bar_top + bar_h / 2;
                self.post_grip_rect = RECT {
                    left: bar_left + sc(8),
                    top: bar_top + sc(8),
                    right: bar_left + sc(8) + grip_w,
                    bottom: bar_top + bar_h - sc(8),
                };
                let mut x = self.post_grip_rect.right + sc(4);

                self.post_buttons.push(PostBarBtnBox {
                    id: PostBarBtnId::OpenSnipOcr,
                    rect: RECT {
                        left: x,
                        top: cy - btn_h / 2,
                        right: x + ocr_w,
                        bottom: cy + btn_h / 2,
                    },
                    gate: gates.act_open_snip_ocr,
                    visual: PostBtnVisual::HuaweiSoftOcrChip,
                    glyph: "\u{EE6F}",
                    text: lbl_ocr,
                });
                x += ocr_w + div_gap;
                self.post_divider_x = x;
                x += 1 + div_gap;

                for (id, gl, gate) in [
                    (PostBarBtnId::CopyOnly, "\u{E8C8}", gates.act_copy_only),
                    (PostBarBtnId::SavePng, "\u{E896}", gates.act_save_png),
                    (PostBarBtnId::Reselect, "\u{E722}", gates.act_reselect),
                    (PostBarBtnId::Cancel, "\u{E711}", gates.act_cancel),
                ] {
                    self.post_buttons.push(PostBarBtnBox {
                        id,
                        rect: RECT {
                            left: x,
                            top: cy - icon_d / 2,
                            right: x + icon_d,
                            bottom: cy + icon_d / 2,
                        },
                        gate,
                        visual: PostBtnVisual::HuaweiCircleIcon,
                        glyph: gl,
                        text: "",
                    });
                    x += icon_d + gap;
                }
                x += sc(6) - gap;

                let finish_gate =
                    if self.config.auto_open_snipping_tool && self.snipping_tool_available {
                        ControlGate::open_highlighted(t.tip_open_snip_enter())
                    } else {
                        ControlGate::open_highlighted(t.tip_copy_and_close_enter())
                    };
                self.post_buttons.push(PostBarBtnBox {
                    id: PostBarBtnId::FinishDefault,
                    rect: RECT {
                        left: x,
                        top: cy - btn_h / 2,
                        right: x + done_w,
                        bottom: cy + btn_h / 2,
                    },
                    gate: finish_gate,
                    visual: PostBtnVisual::HuaweiSolidCapsule,
                    glyph: "",
                    text: lbl_done,
                });
            }
        }

        self.update_hover_states();
    }

    fn place_post_bar_near_selection(
        &self,
        sel: &RECT,
        mon: &RECT,
        total_w: i32,
        bar_h: i32,
        margin: i32,
    ) -> (i32, i32) {
        let min_x = mon.left + margin;
        let max_x = (mon.right - total_w - margin).max(min_x);
        let min_y = mon.top + margin;
        let max_y = (mon.bottom - bar_h - margin).max(min_y);

        if let Some(anc) = self.config.post_bar_anchor {
            let (fx, fy) = anc.to_unit();
            let bx = min_x + (((max_x - min_x) as f32) * fx).round() as i32;
            let by = min_y + (((max_y - min_y) as f32) * fy).round() as i32;
            return (bx.clamp(min_x, max_x), by.clamp(min_y, max_y));
        }

        let bar_left = match self.post_theme {
            // Windows 11, GNOME & macOS căn giữa cân đối theo vùng chọn
            PostCaptureTheme::Win11Fluent
            | PostCaptureTheme::LinuxGnome
            | PostCaptureTheme::MacOs => {
                let sel_cx = (sel.left + sel.right) / 2;
                (sel_cx - total_w / 2).clamp(min_x, max_x)
            }
            // Huawei bám mép phải dưới vùng chọn
            PostCaptureTheme::HuaweiHarmony => {
                if (sel.right - sel.left) < total_w {
                    sel.left.clamp(min_x, max_x)
                } else {
                    (sel.right - total_w).clamp(min_x, max_x)
                }
            }
        };

        let mut bar_top = sel.bottom + margin;
        if bar_top + bar_h + margin * 3 > mon.bottom {
            if sel.top - bar_h - margin >= mon.top + margin {
                bar_top = sel.top - bar_h - margin;
            } else {
                bar_top = (sel.bottom - bar_h - margin).max(mon.top + margin);
            }
        }

        (bar_left, bar_top.clamp(min_y, max_y))
    }

    fn is_top_bar_visible(&self) -> bool {
        if matches!(self.phase, OverlayPhase::Hovering | OverlayPhase::DraggingTopBar) {
            return true;
        }
        if self.video_mode && self.phase == OverlayPhase::AdjustingSelection {
            let inter = intersect_rect(&self.top_bar_rect, &self.post_bar_rect);
            return (inter.right - inter.left) <= 0 || (inter.bottom - inter.top) <= 0;
        }
        false
    }

    fn compute_desired_tooltip(&self) -> Option<TooltipVisualSpec> {
        if self.closing
            || self.mode_menu_open
            || matches!(
                self.phase,
                OverlayPhase::DraggingTopBar
                    | OverlayPhase::DraggingPostBar
                    | OverlayPhase::DraggingRect
                    | OverlayPhase::DraggingFreeform
                    | OverlayPhase::MovingOrResizing(_)
                    | OverlayPhase::PendingPress
                    | OverlayPhase::HandingOff
            )
        {
            return None;
        }

        let t = Tr(self.lang);
        if self.is_top_bar_visible() {
            let s = self.top_bar_scale;
            let sc = |px: i32| ((px as f32) * s).round() as i32;
            if let Some(hidx) = self.hovered_top_idx {
                if let Some(b) = self.top_buttons.get(hidx) {
                    if !b.gate.tooltip.is_empty() {
                        let bcx = (b.rect.left + b.rect.right) / 2;
                        return Some(TooltipVisualSpec {
                            anchor: TooltipAnchorId::TopBtn(hidx),
                            center_x: bcx,
                            top_y: self.top_bar_rect.bottom + sc(8),
                            above_bar: false,
                            scale: s,
                            text: b.gate.tooltip.clone(),
                        });
                    }
                }
            } else if pt_in_rect(self.cursor_local, &self.top_grip_rect) {
                let gcx = (self.top_grip_rect.left + self.top_grip_rect.right) / 2;
                return Some(TooltipVisualSpec {
                    anchor: TooltipAnchorId::TopGrip,
                    center_x: gcx,
                    top_y: self.top_bar_rect.bottom + sc(8),
                    above_bar: false,
                    scale: s,
                    text: t.tip_drag_bar().to_string(),
                });
            }
        }

        if self.phase == OverlayPhase::AdjustingSelection && !self.post_buttons.is_empty() {
            let s = self.post_bar_scale;
            let sc = |px: i32| ((px as f32) * s).round() as i32;
            let bar = self.post_bar_rect;
            let place_below = bar.bottom + sc(38) < self.vh;
            let tip_y = if place_below {
                bar.bottom + sc(7)
            } else {
                (bar.top - sc(35)).max(sc(6))
            };

            if let Some(hidx) = self.hovered_post_idx {
                if let Some(b) = self.post_buttons.get(hidx) {
                    if !b.gate.tooltip.is_empty() {
                        let bcx = (b.rect.left + b.rect.right) / 2;
                        return Some(TooltipVisualSpec {
                            anchor: TooltipAnchorId::PostBtn(hidx),
                            center_x: bcx,
                            top_y: tip_y,
                            above_bar: !place_below,
                            scale: s,
                            text: b.gate.tooltip.clone(),
                        });
                    }
                }
            } else if pt_in_rect(self.cursor_local, &self.post_grip_rect) {
                let gcx = (self.post_grip_rect.left + self.post_grip_rect.right) / 2;
                return Some(TooltipVisualSpec {
                    anchor: TooltipAnchorId::PostGrip,
                    center_x: gcx,
                    top_y: tip_y,
                    above_bar: !place_below,
                    scale: s,
                    text: t.tip_drag_bar().to_string(),
                });
            }
        }

        None
    }

    fn sync_tooltip_target(&mut self) {
        if self.hwnd.0.is_null() {
            return;
        }
        let now = overlay_now_ms();
        let desired = self.compute_desired_tooltip();
        let next_anchor = desired.as_ref().map(|d| d.anchor);

        match desired {
            Some(spec) => {
                if next_anchor == self.tooltip_current_anchor {
                    self.tooltip_active_spec = Some(spec);
                } else {
                    let warm = self.tooltip_alpha > 0.30
                        || now.saturating_sub(self.tooltip_last_visible_ms) <= 260;
                    self.tooltip_current_anchor = next_anchor;
                    self.tooltip_active_spec = Some(spec);
                    if warm {
                        self.tooltip_hover_start_ms = now.saturating_sub(
                            TOOLTIP_INITIAL_DELAY_MS.saturating_sub(TOOLTIP_RESHOW_DELAY_MS),
                        );
                        self.tooltip_alpha = self.tooltip_alpha.min(0.32);
                    } else {
                        self.tooltip_hover_start_ms = now;
                        self.tooltip_alpha = 0.0;
                    }
                    unsafe {
                        let _ = SetTimer(self.hwnd, TIMER_TOOLTIP_ANIM, 16, None);
                    }
                }
            }
            None => {
                if self.tooltip_current_anchor.is_some() {
                    self.tooltip_current_anchor = None;
                    if self.tooltip_alpha > 0.01 {
                        unsafe {
                            let _ = SetTimer(self.hwnd, TIMER_TOOLTIP_ANIM, 16, None);
                        }
                    } else {
                        self.tooltip_alpha = 0.0;
                        self.tooltip_active_spec = None;
                        unsafe {
                            let _ = KillTimer(self.hwnd, TIMER_TOOLTIP_ANIM);
                        }
                    }
                }
            }
        }
    }

    fn update_hover_states(&mut self) {
        let p = self.cursor_local;
        if self.is_top_bar_visible() {
            if self.mode_menu_open {
                self.hovered_menu_idx = self.menu_items.iter().position(|it| pt_in_rect(p, &it.rect));
                self.hovered_top_idx = None;
            } else {
                self.hovered_menu_idx = None;
                self.hovered_top_idx = self.top_buttons.iter().position(|b| pt_in_rect(p, &b.rect));
            }
        } else {
            self.hovered_top_idx = None;
            self.hovered_menu_idx = None;
        }

        if self.phase == OverlayPhase::AdjustingSelection {
            self.hovered_post_idx = self.post_buttons.iter().position(|b| pt_in_rect(p, &b.rect));
        } else {
            self.hovered_post_idx = None;
        }

        self.sync_tooltip_target();
    }

    fn pointer_over_top_chrome(&self, pt: POINT) -> bool {
        if !self.is_top_bar_visible() {
            return false;
        }
        if self.mode_menu_open && pt_in_rect(pt, &self.menu_rect) {
            return true;
        }
        pt_in_rect(pt, &self.top_bar_rect)
    }

    /// Tính năng `Ctrl + Click` chọn nhiều cửa sổ CHỈ hoạt động khi công tắc trong Tab Phím tắt đang Bật
    /// VÀ đang ở chế độ Chụp ảnh `Chụp thông minh` (`Smart`) hoặc `Chụp cửa sổ` (`Window`)!
    fn can_ctrl_multi_select_windows(&self) -> bool {
        self.config.ctrl_click_multi_window
            && !self.video_mode
            && !self.color_picker_active
            && matches!(self.active_mode, SnipMode::Smart | SnipMode::Window)
    }

    fn is_ctrl_multi_hover_active(&self) -> bool {
        self.phase == OverlayPhase::AdjustingSelection
            && is_vk_down(VK_CONTROL.0 as i32)
            && self.can_ctrl_multi_select_windows()
    }

    fn toggle_window_in_multi_list(&mut self, item: MultiWinItem) {
        let same_rect = |a: RECT, b: RECT| -> bool {
            (a.left - b.left).abs() <= 3
                && (a.top - b.top).abs() <= 3
                && (a.right - b.right).abs() <= 3
                && (a.bottom - b.bottom).abs() <= 3
        };

        // Nếu trước đó người dùng đã chọn sẵn 1 cửa sổ đơn (chế độ Hiện thanh chỉnh sửa), tự nâng cấp cửa sổ đó vào danh sách đa cửa sổ!
        if self.multi_window_snaps.is_empty() {
            if let Some((prev_rc, prev_ds, prev_cr)) = self.selected_window_snap.take() {
                self.multi_window_snaps.push(MultiWinItem {
                    hwnd: 0,
                    rect_local: prev_rc,
                    dpi_scale: prev_ds,
                    corner_radius_px: prev_cr,
                });
            }
        }

        if let Some(pos) = self.multi_window_snaps.iter().position(|ex| {
            (item.hwnd != 0 && ex.hwnd == item.hwnd && same_rect(ex.rect_local, item.rect_local))
                || same_rect(ex.rect_local, item.rect_local)
        }) {
            self.multi_window_snaps.remove(pos);
        } else {
            self.multi_window_snaps.push(item);
        }

        if self.multi_window_snaps.is_empty() {
            self.stop_glow_timer();
            self.discard_unconfirmed_autosave();
            self.selection_local = None;
            self.selected_window_snap = None;
            self.post_buttons.clear();
            self.phase = OverlayPhase::Hovering;
            self.refresh_hover_at_cursor();
            self.update_hover_states();
            return;
        }

        let mut u = self.multi_window_snaps[0].rect_local;
        for w in self.multi_window_snaps.iter().skip(1) {
            u = union_rect(u, w.rect_local);
        }
        self.selection_local = Some(u);
        self.selected_window_snap = None;
        self.freeform_pts.clear();

        if self.phase != OverlayPhase::AdjustingSelection {
            self.enter_frozen_adjust_phase();
        } else {
            self.rebuild_post_bar_layout();
            if !self.video_mode {
                self.sync_adjust_clipboard_and_autosave();
            }
        }
        self.refresh_hover_at_cursor();
        self.update_hover_states();
    }

    fn refresh_hover_at_cursor(&mut self) {
        let allow_phase =
            self.phase == OverlayPhase::Hovering || self.is_ctrl_multi_hover_active();
        let over_post_bar = self.phase == OverlayPhase::AdjustingSelection
            && pt_in_rect(self.cursor_local, &self.post_bar_rect);

        if !allow_phase
            || over_post_bar
            || self.color_picker_active
            || (!self.video_mode && !matches!(self.active_mode, SnipMode::Smart | SnipMode::Window))
            || self.pointer_over_top_chrome(self.cursor_local)
        {
            self.hover_rect_local = None;
            self.hover_hwnd = 0;
            self.hover_title.clear();
            self.hover_snap_meta = None;
            return;
        }

        let sx = self.vx + self.cursor_local.x;
        let sy = self.vy + self.cursor_local.y;
        let hits = candidates_at_point(&self.candidates, sx, sy);
        if hits.is_empty() {
            self.hover_rect_local = None;
            self.hover_hwnd = 0;
            self.hover_title.clear();
            self.hover_snap_meta = None;
            return;
        }
        let idx = self.wheel_layer_offset % hits.len();
        let chosen = hits[idx];
        let local = RECT {
            left: (chosen.rect.left - self.vx).clamp(0, self.vw),
            top: (chosen.rect.top - self.vy).clamp(0, self.vh),
            right: (chosen.rect.right - self.vx).clamp(0, self.vw),
            bottom: (chosen.rect.bottom - self.vy).clamp(0, self.vh),
        };
        if (local.right - local.left) >= 2 && (local.bottom - local.top) >= 2 {
            self.hover_rect_local = Some(local);
            self.hover_hwnd = if chosen.kind == SnapLayerKind::WindowFrame {
                chosen.hwnd
            } else {
                0
            };
            self.hover_title = chosen.title.clone();
            self.hover_snap_meta = Some((chosen.kind, chosen.dpi_scale, chosen.corner_radius_px));
        } else {
            self.hover_rect_local = None;
            self.hover_hwnd = 0;
            self.hover_title.clear();
            self.hover_snap_meta = None;
        }
    }

    fn has_valid_selection(&self) -> bool {
        if let Some(r) = self.selection_local {
            (r.right - r.left) >= 2 && (r.bottom - r.top) >= 2
        } else {
            false
        }
    }

    fn hit_test_selection_handles(&self, pt: POINT) -> Option<ResizeHandle> {
        let sel = self.selection_local?;
        let s = self.post_bar_scale;
        let tol = ((10.0 * s).round() as i32).max(8);
        let edge_tol = ((6.0 * s).round() as i32).max(5);
        let cx = (sel.left + sel.right) / 2;
        let cy = (sel.top + sel.bottom) / 2;

        let near = |hx: i32, hy: i32| (pt.x - hx).abs() <= tol && (pt.y - hy).abs() <= tol;

        if near(sel.left, sel.top) {
            return Some(ResizeHandle::TopLeft);
        }
        if near(sel.right, sel.top) {
            return Some(ResizeHandle::TopRight);
        }
        if near(sel.left, sel.bottom) {
            return Some(ResizeHandle::BottomLeft);
        }
        if near(sel.right, sel.bottom) {
            return Some(ResizeHandle::BottomRight);
        }
        if near(cx, sel.top) || ((pt.y - sel.top).abs() <= edge_tol && pt.x > sel.left && pt.x < sel.right) {
            return Some(ResizeHandle::Top);
        }
        if near(cx, sel.bottom) || ((pt.y - sel.bottom).abs() <= edge_tol && pt.x > sel.left && pt.x < sel.right) {
            return Some(ResizeHandle::Bottom);
        }
        if near(sel.left, cy) || ((pt.x - sel.left).abs() <= edge_tol && pt.y > sel.top && pt.y < sel.bottom) {
            return Some(ResizeHandle::Left);
        }
        if near(sel.right, cy) || ((pt.x - sel.right).abs() <= edge_tol && pt.y > sel.top && pt.y < sel.bottom) {
            return Some(ResizeHandle::Right);
        }
        if pt.x > sel.left && pt.x < sel.right && pt.y > sel.top && pt.y < sel.bottom {
            return Some(ResizeHandle::InsideMove);
        }
        None
    }

    fn on_lbutton_down(&mut self, pt: POINT) {
        if self.phase == OverlayPhase::HandingOff {
            return;
        }
        self.cursor_local = pt;
        self.press_local = pt;
        self.last_drag_local = pt;
        self.update_hover_states();

        if self.is_top_bar_visible() && self.mode_menu_open {
            if let Some(midx) = self.hovered_menu_idx {
                let chosen_mode = self.menu_items[midx].mode;
                self.mode_menu_open = false;
                self.active_mode = chosen_mode;
                self.color_picker_active = false;
                self.rebuild_top_bar_layout();

                if chosen_mode == SnipMode::FullScreen {
                    self.selection_local = Some(self.active_mon_local);
                    self.finish_selection_or_adjust();
                } else {
                    self.refresh_hover_at_cursor();
                    self.invalidate_full();
                }
                return;
            }
            self.mode_menu_open = false;
            if pt_in_rect(pt, &self.top_bar_rect) {
                self.update_hover_states();
                self.invalidate_full();
                return;
            }
        }

        if self.is_top_bar_visible() && pt_in_rect(pt, &self.top_bar_rect) {
            if let Some(tidx) = self.hovered_top_idx {
                let btn = self.top_buttons[tidx].clone();
                if btn.gate.enabled {
                    self.handle_top_bar_click(btn.id);
                }
            } else {
                // Cầm tay nắm ⋮⋮ (hoặc khoảng trống trên thanh chụp) để kéo & nhớ chỗ!
                self.mode_menu_open = false;
                self.bar_drag_grab_offset = POINT {
                    x: pt.x - self.top_bar_rect.left,
                    y: pt.y - self.top_bar_rect.top,
                };
                self.phase = OverlayPhase::DraggingTopBar;
                unsafe {
                    SetCapture(self.hwnd);
                }
                self.invalidate_full();
            }
            return;
        }

        if self.phase == OverlayPhase::Hovering && !self.video_mode && self.color_picker_active {
            let t = Tr(self.lang);
            let (r, g, b) = self.sample_rgb_at(pt);
            let hex = format!("#{:02X}{:02X}{:02X}", r, g, b);
            let _ = copy_text_to_clipboard(self.hwnd, &hex);
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
            let title = t.ov_color_copied_title(&hex);
            if self.config.send_win_notification {
                spawn_background_text_toast(title.clone(), t.ov_color_copied_sub().to_string());
            }
            self.last_outcome = Some(CaptureOutcome { status_line: title });
            self.close_overlay();
            return;
        }

        if self.phase == OverlayPhase::AdjustingSelection {
            if pt_in_rect(pt, &self.post_bar_rect) {
                if let Some(pidx) = self.hovered_post_idx {
                    let btn = self.post_buttons[pidx].clone();
                    if btn.gate.enabled {
                        self.execute_post_action(btn.id);
                    }
                } else {
                    // Cầm tay nắm ⋮⋮ (hoặc khoảng trống trên khung nút hậu kỳ) để kéo & nhớ chỗ!
                    self.bar_drag_grab_offset = POINT {
                        x: pt.x - self.post_bar_rect.left,
                        y: pt.y - self.post_bar_rect.top,
                    };
                    self.phase = OverlayPhase::DraggingPostBar;
                    unsafe {
                        SetCapture(self.hwnd);
                    }
                    self.invalidate_full();
                }
                return;
            }

            // Giữ `Ctrl + Click` trong lúc đang chọn để cộng thêm / bỏ bớt cửa sổ (chỉ khi bật công tắc và ở Smart Select / Cửa sổ)!
            if is_vk_down(VK_CONTROL.0 as i32) && self.can_ctrl_multi_select_windows() {
                self.refresh_hover_at_cursor();
                self.phase = OverlayPhase::PendingPress;
                unsafe {
                    SetCapture(self.hwnd);
                }
                self.update_hover_states();
                self.invalidate_full();
                return;
            }

            if self.freeform_pts.is_empty() {
                if let Some(handle) = self.hit_test_selection_handles(pt) {
                    self.drag_start_sel = self.selection_local.unwrap_or_default();
                    self.phase = OverlayPhase::MovingOrResizing(handle);
                    unsafe {
                        SetCapture(self.hwnd);
                    }
                    self.invalidate_full();
                    return;
                }
            } else if let Some(sel) = self.selection_local {
                if pt_in_rect(pt, &sel) {
                    self.drag_start_sel = sel;
                    self.phase = OverlayPhase::MovingOrResizing(ResizeHandle::InsideMove);
                    unsafe {
                        SetCapture(self.hwnd);
                    }
                    self.invalidate_full();
                    return;
                }
            }

            self.discard_unconfirmed_autosave();
            self.selection_local = None;
            self.selected_window_snap = None;
            self.multi_window_snaps.clear();
            self.freeform_pts.clear();
            self.post_buttons.clear();
        }

        unsafe {
            SetCapture(self.hwnd);
        }
        if !self.video_mode && self.active_mode == SnipMode::Freeform {
            self.freeform_pts.clear();
            self.freeform_pts.push(pt);
            self.phase = OverlayPhase::DraggingFreeform;
        } else {
            self.phase = OverlayPhase::PendingPress;
        }
        self.update_hover_states();
        self.invalidate_full();
    }

    fn handle_top_bar_click(&mut self, id: TopBarBtnId) {
        match id {
            TopBarBtnId::SegSnip => {
                self.video_mode = false;
                self.seg_anim_target = 0.0;
                self.color_picker_active = false;
                self.instant_ocr_mode = false;
                self.rebuild_top_bar_layout();
                self.rebuild_post_bar_layout();
                if self.phase == OverlayPhase::AdjustingSelection {
                    self.sync_adjust_clipboard_and_autosave();
                } else {
                    self.refresh_hover_at_cursor();
                }
                self.update_hover_states();
                unsafe {
                    let _ = SetTimer(self.hwnd, TIMER_RECORD_SWITCH, 16, None);
                }
                self.invalidate_full();
            }
            TopBarBtnId::SegRecord => {
                self.discard_unconfirmed_autosave();
                self.video_mode = true;
                self.seg_anim_target = 1.0;
                self.mode_menu_open = false;
                self.color_picker_active = false;
                self.instant_ocr_mode = false;
                self.multi_window_snaps.clear();
                self.freeform_pts.clear();
                self.rebuild_top_bar_layout();
                self.rebuild_post_bar_layout();
                self.refresh_hover_at_cursor();
                self.update_hover_states();
                unsafe {
                    let _ = SetTimer(self.hwnd, TIMER_RECORD_SWITCH, 16, None);
                }
                self.invalidate_full();
            }
            TopBarBtnId::VideoFullScreen => {
                self.selection_local = Some(self.active_mon_local);
                self.selected_window_snap = None;
                self.multi_window_snaps.clear();
                self.freeform_pts.clear();
                self.finish_selection_or_adjust();
                self.update_hover_states();
                self.invalidate_full();
            }
            TopBarBtnId::ModeDropdown => {
                self.mode_menu_open = !self.mode_menu_open;
                self.update_hover_states();
                self.invalidate_full();
            }
            TopBarBtnId::ToggleAdjust => {
                self.config.freeze_and_adjust = !self.config.freeze_and_adjust;
                self.instant_ocr_mode = false;
                self.rebuild_top_bar_layout();
                self.invalidate_full();
            }
            TopBarBtnId::ColorPicker => {
                self.color_picker_active = !self.color_picker_active;
                self.instant_ocr_mode = false;
                self.hover_rect_local = None;
                self.rebuild_top_bar_layout();
                self.invalidate_full();
            }
            TopBarBtnId::TextExtractor => {
                self.instant_ocr_mode = !self.instant_ocr_mode;
                self.color_picker_active = false;
                self.rebuild_top_bar_layout();
                self.refresh_hover_at_cursor();
                self.invalidate_full();
            }
            TopBarBtnId::Close => {
                self.close_overlay();
            }
        }
    }

    fn compute_current_dirty_box(&self) -> RECT {
        let mut u = RECT::default();
        let s = self.top_bar_scale.max(self.post_bar_scale).max(1.0);
        let pad_sel = ((56.0 * s).round() as i32).max(48);
        let pad_bar = ((72.0 * s).round() as i32).max(64);
        if let Some(r) = self.selection_local {
            u = union_rect(u, inflate_rect(r, pad_sel, self.vw, self.vh));
        }
        if let Some(hr) = self.hover_rect_local {
            u = union_rect(u, inflate_rect(hr, pad_sel, self.vw, self.vh));
        }
        if self.is_top_bar_visible() {
            let mut tb_dirty = inflate_rect(self.top_bar_rect, pad_bar, self.vw, self.vh);
            // Mở rộng phần đáy của thanh chụp để bao phủ luôn cả hộp Tooltip tiếng Việt bên dưới!
            tb_dirty.bottom = (self.top_bar_rect.bottom + ((56.0 * s).round() as i32)).min(self.vh);
            tb_dirty.left = (self.top_bar_rect.left - ((160.0 * s).round() as i32)).max(0);
            tb_dirty.right = (self.top_bar_rect.right + ((160.0 * s).round() as i32)).min(self.vw);
            u = union_rect(u, tb_dirty);
            if self.mode_menu_open {
                u = union_rect(u, inflate_rect(self.menu_rect, pad_bar, self.vw, self.vh));
            }
        }
        if matches!(
            self.phase,
            OverlayPhase::AdjustingSelection | OverlayPhase::DraggingPostBar
        ) {
            let mut pb_dirty = inflate_rect(self.post_bar_rect, pad_bar, self.vw, self.vh);
            pb_dirty.bottom = (self.post_bar_rect.bottom + ((56.0 * s).round() as i32)).min(self.vh);
            pb_dirty.top = (self.post_bar_rect.top - ((56.0 * s).round() as i32)).max(0);
            pb_dirty.left = (self.post_bar_rect.left - ((140.0 * s).round() as i32)).max(0);
            pb_dirty.right = (self.post_bar_rect.right + ((140.0 * s).round() as i32)).min(self.vw);
            u = union_rect(u, pb_dirty);
        }
        u
    }

    fn on_mouse_move(&mut self, pt: POINT) {
        let old_dirty = self.compute_current_dirty_box();
        let clamped = POINT {
            x: pt.x.clamp(0, self.vw - 1),
            y: pt.y.clamp(0, self.vh - 1),
        };
        self.cursor_local = clamped;

        match self.phase {
            OverlayPhase::Hovering => {
                if !self.mode_menu_open {
                    self.sync_cursor_monitor_dpi();
                }
                self.update_hover_states();
                self.wheel_layer_offset = 0;
                self.refresh_hover_at_cursor();
            }
            OverlayPhase::DraggingTopBar => {
                let total_w = self.top_bar_rect.right - self.top_bar_rect.left;
                let bar_h = self.top_bar_rect.bottom - self.top_bar_rect.top;
                let margin = ((8.0 * self.top_bar_scale).round() as i32).max(4);
                let min_x = self.active_mon_local.left + margin;
                let max_x = (self.active_mon_local.right - total_w - margin).max(min_x);
                let min_y = self.active_mon_local.top + margin;
                let max_y = (self.active_mon_local.bottom - bar_h - margin).max(min_y);

                let new_left = (clamped.x - self.bar_drag_grab_offset.x).clamp(min_x, max_x);
                let new_top = (clamped.y - self.bar_drag_grab_offset.y).clamp(min_y, max_y);
                let fx = if max_x > min_x {
                    ((new_left - min_x) as f32) / ((max_x - min_x) as f32)
                } else {
                    0.5
                };
                let fy = if max_y > min_y {
                    ((new_top - min_y) as f32) / ((max_y - min_y) as f32)
                } else {
                    0.0
                };
                self.config.top_bar_anchor = Some(NormBarAnchor::from_unit(fx, fy));
                self.rebuild_top_bar_layout();
            }
            OverlayPhase::DraggingPostBar => {
                if let Some(sel) = self.selection_local {
                    let center_screen = POINT {
                        x: self.vx + (sel.left + sel.right) / 2,
                        y: self.vy + (sel.top + sel.bottom) / 2,
                    };
                    let (sel_mon, _) = query_monitor_local_and_scale(
                        center_screen,
                        self.vx,
                        self.vy,
                        self.vw,
                        self.vh,
                    );
                    let total_w = self.post_bar_rect.right - self.post_bar_rect.left;
                    let bar_h = self.post_bar_rect.bottom - self.post_bar_rect.top;
                    let margin = ((12.0 * self.post_bar_scale).round() as i32).max(6);
                    let min_x = sel_mon.left + margin;
                    let max_x = (sel_mon.right - total_w - margin).max(min_x);
                    let min_y = sel_mon.top + margin;
                    let max_y = (sel_mon.bottom - bar_h - margin).max(min_y);

                    let new_left = (clamped.x - self.bar_drag_grab_offset.x).clamp(min_x, max_x);
                    let new_top = (clamped.y - self.bar_drag_grab_offset.y).clamp(min_y, max_y);
                    let fx = if max_x > min_x {
                        ((new_left - min_x) as f32) / ((max_x - min_x) as f32)
                    } else {
                        0.5
                    };
                    let fy = if max_y > min_y {
                        ((new_top - min_y) as f32) / ((max_y - min_y) as f32)
                    } else {
                        0.5
                    };
                    self.config.post_bar_anchor = Some(NormBarAnchor::from_unit(fx, fy));
                    self.rebuild_post_bar_layout();
                }
            }
            OverlayPhase::PendingPress => {
                let dx = clamped.x - self.press_local.x;
                let dy = clamped.y - self.press_local.y;
                if (self.video_mode || self.active_mode != SnipMode::Window)
                    && (dx * dx + dy * dy >= DRAG_THRESHOLD_PX * DRAG_THRESHOLD_PX)
                {
                    self.hover_rect_local = None;
                    self.hover_hwnd = 0;
                    self.multi_window_snaps.clear();
                    self.selected_window_snap = None;
                    self.phase = OverlayPhase::DraggingRect;
                    self.update_dragging_rect(clamped);
                }
            }
            OverlayPhase::DraggingRect => {
                self.update_dragging_rect(clamped);
            }
            OverlayPhase::DraggingFreeform => {
                if let Some(last) = self.freeform_pts.last() {
                    let dx = clamped.x - last.x;
                    let dy = clamped.y - last.y;
                    if dx * dx + dy * dy >= 4 {
                        self.freeform_pts.push(clamped);
                        self.selection_local = bounds_of_points(&self.freeform_pts);
                    }
                }
            }
            OverlayPhase::MovingOrResizing(handle) => {
                self.apply_move_or_resize(handle, clamped);
            }
            OverlayPhase::AdjustingSelection => {
                if self.is_ctrl_multi_hover_active() {
                    self.wheel_layer_offset = 0;
                    self.refresh_hover_at_cursor();
                } else if self.hover_rect_local.is_some() {
                    self.hover_rect_local = None;
                    self.hover_hwnd = 0;
                    self.hover_title.clear();
                    self.hover_snap_meta = None;
                }
                self.update_hover_states();
            }
            OverlayPhase::HandingOff => {}
        }

        let new_dirty = self.compute_current_dirty_box();
        let combined = union_rect(self.last_painted_box, union_rect(old_dirty, new_dirty));
        self.prev_dirty_box = new_dirty;
        if (combined.right - combined.left) > 0 && (combined.bottom - combined.top) > 0 {
            unsafe {
                let _ = InvalidateRect(self.hwnd, Some(&combined), false);
            }
        }
    }

    fn update_dragging_rect(&mut self, pt: POINT) {
        let shift_down = is_vk_down(VK_SHIFT.0 as i32);
        let pan_down = is_vk_down(VK_SPACE.0 as i32) || is_vk_down(VK_CONTROL.0 as i32);

        if pan_down {
            let dx = pt.x - self.last_drag_local.x;
            let dy = pt.y - self.last_drag_local.y;
            self.press_local.x = (self.press_local.x + dx).clamp(0, self.vw - 1);
            self.press_local.y = (self.press_local.y + dy).clamp(0, self.vh - 1);
        }
        self.last_drag_local = pt;

        let mut end_x = pt.x;
        let mut end_y = pt.y;
        if shift_down {
            let dx = end_x - self.press_local.x;
            let dy = end_y - self.press_local.y;
            let side = dx.abs().max(dy.abs());
            end_x = (self.press_local.x + if dx < 0 { -side } else { side }).clamp(0, self.vw);
            end_y = (self.press_local.y + if dy < 0 { -side } else { side }).clamp(0, self.vh);
        }

        self.selection_local = Some(normalize_rect(
            self.press_local.x,
            self.press_local.y,
            end_x,
            end_y,
            self.vw,
            self.vh,
        ));
    }

    fn apply_move_or_resize(&mut self, handle: ResizeHandle, pt: POINT) {
        let s = self.drag_start_sel;
        let dx = pt.x - self.press_local.x;
        let dy = pt.y - self.press_local.y;

        if !self.freeform_pts.is_empty() && handle == ResizeHandle::InsideMove {
            let w = s.right - s.left;
            let h = s.bottom - s.top;
            let nx = (s.left + dx).clamp(0, (self.vw - w).max(0));
            let ny = (s.top + dy).clamp(0, (self.vh - h).max(0));
            let real_dx = nx - s.left;
            let real_dy = ny - s.top;
            if real_dx != 0 || real_dy != 0 {
                for p in &mut self.freeform_pts {
                    p.x += real_dx;
                    p.y += real_dy;
                }
                self.drag_start_sel = RECT {
                    left: nx,
                    top: ny,
                    right: nx + w,
                    bottom: ny + h,
                };
                self.press_local = pt;
                self.selection_local = Some(self.drag_start_sel);
            }
            return;
        }

        let next = match handle {
            ResizeHandle::InsideMove => {
                let w = s.right - s.left;
                let h = s.bottom - s.top;
                let nx = (s.left + dx).clamp(0, (self.vw - w).max(0));
                let ny = (s.top + dy).clamp(0, (self.vh - h).max(0));
                RECT {
                    left: nx,
                    top: ny,
                    right: nx + w,
                    bottom: ny + h,
                }
            }
            ResizeHandle::TopLeft => normalize_rect(s.left + dx, s.top + dy, s.right, s.bottom, self.vw, self.vh),
            ResizeHandle::Top => normalize_rect(s.left, s.top + dy, s.right, s.bottom, self.vw, self.vh),
            ResizeHandle::TopRight => normalize_rect(s.left, s.top + dy, s.right + dx, s.bottom, self.vw, self.vh),
            ResizeHandle::Left => normalize_rect(s.left + dx, s.top, s.right, s.bottom, self.vw, self.vh),
            ResizeHandle::Right => normalize_rect(s.left, s.top, s.right + dx, s.bottom, self.vw, self.vh),
            ResizeHandle::BottomLeft => normalize_rect(s.left + dx, s.top, s.right, s.bottom + dy, self.vw, self.vh),
            ResizeHandle::Bottom => normalize_rect(s.left, s.top, s.right, s.bottom + dy, self.vw, self.vh),
            ResizeHandle::BottomRight => normalize_rect(s.left, s.top, s.right + dx, s.bottom + dy, self.vw, self.vh),
        };
        self.selection_local = Some(next);
    }

    fn on_lbutton_up(&mut self, pt: POINT) {
        if self.phase == OverlayPhase::HandingOff {
            return;
        }
        unsafe {
            let _ = ReleaseCapture();
        }
        self.cursor_local = POINT {
            x: pt.x.clamp(0, self.vw - 1),
            y: pt.y.clamp(0, self.vh - 1),
        };

        match self.phase {
            OverlayPhase::DraggingTopBar => {
                persist_bar_positions_only(self.config.top_bar_anchor, self.config.post_bar_anchor);
                self.phase = OverlayPhase::Hovering;
                self.rebuild_top_bar_layout();
                self.refresh_hover_at_cursor();
            }
            OverlayPhase::DraggingPostBar => {
                persist_bar_positions_only(self.config.top_bar_anchor, self.config.post_bar_anchor);
                self.phase = OverlayPhase::AdjustingSelection;
                self.rebuild_post_bar_layout();
            }
            OverlayPhase::PendingPress => {
                if self.video_mode || matches!(self.active_mode, SnipMode::Smart | SnipMode::Window) {
                    let ctrl_multi =
                        is_vk_down(VK_CONTROL.0 as i32) && self.can_ctrl_multi_select_windows();
                    if ctrl_multi {
                        if let Some(hov) = self.hover_rect_local {
                            let (ds, cr) = match self.hover_snap_meta {
                                Some((SnapLayerKind::WindowFrame, ds, cr)) => (ds, cr),
                                Some((_, ds, _)) => (ds, 0.0),
                                None => (self.post_bar_scale, 0.0),
                            };
                            self.toggle_window_in_multi_list(MultiWinItem {
                                hwnd: self.hover_hwnd,
                                rect_local: hov,
                                dpi_scale: ds,
                                corner_radius_px: cr,
                            });
                        } else if !self.multi_window_snaps.is_empty()
                            || self.selection_local.is_some()
                        {
                            self.phase = OverlayPhase::AdjustingSelection;
                            self.refresh_hover_at_cursor();
                        } else {
                            self.phase = OverlayPhase::Hovering;
                            self.refresh_hover_at_cursor();
                        }
                    } else if let Some(hov) = self.hover_rect_local {
                        self.multi_window_snaps.clear();
                        self.selection_local = Some(hov);
                        self.selected_window_snap = match self.hover_snap_meta {
                            Some((SnapLayerKind::WindowFrame, ds, cr)) => Some((hov, ds, cr)),
                            _ => None,
                        };
                        self.finish_selection_or_adjust();
                    } else {
                        self.phase = OverlayPhase::Hovering;
                        self.refresh_hover_at_cursor();
                    }
                } else {
                    self.phase = OverlayPhase::Hovering;
                }
            }
            OverlayPhase::DraggingRect => {
                self.selected_window_snap = None;
                self.multi_window_snaps.clear();
                if self.has_valid_selection() {
                    self.finish_selection_or_adjust();
                } else {
                    self.selection_local = None;
                    self.phase = OverlayPhase::Hovering;
                    self.refresh_hover_at_cursor();
                }
            }
            OverlayPhase::DraggingFreeform => {
                self.selected_window_snap = None;
                self.multi_window_snaps.clear();
                if self.freeform_pts.len() >= 3 && self.has_valid_selection() {
                    self.finish_selection_or_adjust();
                } else {
                    self.freeform_pts.clear();
                    self.selection_local = None;
                    self.phase = OverlayPhase::Hovering;
                }
            }
            OverlayPhase::MovingOrResizing(_) => {
                if let Some((snap_rc, _, _)) = self.selected_window_snap {
                    if self.selection_local != Some(snap_rc) {
                        self.selected_window_snap = None;
                    }
                }
                self.phase = OverlayPhase::AdjustingSelection;
                self.rebuild_post_bar_layout();
                if !self.video_mode {
                    self.sync_adjust_clipboard_and_autosave();
                }
            }
            _ => {}
        }

        if !self.closing {
            self.update_hover_states();
            self.invalidate_full();
        }
    }

    fn extract_final_selection_bgra(&self) -> Option<(u32, u32, Vec<u8>)> {
        let sel = self.selection_local?;
        if (sel.right - sel.left) < 2 || (sel.bottom - sel.top) < 2 {
            return None;
        }
        let (cw, ch, mut bgra) = crop_bgra_region(
            self.full_dib.as_slice(),
            self.vw,
            self.vh,
            sel.left,
            sel.top,
            sel.right - sel.left,
            sel.bottom - sel.top,
        )?;

        if self.freeform_pts.len() >= 3 {
            apply_freeform_polygon_mask(
                &mut bgra,
                sel.left,
                sel.top,
                cw,
                ch,
                &self.freeform_pts,
            );
            Some((cw, ch, bgra))
        } else if !self.multi_window_snaps.is_empty() {
            let specs: Vec<MultiWindowSliceSpec> = self
                .multi_window_snaps
                .iter()
                .map(|w| MultiWindowSliceSpec {
                    rel_rect: RECT {
                        left: w.rect_local.left - sel.left,
                        top: w.rect_local.top - sel.top,
                        right: w.rect_local.right - sel.left,
                        bottom: w.rect_local.bottom - sel.top,
                    },
                    corner_radius_px: w.corner_radius_px,
                })
                .collect();
            let max_dpi = self
                .multi_window_snaps
                .iter()
                .map(|w| w.dpi_scale)
                .fold(1.0_f32, f32::max);
            // Khi chọn >= 2 cửa sổ bằng Ctrl+Click: toàn bộ phần không thuộc các cửa sổ được chọn luôn trong suốt 100%!
            let bg_mode = if self.multi_window_snaps.len() >= 2 {
                WindowCornerBg::Transparent
            } else {
                self.config.window_corner_bg
            };
            Some(process_multi_window_bgra(
                cw,
                ch,
                bgra,
                &specs,
                max_dpi,
                bg_mode,
                self.config.window_shadow,
            ))
        } else if let Some((snap_rc, dpi_scale, corner_r)) = self.selected_window_snap {
            if sel == snap_rc {
                Some(process_snapped_window_bgra(
                    cw,
                    ch,
                    bgra,
                    corner_r,
                    dpi_scale,
                    self.config.window_corner_bg,
                    self.config.window_shadow,
                ))
            } else {
                Some((cw, ch, bgra))
            }
        } else {
            Some((cw, ch, bgra))
        }
    }

    fn discard_unconfirmed_autosave(&mut self) {
        if let Some(old_path) = self.auto_saved_path.take() {
            let _ = std::fs::remove_file(old_path);
        }
    }

    fn sync_adjust_clipboard_and_autosave(&mut self) {
        if let Some((cw, ch, bgra)) = self.extract_final_selection_bgra() {
            let copied = copy_bgra_to_clipboard(self.hwnd, cw, ch, &bgra).is_ok();
            let mut saved_fname: Option<String> = None;

            if self.config.auto_save_file {
                let target_res = match self.auto_saved_path.clone() {
                    Some(existing) => Ok(existing),
                    None => next_permanent_png_path(
                        &self.config.save_directory,
                        self.config.save_name_format,
                    ),
                };
                if let Ok(path) = target_res {
                    if write_bgra_png_atomic(&path, cw, ch, &bgra).is_ok() {
                        saved_fname = path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned());
                        self.auto_saved_path = Some(path);
                    }
                }
            }

            let t = Tr(self.lang);
            if let Some(fname) = saved_fname {
                self.last_outcome = Some(CaptureOutcome {
                    status_line: t.status_saved_named_img(&fname, cw, ch),
                });
            } else if copied {
                self.last_outcome = Some(CaptureOutcome {
                    status_line: t.status_copied_img(cw, ch),
                });
            }
        }
    }

    fn enter_frozen_adjust_phase(&mut self) {
        self.phase = OverlayPhase::AdjustingSelection;
        self.glow_phase = 0.0;
        self.rebuild_post_bar_layout();
        if !self.video_mode {
            // Đúng chuẩn "Chép vào Clipboard và hiện thanh chỉnh sửa":
            // Ngay khoảnh khắc nhả chuột, ảnh vùng chọn đã nằm sẵn trong Clipboard (và lưu tệp PNG nếu bật Tự động lưu)!
            self.sync_adjust_clipboard_and_autosave();
        }
        unsafe {
            let _ = SetTimer(self.hwnd, TIMER_GLOW_PULSE, 33, None);
        }
    }

    fn stop_glow_timer(&self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_GLOW_PULSE);
        }
    }

    fn finish_selection_or_adjust(&mut self) {
        let alt_instant = is_vk_down(VK_MENU.0 as i32);
        if self.video_mode {
            if alt_instant {
                self.execute_post_action(PostBarBtnId::StartVideoRecord);
            } else {
                self.enter_frozen_adjust_phase();
            }
            return;
        }
        if self.instant_ocr_mode {
            self.execute_post_action(PostBarBtnId::OpenSnipOcr);
        } else if self.config.freeze_and_adjust && !alt_instant {
            self.enter_frozen_adjust_phase();
        } else {
            self.execute_default_confirm();
        }
    }

    fn execute_default_confirm(&mut self) {
        if self.video_mode {
            self.execute_post_action(PostBarBtnId::StartVideoRecord);
            return;
        }
        if self.config.auto_open_snipping_tool && self.snipping_tool_available {
            self.execute_post_action(PostBarBtnId::OpenSnipOcr);
        } else {
            self.execute_post_action(PostBarBtnId::CopyOnly);
        }
    }

    fn execute_post_action(&mut self, btn_id: PostBarBtnId) {
        match btn_id {
            PostBarBtnId::FinishDefault => {
                self.execute_default_confirm();
            }
            PostBarBtnId::Cancel => {
                self.discard_unconfirmed_autosave();
                self.close_overlay();
            }
            PostBarBtnId::ToggleSysAudio => {
                self.config.record_system_audio = !self.config.record_system_audio;
                persist_audio_toggles_only(
                    self.config.record_system_audio,
                    self.config.record_mic_audio,
                );
                self.rebuild_post_bar_layout();
                self.invalidate_full();
            }
            PostBarBtnId::ToggleMicAudio => {
                self.config.record_mic_audio = !self.config.record_mic_audio;
                persist_audio_toggles_only(
                    self.config.record_system_audio,
                    self.config.record_mic_audio,
                );
                self.rebuild_post_bar_layout();
                self.invalidate_full();
            }
            PostBarBtnId::SwitchToPhoto => {
                self.video_mode = false;
                self.seg_anim_target = 0.0;
                self.rebuild_top_bar_layout();
                self.rebuild_post_bar_layout();
                self.sync_adjust_clipboard_and_autosave();
                self.update_hover_states();
                unsafe {
                    let _ = SetTimer(self.hwnd, TIMER_RECORD_SWITCH, 16, None);
                }
                self.invalidate_full();
            }
            PostBarBtnId::StartVideoRecord => {
                let sel = match self.selection_local {
                    Some(r) if (r.right - r.left) >= 4 && (r.bottom - r.top) >= 4 => r,
                    _ => return,
                };
                self.stop_glow_timer();
                self.discard_unconfirmed_autosave();
                self.phase = OverlayPhase::HandingOff;
                unsafe {
                    let _ = ShowWindow(self.hwnd, SW_HIDE);
                }

                let sel_screen = RECT {
                    left: self.vx + sel.left,
                    top: self.vy + sel.top,
                    right: self.vx + sel.right,
                    bottom: self.vy + sel.bottom,
                };
                self.pending_video_start_screen_rect = Some(sel_screen);
                let even_w = ((sel.right - sel.left) & !1).max(64);
                let even_h = ((sel.bottom - sel.top) & !1).max(64);
                self.last_outcome = Some(CaptureOutcome {
                    status_line: Tr(self.lang).status_recording_started(even_w, even_h),
                });
                self.close_overlay();
            }
            PostBarBtnId::Reselect => {
                self.stop_glow_timer();
                self.discard_unconfirmed_autosave();
                self.selection_local = None;
                self.selected_window_snap = None;
                self.multi_window_snaps.clear();
                self.freeform_pts.clear();
                self.post_buttons.clear();
                self.phase = OverlayPhase::Hovering;
                self.refresh_hover_at_cursor();
                self.update_hover_states();
                self.invalidate_full();
            }
            PostBarBtnId::CopyOnly | PostBarBtnId::SavePng | PostBarBtnId::OpenSnipOcr => {
                if !self.has_valid_selection() {
                    return;
                }
                self.stop_glow_timer();
                self.phase = OverlayPhase::HandingOff;

                // Ẩn lớp phủ tức thì (< 0.2ms) ngay khoảnh khắc người dùng nhả chuột!
                unsafe {
                    let _ = ShowWindow(self.hwnd, SW_HIDE);
                }

                if let Some((cw, ch, bgra)) = self.extract_final_selection_bgra() {
                    let bgra_arc = std::sync::Arc::new(bgra);
                    let want_copy = btn_id == PostBarBtnId::CopyOnly || self.config.auto_copy_clipboard;
                    let save_permanent_png =
                        btn_id == PostBarBtnId::SavePng || self.config.auto_save_file;
                    let open_in_snipping_tool = btn_id == PostBarBtnId::OpenSnipOcr;

                    let already_written_on_disk = self.auto_saved_path.is_some();
                    let pre_allocated_save_path = if let Some(existing) = self.auto_saved_path.take() {
                        Some(existing)
                    } else if save_permanent_png {
                        next_permanent_png_path(
                            &self.config.save_directory,
                            self.config.save_name_format,
                        )
                        .ok()
                    } else {
                        None
                    };

                    // Đẩy NGAY LẬP TỨC (0.01ms, chia sẻ Arc không sao chép) sang luồng MTA làm nóng sẵn
                    // TRƯỚC CẢ KHI chép Clipboard để thông báo Windows 11 bung ra song song trên nhân CPU khác!
                    if save_permanent_png || open_in_snipping_tool || self.config.send_win_notification
                    {
                        spawn_background_mta_handoff(MtaHandoffJob {
                            enqueued_at: std::time::Instant::now(),
                            lang: self.lang,
                            img_w: cw,
                            img_h: ch,
                            bgra: std::sync::Arc::clone(&bgra_arc),
                            will_copy_to_clipboard: want_copy,
                            save_permanent_png,
                            save_name_format: self.config.save_name_format,
                            save_directory: self.config.save_directory.clone(),
                            pre_allocated_save_path: pre_allocated_save_path.clone(),
                            already_written_on_disk,
                            open_in_snipping_tool,
                            send_win_notification: self.config.send_win_notification,
                            snipping_tool_available: self.snipping_tool_available,
                        });
                    }

                    let copied = if want_copy {
                        copy_bgra_to_clipboard(self.hwnd, cw, ch, bgra_arc.as_slice()).is_ok()
                    } else {
                        false
                    };

                    let t = Tr(self.lang);
                    let summary_msg = if open_in_snipping_tool && self.snipping_tool_available {
                        t.status_opened_snip(cw, ch)
                    } else if let Some(ref saved_p) = pre_allocated_save_path {
                        let fname = saved_p
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "PNG".to_string());
                        t.status_saved_named_img(&fname, cw, ch)
                    } else if save_permanent_png {
                        t.status_saved_img(cw, ch)
                    } else if copied {
                        t.status_copied_img(cw, ch)
                    } else {
                        t.status_captured_img(cw, ch)
                    };

                    self.last_outcome = Some(CaptureOutcome {
                        status_line: summary_msg,
                    });
                }

                self.close_overlay();
            }
        }
    }

    fn on_rbutton_up(&mut self) {
        unsafe {
            let _ = ReleaseCapture();
        }
        if self.mode_menu_open {
            self.mode_menu_open = false;
            self.update_hover_states();
            self.invalidate_full();
            return;
        }
        if self.color_picker_active {
            self.color_picker_active = false;
            self.rebuild_top_bar_layout();
            self.refresh_hover_at_cursor();
            self.invalidate_full();
            return;
        }
        match self.phase {
            OverlayPhase::DraggingRect
            | OverlayPhase::DraggingFreeform
            | OverlayPhase::PendingPress
            | OverlayPhase::AdjustingSelection
            | OverlayPhase::DraggingPostBar => {
                self.stop_glow_timer();
                self.discard_unconfirmed_autosave();
                self.selection_local = None;
                self.selected_window_snap = None;
                self.multi_window_snaps.clear();
                self.freeform_pts.clear();
                self.post_buttons.clear();
                self.phase = OverlayPhase::Hovering;
                self.refresh_hover_at_cursor();
                self.update_hover_states();
                self.invalidate_full();
            }
            OverlayPhase::DraggingTopBar => {
                self.phase = OverlayPhase::Hovering;
                self.invalidate_full();
            }
            OverlayPhase::Hovering => {
                self.close_overlay();
            }
            _ => {}
        }
    }

    fn on_key_down(&mut self, vk: u32) {
        if vk == VK_ESCAPE.0 as u32 {
            if self.mode_menu_open {
                self.mode_menu_open = false;
                self.invalidate_full();
            } else {
                self.discard_unconfirmed_autosave();
                self.close_overlay();
            }
            return;
        }
        if matches!(vk, x if x == VK_CONTROL.0 as u32 || x == 0xA2 || x == 0xA3) {
            if self.phase == OverlayPhase::AdjustingSelection && self.can_ctrl_multi_select_windows()
            {
                self.refresh_hover_at_cursor();
                self.update_cursor_shape();
                self.invalidate_full();
            }
            return;
        }
        // Phím `T` (0x54): Xoay vòng nóng giữa các bộ Theme hậu kỳ ngay lúc đang căn chỉnh ảnh!
        if vk == 0x54 && !self.video_mode && self.phase == OverlayPhase::AdjustingSelection {
            self.post_theme = self.post_theme.next_cycle();
            self.rebuild_post_bar_layout();
            self.invalidate_full();
            return;
        }
        if vk == VK_RETURN.0 as u32 && self.has_valid_selection() {
            self.execute_default_confirm();
            return;
        }
        if !self.video_mode && is_vk_down(VK_CONTROL.0 as i32) && self.has_valid_selection() {
            if vk == 0x43 {
                self.execute_post_action(PostBarBtnId::CopyOnly);
                return;
            }
            if vk == 0x53 {
                self.execute_post_action(PostBarBtnId::SavePng);
                return;
            }
        }

        if self.phase == OverlayPhase::AdjustingSelection && self.freeform_pts.is_empty() {
            if let Some(mut r) = self.selection_local {
                let step = if is_vk_down(VK_SHIFT.0 as i32) { 10 } else { 1 };
                let resize_edge = is_vk_down(VK_CONTROL.0 as i32);
                let mut moved = true;
                match vk {
                    x if x == VK_LEFT.0 as u32 => {
                        if resize_edge {
                            r.right = (r.right - step).max(r.left + 2);
                        } else {
                            let d = step.min(r.left);
                            r.left -= d;
                            r.right -= d;
                        }
                    }
                    x if x == VK_RIGHT.0 as u32 => {
                        if resize_edge {
                            r.right = (r.right + step).min(self.vw);
                        } else {
                            let d = step.min(self.vw - r.right);
                            r.left += d;
                            r.right += d;
                        }
                    }
                    x if x == VK_UP.0 as u32 => {
                        if resize_edge {
                            r.bottom = (r.bottom - step).max(r.top + 2);
                        } else {
                            let d = step.min(r.top);
                            r.top -= d;
                            r.bottom -= d;
                        }
                    }
                    x if x == VK_DOWN.0 as u32 => {
                        if resize_edge {
                            r.bottom = (r.bottom + step).min(self.vh);
                        } else {
                            let d = step.min(self.vh - r.bottom);
                            r.top += d;
                            r.bottom += d;
                        }
                    }
                    _ => moved = false,
                }
                if moved {
                    if let Some((snap_rc, _, _)) = self.selected_window_snap {
                        if r != snap_rc {
                            self.selected_window_snap = None;
                        }
                    }
                    self.selection_local = Some(r);
                    self.rebuild_post_bar_layout();
                    if !self.video_mode {
                        self.sync_adjust_clipboard_and_autosave();
                    }
                    self.invalidate_full();
                }
            }
        }
    }

    fn on_key_up(&mut self, vk: u32) {
        if matches!(vk, x if x == VK_CONTROL.0 as u32 || x == 0xA2 || x == 0xA3) {
            if self.phase == OverlayPhase::AdjustingSelection && self.hover_rect_local.is_some() {
                self.hover_rect_local = None;
                self.hover_hwnd = 0;
                self.hover_title.clear();
                self.hover_snap_meta = None;
                self.update_cursor_shape();
                self.invalidate_full();
            }
        }
    }

    fn on_mouse_wheel(&mut self, delta: i16) {
        if (self.phase == OverlayPhase::Hovering || self.is_ctrl_multi_hover_active())
            && !self.mode_menu_open
            && (self.video_mode || matches!(self.active_mode, SnipMode::Smart | SnipMode::Window))
            && delta != 0
        {
            if delta > 0 {
                self.wheel_layer_offset = self.wheel_layer_offset.wrapping_add(1);
            } else {
                self.wheel_layer_offset = self.wheel_layer_offset.wrapping_sub(1);
            }
            self.refresh_hover_at_cursor();
            self.invalidate_full();
        }
    }

    fn update_cursor_shape(&self) {
        unsafe {
            let cursor_id = match self.phase {
                OverlayPhase::DraggingTopBar | OverlayPhase::DraggingPostBar => IDC_SIZEALL,
                _ => {
                    if self.pointer_over_top_chrome(self.cursor_local) {
                        if self.mode_menu_open && pt_in_rect(self.cursor_local, &self.menu_rect) {
                            IDC_HAND
                        } else if let Some(tidx) = self.hovered_top_idx {
                            if self.top_buttons[tidx].gate.enabled {
                                IDC_HAND
                            } else {
                                IDC_NO
                            }
                        } else {
                            IDC_SIZEALL
                        }
                    } else {
                        match self.phase {
                            OverlayPhase::Hovering => {
                                if self.active_mode == SnipMode::Window
                                    && !self.video_mode
                                    && self.hover_rect_local.is_some()
                                    && !self.color_picker_active
                                {
                                    IDC_HAND
                                } else {
                                    IDC_CROSS
                                }
                            }
                            OverlayPhase::PendingPress
                            | OverlayPhase::DraggingRect
                            | OverlayPhase::DraggingFreeform => IDC_CROSS,
                            OverlayPhase::HandingOff => IDC_ARROW,
                            OverlayPhase::MovingOrResizing(h) => handle_to_cursor(h),
                            OverlayPhase::AdjustingSelection => {
                                if pt_in_rect(self.cursor_local, &self.post_bar_rect) {
                                    if let Some(idx) = self.hovered_post_idx {
                                        if self.post_buttons[idx].gate.enabled {
                                            IDC_HAND
                                        } else {
                                            IDC_NO
                                        }
                                    } else {
                                        IDC_SIZEALL
                                    }
                                } else if self.freeform_pts.is_empty() {
                                    if let Some(h) =
                                        self.hit_test_selection_handles(self.cursor_local)
                                    {
                                        handle_to_cursor(h)
                                    } else {
                                        IDC_CROSS
                                    }
                                } else if let Some(sel) = self.selection_local {
                                    if pt_in_rect(self.cursor_local, &sel) {
                                        IDC_SIZEALL
                                    } else {
                                        IDC_CROSS
                                    }
                                } else {
                                    IDC_CROSS
                                }
                            }
                            OverlayPhase::DraggingTopBar | OverlayPhase::DraggingPostBar => {
                                IDC_SIZEALL
                            }
                        }
                    }
                }
            };
            if let Ok(hcur) = LoadCursorW(None, cursor_id) {
                SetCursor(hcur);
            }
        }
    }

    fn sample_rgb_at(&self, pt: POINT) -> (u8, u8, u8) {
        let slice = self.full_dib.as_slice();
        let x = pt.x.clamp(0, self.vw - 1) as usize;
        let y = pt.y.clamp(0, self.vh - 1) as usize;
        let off = (y * (self.vw as usize) + x) * 4;
        if off + 2 < slice.len() {
            (slice[off + 2], slice[off + 1], slice[off])
        } else {
            (0, 0, 0)
        }
    }

    /// Đóng cửa sổ Overlay qua hàng đợi `PostMessageW(WM_CLOSE)` bất đồng bộ:
    /// Ngăn chặn triệt để lỗi Use-After-Free (`0xC0000005`) khi `DestroyWindow` giải phóng `Box<OverlaySession>`
    /// ngay giữa lúc `&mut self` vẫn còn trên ngăn xếp của `on_lbutton_up` / `on_lbutton_down`!
    fn close_overlay(&mut self) {
        if self.closing {
            return;
        }
        self.closing = true;
        self.stop_glow_timer();
        crate::hotkey_hook::HotkeyManager::set_active_overlay_hwnd(None);
        unsafe {
            let _ = ReleaseCapture();
            let _ = ShowWindow(self.hwnd, SW_HIDE);
            let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                self.hwnd,
                windows::Win32::UI::WindowsAndMessaging::WM_CLOSE,
                WPARAM(0),
                LPARAM(0),
            );
        }
    }

    fn invalidate_full(&self) {
        unsafe {
            let _ = InvalidateRect(self.hwnd, None, false);
        }
    }

    /// Tối ưu Dirty-Rect trên màn hình 4K: chỉ BitBlt đúng vùng `rc_paint` thay vì 33 MB toàn màn hình!
    unsafe fn paint(&mut self, hdc_win: HDC, rc_paint: RECT) {
        let clip = intersect_rect(
            &rc_paint,
            &RECT {
                left: 0,
                top: 0,
                right: self.vw,
                bottom: self.vh,
            },
        );
        let cw = clip.right - clip.left;
        let ch = clip.bottom - clip.top;
        if cw <= 0 || ch <= 0 {
            return;
        }

        let hdc_back = CreateCompatibleDC(hdc_win);
        let old_back = SelectObject(hdc_back, self.back_dib.hbitmap);

        let hdc_src = CreateCompatibleDC(hdc_win);
        let old_src = SelectObject(hdc_src, self.dim_dib.hbitmap);
        // Chỉ chép phần nền tối nằm trong vùng bẩn `clip`!
        let _ = BitBlt(
            hdc_back,
            clip.left,
            clip.top,
            cw,
            ch,
            hdc_src,
            clip.left,
            clip.top,
            SRCCOPY,
        );

        // Ma trận Spotlight chuẩn ShareX / Snagit + Windows 11 gốc:
        // - Khi đã kéo vùng chọn (`selection_local`), hoặc ở chế độ `Window`, hoặc ở `Smart` đang rê vào một cửa sổ nổi (< 94% màn hình):
        //   làm sáng rõ 100% đúng cửa sổ / vùng đó (`full_dib`) để người dùng thấy tức thì cửa sổ nào đang được bắt!
        let mon_area = ((self.active_mon_local.right - self.active_mon_local.left).max(1) as i64)
            * ((self.active_mon_local.bottom - self.active_mon_local.top).max(1) as i64);
        let hover_is_sub_screen = self
            .hover_rect_local
            .map(|hr| {
                let ha = ((hr.right - hr.left).max(0) as i64)
                    * ((hr.bottom - hr.top).max(0) as i64);
                ha > 0 && ha * 100 < mon_area * 94
            })
            .unwrap_or(false);

        let spotlight_rect = if self.selection_local.is_some() {
            self.selection_local
        } else if self.active_mode == SnipMode::Window {
            self.hover_rect_local
        } else if (self.video_mode || self.active_mode == SnipMode::Smart) && hover_is_sub_screen {
            self.hover_rect_local
        } else {
            None
        };

        if !self.multi_window_snaps.is_empty() {
            SelectObject(hdc_src, self.full_dib.hbitmap);
            let sel_clip = self
                .selection_local
                .map(|s| intersect_rect(&s, &clip))
                .unwrap_or(clip);
            for w in &self.multi_window_snaps {
                let vis = intersect_rect(&w.rect_local, &sel_clip);
                let vw_vis = vis.right - vis.left;
                let vh_vis = vis.bottom - vis.top;
                if vw_vis > 0 && vh_vis > 0 {
                    let _ = BitBlt(
                        hdc_back,
                        vis.left,
                        vis.top,
                        vw_vis,
                        vh_vis,
                        hdc_src,
                        vis.left,
                        vis.top,
                        SRCCOPY,
                    );
                }
            }
            if self.is_ctrl_multi_hover_active() && hover_is_sub_screen {
                if let Some(hr) = self.hover_rect_local {
                    let vis = intersect_rect(&hr, &clip);
                    let vw_vis = vis.right - vis.left;
                    let vh_vis = vis.bottom - vis.top;
                    if vw_vis > 0 && vh_vis > 0 {
                        let _ = BitBlt(
                            hdc_back,
                            vis.left,
                            vis.top,
                            vw_vis,
                            vh_vis,
                            hdc_src,
                            vis.left,
                            vis.top,
                            SRCCOPY,
                        );
                    }
                }
            }
        } else if let Some(r) = spotlight_rect {
            let vis = intersect_rect(&r, &clip);
            let vw_vis = vis.right - vis.left;
            let vh_vis = vis.bottom - vis.top;
            if vw_vis > 0 && vh_vis > 0 {
                SelectObject(hdc_src, self.full_dib.hbitmap);
                let _ = BitBlt(
                    hdc_back,
                    vis.left,
                    vis.top,
                    vw_vis,
                    vh_vis,
                    hdc_src,
                    vis.left,
                    vis.top,
                    SRCCOPY,
                );
            }
        }

        let _ = SetBkMode(hdc_back, TRANSPARENT);
        let is_adjusting = matches!(
            self.phase,
            OverlayPhase::AdjustingSelection
                | OverlayPhase::DraggingPostBar
                | OverlayPhase::MovingOrResizing(_)
        );

        // Khung viền & Nhãn kích thước cửa sổ khi đang rê chuột bắt cửa sổ (`Hovering` hoặc `Ctrl + Hover` đa cửa sổ):
        if ((self.phase == OverlayPhase::Hovering && self.selection_local.is_none())
            || self.is_ctrl_multi_hover_active())
            && (self.video_mode || matches!(self.active_mode, SnipMode::Smart | SnipMode::Window))
        {
            if let Some(hr) = self.hover_rect_local {
                let s = self.top_bar_scale;
                let sc = |px: i32| ((px as f32) * s).round() as i32;
                let (sr, sg, sb) = self.active_border_rgb_tuple();
                let snap_col = Rgba::rgb(sr, sg, sb);
                let glow_k = (self.config.smart_border_glow_size.min(100) as f32) / 100.0;
                let show_glow = self.config.smart_border_glow && glow_k > 0.005;
                let use_dashed = self.config.smart_border_style == SmartBorderStyle::Dashed;
                {
                    let buf = self.back_dib.as_mut_slice();
                    let border_rc = if hover_is_sub_screen || self.active_mode == SnipMode::Window {
                        hr
                    } else {
                        RECT {
                            left: hr.left + 1,
                            top: hr.top + 1,
                            right: hr.right - 1,
                            bottom: hr.bottom - 1,
                        }
                    };
                    if show_glow {
                        let base_spread = if hover_is_sub_screen || self.active_mode == SnipMode::Window {
                            21.0 * s
                        } else {
                            16.0 * s
                        };
                        let base_alpha = if hover_is_sub_screen || self.active_mode == SnipMode::Window {
                            168.0
                        } else {
                            132.0
                        };
                        draw_colored_outer_glow(
                            buf,
                            self.vw,
                            self.vh,
                            border_rc,
                            base_spread * glow_k,
                            (sr, sg, sb),
                            (base_alpha * glow_k.sqrt()).round().clamp(0.0, 255.0) as u8,
                        );
                    }
                    if use_dashed {
                        draw_dashed_rect_thick(
                            buf,
                            self.vw,
                            self.vh,
                            border_rc,
                            ((2.0 * s).round() as i32).max(2),
                            sc(8).max(6),
                            sc(5).max(4),
                            snap_col,
                            Rgba::rgba(0, 0, 0, 72),
                        );
                    } else {
                        fill_round_rect_aa(
                            buf,
                            self.vw,
                            self.vh,
                            border_rc,
                            0.0,
                            Rgba(0, 0, 0, 0),
                            Some(((2.2 * s).max(1.8), snap_col)),
                        );
                    }
                }

                // Nhãn thông tin cửa sổ tinh gọn (đồng bộ bảng màu Light / Dark của hệ thống)
                if hover_is_sub_screen || self.active_mode == SnipMode::Window {
                    let short_t: String = self.hover_title.chars().take(34).collect();
                    let fb_title = Tr(self.lang).ov_fallback_window_title();
                    let pill_txt = format!(
                        "{} · {}×{}",
                        if short_t.is_empty() { fb_title } else { &short_t },
                        hr.right - hr.left,
                        hr.bottom - hr.top
                    );
                    let f_pill = make_fluent_text_font(sc(12), FW_NORMAL.0 as i32);
                    let old_fp = SelectObject(hdc_back, f_pill);
                    let pw = (measure_text_px(hdc_back, &pill_txt) + sc(18))
                        .min((hr.right - hr.left).max(sc(90)));
                    let ph = sc(24);
                    let px = hr.left.clamp(sc(6), (self.vw - pw - sc(6)).max(sc(6)));
                    let py = if hr.top - ph - sc(5) >= sc(6) {
                        hr.top - ph - sc(5)
                    } else {
                        hr.top + sc(6)
                    };
                    let pill_rc = RECT {
                        left: px,
                        top: py,
                        right: px + pw,
                        bottom: py + ph,
                    };
                    let th = self.theme;
                    {
                        let buf = self.back_dib.as_mut_slice();
                        draw_soft_shadow(buf, self.vw, self.vh, pill_rc, 5.0 * s, 8.0 * s, 2.0 * s, 32);
                        fill_round_rect_aa(
                            buf,
                            self.vw,
                            self.vh,
                            pill_rc,
                            5.0 * s,
                            th.flyout_bg,
                            Some((1.0, th.flyout_stroke)),
                        );
                    }
                    SetTextColor(hdc_back, th.text_primary.to_colorref());
                    let mut trc = pill_rc;
                    let mut wide: Vec<u16> = pill_txt.encode_utf16().chain(std::iter::once(0)).collect();
                    DrawTextW(
                        hdc_back,
                        &mut wide,
                        &mut trc,
                        DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
                    );
                    SelectObject(hdc_back, old_fp);
                    let _ = DeleteObject(f_pill);
                }
            }
        }

        // Vẽ khung vùng chọn & tay nắm + Viền Glow nhấp nháy nhịp thở khi vùng chụp/quay đang đóng băng!
        if !self.freeform_pts.is_empty() {
            let (cr, cg, cb) = self.active_border_rgb_tuple();
            let glow_k = (self.config.smart_border_glow_size.min(100) as f32) / 100.0;
            if is_adjusting && self.config.smart_border_glow && glow_k > 0.005 {
                if let Some(r) = spotlight_rect {
                    let pulse = 0.5 + 0.5 * self.glow_phase.sin();
                    let buf = self.back_dib.as_mut_slice();
                    draw_colored_outer_glow(
                        buf,
                        self.vw,
                        self.vh,
                        r,
                        (20.0 + 10.0 * pulse) * glow_k * self.post_bar_scale,
                        (cr, cg, cb),
                        ((115.0 + 65.0 * pulse) * glow_k.sqrt()).round() as u8,
                    );
                }
            }
            let pen_col = COLORREF(((cb as u32) << 16) | ((cg as u32) << 8) | (cr as u32));
            let pen_style = if self.config.smart_border_style == SmartBorderStyle::Dashed {
                windows::Win32::Graphics::Gdi::PS_DOT
            } else {
                PS_SOLID
            };
            let pen_w = CreatePen(
                pen_style,
                if pen_style == PS_SOLID {
                    (1.8 * self.post_bar_scale).round() as i32
                } else {
                    1
                },
                pen_col,
            );
            let op = SelectObject(hdc_back, pen_w);
            let first = self.freeform_pts[0];
            let _ = MoveToEx(hdc_back, first.x, first.y, None);
            for pt in self.freeform_pts.iter().skip(1) {
                let _ = LineTo(hdc_back, pt.x, pt.y);
            }
            if is_adjusting {
                let _ = LineTo(hdc_back, first.x, first.y);
            }
            SelectObject(hdc_back, op);
            let _ = DeleteObject(pen_w);
        } else if !self.multi_window_snaps.is_empty() && is_adjusting {
            // Chế độ Đa cửa sổ (`Ctrl + Click`): vẽ viền + nhịp thở Glow trên từng cửa sổ được chọn kèm huy hiệu thứ tự #1, #2...
            let s = self.post_bar_scale;
            let sc = |px: i32| ((px as f32) * s).round() as i32;
            let (cr, cg, cb) = self.active_border_rgb_tuple();
            let win_col = Rgba::rgb(cr, cg, cb);
            let pulse = 0.5 + 0.5 * self.glow_phase.sin();
            let glow_k = (self.config.smart_border_glow_size.min(100) as f32) / 100.0;
            let show_glow = self.config.smart_border_glow && glow_k > 0.005;
            let use_dashed = self.config.smart_border_style == SmartBorderStyle::Dashed;

            let f_badge = make_fluent_text_font(sc(11).max(10), FW_SEMIBOLD.0 as i32);
            let old_fb = SelectObject(hdc_back, f_badge);

            let multi_list = self.multi_window_snaps.clone();
            for (idx, w) in multi_list.iter().enumerate() {
                let wr = w.rect_local;
                {
                    let buf = self.back_dib.as_mut_slice();
                    if show_glow {
                        draw_colored_outer_glow(
                            buf,
                            self.vw,
                            self.vh,
                            wr,
                            (16.0 + 8.0 * pulse) * glow_k * s,
                            (cr, cg, cb),
                            ((108.0 + 60.0 * pulse) * glow_k.sqrt()).round().clamp(0.0, 255.0) as u8,
                        );
                    }
                    if use_dashed {
                        draw_dashed_rect_thick(
                            buf,
                            self.vw,
                            self.vh,
                            wr,
                            ((2.0 * s).round() as i32).max(2),
                            sc(8).max(6),
                            sc(5).max(4),
                            win_col,
                            Rgba::rgba(0, 0, 0, 72),
                        );
                    } else {
                        fill_round_rect_aa(
                            buf,
                            self.vw,
                            self.vh,
                            wr,
                            0.0,
                            Rgba(0, 0, 0, 0),
                            Some(((2.2 * s).max(1.8), win_col)),
                        );
                    }
                }

                // Huy hiệu số thứ tự cửa sổ `#1`, `#2`... góc trên-trái mỗi cửa sổ đã chọn
                let badge_txt = format!("#{}", idx + 1);
                let bw = (measure_text_px(hdc_back, &badge_txt) + sc(12)).max(sc(24));
                let bh = sc(20).max(18);
                let bx = (wr.left + sc(6)).clamp(0, (self.vw - bw).max(0));
                let by = (wr.top + sc(6)).clamp(0, (self.vh - bh).max(0));
                let b_rc = RECT {
                    left: bx,
                    top: by,
                    right: bx + bw,
                    bottom: by + bh,
                };
                {
                    let buf = self.back_dib.as_mut_slice();
                    fill_round_rect_aa(
                        buf,
                        self.vw,
                        self.vh,
                        b_rc,
                        4.5 * s,
                        Rgba::rgba(cr, cg, cb, 236),
                        Some((1.0, Rgba::rgba(255, 255, 255, 160))),
                    );
                }
                SetTextColor(hdc_back, COLORREF(0x00FF_FFFF));
                let mut trc = b_rc;
                let mut wide: Vec<u16> = badge_txt.encode_utf16().chain(std::iter::once(0)).collect();
                DrawTextW(
                    hdc_back,
                    &mut wide,
                    &mut trc,
                    DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
                );
            }

            SelectObject(hdc_back, old_fb);
            let _ = DeleteObject(f_badge);

            // Nếu chọn >= 2 cửa sổ, vẽ thêm đường bao mảnh gợi ý khung hợp nhất và 8 tay nắm biên ngoài cùng
            if let Some(r) = spotlight_rect {
                let buf = self.back_dib.as_mut_slice();
                if multi_list.len() >= 2 {
                    draw_dashed_rect_thick(
                        buf,
                        self.vw,
                        self.vh,
                        r,
                        1,
                        sc(6).max(4),
                        sc(6).max(4),
                        Rgba::rgba(255, 255, 255, 110),
                        Rgba::rgba(0, 0, 0, 48),
                    );
                }
                draw_win11_crop_handles(buf, self.vw, self.vh, r, s, win_col);
            }
        } else if let Some(r) = spotlight_rect {
            if is_adjusting {
                self.draw_themed_selection_frame_and_handles(r);
            } else if self.selection_local.is_some() {
                // Đang kéo chuột quét vùng chụp / quay: áp dụng đồng nhất màu viền Chụp/Quay + Nét liền/Nét đứt + Glow!
                let s = self.top_bar_scale;
                let sc = |px: i32| ((px as f32) * s).round() as i32;
                let (cr, cg, cb) = self.active_border_rgb_tuple();
                let sweep_col = Rgba::rgb(cr, cg, cb);
                let glow_k = (self.config.smart_border_glow_size.min(100) as f32) / 100.0;
                let show_glow = self.config.smart_border_glow && glow_k > 0.005;
                let use_dashed = self.config.smart_border_style == SmartBorderStyle::Dashed;
                let buf = self.back_dib.as_mut_slice();
                if show_glow {
                    draw_colored_outer_glow(
                        buf,
                        self.vw,
                        self.vh,
                        r,
                        18.0 * s * glow_k,
                        (cr, cg, cb),
                        (142.0 * glow_k.sqrt()).round().clamp(0.0, 255.0) as u8,
                    );
                }
                if use_dashed {
                    draw_dashed_rect_thick(
                        buf,
                        self.vw,
                        self.vh,
                        r,
                        ((2.0 * s).round() as i32).max(2),
                        sc(8).max(6),
                        sc(5).max(4),
                        sweep_col,
                        Rgba::rgba(0, 0, 0, 72),
                    );
                } else {
                    fill_round_rect_aa(
                        buf,
                        self.vw,
                        self.vh,
                        r,
                        0.0,
                        Rgba(0, 0, 0, 0),
                        Some(((1.8 * s).max(1.2), sweep_col)),
                    );
                }
            }
        }

        if self.is_top_bar_visible() {
            self.draw_win11_top_bar(hdc_back, self.top_bar_scale);
            if self.mode_menu_open {
                self.draw_win11_mode_dropdown(hdc_back, self.top_bar_scale);
            }
        }

        if matches!(
            self.phase,
            OverlayPhase::AdjustingSelection | OverlayPhase::DraggingPostBar
        ) && !self.post_buttons.is_empty()
        {
            self.draw_themed_post_bar(hdc_back);
        }

        // Kết xuất Tooltip độ trễ tự nhiên + hiệu ứng mờ dần (Fade-in / Fade-out) mượt chuẩn Windows 11!
        self.draw_active_tooltip_faded(hdc_back);

        self.last_painted_box = self.compute_current_dirty_box();

        SelectObject(hdc_src, old_src);
        let _ = DeleteDC(hdc_src);

        let _ = BitBlt(
            hdc_win,
            clip.left,
            clip.top,
            cw,
            ch,
            hdc_back,
            clip.left,
            clip.top,
            SRCCOPY,
        );
        SelectObject(hdc_back, old_back);
        let _ = DeleteDC(hdc_back);
    }

    fn active_border_rgb_tuple(&self) -> (u8, u8, u8) {
        let raw = if self.video_mode {
            self.config.video_border_rgb
        } else {
            self.config.smart_border_rgb
        } & 0x00FF_FFFF;
        (
            ((raw >> 16) & 0xFF) as u8,
            ((raw >> 8) & 0xFF) as u8,
            (raw & 0xFF) as u8,
        )
    }

    /// Khung chọn tinh tế chuẩn Microsoft Fluent & 3 nền tảng (Chụp & Quay dùng chung Nét liền/Nét đứt & Glow, chỉ khác màu viền).
    fn draw_themed_selection_frame_and_handles(&mut self, sel: RECT) {
        let s = self.post_bar_scale;
        let sc = |v: f32| (v * s).round() as i32;
        let vw = self.vw;
        let vh = self.vh;
        let pulse = 0.5 + 0.5 * self.glow_phase.sin(); // 0.0 -> 1.0 nhịp thở êm
        let glow_k = (self.config.smart_border_glow_size.min(100) as f32) / 100.0;
        let tight_spread = (17.0 + 9.0 * pulse) * glow_k * s;
        let subtle_alpha = ((112.0 + 66.0 * pulse) * glow_k.sqrt()).round() as u8;
        let (cr, cg, cb) = self.active_border_rgb_tuple();
        let buf = self.back_dib.as_mut_slice();

        let show_glow = self.config.smart_border_glow && glow_k > 0.005;
        let use_dashed = self.config.smart_border_style == SmartBorderStyle::Dashed;

        let draw_sel_stroke = |buf: &mut [u8], col: Rgba| {
            if use_dashed {
                draw_dashed_rect_thick(
                    buf,
                    vw,
                    vh,
                    sel,
                    ((2.0 * s).round() as i32).max(2),
                    sc(7.5).max(6),
                    sc(5.0).max(4),
                    col,
                    Rgba::rgba(0, 0, 0, 72),
                );
            } else {
                fill_round_rect_aa(
                    buf,
                    vw,
                    vh,
                    sel,
                    0.0,
                    Rgba(0, 0, 0, 0),
                    Some(((1.8 * s).max(1.2), col)),
                );
            }
        };

        if self.video_mode {
            if show_glow {
                draw_colored_outer_glow(buf, vw, vh, sel, tight_spread, (cr, cg, cb), subtle_alpha);
            }
            let vid_col = Rgba::rgb(cr, cg, cb);
            draw_sel_stroke(buf, vid_col);
            draw_win11_crop_handles(buf, vw, vh, sel, s, vid_col);
            return;
        }

        match self.post_theme {
            PostCaptureTheme::Win11Fluent => {
                if show_glow {
                    draw_colored_outer_glow(buf, vw, vh, sel, tight_spread, (cr, cg, cb), subtle_alpha);
                }
                let br_col = Rgba::rgb(cr, cg, cb);
                draw_sel_stroke(buf, br_col);
                draw_win11_crop_handles(buf, vw, vh, sel, s, br_col);
            }

            PostCaptureTheme::MacOs => {
                if show_glow {
                    draw_colored_outer_glow(buf, vw, vh, sel, tight_spread, (cr, cg, cb), subtle_alpha);
                }
                if use_dashed {
                    draw_dashed_rect_thick(
                        buf,
                        vw,
                        vh,
                        sel,
                        ((1.8 * s).round() as i32).max(1),
                        sc(6.5).max(5),
                        sc(4.5).max(3),
                        Rgba::rgb(cr, cg, cb),
                        Rgba::rgba(0, 0, 0, 120),
                    );
                } else {
                    fill_round_rect_aa(
                        buf,
                        vw,
                        vh,
                        sel,
                        0.0,
                        Rgba(0, 0, 0, 0),
                        Some(((1.8 * s).max(1.2), Rgba::rgb(cr, cg, cb))),
                    );
                }
                draw_win11_crop_handles(buf, vw, vh, sel, s, Rgba::rgba(0, 0, 0, 95));
            }

            PostCaptureTheme::LinuxGnome => {
                if show_glow {
                    draw_colored_outer_glow(buf, vw, vh, sel, tight_spread, (cr, cg, cb), subtle_alpha);
                }
                draw_sel_stroke(buf, Rgba::rgba(cr, cg, cb, 245));

                let r = sc(5.5).max(5);
                for (px, py) in [
                    (sel.left, sel.top),
                    (sel.right, sel.top),
                    (sel.left, sel.bottom),
                    (sel.right, sel.bottom),
                ] {
                    let hr = RECT {
                        left: px - r,
                        top: py - r,
                        right: px + r,
                        bottom: py + r,
                    };
                    draw_soft_shadow(buf, vw, vh, hr, r as f32, 4.0 * s, 1.0 * s, 48);
                    fill_round_rect_aa(
                        buf,
                        vw,
                        vh,
                        hr,
                        r as f32,
                        Rgba::rgb(255, 255, 255),
                        Some(((1.6 * s).max(1.2), Rgba::rgb(cr, cg, cb))),
                    );
                }
            }

            PostCaptureTheme::HuaweiHarmony => {
                if show_glow {
                    draw_colored_outer_glow(buf, vw, vh, sel, tight_spread, (cr, cg, cb), subtle_alpha);
                }
                draw_sel_stroke(buf, Rgba::rgba(cr, cg, cb, 225));
                draw_huawei_l_corners(
                    buf,
                    vw,
                    vh,
                    sel,
                    sc(13.0).max(10),
                    sc(2.6).max(2),
                    Rgba::rgb(cr, cg, cb),
                );
            }
        }
    }

    /// Kết xuất Thanh Hậu Kỳ theo đúng chuẩn Microsoft Fluent 2 (`Windows 11` gốc) và 3 nền tảng (`macOS` · `Linux` · `Huawei`).
    unsafe fn draw_themed_post_bar(&mut self, hdc: HDC) {
        let s = self.post_bar_scale;
        let sc = |px: i32| ((px as f32) * s).round() as i32;
        let th = self.theme;
        let vw = self.vw;
        let vh = self.vh;
        let bar = self.post_bar_rect;
        let bar_h = bar.bottom - bar.top;

        if self.video_mode {
            let r8 = 8.0 * s;
            let r5 = 5.0 * s;
            {
                let buf = self.back_dib.as_mut_slice();
                draw_soft_shadow(buf, vw, vh, bar, r8, 16.0 * s, 4.0 * s, 44);
                fill_round_rect_aa(
                    buf,
                    vw,
                    vh,
                    bar,
                    r8,
                    th.flyout_bg,
                    Some((1.0, th.flyout_stroke)),
                );

                let div_y0 = bar.top + sc(11);
                let div_y1 = bar.bottom - sc(11);
                draw_v_divider(buf, vw, vh, self.post_divider_x, div_y0, div_y1, th.divider);
                draw_v_divider(buf, vw, vh, self.post_divider2_x, div_y0, div_y1, th.divider);

                for (idx, b) in self.post_buttons.iter().enumerate() {
                    let is_hov = self.hovered_post_idx == Some(idx);
                    match b.visual {
                        PostBtnVisual::Win11IconBtn => {
                            if is_hov && b.gate.enabled {
                                fill_round_rect_aa(buf, vw, vh, b.rect, r5, th.item_hover, None);
                            }
                        }
                        PostBtnVisual::Win11AudioToggle { active } => {
                            if active {
                                fill_round_rect_aa(
                                    buf,
                                    vw,
                                    vh,
                                    b.rect,
                                    r5,
                                    th.card_bg,
                                    Some((1.0, th.card_stroke)),
                                );
                                let iw = sc(12);
                                let ih = sc(3).max(2);
                                let bcx = (b.rect.left + b.rect.right) / 2;
                                fill_round_rect_aa(
                                    buf,
                                    vw,
                                    vh,
                                    RECT {
                                        left: bcx - iw / 2,
                                        top: b.rect.bottom - ih - 1,
                                        right: bcx + iw / 2,
                                        bottom: b.rect.bottom - 1,
                                    },
                                    1.5 * s,
                                    th.accent_indicator,
                                    None,
                                );
                            } else if is_hov && b.gate.enabled {
                                fill_round_rect_aa(buf, vw, vh, b.rect, r5, th.item_hover, None);
                            }
                        }
                        PostBtnVisual::Win11RecordStartPill => {
                            let fill = if !b.gate.enabled {
                                th.disabled_bg
                            } else if is_hov {
                                if th.is_light {
                                    Rgba::rgba(0, 0, 0, 13)
                                } else {
                                    Rgba::rgba(255, 255, 255, 22)
                                }
                            } else {
                                th.card_bg
                            };
                            fill_round_rect_aa(
                                buf,
                                vw,
                                vh,
                                b.rect,
                                r5,
                                fill,
                                Some((1.0, th.card_stroke)),
                            );

                            let dot_r = sc(5).max(4);
                            let dcx = b.rect.left + sc(16);
                            let dcy = (b.rect.top + b.rect.bottom) / 2;
                            let dot_rc = RECT {
                                left: dcx - dot_r,
                                top: dcy - dot_r,
                                right: dcx + dot_r,
                                bottom: dcy + dot_r,
                            };
                            let dot_col = if b.gate.enabled {
                                Rgba::rgb(209, 52, 56)
                            } else {
                                th.text_disabled
                            };
                            fill_round_rect_aa(buf, vw, vh, dot_rc, dot_r as f32, dot_col, None);
                        }
                        _ => {}
                    }
                }

                let gcx = (self.post_grip_rect.left + self.post_grip_rect.right) / 2;
                let gcy = (self.post_grip_rect.top + self.post_grip_rect.bottom) / 2;
                let grip_col = if self.phase == OverlayPhase::DraggingPostBar {
                    if th.is_light {
                        Rgba::rgba(70, 74, 82, 185)
                    } else {
                        Rgba::rgba(230, 232, 240, 185)
                    }
                } else if th.is_light {
                    Rgba::rgba(105, 110, 118, 115)
                } else {
                    Rgba::rgba(210, 214, 224, 115)
                };
                draw_drag_grip_dots(buf, vw, vh, gcx, gcy, s, grip_col);
            }

            let f_icon = make_fluent_icon_font(sc(16));
            let f_txt = make_fluent_text_font(sc(13), FW_NORMAL.0 as i32);
            let f_dim = make_fluent_text_font(sc(12), FW_NORMAL.0 as i32);
            let old_f = SelectObject(hdc, f_icon);

            if let Some(sel) = self.selection_local {
                let even_w = ((sel.right - sel.left) & !1).max(64);
                let even_h = ((sel.bottom - sel.top) & !1).max(64);
                let dim_str = format!("{} × {}", even_w, even_h);
                SelectObject(hdc, f_dim);
                SetTextColor(hdc, th.text_secondary.to_colorref());
                let mut drc = self.post_dim_rect;
                let mut wide: Vec<u16> =
                    dim_str.encode_utf16().chain(std::iter::once(0)).collect();
                DrawTextW(
                    hdc,
                    &mut wide,
                    &mut drc,
                    DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
                );
            }

            for b in &self.post_buttons {
                let fg = match b.visual {
                    _ if !b.gate.enabled => th.text_disabled,
                    PostBtnVisual::Win11AudioToggle { active: false } => th.text_secondary,
                    _ => th.text_primary,
                };
                SetTextColor(hdc, fg.to_colorref());
                match b.visual {
                    PostBtnVisual::Win11IconBtn | PostBtnVisual::Win11AudioToggle { .. } => {
                        SelectObject(hdc, f_icon);
                        draw_centered_glyph(hdc, b.glyph, b.rect);
                    }
                    PostBtnVisual::Win11RecordStartPill => {
                        SelectObject(hdc, f_txt);
                        let mut tr = RECT {
                            left: b.rect.left + sc(27),
                            top: b.rect.top,
                            right: b.rect.right - sc(8),
                            bottom: b.rect.bottom,
                        };
                        let mut wide: Vec<u16> =
                            b.text.encode_utf16().chain(std::iter::once(0)).collect();
                        DrawTextW(
                            hdc,
                            &mut wide,
                            &mut tr,
                            DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
                        );
                    }
                    _ => {}
                }
            }

            SelectObject(hdc, old_f);
            let _ = DeleteObject(f_dim);
            let _ = DeleteObject(f_txt);
            let _ = DeleteObject(f_icon);
            return;
        }

        match self.post_theme {
            PostCaptureTheme::Win11Fluent => {
                // Chuẩn 100% Microsoft Windows 11 `CommandBarFlyout` (giống hệt Thanh chụp đỉnh màn hình gốc)
                let r8 = 8.0 * s;
                let r5 = 5.0 * s;
                {
                    let buf = self.back_dib.as_mut_slice();
                    draw_soft_shadow(buf, vw, vh, bar, r8, 16.0 * s, 4.0 * s, 44);
                    fill_round_rect_aa(
                        buf,
                        vw,
                        vh,
                        bar,
                        r8,
                        th.flyout_bg,
                        Some((1.0, th.flyout_stroke)),
                    );

                    let div_y0 = bar.top + sc(11);
                    let div_y1 = bar.bottom - sc(11);
                    draw_v_divider(buf, vw, vh, self.post_divider_x, div_y0, div_y1, th.divider);
                    draw_v_divider(buf, vw, vh, self.post_divider2_x, div_y0, div_y1, th.divider);

                    for (idx, b) in self.post_buttons.iter().enumerate() {
                        let is_hov = self.hovered_post_idx == Some(idx);
                        match b.visual {
                            PostBtnVisual::Win11IconBtn => {
                                if is_hov && b.gate.enabled {
                                    fill_round_rect_aa(buf, vw, vh, b.rect, r5, th.item_hover, None);
                                }
                            }
                            PostBtnVisual::Win11AccentPill => {
                                let fill = if !b.gate.enabled {
                                    th.disabled_bg
                                } else if is_hov {
                                    th.accent_hover
                                } else {
                                    th.accent
                                };
                                let stroke = if b.gate.enabled {
                                    Some((1.0, Rgba::rgba(255, 255, 255, 36)))
                                } else {
                                    Some((1.0, th.card_stroke))
                                };
                                fill_round_rect_aa(buf, vw, vh, b.rect, r5, fill, stroke);
                            }
                            _ => {}
                        }
                    }
                }

                {
                    let buf = self.back_dib.as_mut_slice();
                    let gcx = (self.post_grip_rect.left + self.post_grip_rect.right) / 2;
                    let gcy = (self.post_grip_rect.top + self.post_grip_rect.bottom) / 2;
                    let grip_col = if self.phase == OverlayPhase::DraggingPostBar {
                        if th.is_light {
                            Rgba::rgba(70, 74, 82, 185)
                        } else {
                            Rgba::rgba(230, 232, 240, 185)
                        }
                    } else if th.is_light {
                        Rgba::rgba(105, 110, 118, 115)
                    } else {
                        Rgba::rgba(210, 214, 224, 115)
                    };
                    draw_drag_grip_dots(buf, vw, vh, gcx, gcy, s, grip_col);
                }

                let f_icon = make_fluent_icon_font(sc(16));
                let f_txt = make_fluent_text_font(sc(13), FW_NORMAL.0 as i32);
                let old_f = SelectObject(hdc, f_icon);

                for b in &self.post_buttons {
                    match b.visual {
                        PostBtnVisual::Win11IconBtn => {
                            let fg = if !b.gate.enabled {
                                th.text_disabled
                            } else {
                                th.text_primary
                            };
                            SelectObject(hdc, f_icon);
                            SetTextColor(hdc, fg.to_colorref());
                            draw_centered_glyph(hdc, b.glyph, b.rect);
                        }
                        PostBtnVisual::Win11AccentPill => {
                            let fg = if !b.gate.enabled {
                                th.text_disabled
                            } else {
                                th.text_on_accent
                            };
                            let ic_rc = RECT {
                                left: b.rect.left + sc(8),
                                top: b.rect.top,
                                right: b.rect.left + sc(28),
                                bottom: b.rect.bottom,
                            };
                            SelectObject(hdc, f_icon);
                            SetTextColor(hdc, fg.to_colorref());
                            draw_centered_glyph(hdc, b.glyph, ic_rc);

                            SelectObject(hdc, f_txt);
                            let mut tr = RECT {
                                left: b.rect.left + sc(30),
                                top: b.rect.top,
                                right: b.rect.right - sc(8),
                                bottom: b.rect.bottom,
                            };
                            let mut wide: Vec<u16> =
                                b.text.encode_utf16().chain(std::iter::once(0)).collect();
                            DrawTextW(
                                hdc,
                                &mut wide,
                                &mut tr,
                                DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
                            );
                        }
                        _ => {}
                    }
                }

                SelectObject(hdc, old_f);
                let _ = DeleteObject(f_txt);
                let _ = DeleteObject(f_icon);
            }

            PostCaptureTheme::MacOs => {
                let rad = 10.0 * s;
                {
                    let buf = self.back_dib.as_mut_slice();
                    draw_soft_shadow(buf, vw, vh, bar, rad, 16.0 * s, 5.0 * s, 60);
                    blur_rect_bgra(buf, vw, vh, bar, sc(6).max(4), rad);
                    fill_round_rect_aa(
                        buf,
                        vw,
                        vh,
                        bar,
                        rad,
                        Rgba::rgba(30, 30, 34, 224),
                        Some((1.0, Rgba::rgba(255, 255, 255, 34))),
                    );

                    draw_v_divider(
                        buf,
                        vw,
                        vh,
                        self.post_divider_x,
                        bar.top + sc(10),
                        bar.bottom - sc(10),
                        Rgba::rgba(255, 255, 255, 32),
                    );

                    for (idx, b) in self.post_buttons.iter().enumerate() {
                        let is_hov = self.hovered_post_idx == Some(idx);
                        match b.visual {
                            PostBtnVisual::MacGhostText => {
                                if is_hov && b.gate.enabled {
                                    fill_round_rect_aa(
                                        buf,
                                        vw,
                                        vh,
                                        b.rect,
                                        6.0 * s,
                                        Rgba::rgba(255, 255, 255, 24),
                                        None,
                                    );
                                }
                            }
                            PostBtnVisual::MacFrostedPrimary => {
                                let fill = if !b.gate.enabled {
                                    Rgba::rgba(255, 255, 255, 14)
                                } else if is_hov {
                                    Rgba::rgba(255, 255, 255, 56)
                                } else {
                                    Rgba::rgba(255, 255, 255, 34)
                                };
                                fill_round_rect_aa(buf, vw, vh, b.rect, 6.0 * s, fill, None);
                            }
                            PostBtnVisual::MacCircleClose => {
                                if is_hov {
                                    let r = ((b.rect.bottom - b.rect.top) as f32) * 0.5;
                                    fill_round_rect_aa(
                                        buf,
                                        vw,
                                        vw.max(vh),
                                        b.rect,
                                        r,
                                        Rgba::rgba(255, 255, 255, 28),
                                        None,
                                    );
                                }
                            }
                            _ => {}
                        }
                    }
                }

                {
                    let buf = self.back_dib.as_mut_slice();
                    let gcx = (self.post_grip_rect.left + self.post_grip_rect.right) / 2;
                    let gcy = (self.post_grip_rect.top + self.post_grip_rect.bottom) / 2;
                    let grip_col = if self.phase == OverlayPhase::DraggingPostBar {
                        Rgba::rgba(235, 235, 242, 190)
                    } else {
                        Rgba::rgba(190, 192, 202, 120)
                    };
                    draw_drag_grip_dots(buf, vw, vh, gcx, gcy, s, grip_col);
                }

                let f_icon = make_fluent_icon_font(sc(14));
                let f_txt = make_fluent_text_font(sc(13), FW_NORMAL.0 as i32);
                let old_f = SelectObject(hdc, f_icon);

                for b in &self.post_buttons {
                    let fg = if !b.gate.enabled {
                        Rgba::rgb(130, 130, 138)
                    } else {
                        Rgba::rgb(245, 245, 248)
                    };
                    SetTextColor(hdc, fg.to_colorref());

                    match b.visual {
                        PostBtnVisual::MacGhostText | PostBtnVisual::MacFrostedPrimary => {
                            let ic = RECT {
                                left: b.rect.left + sc(8),
                                top: b.rect.top,
                                right: b.rect.left + sc(25),
                                bottom: b.rect.bottom,
                            };
                            SelectObject(hdc, f_icon);
                            draw_centered_glyph(hdc, b.glyph, ic);
                            SelectObject(hdc, f_txt);
                            let mut tr = RECT {
                                left: b.rect.left + sc(27),
                                top: b.rect.top,
                                right: b.rect.right - sc(6),
                                bottom: b.rect.bottom,
                            };
                            let mut wide: Vec<u16> =
                                b.text.encode_utf16().chain(std::iter::once(0)).collect();
                            DrawTextW(
                                hdc,
                                &mut wide,
                                &mut tr,
                                DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
                            );
                        }
                        PostBtnVisual::MacCircleClose => {
                            SelectObject(hdc, f_icon);
                            draw_centered_glyph(hdc, b.glyph, b.rect);
                        }
                        _ => {}
                    }
                }

                SelectObject(hdc, old_f);
                let _ = DeleteObject(f_txt);
                let _ = DeleteObject(f_icon);
            }

            PostCaptureTheme::LinuxGnome => {
                let rad = (bar_h as f32) * 0.5;
                let sub_track = self.post_sub_track_rect;
                let sub_rad = ((sub_track.bottom - sub_track.top) as f32) * 0.5;
                {
                    let buf = self.back_dib.as_mut_slice();
                    draw_soft_shadow(buf, vw, vh, bar, rad, 16.0 * s, 5.0 * s, 60);
                    blur_rect_bgra(buf, vw, vh, bar, sc(6).max(4), rad);
                    fill_round_rect_aa(
                        buf,
                        vw,
                        vh,
                        bar,
                        rad,
                        Rgba::rgba(34, 34, 38, 236),
                        Some((1.0, Rgba::rgba(255, 255, 255, 26))),
                    );
                    fill_round_rect_aa(
                        buf,
                        vw,
                        vh,
                        sub_track,
                        sub_rad,
                        Rgba::rgba(255, 255, 255, 20),
                        None,
                    );

                    for (idx, b) in self.post_buttons.iter().enumerate() {
                        let is_hov = self.hovered_post_idx == Some(idx);
                        let br = ((b.rect.bottom - b.rect.top) as f32) * 0.5;
                        match b.visual {
                            PostBtnVisual::GnomeTrackCircle | PostBtnVisual::GnomeCircleClose => {
                                if is_hov && b.gate.enabled {
                                    fill_round_rect_aa(
                                        buf,
                                        vw,
                                        vh,
                                        b.rect,
                                        br,
                                        Rgba::rgba(255, 255, 255, 32),
                                        None,
                                    );
                                }
                            }
                            PostBtnVisual::GnomeBlueShutter => {
                                let fill = if !b.gate.enabled {
                                    Rgba::rgba(255, 255, 255, 20)
                                } else if is_hov {
                                    Rgba::rgb(74, 148, 238)
                                } else {
                                    Rgba::rgb(53, 132, 228)
                                };
                                fill_round_rect_aa(buf, vw, vh, b.rect, br, fill, None);
                            }
                            _ => {}
                        }
                    }
                }

                {
                    let buf = self.back_dib.as_mut_slice();
                    let gcx = (self.post_grip_rect.left + self.post_grip_rect.right) / 2;
                    let gcy = (self.post_grip_rect.top + self.post_grip_rect.bottom) / 2;
                    let grip_col = if self.phase == OverlayPhase::DraggingPostBar {
                        Rgba::rgba(235, 235, 242, 190)
                    } else {
                        Rgba::rgba(185, 188, 198, 120)
                    };
                    draw_drag_grip_dots(buf, vw, vh, gcx, gcy, s, grip_col);
                }

                let f_icon = make_fluent_icon_font(sc(15));
                let f_dim = make_fluent_text_font(sc(12), FW_NORMAL.0 as i32);
                let old_f = SelectObject(hdc, f_icon);

                if let Some(sel) = self.selection_local {
                    let dim_str = format!("{}×{}", sel.right - sel.left, sel.bottom - sel.top);
                    SelectObject(hdc, f_dim);
                    SetTextColor(hdc, Rgba::rgb(185, 185, 195).to_colorref());
                    let mut drc = self.post_dim_rect;
                    let mut wide: Vec<u16> =
                        dim_str.encode_utf16().chain(std::iter::once(0)).collect();
                    DrawTextW(
                        hdc,
                        &mut wide,
                        &mut drc,
                        DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
                    );
                }

                SelectObject(hdc, f_icon);
                for b in &self.post_buttons {
                    let fg = if !b.gate.enabled {
                        Rgba::rgb(110, 110, 118)
                    } else {
                        Rgba::rgb(248, 248, 250)
                    };
                    SetTextColor(hdc, fg.to_colorref());
                    draw_centered_glyph(hdc, b.glyph, b.rect);
                }
                SelectObject(hdc, old_f);
                let _ = DeleteObject(f_dim);
                let _ = DeleteObject(f_icon);
            }

            PostCaptureTheme::HuaweiHarmony => {
                let rad = (bar_h as f32) * 0.5;
                {
                    let buf = self.back_dib.as_mut_slice();
                    draw_soft_shadow(buf, vw, vh, bar, rad, 16.0 * s, 4.0 * s, 44);
                    blur_rect_bgra(buf, vw, vh, bar, sc(6).max(4), rad);
                    fill_round_rect_aa(
                        buf,
                        vw,
                        vh,
                        bar,
                        rad,
                        Rgba::rgba(250, 250, 252, 244),
                        Some((1.0, Rgba::rgba(0, 0, 0, 22))),
                    );

                    draw_v_divider(
                        buf,
                        vw,
                        vh,
                        self.post_divider_x,
                        bar.top + sc(11),
                        bar.bottom - sc(11),
                        Rgba::rgba(0, 0, 0, 24),
                    );

                    for (idx, b) in self.post_buttons.iter().enumerate() {
                        let is_hov = self.hovered_post_idx == Some(idx);
                        let br = ((b.rect.bottom - b.rect.top) as f32) * 0.5;
                        match b.visual {
                            PostBtnVisual::HuaweiSoftOcrChip => {
                                let fill = if !b.gate.enabled {
                                    Rgba::rgba(0, 0, 0, 10)
                                } else if is_hov {
                                    Rgba::rgba(10, 89, 247, 34)
                                } else {
                                    Rgba::rgba(10, 89, 247, 20)
                                };
                                fill_round_rect_aa(buf, vw, vh, b.rect, br, fill, None);
                            }
                            PostBtnVisual::HuaweiCircleIcon => {
                                if is_hov && b.gate.enabled {
                                    fill_round_rect_aa(
                                        buf,
                                        vw,
                                        vh,
                                        b.rect,
                                        br,
                                        Rgba::rgba(0, 0, 0, 14),
                                        None,
                                    );
                                }
                            }
                            PostBtnVisual::HuaweiSolidCapsule => {
                                let fill = if is_hov {
                                    Rgba::rgb(28, 104, 255)
                                } else {
                                    Rgba::rgb(10, 89, 247)
                                };
                                fill_round_rect_aa(buf, vw, vh, b.rect, br, fill, None);
                            }
                            _ => {}
                        }
                    }
                }

                {
                    let buf = self.back_dib.as_mut_slice();
                    let gcx = (self.post_grip_rect.left + self.post_grip_rect.right) / 2;
                    let gcy = (self.post_grip_rect.top + self.post_grip_rect.bottom) / 2;
                    let grip_col = if self.phase == OverlayPhase::DraggingPostBar {
                        Rgba::rgba(65, 72, 84, 185)
                    } else {
                        Rgba::rgba(110, 118, 130, 118)
                    };
                    draw_drag_grip_dots(buf, vw, vh, gcx, gcy, s, grip_col);
                }

                let f_icon = make_fluent_icon_font(sc(15));
                let f_txt = make_fluent_text_font(sc(13), FW_NORMAL.0 as i32);
                let old_f = SelectObject(hdc, f_icon);

                for b in &self.post_buttons {
                    match b.visual {
                        PostBtnVisual::HuaweiSoftOcrChip => {
                            let fg = if b.gate.enabled {
                                Rgba::rgb(10, 89, 247)
                            } else {
                                Rgba::rgb(150, 155, 165)
                            };
                            let ic = RECT {
                                left: b.rect.left + sc(8),
                                top: b.rect.top,
                                right: b.rect.left + sc(26),
                                bottom: b.rect.bottom,
                            };
                            SelectObject(hdc, f_icon);
                            SetTextColor(hdc, fg.to_colorref());
                            draw_centered_glyph(hdc, b.glyph, ic);

                            SelectObject(hdc, f_txt);
                            let mut tr = RECT {
                                left: b.rect.left + sc(28),
                                top: b.rect.top,
                                right: b.rect.right - sc(10),
                                bottom: b.rect.bottom,
                            };
                            let mut wide: Vec<u16> =
                                b.text.encode_utf16().chain(std::iter::once(0)).collect();
                            DrawTextW(
                                hdc,
                                &mut wide,
                                &mut tr,
                                DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
                            );
                        }
                        PostBtnVisual::HuaweiCircleIcon => {
                            SelectObject(hdc, f_icon);
                            SetTextColor(hdc, Rgba::rgb(28, 32, 38).to_colorref());
                            draw_centered_glyph(hdc, b.glyph, b.rect);
                        }
                        PostBtnVisual::HuaweiSolidCapsule => {
                            SelectObject(hdc, f_txt);
                            SetTextColor(hdc, Rgba::rgb(255, 255, 255).to_colorref());
                            let mut tr = b.rect;
                            let mut wide: Vec<u16> =
                                b.text.encode_utf16().chain(std::iter::once(0)).collect();
                            DrawTextW(
                                hdc,
                                &mut wide,
                                &mut tr,
                                DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
                            );
                        }
                        _ => {}
                    }
                }

                SelectObject(hdc, old_f);
                let _ = DeleteObject(f_txt);
                let _ = DeleteObject(f_icon);
            }
        }
    }

    unsafe fn draw_win11_top_bar(&mut self, hdc: HDC, scale: f32) {
        let sc = |px: i32| ((px as f32) * scale).round() as i32;
        let th = self.theme;
        let vw = self.vw;
        let vh = self.vh;
        let bar = self.top_bar_rect;
        let seg_track = self.top_seg_track_rect;
        let r8 = 8.0 * scale;
        let r5 = 5.0 * scale;

        {
            let buf = self.back_dib.as_mut_slice();
            draw_soft_shadow(buf, vw, vh, bar, r8, 16.0 * scale, 4.0 * scale, 44);
            fill_round_rect_aa(
                buf,
                vw,
                vh,
                bar,
                r8,
                th.flyout_bg,
                Some((1.0, th.flyout_stroke)),
            );

            fill_round_rect_aa(buf, vw, vh, seg_track, r5, th.subtle_track, None);

            let div_y0 = bar.top + sc(13);
            let div_y1 = bar.bottom - sc(13);
            let div1_x = seg_track.right + sc(6);
            draw_v_divider(buf, vw, vh, div1_x, div_y0, div_y1, th.divider);
            if self.video_mode {
                if let Some(fs_btn) = self.top_buttons.get(2) {
                    let div2_x = fs_btn.rect.right + sc(6);
                    draw_v_divider(buf, vw, vh, div2_x, div_y0, div_y1, th.divider);
                }
            } else if self.top_buttons.len() >= 6 {
                let div2_x = self.top_buttons[3].rect.right + sc(6);
                let div3_x = self.top_buttons[5].rect.right + sc(6);
                draw_v_divider(buf, vw, vh, div2_x, div_y0, div_y1, th.divider);
                draw_v_divider(buf, vw, vh, div3_x, div_y0, div_y1, th.divider);
            }

            // Thẻ nổi + thanh chỉ báo xanh trượt mượt hai chiều giữa [📷 Chụp ảnh] <-> [🎥 Quay phim] chuẩn WinUI 3!
            if self.top_buttons.len() >= 2 && (!self.color_picker_active || self.video_mode) {
                let u = self.seg_anim_pos.clamp(0.0, 1.0);
                // Smoothstep bậc 3 hai chiều tự nhiên
                let ease = u * u * (3.0 - 2.0 * u);
                let r_snip = self.top_buttons[0].rect;
                let r_rec = self.top_buttons[1].rect;
                let slide_rc = RECT {
                    left: ((r_snip.left as f32) + ((r_rec.left - r_snip.left) as f32) * ease).round()
                        as i32,
                    top: r_snip.top,
                    right: ((r_snip.right as f32) + ((r_rec.right - r_snip.right) as f32) * ease)
                        .round() as i32,
                    bottom: r_snip.bottom,
                };
                fill_round_rect_aa(
                    buf,
                    vw,
                    vh,
                    slide_rc,
                    r5,
                    th.card_bg,
                    Some((1.0, th.card_stroke)),
                );
                let moving = (self.seg_anim_pos - self.seg_anim_target).abs() > 0.01;
                let stretch = if moving {
                    (1.0 - (2.0 * u - 1.0).abs()) * (sc(8) as f32)
                } else {
                    0.0
                };
                let ind_w = sc(16) + (stretch.round() as i32);
                let ind_h = sc(3).max(2);
                let bcx = (slide_rc.left + slide_rc.right) / 2;
                let ind_rc = RECT {
                    left: bcx - ind_w / 2,
                    top: slide_rc.bottom - ind_h - 1,
                    right: bcx + ind_w / 2,
                    bottom: slide_rc.bottom - 1,
                };
                fill_round_rect_aa(
                    buf,
                    vw,
                    vh,
                    ind_rc,
                    (ind_h as f32) * 0.5,
                    th.accent_indicator,
                    None,
                );
            }

            for (idx, b) in self.top_buttons.iter().enumerate() {
                let is_hov = self.hovered_top_idx == Some(idx);
                let is_seg_active = (b.id == TopBarBtnId::SegSnip && !self.video_mode && !self.color_picker_active)
                    || (b.id == TopBarBtnId::SegRecord && self.video_mode);
                let is_active_card = (b.id == TopBarBtnId::ColorPicker && self.color_picker_active)
                    || (b.id == TopBarBtnId::TextExtractor && self.instant_ocr_mode);

                if is_active_card {
                    fill_round_rect_aa(
                        buf,
                        vw,
                        vh,
                        b.rect,
                        r5,
                        th.card_bg,
                        Some((1.0, th.card_stroke)),
                    );
                    let ind_w = sc(16);
                    let ind_h = sc(3).max(2);
                    let bcx = (b.rect.left + b.rect.right) / 2;
                    let ind_rc = RECT {
                        left: bcx - ind_w / 2,
                        top: b.rect.bottom - ind_h - 1,
                        right: bcx + ind_w / 2,
                        bottom: b.rect.bottom - 1,
                    };
                    fill_round_rect_aa(
                        buf,
                        vw,
                        vh,
                        ind_rc,
                        (ind_h as f32) * 0.5,
                        th.accent_indicator,
                        None,
                    );
                } else if is_hov
                    && b.gate.enabled
                    && !is_seg_active
                    && !((self.seg_anim_pos - self.seg_anim_target).abs() > 0.02
                        && matches!(b.id, TopBarBtnId::SegSnip | TopBarBtnId::SegRecord))
                {
                    fill_round_rect_aa(buf, vw, vh, b.rect, r5, th.item_hover, None);
                }

                if b.id == TopBarBtnId::ToggleAdjust && self.config.freeze_and_adjust && b.gate.enabled {
                    let ind_w = sc(12);
                    let ind_h = sc(3).max(2);
                    let bcx = (b.rect.left + b.rect.right) / 2;
                    let ind_rc = RECT {
                        left: bcx - ind_w / 2,
                        top: b.rect.bottom - ind_h - 2,
                        right: bcx + ind_w / 2,
                        bottom: b.rect.bottom - 2,
                    };
                    fill_round_rect_aa(buf, vw, vh, ind_rc, 1.5 * scale, th.accent_indicator, None);
                }
            }
        }

        {
            let buf = self.back_dib.as_mut_slice();
            let gcx = (self.top_grip_rect.left + self.top_grip_rect.right) / 2;
            let gcy = (self.top_grip_rect.top + self.top_grip_rect.bottom) / 2;
            let grip_col = if self.phase == OverlayPhase::DraggingTopBar {
                if th.is_light {
                    Rgba::rgba(70, 74, 82, 185)
                } else {
                    Rgba::rgba(230, 232, 240, 185)
                }
            } else if th.is_light {
                Rgba::rgba(105, 110, 118, 115)
            } else {
                Rgba::rgba(210, 214, 224, 115)
            };
            draw_drag_grip_dots(buf, vw, vh, gcx, gcy, scale, grip_col);
        }

        let f_icon = make_fluent_icon_font(sc(16));
        let f_chev = make_fluent_icon_font(sc(10));
        let old_f = SelectObject(hdc, f_icon);
        for b in &self.top_buttons {
            let col = if !b.gate.enabled {
                th.text_disabled
            } else {
                th.text_primary
            };
            SetTextColor(hdc, col.to_colorref());

            match b.id {
                TopBarBtnId::SegSnip => draw_centered_glyph(hdc, "\u{E722}", b.rect),
                TopBarBtnId::SegRecord => draw_centered_glyph(hdc, "\u{E714}", b.rect),
                TopBarBtnId::VideoFullScreen => draw_centered_glyph(hdc, "\u{E9A6}", b.rect),
                TopBarBtnId::ModeDropdown => {
                    let left_part = RECT {
                        left: b.rect.left + sc(4),
                        top: b.rect.top,
                        right: b.rect.right - sc(16),
                        bottom: b.rect.bottom,
                    };
                    SelectObject(hdc, f_icon);
                    draw_centered_glyph(hdc, self.active_mode.fluent_glyph(), left_part);

                    let chev_part = RECT {
                        left: b.rect.right - sc(18),
                        top: b.rect.top + sc(1),
                        right: b.rect.right - sc(3),
                        bottom: b.rect.bottom,
                    };
                    SelectObject(hdc, f_chev);
                    draw_centered_glyph(hdc, "\u{E70D}", chev_part);
                    SelectObject(hdc, f_icon);
                }
                TopBarBtnId::ToggleAdjust => draw_centered_glyph(hdc, "\u{E7A8}", b.rect),
                TopBarBtnId::ColorPicker => draw_centered_glyph(hdc, "\u{EF3C}", b.rect),
                TopBarBtnId::TextExtractor => draw_centered_glyph(hdc, "\u{EE6F}", b.rect),
                TopBarBtnId::Close => draw_centered_glyph(hdc, "\u{E711}", b.rect),
            }
        }

        SelectObject(hdc, old_f);
        let _ = DeleteObject(f_chev);
        let _ = DeleteObject(f_icon);
    }

    unsafe fn draw_win11_mode_dropdown(&mut self, hdc: HDC, scale: f32) {
        let sc = |px: i32| ((px as f32) * scale).round() as i32;
        let th = self.theme;
        let vw = self.vw;
        let vh = self.vh;
        let mr = self.menu_rect;
        let r8 = 8.0 * scale;
        let r5 = 5.0 * scale;

        {
            let buf = self.back_dib.as_mut_slice();
            draw_soft_shadow(buf, vw, vh, mr, r8, 18.0 * scale, 6.0 * scale, 52);
            fill_round_rect_aa(
                buf,
                vw,
                vh,
                mr,
                r8,
                th.flyout_bg,
                Some((1.0, th.flyout_stroke)),
            );

            for (idx, it) in self.menu_items.iter().enumerate() {
                let is_sel = it.mode == self.active_mode;
                let is_hov = self.hovered_menu_idx == Some(idx);

                if is_hov || is_sel {
                    let fill = if is_hov {
                        th.item_hover
                    } else if th.is_light {
                        Rgba::rgba(0, 0, 0, 7)
                    } else {
                        Rgba::rgba(255, 255, 255, 10)
                    };
                    fill_round_rect_aa(buf, vw, vh, it.rect, r5, fill, None);
                }

                if is_sel {
                    let pill_h = sc(16);
                    let pill_w = sc(3).max(3);
                    let icy = (it.rect.top + it.rect.bottom) / 2;
                    let pill_rc = RECT {
                        left: it.rect.left,
                        top: icy - pill_h / 2,
                        right: it.rect.left + pill_w,
                        bottom: icy + pill_h / 2,
                    };
                    fill_round_rect_aa(buf, vw, vh, pill_rc, 1.5 * scale, th.accent_indicator, None);
                }
            }
        }

        let f_icon = make_fluent_icon_font(sc(16));
        let f_txt = make_fluent_text_font(sc(14), FW_NORMAL.0 as i32);
        let old_f = SelectObject(hdc, f_icon);
        SetTextColor(hdc, th.text_primary.to_colorref());

        for it in &self.menu_items {
            let icon_box = RECT {
                left: it.rect.left + sc(10),
                top: it.rect.top,
                right: it.rect.left + sc(38),
                bottom: it.rect.bottom,
            };
            SelectObject(hdc, f_icon);
            draw_centered_glyph(hdc, it.mode.fluent_glyph(), icon_box);

            SelectObject(hdc, f_txt);
            let mut txt_rc = RECT {
                left: it.rect.left + sc(42),
                top: it.rect.top,
                right: it.rect.right - sc(8),
                bottom: it.rect.bottom,
            };
            let mut wide: Vec<u16> = it
                .mode
                .label(self.lang)
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            DrawTextW(
                hdc,
                &mut wide,
                &mut txt_rc,
                DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
            );
        }

        SelectObject(hdc, old_f);
        let _ = DeleteObject(f_txt);
        let _ = DeleteObject(f_icon);
    }

    /// Kết xuất Tooltip với độ trễ tự nhiên + hiệu ứng mờ dần & trượt vi mô (`PopupThemeTransition`) chuẩn WinUI 3!
    unsafe fn draw_active_tooltip_faded(&mut self, hdc: HDC) {
        if self.tooltip_alpha <= 0.01 {
            return;
        }
        let Some(spec) = self.tooltip_active_spec.clone() else {
            return;
        };

        let raw_a = self.tooltip_alpha.clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - raw_a).powi(3);
        let scale = spec.scale;
        let sc = |px: i32| ((px as f32) * scale).round() as i32;
        let th = self.theme;
        let f_tip = make_fluent_text_font(sc(12), FW_NORMAL.0 as i32);
        let old_f = SelectObject(hdc, f_tip);

        let tw = measure_text_px(hdc, &spec.text) + sc(22);
        let th_px = sc(28);
        let float_dy = (((1.0 - ease) * 2.5 * scale).round() as i32)
            * if spec.above_bar { 1 } else { -1 };
        let left = (spec.center_x - tw / 2).clamp(sc(8), (self.vw - tw - sc(8)).max(sc(8)));
        let top = (spec.top_y + float_dy).clamp(sc(8), (self.vh - th_px - sc(8)).max(sc(8)));
        let rc = RECT {
            left,
            top,
            right: left + tw,
            bottom: top + th_px,
        };

        let blend_rc = inflate_rect(rc, sc(16).max(12), self.vw, self.vh);
        let bw_box = (blend_rc.right - blend_rc.left).max(0) as usize;
        let bh_box = (blend_rc.bottom - blend_rc.top).max(0) as usize;
        let stride = (self.vw as usize) * 4;

        let mut saved_bg: Vec<u8> = Vec::new();
        if ease < 0.995 && bw_box > 0 && bh_box > 0 {
            saved_bg.resize(bw_box * bh_box * 4, 0);
            let buf = self.back_dib.as_slice();
            for ry in 0..bh_box {
                let src_off = ((blend_rc.top as usize) + ry) * stride + (blend_rc.left as usize) * 4;
                let dst_off = ry * bw_box * 4;
                saved_bg[dst_off..dst_off + bw_box * 4]
                    .copy_from_slice(&buf[src_off..src_off + bw_box * 4]);
            }
        }

        {
            let buf = self.back_dib.as_mut_slice();
            draw_soft_shadow(buf, self.vw, self.vh, rc, 6.0 * scale, 10.0 * scale, 3.0 * scale, 36);
            fill_round_rect_aa(
                buf,
                self.vw,
                self.vh,
                rc,
                6.0 * scale,
                th.flyout_bg,
                Some((1.0, th.flyout_stroke)),
            );
        }

        SetTextColor(hdc, th.text_primary.to_colorref());
        let mut txt_rc = rc;
        let mut wide: Vec<u16> = spec.text.encode_utf16().chain(std::iter::once(0)).collect();
        DrawTextW(
            hdc,
            &mut wide,
            &mut txt_rc,
            DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
        );

        if !saved_bg.is_empty() {
            let w_fg = (ease * 256.0).round().clamp(0.0, 256.0) as u32;
            let w_bg = 256u32.saturating_sub(w_fg);
            let buf = self.back_dib.as_mut_slice();
            for ry in 0..bh_box {
                let row_off = ((blend_rc.top as usize) + ry) * stride + (blend_rc.left as usize) * 4;
                let sav_off = ry * bw_box * 4;
                for i in 0..(bw_box * 4) {
                    let fg_v = buf[row_off + i] as u32;
                    let bg_v = saved_bg[sav_off + i] as u32;
                    buf[row_off + i] = ((fg_v * w_fg + bg_v * w_bg + 128) >> 8) as u8;
                }
            }
        }

        SelectObject(hdc, old_f);
        let _ = DeleteObject(f_tip);
    }
}

/// Lấy khung màn hình (trong hệ tọa độ lớp phủ) và hệ số DPI chính xác của đúng chiếc màn hình chứa điểm `screen_pt`!
fn query_monitor_local_and_scale(
    screen_pt: POINT,
    vx: i32,
    vy: i32,
    vw: i32,
    vh: i32,
) -> (RECT, f32) {
    unsafe {
        let hmon = MonitorFromPoint(screen_pt, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let mon_local = if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            RECT {
                left: mi.rcMonitor.left - vx,
                top: mi.rcMonitor.top - vy,
                right: mi.rcMonitor.right - vx,
                bottom: mi.rcMonitor.bottom - vy,
            }
        } else {
            RECT {
                left: 0,
                top: 0,
                right: vw,
                bottom: vh,
            }
        };

        let mut dx: u32 = 0;
        let mut dy: u32 = 0;
        let scale = if GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy).is_ok() && dx > 0
        {
            (dx as f32 / 96.0).clamp(1.0, 4.0)
        } else {
            let sys = GetDpiForSystem();
            if sys == 0 {
                1.0
            } else {
                (sys as f32 / 96.0).clamp(1.0, 4.0)
            }
        };

        (mon_local, scale)
    }
}

unsafe extern "system" fn overlay_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_CREATE {
        let cs = &*(lparam.0 as *const CREATESTRUCTW);
        let ptr = cs.lpCreateParams as *mut OverlaySession;
        if !ptr.is_null() {
            (*ptr).hwnd = hwnd;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, ptr as isize);
        }
        return LRESULT(0);
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlaySession;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    if msg == windows::Win32::UI::WindowsAndMessaging::WM_CLOSE {
        let _ = DestroyWindow(hwnd);
        return LRESULT(0);
    }
    if (*ptr).closing && msg != WM_DESTROY {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let sess = &mut *ptr;

    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_SETTINGCHANGE => {
            sess.theme = FluentTheme::resolve(sess.config.theme_mode);
            sess.lang = sess.config.ui_lang();
            sess.rebuild_top_bar_layout();
            if sess.phase == OverlayPhase::AdjustingSelection {
                sess.rebuild_post_bar_layout();
            }
            sess.invalidate_full();
            LRESULT(0)
        }
        WM_SETCURSOR => {
            sess.update_cursor_shape();
            LRESULT(1)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            sess.paint(hdc, ps.rcPaint);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let pt = unpack_point(lparam);
            sess.on_mouse_move(pt);
            sess.update_cursor_shape();
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let pt = unpack_point(lparam);
            sess.on_lbutton_down(pt);
            if !sess.closing {
                sess.update_cursor_shape();
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let pt = unpack_point(lparam);
            sess.on_lbutton_up(pt);
            if !sess.closing {
                sess.update_cursor_shape();
            }
            LRESULT(0)
        }
        WM_LBUTTONDBLCLK => {
            let pt = unpack_point(lparam);
            if sess.is_top_bar_visible() && pt_in_rect(pt, &sess.top_grip_rect) {
                sess.config.top_bar_anchor = None;
                persist_bar_positions_only(sess.config.top_bar_anchor, sess.config.post_bar_anchor);
                sess.rebuild_top_bar_layout();
                sess.invalidate_full();
            } else if sess.phase == OverlayPhase::AdjustingSelection
                && pt_in_rect(pt, &sess.post_grip_rect)
            {
                sess.config.post_bar_anchor = None;
                persist_bar_positions_only(sess.config.top_bar_anchor, sess.config.post_bar_anchor);
                sess.rebuild_post_bar_layout();
                sess.invalidate_full();
            } else if sess.has_valid_selection()
                && !sess.pointer_over_top_chrome(pt)
                && !pt_in_rect(pt, &sess.post_bar_rect)
            {
                sess.execute_default_confirm();
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_GLOW_PULSE {
                sess.glow_phase += 0.18;
                if sess.glow_phase > std::f32::consts::TAU {
                    sess.glow_phase -= std::f32::consts::TAU;
                }
                if let Some(sel) = sess.selection_local {
                    let pad = ((40.0 * sess.post_bar_scale).round() as i32).max(36);
                    let glow_dirty = union_rect(
                        inflate_rect(sel, pad, sess.vw, sess.vh),
                        inflate_rect(sess.post_bar_rect, pad, sess.vw, sess.vh),
                    );
                    let _ = InvalidateRect(hwnd, Some(&glow_dirty), false);
                }
            } else if wparam.0 == TIMER_RECORD_SWITCH {
                let diff = sess.seg_anim_target - sess.seg_anim_pos;
                if diff.abs() <= 0.16 {
                    sess.seg_anim_pos = sess.seg_anim_target;
                    let _ = KillTimer(hwnd, TIMER_RECORD_SWITCH);
                } else {
                    sess.seg_anim_pos += diff.signum() * 0.16;
                }
                let tb_dirty = inflate_rect(sess.top_bar_rect, 16, sess.vw, sess.vh);
                let _ = InvalidateRect(hwnd, Some(&tb_dirty), false);
            } else if wparam.0 == TIMER_TOOLTIP_ANIM {
                let now = overlay_now_ms();
                let mut changed = false;
                if sess.tooltip_current_anchor.is_some() {
                    if now.saturating_sub(sess.tooltip_hover_start_ms) >= TOOLTIP_INITIAL_DELAY_MS {
                        let prev = sess.tooltip_alpha;
                        sess.tooltip_alpha = (sess.tooltip_alpha + 0.15).min(1.0);
                        sess.tooltip_last_visible_ms = now;
                        changed = (sess.tooltip_alpha - prev).abs() > 0.001;
                        if sess.tooltip_alpha >= 0.999 {
                            sess.tooltip_alpha = 1.0;
                            let _ = KillTimer(hwnd, TIMER_TOOLTIP_ANIM);
                        }
                    }
                } else {
                    let prev = sess.tooltip_alpha;
                    sess.tooltip_alpha = (sess.tooltip_alpha - 0.18).max(0.0);
                    changed = (sess.tooltip_alpha - prev).abs() > 0.001;
                    if sess.tooltip_alpha <= 0.005 {
                        sess.tooltip_alpha = 0.0;
                        sess.tooltip_active_spec = None;
                        let _ = KillTimer(hwnd, TIMER_TOOLTIP_ANIM);
                    }
                }
                if changed {
                    if let Some(ref spec) = sess.tooltip_active_spec {
                        let s = spec.scale;
                        let half_w = ((210.0 * s).round() as i32).max(180);
                        let hh = ((52.0 * s).round() as i32).max(44);
                        let tip_dirty = RECT {
                            left: (spec.center_x - half_w).clamp(0, sess.vw),
                            top: (spec.top_y - 16).clamp(0, sess.vh),
                            right: (spec.center_x + half_w).clamp(0, sess.vw),
                            bottom: (spec.top_y + hh).clamp(0, sess.vh),
                        };
                        let _ = InvalidateRect(hwnd, Some(&tip_dirty), false);
                    } else {
                        let d = sess.compute_current_dirty_box();
                        let _ = InvalidateRect(hwnd, Some(&d), false);
                    }
                }
            }
            LRESULT(0)
        }
        WM_RBUTTONDOWN => LRESULT(0),
        WM_RBUTTONUP => {
            sess.on_rbutton_up();
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as i16;
            sess.on_mouse_wheel(delta);
            LRESULT(0)
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            sess.on_key_down(wparam.0 as u32);
            LRESULT(0)
        }
        WM_KEYUP | WM_SYSKEYUP => {
            sess.on_key_up(wparam.0 as u32);
            LRESULT(0)
        }
        WM_DESTROY => {
            crate::hotkey_hook::HotkeyManager::set_active_overlay_hwnd(None);
            let _ = KillTimer(hwnd, TIMER_GLOW_PULSE);
            let _ = KillTimer(hwnd, TIMER_RECORD_SWITCH);
            let _ = KillTimer(hwnd, TIMER_TOOLTIP_ANIM);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            let boxed = Box::from_raw(ptr);
            let notify_hwnd = boxed.notify_hub_hwnd;
            let report = OverlayFinishReport {
                top_bar_anchor: boxed.config.top_bar_anchor,
                post_bar_anchor: boxed.config.post_bar_anchor,
                updated_theme: boxed.post_theme,
                updated_audio_prefs: (
                    boxed.config.record_system_audio,
                    boxed.config.record_mic_audio,
                ),
                start_video_rect_screen: boxed.pending_video_start_screen_rect,
                outcome: boxed.last_outcome,
            };
            let report_ptr = Box::into_raw(Box::new(report)) as isize;
            let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                notify_hwnd,
                WM_APP_OVERLAY_FINISHED,
                WPARAM(0),
                LPARAM(report_ptr),
            );
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn pt_in_rect(pt: POINT, r: &RECT) -> bool {
    pt.x >= r.left && pt.x < r.right && pt.y >= r.top && pt.y < r.bottom
}

fn unpack_point(lparam: LPARAM) -> POINT {
    let x = (lparam.0 & 0xFFFF) as i16 as i32;
    let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
    POINT { x, y }
}

fn normalize_rect(x1: i32, y1: i32, x2: i32, y2: i32, max_w: i32, max_h: i32) -> RECT {
    let left = x1.min(x2).clamp(0, max_w);
    let right = x1.max(x2).clamp(0, max_w);
    let top = y1.min(y2).clamp(0, max_h);
    let bottom = y1.max(y2).clamp(0, max_h);
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

fn inflate_rect(r: RECT, pad: i32, max_w: i32, max_h: i32) -> RECT {
    if r.right <= r.left || r.bottom <= r.top {
        return RECT::default();
    }
    RECT {
        left: (r.left - pad).clamp(0, max_w),
        top: (r.top - pad).clamp(0, max_h),
        right: (r.right + pad).clamp(0, max_w),
        bottom: (r.bottom + pad).clamp(0, max_h),
    }
}

fn union_rect(a: RECT, b: RECT) -> RECT {
    let a_empty = a.right <= a.left || a.bottom <= a.top;
    let b_empty = b.right <= b.left || b.bottom <= b.top;
    if a_empty {
        return b;
    }
    if b_empty {
        return a;
    }
    RECT {
        left: a.left.min(b.left),
        top: a.top.min(b.top),
        right: a.right.max(b.right),
        bottom: a.bottom.max(b.bottom),
    }
}

fn bounds_of_points(pts: &[POINT]) -> Option<RECT> {
    if pts.is_empty() {
        return None;
    }
    let mut l = i32::MAX;
    let mut t = i32::MAX;
    let mut r = i32::MIN;
    let mut b = i32::MIN;
    for p in pts {
        l = l.min(p.x);
        t = t.min(p.y);
        r = r.max(p.x);
        b = b.max(p.y);
    }
    Some(RECT {
        left: l,
        top: t,
        right: r,
        bottom: b,
    })
}

fn handle_to_cursor(h: ResizeHandle) -> PCWSTR {
    match h {
        ResizeHandle::TopLeft | ResizeHandle::BottomRight => IDC_SIZENWSE,
        ResizeHandle::TopRight | ResizeHandle::BottomLeft => IDC_SIZENESW,
        ResizeHandle::Top | ResizeHandle::Bottom => IDC_SIZENS,
        ResizeHandle::Left | ResizeHandle::Right => IDC_SIZEWE,
        ResizeHandle::InsideMove => IDC_SIZEALL,
    }
}

fn is_vk_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

pub unsafe fn measure_text_px(hdc: HDC, text: &str) -> i32 {
    let wide: Vec<u16> = text.encode_utf16().collect();
    if wide.is_empty() {
        return 0;
    }
    let mut sz = SIZE::default();
    if GetTextExtentPoint32W(hdc, &wide, &mut sz).as_bool() {
        sz.cx
    } else {
        (text.chars().count() as i32) * 8
    }
}

unsafe fn draw_centered_glyph(hdc: HDC, glyph: &str, mut rc: RECT) {
    let mut wide: Vec<u16> = glyph.encode_utf16().chain(std::iter::once(0)).collect();
    DrawTextW(
        hdc,
        &mut wide,
        &mut rc,
        DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
    );
}

fn overlay_now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
