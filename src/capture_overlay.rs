mod photo;
mod ocr_review;
use ocr_review::{BlurItem, BlurMode};
use crate::capture_target::VideoRequest;
mod toolbar;
mod typing;
mod geometry;
mod marks;
mod history;
use history::AnnotationHistory;
use geometry::apply_annot_rect_resize;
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
    GetAsyncKeyState, ReleaseCapture, SetCapture, SetFocus, VK_BACK, VK_CONTROL, VK_DELETE,
    VK_DOWN, VK_ESCAPE, VK_LEFT, VK_MENU, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CallWindowProcW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DestroyWindow, GetCursorPos, GetSystemMetrics, GetWindowLongPtrW, KillTimer, LoadCursorW, MoveWindow, RegisterClassExW, SendMessageW, SetCursor,
    SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow,
    TrackPopupMenu, CREATESTRUCTW, CS_DBLCLKS, CS_HREDRAW, CS_VREDRAW, ES_AUTOVSCROLL,
    ES_MULTILINE, GWLP_USERDATA, GWLP_WNDPROC, HWND_TOPMOST, IDC_ARROW, IDC_CROSS, IDC_HAND,
    IDC_IBEAM, IDC_NO, IDC_SIZEALL, IDC_SIZENESW, IDC_SIZENS, IDC_SIZENWSE, IDC_SIZEWE,
    MF_SEPARATOR, MF_STRING, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN, SWP_SHOWWINDOW, SW_HIDE, SW_SHOW, TPM_LEFTALIGN, TPM_NONOTIFY,
    TPM_RETURNCMD, TPM_RIGHTBUTTON, TPM_TOPALIGN, WINDOW_STYLE, WM_CHAR, WM_CLEAR, WM_CREATE,
    WM_CUT, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT, WM_PASTE, WM_RBUTTONDOWN, WM_RBUTTONUP,
    WM_SETCURSOR, WM_SETTINGCHANGE, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER, WNDCLASSEXW, WNDPROC,
    WS_CHILD, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};

use crate::annotations::{
    compute_thinking_body_from_tip_drag, draw_freehand_wave_glyph,
    draw_thinking_cloud_button_glyph, draw_trash_delete_glyph, map_crlf_utf16_sel_to_lf_bytes,
    measure_thinking_box_min_height, render_annotations_cached_onto_bgra,
    render_annotations_onto_bgra, smooth_freehand_points, AnnotResizeHandle, AnnotationHitKind,
    draw_mark_glyph, AnnotationItem, AnnotationRenderCache, AnnotationTool, HighlightShape,
    ThinkingEditVisual, ToolSizes, HIGHLIGHT_COLOR_PRESETS, MARKER_YELLOW, THINKING_CLOUD_STYLES,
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
const TIMER_CARET_BLINK: usize = 804;
const TIMER_CLIPBOARD_SYNC: usize = 805;
/// Balloons wrap like the hidden EDIT. Plain text wraps only at the capture edge, so its
/// EDIT must not wrap, or Home/End would stop at line breaks nobody sees.
const BALLOON_EDIT_W: i32 = 260;
const TEXT_EDIT_W: i32 = 32000;
const EM_SETSEL_MSG: u32 = 0x00B1;
#[cfg(test)]
const EM_GETSEL_MSG: u32 = 0x00B0;
#[cfg(test)]
use windows::Win32::UI::WindowsAndMessaging::{GetWindowTextLengthW, GetWindowTextW};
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
    DrawingHighlight,
    DrawingFreehand,
    DrawingThinkingCloud,
    DrawingLine,
    PlacingNumber,
    InteractingAnnotation {
        idx: usize,
        kind: AnnotationHitKind,
    },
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
    Blur(BlurMode),
    ToggleEditor,
    Shape(HighlightShape),
    Freehand,
    Tool(AnnotationTool),
    ToggleToolHighlight,
    ToggleToolThinking,
    UndoAnnotation,
    RedoAnnotation,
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
enum AnnotSubAction {
    SelectHighlightShape(HighlightShape),
    SelectHighlightFreehand,
    SelectTool(AnnotationTool),
    SelectSize(i32),
    SelectHighlightColor(u32),
    SelectThinkingStyle(usize),
    DeleteSelectedAnnotation,
}

#[derive(Debug, Clone)]
struct AnnotSubBtnBox {
    action: AnnotSubAction,
    rect: RECT,
    selected: bool,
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
    AnnotSubBtn(usize),
    /// `None` is the drag handle.
    BlurTray(Option<BlurItem>),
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
struct WindowSnap {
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
    is_active_toggle: bool,
}

pub struct CaptureOutcome {
    pub status_line: String,
}

pub struct OverlayFinishReport {
    pub top_bar_anchor: Option<NormBarAnchor>,
    pub post_bar_anchor: Option<NormBarAnchor>,
    pub updated_theme: PostCaptureTheme,
    pub updated_audio_prefs: (bool, bool),
    pub video_request: Option<VideoRequest>,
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
    // Creation failures are owned by launch, not WM_NCDESTROY.
    window_owns_session: bool,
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

    photo: Option<photo::Photo>,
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
    notes_from_ocr: bool,
    guide_start: u64,
    guide_edit: bool,
    guide_rect: RECT,
    review: Option<ocr_review::Review>,

    cursor_local: POINT,
    press_local: POINT,
    last_drag_local: POINT,
    bar_drag_grab_offset: POINT,
    wheel_layer_offset: usize,

    hover_rect_local: Option<RECT>,
    hover_hwnd: isize,
    hover_title: String,
    hover_snap_meta: Option<(SnapLayerKind, f32, f32)>,
    selected_window_snap: Option<WindowSnap>,
    multi_window_snaps: Vec<WindowSnap>,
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
    post_divider3_x: i32,
    post_close_divider_x: i32,
    post_buttons: Vec<PostBarBtnBox>,
    hovered_post_idx: Option<usize>,

    // Hệ thống Ghi chú nhanh (`Khoanh khung` / `Khoanh tự do` + Đám mây `Thinking Box` + Lịch sử Tiến/Lùi)
    annot_tool: AnnotationTool,
    highlight_shape: HighlightShape,
    highlight_rgb: u32,
    marker_rgb: u32,
    tool_sizes: ToolSizes,
    wheel_rest: i32,
    last_size_edit: Option<(usize, u64)>,
    thinking_style_idx: usize,
    annotations: Vec<AnnotationItem>,
    history: AnnotationHistory,
    pending_pre_action_snapshot: Option<Vec<AnnotationItem>>,
    selected_annot_idx: Option<usize>,
    editing_annot_idx: Option<usize>,
    annot_drag_origin_rect: RECT,
    annot_drag_origin_tail: POINT,
    annot_drag_origin_pts: Vec<POINT>,
    annot_drag_origin_item: Option<AnnotationItem>,
    annot_subbar_rect: RECT,
    annot_sub_dividers: Vec<i32>,
    annot_size_label: Option<(RECT, i32)>,
    post_group_divider_x: i32,
    annot_sub_buttons: Vec<AnnotSubBtnBox>,
    hovered_annot_sub_idx: Option<usize>,
    annot_cache: AnnotationRenderCache,
    text_edit_hwnd: HWND,
    /// Set only while the app is elevated and notes were typed.
    note_input: Option<crate::note_input::NoteInput>,
    note_input_failures: u8,
    composing_note: bool,
    orig_edit_wndproc: isize,
    caret_visible: bool,
    edit_sel_range: (usize, usize),
    clipboard_sync_pending: bool,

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
    pending_video_request: Option<VideoRequest>,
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

            // Hidden test capture: no desktop pixels, enumeration or foreground changes.
            let synthetic = cfg!(test) && notify_hub_hwnd.0.is_null();
            let (vx, vy, vw, vh) = if synthetic { (0, 0, 640, 360) } else { (vx, vy, vw, vh) };
            let candidates = if synthetic { Vec::new() } else { enumerate_snap_candidates(exclude_hwnds) };

            let hdc_screen = GetDC(HWND::default());
            let hdc_mem = CreateCompatibleDC(hdc_screen);

            let mut full_dib = DibBuffer::new(hdc_screen, vw, vh)?;
            if synthetic {
                full_dib.as_mut_slice().fill(255);
            } else {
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
                if config.capture_show_cursor {
                    crate::screen_recorder::draw_live_cursor_onto_dc(hdc_mem, vx, vy);
                }
                SelectObject(hdc_mem, old_obj);
            }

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

            let ocr_default = config.ocr_default && !initial_video;
            let mut session = Box::new(OverlaySession {
                window_owns_session: false,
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
                photo: None,
                full_dib,
                dim_dib,
                back_dib,
                candidates,
                phase: OverlayPhase::Hovering,
                active_mode: initial_mode,
                post_theme: initial_post_theme,
                mode_menu_open: false,
                color_picker_active: false,
                instant_ocr_mode: ocr_default,
                notes_from_ocr: false,
                guide_start: overlay_now_ms(),
                guide_edit: false,
                guide_rect: RECT::default(),
                review: None,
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
                post_divider3_x: 0,
            post_close_divider_x: 0,
                post_buttons: Vec::new(),
                hovered_post_idx: None,
                annot_tool: AnnotationTool::None,
                highlight_shape: HighlightShape::RoundedRect,
                highlight_rgb: HIGHLIGHT_COLOR_PRESETS[0],
                marker_rgb: MARKER_YELLOW,
                tool_sizes: ToolSizes::default(),
                wheel_rest: 0,
                last_size_edit: None,
                thinking_style_idx: 0,
                annotations: Vec::new(),
                history: AnnotationHistory::default(),
                pending_pre_action_snapshot: None,
                selected_annot_idx: None,
                editing_annot_idx: None,
                annot_drag_origin_rect: RECT::default(),
                annot_drag_origin_tail: POINT::default(),
                annot_drag_origin_pts: Vec::new(),
                annot_drag_origin_item: None,
                annot_subbar_rect: RECT::default(),
                annot_sub_dividers: Vec::new(),
                annot_size_label: None,
                post_group_divider_x: 0,
                annot_sub_buttons: Vec::new(),
                hovered_annot_sub_idx: None,
                annot_cache: AnnotationRenderCache::new(),
                text_edit_hwnd: HWND::default(),
                note_input: None,
                note_input_failures: 0,
                composing_note: false,
                orig_edit_wndproc: 0,
                caret_visible: true,
                edit_sel_range: (0, 0),
                clipboard_sync_pending: false,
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
                pending_video_request: None,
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

            (*raw_ptr).window_owns_session = true;
            if synthetic { return Ok(hwnd); }
            let _ = SetWindowPos(hwnd, HWND_TOPMOST, vx, vy, vw, vh, SWP_SHOWWINDOW);
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);

            let sess_ref = &mut *(GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlaySession);
            sess_ref.restart_guide();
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
        let btn_gap = sc(8);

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
        x += mode_btn_w + div_margin * 2 + 1;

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
        x += icon_btn_w + btn_gap;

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
        x += icon_btn_w + btn_gap;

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
        self.post_divider3_x = 0;
        self.post_close_divider_x = 0;
        self.annot_subbar_rect = RECT::default();
        self.annot_sub_dividers.clear();
        self.annot_size_label = None;
        self.annot_sub_buttons.clear();
        self.hovered_annot_sub_idx = None;

        if !matches!(
            self.phase,
            OverlayPhase::AdjustingSelection
                | OverlayPhase::DraggingPostBar
                | OverlayPhase::DrawingHighlight
                | OverlayPhase::DrawingFreehand
                | OverlayPhase::DrawingThinkingCloud
                | OverlayPhase::DrawingLine
                | OverlayPhase::PlacingNumber
                | OverlayPhase::InteractingAnnotation { .. }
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
        if !self.unified() && ((mon_w as f32) / s) < 1024.0 {
            s *= 0.9;
        }
        if self.notes_from_ocr && !self.unified() {
            // Side by side when both fit at full size, otherwise one above the other.
            let mon_w = sel_mon.right - sel_mon.left;
            let tray = self.review.as_ref().map_or(0, |r| r.controls_width(sel_mon, self.top_bar_scale, false));
            if tray + 12 + (540.0 * s) as i32 > mon_w {
                s = s.min(((mon_w - 16) as f32 / 540.0).max(0.65));
            }
        }
        self.post_bar_scale = s;
        let sc = |px: i32| ((px as f32) * s).round() as i32;
        let grip_w = sc(16);

        let t = Tr(self.lang);
        let hl_mode = self.annot_tool.highlight_mode_code();
        let hl_active = hl_mode > 0 || self.annot_tool.is_mark();
        let is_freehand = hl_mode == 2;
        let thk_active = self.annot_tool == AnnotationTool::ThinkingCloud;
        let gates: OverlayUiGates = compute_overlay_ui_gates(OverlayGateInput {
            lang: self.lang,
            has_valid_selection: true,
            snipping_tool_available: self.snipping_tool_available,
            handoff_busy: false,
            highlight_mode: hl_mode,
            thinking_tool_active: thk_active,
            undo_count: self.history.undo_count(),
            redo_count: self.history.redo_count(),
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

            let (bar_left, bar_top) = if is_fullscreen_sel && !self.notes_from_ocr && self.config.post_bar_anchor.is_none()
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
                is_active_toggle: false,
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
                is_active_toggle: sys_on,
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
                is_active_toggle: mic_on,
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
                is_active_toggle: false,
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
                is_active_toggle: false,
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
                is_active_toggle: false,
            });
            self.update_hover_states();
            return;
        }

        match self.post_theme {
            PostCaptureTheme::Win11Fluent => self.layout_editor(sel, sel_mon, gates),
            PostCaptureTheme::MacOs => {
                let pad_x = sc(8);
                let pad_y = sc(6);
                let btn_h = sc(30);
                let icon_w = sc(30);
                let bar_h = btn_h + pad_y * 2;
                let gap = sc(4);
                let div_gap = sc(7);
                let lbl_hl = t.ov_btn_highlight(is_freehand);
                let lbl_thk = t.ov_btn_thinking();
                let lbl_ok = t.ov_btn_ok();
                let lbl_save = t.ov_btn_save();
                let lbl_retake = t.ov_btn_retake();

                let (w_hl, w_thk, w_ok, w_save, w_redo, w_open) = unsafe {
                    let hdc = GetDC(self.hwnd);
                    let f_txt = make_fluent_text_font(sc(13), FW_NORMAL.0 as i32);
                    let old = SelectObject(hdc, f_txt);
                    let hl = measure_text_px(hdc, lbl_hl) + sc(32);
                    let tk = measure_text_px(hdc, lbl_thk) + sc(32);
                    let c = measure_text_px(hdc, lbl_ok) + sc(34);
                    let sv = measure_text_px(hdc, lbl_save) + sc(34);
                    let rd = measure_text_px(hdc, lbl_retake) + sc(34);
                    let op = measure_text_px(hdc, "Snipping Tool") + sc(38);
                    SelectObject(hdc, old);
                    let _ = DeleteObject(f_txt);
                    let _ = ReleaseDC(self.hwnd, hdc);
                    (hl, tk, c, sv, rd, op)
                };
                let close_d = sc(28);
                let total_w = sc(6)
                    + grip_w
                    + sc(4)
                    + w_hl
                    + gap
                    + w_thk
                    + gap
                    + icon_w * 2
                    + gap
                    + div_gap * 2
                    + 1
                    + w_ok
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
                    id: PostBarBtnId::ToggleToolHighlight,
                    rect: RECT {
                        left: x,
                        top: y0,
                        right: x + w_hl,
                        bottom: y1,
                    },
                    gate: gates.act_annotate_highlight,
                    visual: PostBtnVisual::MacGhostText,
                    glyph: "\u{F407}",
                    text: lbl_hl,
                    is_active_toggle: hl_active,
                });
                x += w_hl + gap;

                self.post_buttons.push(PostBarBtnBox {
                    id: PostBarBtnId::ToggleToolThinking,
                    rect: RECT {
                        left: x,
                        top: y0,
                        right: x + w_thk,
                        bottom: y1,
                    },
                    gate: gates.act_annotate_thinking,
                    visual: PostBtnVisual::MacGhostText,
                    glyph: "\u{E8BD}",
                    text: lbl_thk,
                    is_active_toggle: thk_active,
                });
                x += w_thk + gap;

                self.post_buttons.push(PostBarBtnBox {
                    id: PostBarBtnId::UndoAnnotation,
                    rect: RECT {
                        left: x,
                        top: y0,
                        right: x + icon_w,
                        bottom: y1,
                    },
                    gate: gates.act_undo_annotation,
                    visual: PostBtnVisual::MacGhostText,
                    glyph: "\u{E7A7}",
                    text: "",
                    is_active_toggle: false,
                });
                x += icon_w + gap;

                self.post_buttons.push(PostBarBtnBox {
                    id: PostBarBtnId::RedoAnnotation,
                    rect: RECT {
                        left: x,
                        top: y0,
                        right: x + icon_w,
                        bottom: y1,
                    },
                    gate: gates.act_redo_annotation,
                    visual: PostBtnVisual::MacGhostText,
                    glyph: "\u{E7A6}",
                    text: "",
                    is_active_toggle: false,
                });
                x += icon_w + div_gap;
                self.post_divider3_x = x;
                x += 1 + div_gap;

                self.post_buttons.push(PostBarBtnBox {
                    id: PostBarBtnId::CopyOnly,
                    rect: RECT {
                        left: x,
                        top: y0,
                        right: x + w_ok,
                        bottom: y1,
                    },
                    gate: gates.act_copy_only,
                    visual: PostBtnVisual::MacGhostText,
                    glyph: toolbar::OK_GLYPH,
                    text: lbl_ok,
                    is_active_toggle: false,
                });
                x += w_ok + gap;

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
                    is_active_toggle: false,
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
                    is_active_toggle: false,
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
                    is_active_toggle: false,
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
                    is_active_toggle: false,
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
                let track_w = track_pad * 2 + circle_d * 7 + gap * 6;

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
                for (id, gl, gate, act) in [
                    (
                        PostBarBtnId::ToggleToolHighlight,
                        "\u{F407}",
                        gates.act_annotate_highlight,
                        hl_active,
                    ),
                    (
                        PostBarBtnId::ToggleToolThinking,
                        "\u{E8BD}",
                        gates.act_annotate_thinking,
                        thk_active,
                    ),
                    (
                        PostBarBtnId::UndoAnnotation,
                        "\u{E7A7}",
                        gates.act_undo_annotation,
                        false,
                    ),
                    (
                        PostBarBtnId::RedoAnnotation,
                        "\u{E7A6}",
                        gates.act_redo_annotation,
                        false,
                    ),
                    (PostBarBtnId::CopyOnly, toolbar::OK_GLYPH, gates.act_copy_only, false),
                    (PostBarBtnId::SavePng, "\u{E896}", gates.act_save_png, false),
                    (PostBarBtnId::Reselect, "\u{E722}", gates.act_reselect, false),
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
                        is_active_toggle: act,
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
                    is_active_toggle: false,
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
                    is_active_toggle: false,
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
                    is_active_toggle: false,
                });
                x += ocr_w + div_gap;
                self.post_divider_x = x;
                x += 1 + div_gap;

                for (id, gl, gate, act) in [
                    (
                        PostBarBtnId::ToggleToolHighlight,
                        "\u{F407}",
                        gates.act_annotate_highlight,
                        hl_active,
                    ),
                    (
                        PostBarBtnId::ToggleToolThinking,
                        "\u{E8BD}",
                        gates.act_annotate_thinking,
                        thk_active,
                    ),
                    (
                        PostBarBtnId::UndoAnnotation,
                        "\u{E7A7}",
                        gates.act_undo_annotation,
                        false,
                    ),
                    (
                        PostBarBtnId::RedoAnnotation,
                        "\u{E7A6}",
                        gates.act_redo_annotation,
                        false,
                    ),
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
                        is_active_toggle: act,
                    });
                    x += icon_d + gap;
                }
                x = x - gap + div_gap;
                self.post_divider3_x = x;
                x += 1 + div_gap;

                for (id, gl, gate) in [
                    (PostBarBtnId::CopyOnly, toolbar::OK_GLYPH, gates.act_copy_only),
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
                        is_active_toggle: false,
                    });
                    x += icon_d + gap;
                }
                x += sc(6) - gap;

                let finish_gate = if self
                    .config
                    .after_screenshot_action
                    .auto_opens_snipping_tool()
                    && self.snipping_tool_available
                {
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
                    is_active_toggle: false,
                });
            }
        }

        self.rebuild_annot_subbar_layout(&sel, &sel_mon);
        self.update_hover_states();
    }

    fn rebuild_annot_subbar_layout(&mut self, sel: &RECT, sel_mon: &RECT) {
        self.annot_subbar_rect = RECT::default();
        self.annot_sub_dividers.clear();
        self.annot_size_label = None;
        self.annot_sub_buttons.clear();

        if self.video_mode {
            return;
        }

        let selected_is_thinking = self
            .selected_annot_idx
            .and_then(|idx| self.annotations.get(idx))
            .map(|it| matches!(it, AnnotationItem::ThinkingCloud { .. }))
            .unwrap_or(false);

        let show_thinking_palette = if selected_is_thinking {
            true
        } else if self.annot_tool == AnnotationTool::ThinkingCloud {
            true
        } else if self.annot_tool != AnnotationTool::None {
            false
        } else if self.selected_annot_idx.is_some() {
            false
        } else {
            return;
        };

        let has_selected_item = self
            .selected_annot_idx
            .map(|i| i < self.annotations.len())
            .unwrap_or(false);

        let s = self.post_bar_scale;
        let sc = |px: i32| ((px as f32) * s).round() as i32;
        let sub_h = sc(32);
        let pad_x = sc(8);
        let dot_sz = sc(20);
        let shape_w = sc(28);
        let gap = sc(6);
        let del_extra = if has_selected_item {
            sc(5) + 1 + sc(5) + shape_w
        } else {
            0
        };

        let dots = if show_thinking_palette {
            THINKING_CLOUD_STYLES.len()
        } else {
            HIGHLIGHT_COLOR_PRESETS.len()
        } as i32;
        let dots_w = dot_sz * dots + gap * (dots - 1);
        let sizes = if show_thinking_palette {
            &[][..]
        } else {
            crate::annotations::size_presets(self.focus_size().0)
        };
        let (size_w, size_gap, value_w) = (sc(26), sc(2), sc(26));
        let sizes_w = if sizes.is_empty() {
            0
        } else {
            sc(8) + 1 + sc(8) + (size_w + size_gap) * sizes.len() as i32 + value_w
        };
        let tools_w = if show_thinking_palette || self.unified() {
            0
        } else {
            let tools = 3 + AnnotationTool::MARKS.len() as i32;
            shape_w * tools + gap * (tools - 1) + sc(10) + 1
        };
        let base_w = pad_x * 2 + tools_w + dots_w + sizes_w;
        let total_w = base_w + del_extra;

        let min_x = sel_mon.left + sc(8);
        let max_x = (sel_mon.right - total_w - sc(8)).max(min_x);
        let sub_left = if self.unified() {
            // Center under the note tools, from the note switch to the line before Undo.
            // The delete button is left out so the colors stay put when it appears.
            let first = self.post_buttons.iter().find(|b| b.id == PostBarBtnId::ToggleEditor);
            let left = first.map_or(self.post_bar_rect.left, |b| b.rect.left);
            (left + self.post_divider_x) / 2 - base_w / 2
        } else {
            (self.post_bar_rect.left + self.post_bar_rect.right) / 2 - total_w / 2
        }
        .clamp(min_x, max_x);

        let bar_is_above_sel = self.post_bar_rect.bottom <= sel.top + sc(4);
        let sub_top = if (self.unified() || self.notes_from_ocr || !bar_is_above_sel)
            && self.post_bar_rect.bottom + sc(6) + sub_h <= sel_mon.bottom - sc(6)
        {
            self.post_bar_rect.bottom + sc(6)
        } else {
            (self.post_bar_rect.top - sc(6) - sub_h).max(sel_mon.top + sc(6))
        };

        self.annot_subbar_rect = RECT {
            left: sub_left,
            top: sub_top,
            right: sub_left + total_w,
            bottom: sub_top + sub_h,
        };

        let cy = sub_top + sub_h / 2;
        let mut x = sub_left + pad_x;

        if show_thinking_palette {
            let active_style = self
                .selected_annot_idx
                .and_then(|idx| match self.annotations.get(idx) {
                    Some(AnnotationItem::ThinkingCloud { style_idx, .. }) => Some(*style_idx),
                    _ => None,
                })
                .unwrap_or(self.thinking_style_idx);

            for i in 0..THINKING_CLOUD_STYLES.len() {
                self.annot_sub_buttons.push(AnnotSubBtnBox {
                    action: AnnotSubAction::SelectThinkingStyle(i),
                    rect: RECT {
                        left: x,
                        top: cy - dot_sz / 2,
                        right: x + dot_sz,
                        bottom: cy + dot_sz / 2,
                    },
                    selected: active_style == i,
                });
                x += dot_sz + gap;
            }
        } else {
            let selected_item = self.selected_annot_idx.and_then(|i| self.annotations.get(i));
            let focus = self.focus_tool();
            let active_shape = match selected_item {
                Some(AnnotationItem::HighlightBox { shape, .. }) => *shape,
                _ => self.highlight_shape,
            };
            let active_rgb = selected_item
                .and_then(|it| it.rgb())
                .unwrap_or_else(|| self.tool_rgb(self.annot_tool));

            if !self.unified() {
                for sh in [HighlightShape::RoundedRect, HighlightShape::Ellipse] {
                    self.annot_sub_buttons.push(AnnotSubBtnBox {
                        action: AnnotSubAction::SelectHighlightShape(sh),
                        rect: RECT {
                            left: x,
                            top: cy - sc(12),
                            right: x + shape_w,
                            bottom: cy + sc(12),
                        },
                        selected: focus == AnnotationTool::HighlightShape && active_shape == sh,
                    });
                    x += shape_w + gap;
                }
                self.annot_sub_buttons.push(AnnotSubBtnBox {
                    action: AnnotSubAction::SelectHighlightFreehand,
                    rect: RECT {
                        left: x,
                        top: cy - sc(12),
                        right: x + shape_w,
                        bottom: cy + sc(12),
                    },
                    selected: focus == AnnotationTool::HighlightFreehand,
                });
                for tool in AnnotationTool::MARKS {
                    x += shape_w + gap;
                    self.annot_sub_buttons.push(AnnotSubBtnBox {
                        action: AnnotSubAction::SelectTool(tool),
                        rect: RECT {
                            left: x,
                            top: cy - sc(12),
                            right: x + shape_w,
                            bottom: cy + sc(12),
                        },
                        selected: focus == tool,
                    });
                }
                x += shape_w + sc(5);
                self.annot_sub_dividers.push(x);
                x += 1 + sc(5);

            }
            for rgb in HIGHLIGHT_COLOR_PRESETS {
                self.annot_sub_buttons.push(AnnotSubBtnBox {
                    action: AnnotSubAction::SelectHighlightColor(rgb),
                    rect: RECT {
                        left: x,
                        top: cy - dot_sz / 2,
                        right: x + dot_sz,
                        bottom: cy + dot_sz / 2,
                    },
                    selected: active_rgb == rgb,
                });
                x += dot_sz + gap;
            }
            if let Some(now) = self.focus_size().1.filter(|_| !sizes.is_empty()) {
                x += sc(8) - gap;
                self.annot_sub_dividers.push(x);
                x += 1 + sc(8);
                let row = |left: i32, w: i32| RECT {
                    left,
                    top: cy - sc(12),
                    right: left + w,
                    bottom: cy + sc(12),
                };
                for &value in sizes {
                    self.annot_sub_buttons.push(AnnotSubBtnBox {
                        action: AnnotSubAction::SelectSize(value),
                        rect: row(x, size_w),
                        selected: now == value,
                    });
                    x += size_w + size_gap;
                }
                self.annot_size_label = Some((row(x, value_w), now));
                x += value_w + gap;
            }
        }

        if has_selected_item {
            x = x - gap + sc(5);
            self.annot_sub_dividers.push(x);
            x += 1 + sc(5);
            self.annot_sub_buttons.push(AnnotSubBtnBox {
                action: AnnotSubAction::DeleteSelectedAnnotation,
                rect: RECT {
                    left: x,
                    top: cy - sc(12),
                    right: x + shape_w,
                    bottom: cy + sc(12),
                },
                selected: false,
            });
        }
    }

    fn place_post_bar_near_selection(
        &mut self,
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

        let tail = if self.unified() {
            (toolbar::SNIP_TAIL_DIP as f32 * self.post_bar_scale).round() as i32
        } else {
            0
        };
        if self.notes_from_ocr && self.unified() {
            if let Some(review) = &self.review {
                let origin = review.editor_origin(total_w - tail);
                return (origin.x.clamp(min_x,max_x),(origin.y-bar_h/2).clamp(min_y,max_y));
            }
        }
        if self.notes_from_ocr && !self.unified() {
            if let Some(review) = &mut self.review {
                return review.dock(*mon, self.top_bar_scale, total_w, bar_h);
            }
        }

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
                (sel_cx - (total_w - tail) / 2).clamp(min_x, max_x)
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

        // The color and size row hangs under the main bar, so keep room for it.
        let row_h = if self.unified() {
            (38.0 * self.post_bar_scale).round() as i32
        } else {
            0
        };
        let bar_h = bar_h + row_h;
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

    fn push_undo_snapshot(&mut self, prev: Vec<AnnotationItem>) {
        self.last_size_edit = None;
        self.history.record(prev, &self.annotations);
    }

    fn clear_all_annotations(&mut self) {
        self.commit_active_thinking_edit();
        self.annotations.clear();
        self.annot_cache.clear();
        self.history.clear();
        self.pending_pre_action_snapshot = None;
        self.annot_drag_origin_pts.clear();
        self.annot_drag_origin_item = None;
        self.last_size_edit = None;
        self.selected_annot_idx = None;
        self.editing_annot_idx = None;
        self.edit_sel_range = (0, 0);
        self.annot_tool = AnnotationTool::None;
        self.annot_sub_buttons.clear();
        self.annot_subbar_rect = RECT::default();
        self.hovered_annot_sub_idx = None;
    }

    fn delete_annotation_at(&mut self, mut idx: usize) {
        if let Some(eidx) = self.editing_annot_idx {
            if eidx == idx && self.annotations.get(idx).is_some_and(|it| it.is_blank_text()) {
                // Committing drops an empty text mark without recording it.
                self.commit_active_thinking_edit();
                return;
            }
            if eidx == idx {
                self.editing_annot_idx = None;
                self.edit_sel_range = (0, 0);
                self.pending_pre_action_snapshot = None;
                self.leave_editor();
            } else {
                let old_len = self.annotations.len();
                self.commit_active_thinking_edit();
                if self.annotations.len() < old_len && eidx < idx {
                    idx = idx.saturating_sub(1);
                }
            }
        }
        if idx >= self.annotations.len() {
            return;
        }
        let before = self.annotations.clone();
        self.annotations.remove(idx);
        self.annot_cache.clear();
        self.selected_annot_idx = None;
        self.push_undo_snapshot(before);
        self.rebuild_post_bar_layout();
        self.schedule_adjust_clipboard_sync();
        self.invalidate_full();
    }

    fn delete_all_annotations_undoable(&mut self) {
        self.commit_active_thinking_edit();
        if self.annotations.is_empty() {
            return;
        }
        let before = self.annotations.clone();
        self.annotations.clear();
        self.annot_cache.clear();
        self.selected_annot_idx = None;
        self.push_undo_snapshot(before);
        self.rebuild_post_bar_layout();
        self.schedule_adjust_clipboard_sync();
        self.invalidate_full();
    }

    fn start_editing_thinking_cloud(&mut self, idx: usize, select_all: bool) {
        if self.editing_annot_idx == Some(idx) && !select_all {
            self.focus_editor();
            self.pull_text_from_edit_hwnd();
            return;
        }
        if self.editing_annot_idx.is_some() && self.editing_annot_idx != Some(idx) {
            self.commit_active_thinking_edit();
        }
        if idx >= self.annotations.len() {
            return;
        }
        if self.pending_pre_action_snapshot.is_none() {
            self.pending_pre_action_snapshot = Some(self.annotations.clone());
        }
        let Some(text) = self.annotations.get(idx).and_then(|it| it.note_text()) else {
            return;
        };
        let norm_len = text.len();
        let is_text = self.annotations[idx].tool() == AnnotationTool::Text;
        let edit_w = if is_text { TEXT_EDIT_W } else { BALLOON_EDIT_W };
        let initial_txt = text.replace('\n', "\r\n");
        self.selected_annot_idx = Some(idx);
        self.composing_note = false;
        self.editing_annot_idx = Some(idx);
        self.caret_visible = true;
        self.edit_sel_range = if select_all {
            (0, norm_len)
        } else {
            (norm_len, norm_len)
        };
        unsafe {
            if !self.text_edit_hwnd.0.is_null() {
                let wide: Vec<u16> = initial_txt
                    .encode_utf16()
                    .chain(std::iter::once(0))
                    .collect();
                let _ = MoveWindow(self.text_edit_hwnd, -3200, -3200, edit_w, 90, false);
                let _ = SetWindowTextW(self.text_edit_hwnd, PCWSTR(wide.as_ptr()));
                let char_len = wide.len().saturating_sub(1);
                if select_all && char_len > 0 {
                    let _ = SendMessageW(
                        self.text_edit_hwnd,
                        EM_SETSEL_MSG,
                        WPARAM(0),
                        LPARAM(char_len as isize),
                    );
                } else {
                    let _ = SendMessageW(
                        self.text_edit_hwnd,
                        EM_SETSEL_MSG,
                        WPARAM(char_len),
                        LPARAM(char_len as isize),
                    );
                }
                let _ = SetFocus(self.text_edit_hwnd);
            }
            let _ = SetTimer(self.hwnd, TIMER_CARET_BLINK, 500, None);
        }
        self.open_note_input();
        self.rebuild_post_bar_layout();
        self.invalidate_full();
    }

    fn pull_text_from_edit_hwnd(&mut self) {
        let Some(eidx) = self.editing_annot_idx else {
            return;
        };
        if self.text_edit_hwnd.0.is_null() {
            return;
        }
        let Some(state) = (unsafe { crate::note_input::read_edit(self.editor()) }) else {
            return;
        };
        let raw_txt = String::from_utf16_lossy(&state.text);
        let (sel_s_u16, sel_e_u16) = (state.sel.0 as usize, state.sel.1 as usize);
        let (normalized, sb, eb) =
            map_crlf_utf16_sel_to_lf_bytes(&raw_txt, sel_s_u16, sel_e_u16);
        self.edit_sel_range = (sb, eb);

        let scale = self.post_bar_scale;
        let mut old_bounds = RECT::default();
        let mut new_bounds = RECT::default();
        if let Some(item) = self.annotations.get_mut(eidx) {
            old_bounds = item.visual_bounds_local(scale);
            if let AnnotationItem::Text { text, .. } = item {
                if *text != normalized {
                    *text = normalized;
                    self.fit_text_mark(eidx);
                }
            } else if let AnnotationItem::ThinkingCloud {
                body_local, text, ..
            } = item
            {
                let text_changed = *text != normalized;
                if text_changed {
                    *text = normalized;
                    let body_w = (body_local.right - body_local.left).max(60);
                    let cur_h = (body_local.bottom - body_local.top).max(36);
                    let needed_h = measure_thinking_box_min_height(text, body_w, scale);
                    if needed_h > cur_h {
                        body_local.bottom = (body_local.top + needed_h).min(self.vh - 4);
                    }
                }
            }
        }
        if let Some(item) = self.annotations.get(eidx) {
            new_bounds = item.visual_bounds_local(scale);
        }
        self.caret_visible = true;
        let dirty = inflate_rect(union_rect(old_bounds, new_bounds), 16, self.vw, self.vh);
        if dirty.right > dirty.left && dirty.bottom > dirty.top {
            unsafe {
                let _ = InvalidateRect(self.hwnd, Some(&dirty), false);
            }
        } else {
            self.invalidate_full();
        }
    }

    unsafe fn undo_while_editing(&mut self) {
        if is_vk_down(VK_SHIFT.0 as i32) {
            self.execute_post_action(PostBarBtnId::RedoAnnotation);
        } else {
            self.undo_note_or_mark();
        }
    }

    /// Typed letters first, then the marks on the image.
    unsafe fn undo_note_or_mark(&mut self) {
        if self.text_edit_hwnd.0.is_null() || !crate::note_input::undo_edit(self.editor()) {
            self.execute_post_action(PostBarBtnId::UndoAnnotation);
        }
    }

    fn commit_active_thinking_edit(&mut self) {
        let Some(eidx) = self.editing_annot_idx else {
            return;
        };
        self.pull_text_from_edit_hwnd();
        self.editing_annot_idx = None;
        self.edit_sel_range = (0, 0);
        self.leave_editor();
        // Không tự động xóa ngầm Thinking Box khi chữ còn trống!
        // Nhờ đó người dùng thoải mái kéo góc chỉnh kích thước, đổi màu đám mây hoặc di chuyển hộp trước khi gõ chữ
        // mà không bao giờ bị mất hộp đột ngột (khi muốn xóa đã có sẵn nút [×], Delete/Backspace, [🗑] hoặc chuột phải).
        // Chữ đặt thẳng lên ảnh thì khác: để trống là vô hình, nên bỏ luôn.
        if self.annotations.get(eidx).is_some_and(|it| it.is_blank_text()) {
            self.annotations.remove(eidx);
            self.annot_cache.clear();
            self.selected_annot_idx = None;
        }
        if let Some(prev) = self.pending_pre_action_snapshot.take() {
            self.push_undo_snapshot(prev);
        }
        self.rebuild_post_bar_layout();
        self.schedule_adjust_clipboard_sync();
        self.invalidate_full();
    }

    fn handle_annot_sub_click(&mut self, action: AnnotSubAction) {
        self.restart_guide();
        if action == AnnotSubAction::DeleteSelectedAnnotation {
            if let Some(sidx) = self.selected_annot_idx {
                self.delete_annotation_at(sidx);
            }
            return;
        }
        // Nếu đang gõ trong Thinking Box mà bấm đổi màu đám mây trên thanh phụ -> đổi màu trực tiếp và giữ nguyên con trỏ gõ chữ!
        if let AnnotSubAction::SelectThinkingStyle(st_idx) = action {
            self.thinking_style_idx = st_idx;
            if let Some(sidx) = self.selected_annot_idx {
                let before = self.annotations.clone();
                if let Some(AnnotationItem::ThinkingCloud { style_idx, .. }) =
                    self.annotations.get_mut(sidx)
                {
                    *style_idx = st_idx;
                }
                if self.editing_annot_idx != Some(sidx) {
                    self.push_undo_snapshot(before);
                }
            }
            if self.editing_annot_idx.is_some() {
                self.focus_editor();
            }
            self.rebuild_post_bar_layout();
            self.schedule_adjust_clipboard_sync();
            self.invalidate_full();
            return;
        }

        match action {
            AnnotSubAction::SelectTool(tool) => {
                self.select_mark_tool(tool);
                return;
            }
            AnnotSubAction::SelectHighlightColor(rgb) if self.recolor_open_text(rgb) => return,
            AnnotSubAction::SelectSize(value) => {
                self.apply_size(value);
                return;
            }
            _ => {}
        }

        self.commit_active_thinking_edit();
        let before = self.annotations.clone();
        match action {
            AnnotSubAction::SelectHighlightShape(sh) => {
                self.highlight_shape = sh;
                self.annot_tool = AnnotationTool::HighlightShape;
                if let Some(sidx) = self.selected_annot_idx {
                    if let Some(AnnotationItem::HighlightBox { shape, .. }) =
                        self.annotations.get_mut(sidx)
                    {
                        *shape = sh;
                    } else {
                        self.selected_annot_idx = None;
                    }
                }
            }
            AnnotSubAction::SelectHighlightFreehand => {
                self.annot_tool = AnnotationTool::HighlightFreehand;
                self.selected_annot_idx = None;
            }
            AnnotSubAction::SelectHighlightColor(rgb_val) => {
                self.apply_color(rgb_val);
            }
            AnnotSubAction::SelectThinkingStyle(st_idx) => {
                self.thinking_style_idx = st_idx;
                if let Some(sidx) = self.selected_annot_idx {
                    if let Some(AnnotationItem::ThinkingCloud { style_idx, .. }) =
                        self.annotations.get_mut(sidx)
                    {
                        *style_idx = st_idx;
                    }
                }
            }
            AnnotSubAction::DeleteSelectedAnnotation
            | AnnotSubAction::SelectTool(_)
            | AnnotSubAction::SelectSize(_) => {}
        }
        self.push_undo_snapshot(before);
        self.rebuild_post_bar_layout();
        self.schedule_adjust_clipboard_sync();
        self.invalidate_full();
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
                    | OverlayPhase::DrawingHighlight
                    | OverlayPhase::DrawingFreehand
                    | OverlayPhase::DrawingThinkingCloud
                | OverlayPhase::DrawingLine
                | OverlayPhase::PlacingNumber
                    | OverlayPhase::InteractingAnnotation { .. }
                    | OverlayPhase::PendingPress
                    | OverlayPhase::HandingOff
            )
        {
            return None;
        }

        if let Ok(tray) = self.blur_tray_tooltip() {
            return tray;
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
            // Do not cover the color row while there is room above the bar.
            let row = self.annot_subbar_rect;
            let row_below = self.unified() && row.bottom > row.top && row.top >= bar.bottom;
            let place_below =
                bar.bottom + sc(38) < self.vh && !(row_below && bar.top >= sc(41));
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
            } else if let Some(sidx) = self.hovered_annot_sub_idx {
                if let Some(sb) = self.annot_sub_buttons.get(sidx) {
                    let sub_tip = match sb.action {
                        AnnotSubAction::SelectHighlightShape(HighlightShape::RoundedRect) => {
                            Some(t.ov_shape_rect())
                        }
                        AnnotSubAction::SelectHighlightShape(HighlightShape::Ellipse) => {
                            Some(t.ov_shape_ellipse())
                        }
                        AnnotSubAction::SelectHighlightFreehand => Some(t.ov_shape_freehand()),
                        AnnotSubAction::SelectTool(tool) => Some(marks::mark_name(self.lang, tool)),
                        AnnotSubAction::SelectSize(_) => Some(self.size_tip()),
                        AnnotSubAction::DeleteSelectedAnnotation => {
                            Some(t.tip_delete_selected_annot())
                        }
                        _ => None,
                    };
                    if let Some(txt) = sub_tip {
                        let sub_bar = self.annot_subbar_rect;
                        let sub_below = sub_bar.bottom + sc(36) < self.vh
                            && sub_bar.top >= self.post_bar_rect.bottom;
                        let sy = if sub_below {
                            sub_bar.bottom + sc(6)
                        } else {
                            (sub_bar.top - sc(34)).max(sc(6))
                        };
                        return Some(TooltipVisualSpec {
                            anchor: TooltipAnchorId::AnnotSubBtn(sidx),
                            center_x: (sb.rect.left + sb.rect.right) / 2,
                            top_y: sy,
                            above_bar: !sub_below,
                            scale: s,
                            text: txt.to_string(),
                        });
                    }
                }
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
            self.hovered_annot_sub_idx = self
                .annot_sub_buttons
                .iter()
                .position(|b| pt_in_rect(p, &b.rect));
        } else {
            self.hovered_post_idx = None;
            self.hovered_annot_sub_idx = None;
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
        if self.notes_from_ocr { return false; }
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

    fn toggle_window_in_multi_list(&mut self, item: WindowSnap) {
        let same_rect = |a: RECT, b: RECT| -> bool {
            (a.left - b.left).abs() <= 3
                && (a.top - b.top).abs() <= 3
                && (a.right - b.right).abs() <= 3
                && (a.bottom - b.bottom).abs() <= 3
        };

        // Nếu trước đó người dùng đã chọn sẵn 1 cửa sổ đơn (chế độ Hiện thanh chỉnh sửa), tự nâng cấp cửa sổ đó vào danh sách đa cửa sổ!
        if self.multi_window_snaps.is_empty() {
            if let Some(previous) = self.selected_window_snap.take() {
                self.multi_window_snaps.push(previous);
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
            self.photo = None;
            self.stop_glow_timer();
            self.clear_all_annotations();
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
        if !self.prepare_photo() { return; }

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
            && (pt_in_rect(self.cursor_local, &self.post_bar_rect)
                || pt_in_rect(self.cursor_local, &self.annot_subbar_rect));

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
                self.guide_edit = false;
                self.restart_guide();
                self.color_picker_active = false;
                self.rebuild_top_bar_layout();

                if chosen_mode == SnipMode::FullScreen {
                    self.selected_window_snap = None;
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
            if self.config.after_screenshot_action.sends_notification() {
                spawn_background_text_toast(title.clone(), t.ov_color_copied_sub().to_string());
            }
            self.last_outcome = Some(CaptureOutcome { status_line: title });
            self.close_overlay();
            return;
        }

        if self.phase == OverlayPhase::AdjustingSelection {
            if !self.annot_sub_buttons.is_empty() && pt_in_rect(pt, &self.annot_subbar_rect) {
                if let Some(sidx) = self.hovered_annot_sub_idx {
                    let act = self.annot_sub_buttons[sidx].action;
                    self.handle_annot_sub_click(act);
                }
                return;
            }

            let guide_drag = self.unified() && pt_in_rect(pt,&self.guide_rect);
            if pt_in_rect(pt, &self.post_bar_rect) || guide_drag {
                // Undo commits by itself so it can tell when an empty text was cancelled.
                let commits_later = self
                    .hovered_post_idx
                    .is_some_and(|i| self.post_buttons[i].id == PostBarBtnId::UndoAnnotation);
                if !commits_later {
                    self.commit_active_thinking_edit();
                }
                if let Some(pidx) = self.hovered_post_idx.filter(|_| !guide_drag) {
                    let btn = self.post_buttons[pidx].clone();
                    if btn.gate.enabled {
                        self.execute_post_action(btn.id);
                    }
                } else if self.notes_from_ocr && !self.unified() {
                    if let Some(review) = &mut self.review {
                        review.move_tray(pt);
                        unsafe { SetCapture(self.hwnd); }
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

            // Ưu tiên Hit-Test trên các đối tượng ghi chú đã vẽ (theo thứ tự Z từ trên xuống dưới):
            // - Nhấp nút đỏ `[×]` góc trên-phải -> xóa ngay trong 1 cú nhấp!
            // - Nhấp vào viền (`MoveBorder`) -> thoát chế độ gõ chữ, chọn cả hộp để nhấn `Delete`/`Backspace` xóa ngay hoặc kéo di chuyển!
            // - Nhấp vào lòng chữ (`EditTextInterior`) -> kéo thì di chuyển hộp, nhấp tại chỗ thì vào chế độ gõ / `Ctrl+A` chọn chữ!
            if !self.video_mode {
                let mut hit_annot: Option<(usize, AnnotationHitKind)> = None;
                for idx in (0..self.annotations.len()).rev() {
                    let is_sel = self.selected_annot_idx == Some(idx);
                    if let Some(kind) =
                        self.annotations[idx].hit_test_with_selection(pt, self.post_bar_scale, is_sel)
                    {
                        hit_annot = Some((idx, kind));
                        break;
                    }
                }

                if let Some((mut idx, kind)) = hit_annot {
                    if kind == AnnotationHitKind::DeleteBadge {
                        self.delete_annotation_at(idx);
                        return;
                    }

                    // Nếu đang gõ ở một Thinking Box KHÁC (`eidx != idx`) thì chốt hộp cũ trước;
                    // Còn nếu đang gõ chính hộp này (`eidx == idx`):
                    // - Bấm kéo Góc chỉnh cỡ (`Resize`) hoặc Đầu nhọn (`DragTailTip`) -> giữ nguyên chế độ gõ chữ để kéo xong gõ tiếp ngay!
                    // - Bấm vào Viền (`MoveBorder`) -> thoát chế độ gõ để chọn khung (nhấn Delete/Backspace xóa hộp ngay, không bao giờ tự mất hộp!).
                    if let Some(eidx) = self.editing_annot_idx {
                        if eidx != idx || kind == AnnotationHitKind::MoveBorder {
                            let count = self.annotations.len();
                            self.commit_active_thinking_edit();
                            if self.annotations.len() < count {
                                // An empty text mark was dropped by the commit.
                                if eidx == idx {
                                    return;
                                }
                                if eidx < idx {
                                    idx -= 1;
                                }
                            }
                        } else {
                            self.pull_text_from_edit_hwnd();
                        }
                    }

                    if idx < self.annotations.len() {
                        if self.pending_pre_action_snapshot.is_none() {
                            self.pending_pre_action_snapshot = Some(self.annotations.clone());
                        }
                        self.selected_annot_idx = Some(idx);
                        self.annot_drag_origin_item = Some(self.annotations[idx].clone());
                        match &self.annotations[idx] {
                            AnnotationItem::HighlightBox { rect_local, .. } => {
                                self.annot_drag_origin_rect = *rect_local;
                                self.annot_drag_origin_tail = POINT::default();
                                self.annot_drag_origin_pts.clear();
                            }
                            AnnotationItem::FreehandStroke { pts_local, .. } => {
                                self.annot_drag_origin_rect = RECT::default();
                                self.annot_drag_origin_tail = POINT::default();
                                self.annot_drag_origin_pts = pts_local.clone();
                            }
                            AnnotationItem::ThinkingCloud {
                                body_local,
                                tail_local,
                                ..
                            } => {
                                self.annot_drag_origin_rect = *body_local;
                                self.annot_drag_origin_tail = *tail_local;
                                self.annot_drag_origin_pts.clear();
                            }
                            _ => {}
                        }
                        self.phase = OverlayPhase::InteractingAnnotation { idx, kind };
                        unsafe {
                            SetCapture(self.hwnd);
                        }
                        self.rebuild_post_bar_layout();
                        self.invalidate_full();
                        return;
                    }
                }
            }

            // Nếu đang gõ chữ trong một Thinking Box mà bấm ra vùng trống bên ngoài -> chốt chữ trước khi vẽ mới!
            if let Some(eidx) = self.editing_annot_idx {
                let was_text = self
                    .annotations
                    .get(eidx)
                    .is_some_and(|it| it.tool() == AnnotationTool::Text);
                self.commit_active_thinking_edit();
                if was_text && self.annot_tool == AnnotationTool::Text {
                    // This click only ends the typing; the next one starts new text.
                    return;
                }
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

            // Ưu tiên kéo 4 góc / cạnh khung vùng chọn (cố định phần ruột vùng chọn, không di chuyển cả khung khi rê vào trong!)
            if !self.notes_from_ocr && self.freeform_pts.is_empty() && self.current_photo().is_none() {
                if let Some(handle) = self.hit_test_selection_handles(pt) {
                    self.selected_annot_idx = None;
                    self.drag_start_sel = self.selection_local.unwrap_or_default();
                    self.phase = OverlayPhase::MovingOrResizing(handle);
                    unsafe {
                        SetCapture(self.hwnd);
                    }
                    self.rebuild_post_bar_layout();
                    self.invalidate_full();
                    return;
                }
            }

            if !self.video_mode && self.begin_mark(pt) {
                return;
            }

            if !self.video_mode {
                // Chế độ 1 (mặc định ngay sau khi chụp): Khoanh khung chữ nhật bo góc / elip!
                if self.annot_tool == AnnotationTool::HighlightShape {
                    self.pending_pre_action_snapshot = Some(self.annotations.clone());
                    self.selected_annot_idx = None;
                    self.annotations.push(AnnotationItem::HighlightBox {
                        rect_local: RECT {
                            left: pt.x,
                            top: pt.y,
                            right: pt.x,
                            bottom: pt.y,
                        },
                        shape: self.highlight_shape,
                        rgb: self.highlight_rgb,
                        thick: self.tool_sizes.get(self.annot_tool),
                    });
                    self.phase = OverlayPhase::DrawingHighlight;
                    unsafe {
                        SetCapture(self.hwnd);
                    }
                    self.rebuild_post_bar_layout();
                    self.invalidate_full();
                    return;
                }

                // Chế độ 2 (nhấn nút Khoanh lần nữa): Khoanh tự do theo nét kéo chuột!
                if matches!(
                    self.annot_tool,
                    AnnotationTool::HighlightFreehand | AnnotationTool::Marker
                ) {
                    self.pending_pre_action_snapshot = Some(self.annotations.clone());
                    self.selected_annot_idx = None;
                    self.annotations.push(AnnotationItem::FreehandStroke {
                        pts_local: vec![pt],
                        rgb: self.tool_rgb(self.annot_tool),
                        thick: self.tool_sizes.get(self.annot_tool),
                        marker: self.annot_tool == AnnotationTool::Marker,
                    });
                    self.phase = OverlayPhase::DrawingFreehand;
                    unsafe {
                        SetCapture(self.hwnd);
                    }
                    self.rebuild_post_bar_layout();
                    self.invalidate_full();
                    return;
                }

                // Công cụ `Thinking Box`: điểm nhấn chuột `pt` cố định là ĐẦU NHỌN chỉ vào đối tượng,
                // kéo chuột lên trên sẽ tạo đám mây phía trên và kéo xuống dưới sẽ tạo đám mây phía dưới!
                if self.annot_tool == AnnotationTool::ThinkingCloud {
                    self.pending_pre_action_snapshot = Some(self.annotations.clone());
                    self.selected_annot_idx = None;
                    let clamp_bounds = self.selection_local.unwrap_or(self.active_mon_local);
                    let body_local = compute_thinking_body_from_tip_drag(
                        pt,
                        pt,
                        clamp_bounds,
                        self.post_bar_scale,
                    );
                    self.annotations.push(AnnotationItem::ThinkingCloud {
                        body_local,
                        tail_local: pt,
                        style_idx: self.thinking_style_idx,
                        text: String::new(),
                    });
                    self.phase = OverlayPhase::DrawingThinkingCloud;
                    unsafe {
                        SetCapture(self.hwnd);
                    }
                    self.rebuild_post_bar_layout();
                    self.invalidate_full();
                    return;
                }
            }

            self.selected_annot_idx = None;
            // Nếu nhấp bên trong vùng chọn khi đã chủ động tắt công cụ ghi chú: giữ cố định vùng chọn (không di chuyển, không xóa vùng chọn)!
            if let Some(sel) = self.selection_local {
                if pt_in_rect(pt, &sel) {
                    self.rebuild_post_bar_layout();
                    self.invalidate_full();
                    return;
                }
            }

            self.clear_all_annotations();
            self.discard_unconfirmed_autosave();
            self.selection_local = None;
            self.selected_window_snap = None;
            self.multi_window_snaps.clear();
            self.photo = None;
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
        self.restart_guide();
        self.guide_edit = id == TopBarBtnId::ToggleAdjust;
        match id {
            TopBarBtnId::SegSnip => {
                self.video_mode = false;
                self.seg_anim_target = 0.0;
                self.color_picker_active = false;
                self.instant_ocr_mode = false;
                if self.phase == OverlayPhase::AdjustingSelection
                    && self.annot_tool == AnnotationTool::None
                {
                    self.annot_tool = AnnotationTool::HighlightShape;
                }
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
                self.clear_all_annotations();
                self.discard_unconfirmed_autosave();
                self.video_mode = true;
                self.seg_anim_target = 1.0;
                self.mode_menu_open = false;
                self.color_picker_active = false;
                self.instant_ocr_mode = false;
                self.multi_window_snaps.clear();
                self.photo = None;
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
                self.photo = None;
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
                self.config.freeze_and_adjust = self.instant_ocr_mode || !self.config.freeze_and_adjust;
                self.color_picker_active = false;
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
            OverlayPhase::AdjustingSelection
                | OverlayPhase::DraggingPostBar
                | OverlayPhase::DrawingHighlight
                | OverlayPhase::DrawingFreehand
                | OverlayPhase::DrawingThinkingCloud
                | OverlayPhase::DrawingLine
                | OverlayPhase::PlacingNumber
                | OverlayPhase::InteractingAnnotation { .. }
        ) {
            let mut pb_dirty = inflate_rect(self.post_bar_rect, pad_bar, self.vw, self.vh);
            pb_dirty.bottom = (self.post_bar_rect.bottom + ((56.0 * s).round() as i32)).min(self.vh);
            pb_dirty.top = (self.post_bar_rect.top - ((56.0 * s).round() as i32)).max(0);
            pb_dirty.left = (self.post_bar_rect.left - ((140.0 * s).round() as i32)).max(0);
            pb_dirty.right = (self.post_bar_rect.right + ((140.0 * s).round() as i32)).min(self.vw);
            u = union_rect(u, pb_dirty);
            if !self.annot_sub_buttons.is_empty() {
                u = union_rect(
                    u,
                    inflate_rect(self.annot_subbar_rect, pad_bar, self.vw, self.vh),
                );
            }
        }
        for it in &self.annotations {
            let ab = it.visual_bounds_local(self.post_bar_scale);
            u = union_rect(u, inflate_rect(ab, 16, self.vw, self.vh));
        }
        u
    }

    fn active_dragging_annot_bounds(&self) -> Option<RECT> {
        let s = self.post_bar_scale;
        match self.phase {
            OverlayPhase::DrawingHighlight
            | OverlayPhase::DrawingFreehand
            | OverlayPhase::DrawingThinkingCloud
                | OverlayPhase::DrawingLine
                | OverlayPhase::PlacingNumber => {
                self.annotations.last().map(|it| it.visual_bounds_local(s))
            }
            OverlayPhase::InteractingAnnotation { idx, .. } => {
                self.annotations.get(idx).map(|it| it.visual_bounds_local(s))
            }
            _ => None,
        }
    }

    fn on_mouse_move(&mut self, pt: POINT) {
        let prev_annot_vb = self.active_dragging_annot_bounds();
        let old_dirty = if prev_annot_vb.is_some() {
            RECT::default()
        } else {
            self.compute_current_dirty_box()
        };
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
                    if self.notes_from_ocr && self.unified() {
                        if let Some(r) = &mut self.review {r.move_editor(new_left,new_top,bar_h);}
                    } else {
                        self.config.post_bar_anchor = Some(NormBarAnchor::from_unit(fx, fy));
                    }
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
                    self.photo = None;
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
            OverlayPhase::DrawingHighlight => {
                let mut end_x = clamped.x;
                let mut end_y = clamped.y;
                if is_vk_down(VK_SHIFT.0 as i32) {
                    let dx = end_x - self.press_local.x;
                    let dy = end_y - self.press_local.y;
                    let side = dx.abs().max(dy.abs());
                    end_x = (self.press_local.x + if dx < 0 { -side } else { side }).clamp(0, self.vw);
                    end_y = (self.press_local.y + if dy < 0 { -side } else { side }).clamp(0, self.vh);
                }
                let nr = normalize_rect(
                    self.press_local.x,
                    self.press_local.y,
                    end_x,
                    end_y,
                    self.vw,
                    self.vh,
                );
                if let Some(AnnotationItem::HighlightBox { rect_local, .. }) =
                    self.annotations.last_mut()
                {
                    *rect_local = nr;
                }
            }
            OverlayPhase::DrawingFreehand => {
                if let Some(AnnotationItem::FreehandStroke { pts_local, .. }) =
                    self.annotations.last_mut()
                {
                    if is_vk_down(VK_SHIFT.0 as i32) {
                        // Shift: một đoạn thẳng từ điểm nhấn, bám góc 45°.
                        let end = crate::annotations::snap_45(self.press_local, clamped);
                        *pts_local = vec![self.press_local, end];
                        pts_local.dedup();
                    }
                    let add = !is_vk_down(VK_SHIFT.0 as i32) && match pts_local.last() {
                        Some(last) => {
                            let dx = clamped.x - last.x;
                            let dy = clamped.y - last.y;
                            dx * dx + dy * dy >= 4
                        }
                        None => true,
                    };
                    if add {
                        pts_local.push(clamped);
                    }
                }
            }
            OverlayPhase::DrawingThinkingCloud => {
                let clamp_bounds = self.selection_local.unwrap_or(self.active_mon_local);
                let next_body = compute_thinking_body_from_tip_drag(
                    self.press_local,
                    clamped,
                    clamp_bounds,
                    self.post_bar_scale,
                );
                if let Some(AnnotationItem::ThinkingCloud {
                    body_local,
                    tail_local,
                    ..
                }) = self.annotations.last_mut()
                {
                    *tail_local = self.press_local;
                    *body_local = next_body;
                }
            }
            OverlayPhase::DrawingLine | OverlayPhase::PlacingNumber => self.drag_new_mark(clamped),
            OverlayPhase::InteractingAnnotation { idx, kind } => {
                let dx = clamped.x - self.press_local.x;
                let dy = clamped.y - self.press_local.y;
                let s = self.post_bar_scale;
                let orig_rc = self.annot_drag_origin_rect;
                let orig_tail = self.annot_drag_origin_tail;
                let moved = self.drag_existing_mark(idx, kind, clamped);
                if let Some(item) = self.annotations.get_mut(idx).filter(|_| !moved) {
                    match (item, kind) {
                        (
                            AnnotationItem::HighlightBox { rect_local, .. },
                            AnnotationHitKind::MoveBorder,
                        ) => {
                            *rect_local = RECT {
                                left: orig_rc.left + dx,
                                top: orig_rc.top + dy,
                                right: orig_rc.right + dx,
                                bottom: orig_rc.bottom + dy,
                            };
                        }
                        (
                            AnnotationItem::FreehandStroke { pts_local, .. },
                            AnnotationHitKind::MoveBorder,
                        ) => {
                            if pts_local.len() == self.annot_drag_origin_pts.len() {
                                for (dst, src) in
                                    pts_local.iter_mut().zip(self.annot_drag_origin_pts.iter())
                                {
                                    dst.x = src.x + dx;
                                    dst.y = src.y + dy;
                                }
                            }
                        }
                        (
                            AnnotationItem::HighlightBox { rect_local, .. },
                            AnnotationHitKind::Resize(rh),
                        ) => {
                            let min_sz = ((16.0 * s).round() as i32).max(12);
                            *rect_local = apply_annot_rect_resize(
                                orig_rc,
                                rh,
                                dx,
                                dy,
                                min_sz,
                                min_sz,
                                self.vw,
                                self.vh,
                            );
                        }
                        (
                            AnnotationItem::ThinkingCloud {
                                body_local,
                                tail_local,
                                ..
                            },
                            AnnotationHitKind::MoveBorder | AnnotationHitKind::EditTextInterior,
                        ) => {
                            *body_local = RECT {
                                left: orig_rc.left + dx,
                                top: orig_rc.top + dy,
                                right: orig_rc.right + dx,
                                bottom: orig_rc.bottom + dy,
                            };
                            *tail_local = POINT {
                                x: orig_tail.x + dx,
                                y: orig_tail.y + dy,
                            };
                        }
                        (
                            AnnotationItem::ThinkingCloud {
                                body_local, text, ..
                            },
                            AnnotationHitKind::Resize(rh),
                        ) => {
                            let min_w = ((76.0 * s).round() as i32).max(64);
                            let draft_w = match rh {
                                AnnotResizeHandle::TopLeft
                                | AnnotResizeHandle::BottomLeft
                                | AnnotResizeHandle::Left => {
                                    (orig_rc.right - (orig_rc.left + dx)).max(min_w)
                                }
                                AnnotResizeHandle::BottomRight | AnnotResizeHandle::Right => {
                                    ((orig_rc.right + dx) - orig_rc.left).max(min_w)
                                }
                                AnnotResizeHandle::Top | AnnotResizeHandle::Bottom => {
                                    (orig_rc.right - orig_rc.left).max(min_w)
                                }
                            };
                            let min_h = measure_thinking_box_min_height(text, draft_w, s);
                            *body_local = apply_annot_rect_resize(
                                orig_rc,
                                rh,
                                dx,
                                dy,
                                min_w,
                                min_h,
                                self.vw,
                                self.vh,
                            );
                        }
                        (
                            AnnotationItem::ThinkingCloud { tail_local, .. },
                            AnnotationHitKind::DragTailTip,
                        ) => {
                            *tail_local = clamped;
                        }
                        _ => {}
                    }
                }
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

        // Tối ưu vùng bẩn cục bộ khi đang vẽ / kéo Ô khoanh hoặc Thinking Box:
        // Chỉ Invalidate đúng hộp bao nhỏ của đối tượng đang kéo (~0.14 MB) thay vì toàn bộ vùng chụp 4K (33 MB)!
        if let (Some(prev_ab), Some(next_ab)) = (prev_annot_vb, self.active_dragging_annot_bounds()) {
            let local_dirty = inflate_rect(union_rect(prev_ab, next_ab), 20, self.vw, self.vh);
            if local_dirty.right > local_dirty.left && local_dirty.bottom > local_dirty.top {
                unsafe {
                    let _ = InvalidateRect(self.hwnd, Some(&local_dirty), false);
                }
            }
            return;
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

        let next = match handle {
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
                if !self.notes_from_ocr {
                    persist_bar_positions_only(self.config.top_bar_anchor, self.config.post_bar_anchor);
                }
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
                            self.toggle_window_in_multi_list(WindowSnap {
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
                        self.photo = None;
                        self.selection_local = Some(hov);
                        self.selected_window_snap = match self.hover_snap_meta {
                            Some((SnapLayerKind::WindowFrame, ds, cr)) => Some(WindowSnap {
                                hwnd: self.hover_hwnd,
                                rect_local: hov,
                                dpi_scale: ds,
                                corner_radius_px: cr,
                            }),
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
                self.photo = None;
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
                self.photo = None;
                if self.freeform_pts.len() >= 3 && self.has_valid_selection() {
                    self.finish_selection_or_adjust();
                } else {
                    self.freeform_pts.clear();
                    self.selection_local = None;
                    self.phase = OverlayPhase::Hovering;
                }
            }
            OverlayPhase::MovingOrResizing(_) => {
                if let Some(snap) = self.selected_window_snap {
                    if self.selection_local != Some(snap.rect_local) {
                        self.selected_window_snap = None;
                    }
                }
                self.phase = OverlayPhase::AdjustingSelection;
                self.rebuild_post_bar_layout();
                self.schedule_adjust_clipboard_sync();
            }
            OverlayPhase::DrawingHighlight => {
                let keep = match self.annotations.last() {
                    Some(AnnotationItem::HighlightBox { rect_local, .. }) => {
                        (rect_local.right - rect_local.left) >= 6
                            && (rect_local.bottom - rect_local.top) >= 6
                    }
                    _ => false,
                };
                if keep {
                    self.selected_annot_idx = Some(self.annotations.len().saturating_sub(1));
                    if let Some(prev) = self.pending_pre_action_snapshot.take() {
                        self.push_undo_snapshot(prev);
                    }
                } else {
                    self.annotations.pop();
                    self.pending_pre_action_snapshot = None;
                }
                self.phase = OverlayPhase::AdjustingSelection;
                self.rebuild_post_bar_layout();
                if keep {
                    self.schedule_adjust_clipboard_sync();
                }
            }
            OverlayPhase::DrawingFreehand => {
                let keep = match self.annotations.last() {
                    Some(AnnotationItem::FreehandStroke { pts_local, .. }) => {
                        if pts_local.len() < 2 {
                            false
                        } else if let Some(b) = bounds_of_points(pts_local) {
                            (b.right - b.left) >= 5 || (b.bottom - b.top) >= 5
                        } else {
                            false
                        }
                    }
                    _ => false,
                };
                if keep {
                    if let Some(AnnotationItem::FreehandStroke { pts_local, .. }) =
                        self.annotations.last_mut()
                    {
                        *pts_local = smooth_freehand_points(pts_local);
                    }
                    self.selected_annot_idx = Some(self.annotations.len().saturating_sub(1));
                    if let Some(prev) = self.pending_pre_action_snapshot.take() {
                        self.push_undo_snapshot(prev);
                    }
                } else {
                    self.annotations.pop();
                    self.pending_pre_action_snapshot = None;
                }
                self.phase = OverlayPhase::AdjustingSelection;
                self.rebuild_post_bar_layout();
                if keep {
                    self.schedule_adjust_clipboard_sync();
                }
            }
            OverlayPhase::DrawingLine | OverlayPhase::PlacingNumber => self.finish_new_mark(),
            OverlayPhase::DrawingThinkingCloud => {
                let clamp_bounds = self.selection_local.unwrap_or(self.active_mon_local);
                let final_body = compute_thinking_body_from_tip_drag(
                    self.press_local,
                    self.cursor_local,
                    clamp_bounds,
                    self.post_bar_scale,
                );
                if let Some(AnnotationItem::ThinkingCloud {
                    body_local,
                    tail_local,
                    ..
                }) = self.annotations.last_mut()
                {
                    *tail_local = self.press_local;
                    *body_local = final_body;
                }
                let new_idx = self.annotations.len().saturating_sub(1);
                self.phase = OverlayPhase::AdjustingSelection;
                // Giữ nguyên `pending_pre_action_snapshot` để khi gõ xong chữ sẽ gom trọn thao tác tạo + chữ thành 1 bước Undo gọn!
                self.start_editing_thinking_cloud(new_idx, false);
            }
            OverlayPhase::InteractingAnnotation { idx, kind } => {
                let moved_px = (self.cursor_local.x - self.press_local.x).abs()
                    + (self.cursor_local.y - self.press_local.y).abs();
                self.phase = OverlayPhase::AdjustingSelection;
                if kind == AnnotationHitKind::EditTextInterior
                    && moved_px <= 3
                    && self.annotations.get(idx).is_some_and(|it| it.note_text().is_some())
                {
                    if self.editing_annot_idx != Some(idx) {
                        self.pending_pre_action_snapshot = None;
                    }
                    self.start_editing_thinking_cloud(idx, false);
                } else if self.editing_annot_idx == Some(idx) {
                    // Vừa kéo thay đổi kích thước (`Resize`) hoặc chỉnh đuôi (`DragTailTip`) của Thinking Box đang gõ:
                    // Trả lại tiêu điểm bàn phím cho `text_edit_hwnd` ngay để người dùng gõ chữ tiếp liền mạch!
                    self.focus_editor();
                    self.rebuild_post_bar_layout();
                    if moved_px > 0 {
                        self.schedule_adjust_clipboard_sync();
                    }
                } else {
                    if let Some(prev) = self.pending_pre_action_snapshot.take() {
                        if moved_px > 0 {
                            self.push_undo_snapshot(prev);
                        }
                    }
                    self.rebuild_post_bar_layout();
                    if moved_px > 0 {
                        self.schedule_adjust_clipboard_sync();
                    }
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
        if let Some(photo) = self.current_photo() {
            return Some(photo.export(self));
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

        let (out_w, out_h, mut out_bgra, pad_x, pad_y) = if self.freeform_pts.len() >= 3 {
            apply_freeform_polygon_mask(
                &mut bgra,
                sel.left,
                sel.top,
                cw,
                ch,
                &self.freeform_pts,
            );
            (cw, ch, bgra, 0, 0)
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
            let (ow, oh, ob) = process_multi_window_bgra(
                cw,
                ch,
                bgra,
                &specs,
                max_dpi,
                bg_mode,
                self.config.window_shadow,
            );
            let (px, py) = if ow > cw && oh > ch {
                let s = max_dpi.clamp(1.0, 3.0);
                ((24.0 * s).round() as i32, (16.0 * s).round() as i32)
            } else {
                (0, 0)
            };
            (ow, oh, ob, px, py)
        } else if let Some(WindowSnap { rect_local: snap_rc, dpi_scale, corner_radius_px: corner_r, .. }) = self.selected_window_snap {
            if sel == snap_rc {
                let (ow, oh, ob) = process_snapped_window_bgra(
                    cw,
                    ch,
                    bgra,
                    corner_r,
                    dpi_scale,
                    self.config.window_corner_bg,
                    self.config.window_shadow,
                );
                let (px, py) = if ow > cw && oh > ch {
                    let s = dpi_scale.clamp(1.0, 3.0);
                    ((24.0 * s).round() as i32, (16.0 * s).round() as i32)
                } else {
                    (0, 0)
                };
                (ow, oh, ob, px, py)
            } else {
                (cw, ch, bgra, 0, 0)
            }
        } else {
            (cw, ch, bgra, 0, 0)
        };

        if !self.annotations.is_empty() {
            render_annotations_onto_bgra(
                &mut out_bgra,
                out_w as i32,
                out_h as i32,
                &self.annotations,
                -sel.left + pad_x,
                -sel.top + pad_y,
                self.post_bar_scale,
                None,
                None,
            );
        }

        Some((out_w, out_h, out_bgra))
    }

    fn discard_unconfirmed_autosave(&mut self) {
        if let Some(old_path) = self.auto_saved_path.take() {
            let _ = std::fs::remove_file(old_path);
        }
    }

    fn schedule_adjust_clipboard_sync(&mut self) {
        if self.video_mode || self.closing || !self.has_valid_selection() {
            return;
        }
        self.clipboard_sync_pending = true;
        unsafe {
            if !self.hwnd.0.is_null() {
                let _ = SetTimer(self.hwnd, TIMER_CLIPBOARD_SYNC, 200, None);
            }
        }
    }

    fn flush_pending_adjust_clipboard_sync(&mut self) {
        if !self.clipboard_sync_pending {
            return;
        }
        self.clipboard_sync_pending = false;
        unsafe {
            if !self.hwnd.0.is_null() {
                let _ = KillTimer(self.hwnd, TIMER_CLIPBOARD_SYNC);
            }
        }
        if !self.video_mode && !self.closing && self.has_valid_selection() {
            self.sync_adjust_clipboard_and_autosave();
        }
    }

    fn sync_adjust_clipboard_and_autosave(&mut self) {
        if self.instant_ocr_mode || self.review.is_some() { return; }
        self.clipboard_sync_pending = false;
        unsafe {
            if !self.hwnd.0.is_null() {
                let _ = KillTimer(self.hwnd, TIMER_CLIPBOARD_SYNC);
            }
        }
        if let Some((cw, ch, bgra)) = self.extract_final_selection_bgra() {
            let copied = copy_bgra_to_clipboard(self.hwnd, cw, ch, &bgra).is_ok();
            let mut saved_fname: Option<String> = None;

            if self.config.after_screenshot_action.auto_saves_image() {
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
        self.restart_guide();
        self.phase = OverlayPhase::AdjustingSelection;
        self.glow_phase = 0.0;
        if !self.video_mode {
            // Mặc định bật sẵn nút `Khoanh khung` trên thanh hậu kỳ để người dùng khoanh ngay không cần bấm thêm nút!
            self.annot_tool = AnnotationTool::HighlightShape;
        }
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
        if !self.prepare_photo() { return; }
        if self.instant_ocr_mode {
            self.start_review();
        } else if self.config.freeze_and_adjust && !alt_instant {
            self.enter_frozen_adjust_phase();
        } else {
            self.execute_default_confirm();
        }
    }

    fn execute_default_confirm(&mut self) {
        if self.instant_ocr_mode && !self.video_mode {
            self.start_review();
            return;
        }
        if self.video_mode {
            self.execute_post_action(PostBarBtnId::StartVideoRecord);
            return;
        }
        match self.config.after_screenshot_action {
            crate::config::AfterScreenshotAction::OpenSnippingToolNow
                if self.snipping_tool_available =>
            {
                self.execute_post_action(PostBarBtnId::OpenSnipOcr);
            }
            crate::config::AfterScreenshotAction::CreateAndSaveImageNow => {
                self.execute_post_action(PostBarBtnId::SavePng);
            }
            _ => {
                self.execute_post_action(PostBarBtnId::CopyOnly);
            }
        }
    }

    fn execute_post_action(&mut self, btn_id: PostBarBtnId) {
        if self.instant_ocr_mode && !self.video_mode {
            if self.has_valid_selection() && self.review.is_none() { self.start_review(); }
            return;
        }
        if matches!(btn_id, PostBarBtnId::UndoAnnotation | PostBarBtnId::RedoAnnotation)
            && self.phase != OverlayPhase::AdjustingSelection
        {
            // Swapping the list under an unfinished drag would lose or duplicate marks.
            return;
        }
        self.restart_guide();
        match btn_id {
            PostBarBtnId::Blur(_) | PostBarBtnId::ToggleEditor => {
                self.switch_to_blur(btn_id);
            }
            PostBarBtnId::Shape(shape) => self.handle_annot_sub_click(AnnotSubAction::SelectHighlightShape(shape)),
            PostBarBtnId::Freehand => self.handle_annot_sub_click(AnnotSubAction::SelectHighlightFreehand),
            PostBarBtnId::Tool(tool) => self.handle_annot_sub_click(AnnotSubAction::SelectTool(tool)),
            PostBarBtnId::ToggleToolHighlight => {
                self.commit_active_thinking_edit();
                // Luân chuyển 2 chế độ Khoanh: đang ở Khoanh khung -> nhấn lần nữa sang Khoanh tự do (và ngược lại)!
                self.annot_tool = match self.annot_tool {
                    AnnotationTool::HighlightShape => AnnotationTool::HighlightFreehand,
                    _ => AnnotationTool::HighlightShape,
                };
                self.selected_annot_idx = None;
                self.rebuild_post_bar_layout();
                self.invalidate_full();
            }
            PostBarBtnId::ToggleToolThinking => {
                self.commit_active_thinking_edit();
                self.annot_tool = if self.annot_tool == AnnotationTool::ThinkingCloud {
                    AnnotationTool::HighlightShape
                } else {
                    self.prepare_note_input();
                    AnnotationTool::ThinkingCloud
                };
                self.selected_annot_idx = None;
                self.rebuild_post_bar_layout();
                self.invalidate_full();
            }
            PostBarBtnId::UndoAnnotation => {
                // Undoing a text mark that is still empty only cancels that mark.
                let count = self.annotations.len();
                self.commit_active_thinking_edit();
                if self.annotations.len() < count {
                    return;
                }
                self.last_size_edit = None;
                if self.history.undo(&mut self.annotations) {
                    self.annot_cache.clear();
                    self.selected_annot_idx = None;
                    self.rebuild_post_bar_layout();
                    self.schedule_adjust_clipboard_sync();
                    self.invalidate_full();
                }
            }
            PostBarBtnId::RedoAnnotation => {
                self.commit_active_thinking_edit();
                self.last_size_edit = None;
                if self.history.redo(&mut self.annotations) {
                    self.annot_cache.clear();
                    self.selected_annot_idx = None;
                    self.rebuild_post_bar_layout();
                    self.schedule_adjust_clipboard_sync();
                    self.invalidate_full();
                }
            }
            PostBarBtnId::FinishDefault => {
                self.commit_active_thinking_edit();
                self.execute_default_confirm();
            }
            PostBarBtnId::Cancel => {
                self.clear_all_annotations();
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
                self.annot_tool = AnnotationTool::HighlightShape;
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
                // Use the committed snap, never the current hover or a lookup by coordinates.
                let selected_window = self.selected_window_snap
                    .filter(|snap| snap.rect_local == sel && self.multi_window_snaps.is_empty())
                    .and_then(|snap| std::num::NonZeroIsize::new(snap.hwnd));
                // Keep the owner observed when the desktop snapshot was taken.
                // An unavailable owner must fail validation, never become a desktop crop.
                let owner = selected_window.and_then(|id| self.candidates.iter()
                    .find(|c| c.hwnd == id.get() && c.kind == SnapLayerKind::WindowFrame))
                    .map(|c| c.owner).unwrap_or_default();
                self.pending_video_request = Some(VideoRequest::new(sel_screen, selected_window, owner));
                let even_w = ((sel.right - sel.left) & !1).max(64);
                let even_h = ((sel.bottom - sel.top) & !1).max(64);
                self.last_outcome = Some(CaptureOutcome {
                    status_line: Tr(self.lang).status_recording_started(even_w, even_h),
                });
                self.close_overlay();
            }
            PostBarBtnId::Reselect => {
                self.review=None;
                self.notes_from_ocr=false;
                self.stop_glow_timer();
                self.clear_all_annotations();
                self.discard_unconfirmed_autosave();
                self.selection_local = None;
                self.selected_window_snap = None;
                self.multi_window_snaps.clear();
                self.photo = None;
                self.freeform_pts.clear();
                self.post_buttons.clear();
                self.phase = OverlayPhase::Hovering;
                self.refresh_hover_at_cursor();
                self.update_hover_states();
                self.invalidate_full();
            }
            PostBarBtnId::CopyOnly | PostBarBtnId::SavePng | PostBarBtnId::OpenSnipOcr => {
                self.commit_active_thinking_edit();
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
                    let save_permanent_png = btn_id == PostBarBtnId::SavePng
                        || self.config.after_screenshot_action.auto_saves_image();
                    let open_in_snipping_tool = btn_id == PostBarBtnId::OpenSnipOcr;
                    let send_win_notification = self
                        .config
                        .after_screenshot_action
                        .sends_notification()
                        && !open_in_snipping_tool;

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
                    if save_permanent_png || open_in_snipping_tool || send_win_notification {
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
                            send_win_notification,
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

    fn show_annotation_context_menu(&mut self, mut idx: usize, pt_local: POINT) {
        if let Some(eidx) = self.editing_annot_idx {
            if eidx == idx {
                self.pull_text_from_edit_hwnd();
                if self.annotations[idx].is_blank_text() {
                    self.commit_active_thinking_edit();
                    return;
                }
                self.editing_annot_idx = None;
                self.edit_sel_range = (0, 0);
                self.leave_editor();
                if let Some(prev) = self.pending_pre_action_snapshot.take() {
                    self.push_undo_snapshot(prev);
                }
            } else {
                let old_len = self.annotations.len();
                self.commit_active_thinking_edit();
                if self.annotations.len() < old_len && eidx < idx {
                    idx = idx.saturating_sub(1);
                }
            }
        }
        if idx >= self.annotations.len() {
            return;
        }

        self.selected_annot_idx = Some(idx);
        self.rebuild_post_bar_layout();
        self.invalidate_full();

        let is_thinking = self.annotations[idx].note_text().is_some();
        let has_multiple = self.annotations.len() > 1;
        let t = Tr(self.lang);

        let cmd = unsafe {
            let Ok(hmenu) = CreatePopupMenu() else {
                return;
            };
            if is_thinking {
                let edit_w: Vec<u16> = t
                    .menu_annot_edit_text()
                    .encode_utf16()
                    .chain(std::iter::once(0))
                    .collect();
                let _ = AppendMenuW(hmenu, MF_STRING, 1, PCWSTR(edit_w.as_ptr()));
            }
            let del_w: Vec<u16> = t
                .menu_annot_delete_item()
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let _ = AppendMenuW(hmenu, MF_STRING, 2, PCWSTR(del_w.as_ptr()));

            if has_multiple {
                let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
                let clear_w: Vec<u16> = t
                    .menu_annot_delete_all()
                    .encode_utf16()
                    .chain(std::iter::once(0))
                    .collect();
                let _ = AppendMenuW(hmenu, MF_STRING, 3, PCWSTR(clear_w.as_ptr()));
            }

            let _ = SetForegroundWindow(self.hwnd);
            let picked = TrackPopupMenu(
                hmenu,
                TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
                self.vx + pt_local.x,
                self.vy + pt_local.y,
                0,
                self.hwnd,
                None,
            );
            let _ = DestroyMenu(hmenu);
            picked.0
        };

        match cmd {
            1 => self.start_editing_thinking_cloud(idx, true),
            2 => self.delete_annotation_at(idx),
            3 => self.delete_all_annotations_undoable(),
            _ => {
                self.invalidate_full();
            }
        }
    }

    fn on_rbutton_up(&mut self, pt: POINT) {
        self.cursor_local = POINT {
            x: pt.x.clamp(0, self.vw - 1),
            y: pt.y.clamp(0, self.vh - 1),
        };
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
            OverlayPhase::DrawingHighlight
            | OverlayPhase::DrawingFreehand
            | OverlayPhase::DrawingThinkingCloud
                | OverlayPhase::DrawingLine
                | OverlayPhase::PlacingNumber => {
                self.annotations.pop();
                self.annot_cache.clear();
                self.pending_pre_action_snapshot = None;
                self.phase = OverlayPhase::AdjustingSelection;
                self.rebuild_post_bar_layout();
                self.invalidate_full();
            }
            OverlayPhase::InteractingAnnotation { idx, .. } => {
                if self.editing_annot_idx.is_some() {
                    // The pending snapshot predates this note, so restoring it would drop
                    // the note while its editor is still open. Undo only the drag.
                    if let (Some(item), Some(origin)) =
                        (self.annotations.get_mut(idx), self.annot_drag_origin_item.clone())
                    {
                        *item = origin;
                    }
                } else if let Some(prev) = self.pending_pre_action_snapshot.take() {
                    self.annotations = prev;
                    self.annot_cache.clear();
                }
                self.phase = OverlayPhase::AdjustingSelection;
                self.rebuild_post_bar_layout();
                self.invalidate_full();
            }
            OverlayPhase::AdjustingSelection => {
                // Nếu chuột phải trúng vào viền hoặc thân của một Thinking Box / Ô khoanh / Khoanh tự do:
                // Mở ngay Menu ngữ cảnh (Sửa chữ / Xóa ghi chú này / Xóa toàn bộ ghi chú) thay vì hủy vùng chụp!
                if !self.video_mode {
                    let hit_idx = (0..self.annotations.len()).rev().find(|&idx| {
                        self.annotations[idx]
                            .hit_test_for_context_menu(self.cursor_local, self.post_bar_scale)
                    });
                    if let Some(idx) = hit_idx {
                        let p = self.cursor_local;
                        self.show_annotation_context_menu(idx, p);
                        return;
                    }
                    if self.editing_annot_idx.is_some() {
                        self.commit_active_thinking_edit();
                        return;
                    }
                }
                self.stop_glow_timer();
                self.clear_all_annotations();
                self.discard_unconfirmed_autosave();
                self.selection_local = None;
                self.selected_window_snap = None;
                self.multi_window_snaps.clear();
                self.photo = None;
                self.freeform_pts.clear();
                self.post_buttons.clear();
                self.phase = OverlayPhase::Hovering;
                self.refresh_hover_at_cursor();
                self.update_hover_states();
                self.invalidate_full();
            }
            OverlayPhase::DraggingRect
            | OverlayPhase::DraggingFreeform
            | OverlayPhase::PendingPress
            | OverlayPhase::DraggingPostBar => {
                self.stop_glow_timer();
                self.clear_all_annotations();
                self.discard_unconfirmed_autosave();
                self.selection_local = None;
                self.selected_window_snap = None;
                self.multi_window_snaps.clear();
                self.photo = None;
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
        if self.editing_annot_idx.is_some() {
            // Phòng trường hợp tiêu điểm tạm rơi về cửa sổ cha `self.hwnd` trong lúc đang sửa Thinking Box:
            // Chuyển tiếp `Ctrl + A`, `Enter`, `Escape` và trả ngay Focus về `text_edit_hwnd`!
            if vk == 0x5A && is_vk_down(VK_CONTROL.0 as i32) {
                unsafe { self.undo_while_editing(); }
                return;
            }
            if vk == VK_ESCAPE.0 as u32 {
                self.commit_active_thinking_edit();
                return;
            }
            if vk == VK_RETURN.0 as u32 && !is_vk_down(VK_SHIFT.0 as i32) {
                self.commit_active_thinking_edit();
                return;
            }
            unsafe {
                if !self.text_edit_hwnd.0.is_null() {
                    self.focus_editor();
                    if vk == 0x41 && is_vk_down(VK_CONTROL.0 as i32) {
                        crate::note_input::select_all(self.editor());
                        self.pull_text_from_edit_hwnd();
                    }
                }
            }
            return;
        }
        if vk == VK_ESCAPE.0 as u32 {
            if self.mode_menu_open {
                self.mode_menu_open = false;
                self.invalidate_full();
            } else {
                self.clear_all_annotations();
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
        let ctrl_down = is_vk_down(VK_CONTROL.0 as i32);
        // Phím `R` / `B` khi đang tinh chỉnh ảnh: bật/tắt nhanh `Khoanh vùng` và `Thinking Box`;
        // Phím `Delete` hoặc `Backspace` khi đã chọn một Thinking Box / Ô khoanh: xóa ngay đối tượng đó!
        if !ctrl_down && !self.video_mode && self.phase == OverlayPhase::AdjustingSelection {
            if vk == 0x52 {
                self.execute_post_action(PostBarBtnId::ToggleToolHighlight);
                return;
            }
            if vk == 0x42 {
                self.execute_post_action(PostBarBtnId::ToggleToolThinking);
                return;
            }
            if vk == VK_DELETE.0 as u32 || vk == VK_BACK.0 as u32 {
                if let Some(sidx) = self.selected_annot_idx {
                    self.delete_annotation_at(sidx);
                    return;
                }
            }
        }
        // Phím `T` (0x54): Xoay vòng nóng giữa các bộ Theme hậu kỳ ngay lúc đang căn chỉnh ảnh!
        if !ctrl_down && vk == 0x54 && !self.video_mode && self.phase == OverlayPhase::AdjustingSelection {
            self.post_theme = self.post_theme.next_cycle();
            self.rebuild_post_bar_layout();
            self.invalidate_full();
            return;
        }
        if vk == VK_RETURN.0 as u32 && self.has_valid_selection() {
            self.execute_default_confirm();
            return;
        }
        if !self.video_mode && ctrl_down && self.has_valid_selection() {
            if vk == 0x5A {
                if is_vk_down(VK_SHIFT.0 as i32) {
                    self.execute_post_action(PostBarBtnId::RedoAnnotation);
                } else {
                    self.execute_post_action(PostBarBtnId::UndoAnnotation);
                }
                return;
            }
            if vk == 0x59 && !is_vk_down(VK_SHIFT.0 as i32) {
                self.execute_post_action(PostBarBtnId::RedoAnnotation);
                return;
            }
            if vk == 0x43 {
                self.execute_post_action(PostBarBtnId::CopyOnly);
                return;
            }
            if vk == 0x53 {
                self.execute_post_action(PostBarBtnId::SavePng);
                return;
            }
        }

        if self.phase == OverlayPhase::AdjustingSelection {
            let step = if is_vk_down(VK_SHIFT.0 as i32) { 10 } else { 1 };
            // Nếu đang chọn một đối tượng ghi chú: phím mũi tên tinh chỉnh vị trí ghi chú đó từng pixel!
            if !is_vk_down(VK_CONTROL.0 as i32) {
                if let Some(sidx) = self.selected_annot_idx {
                    let (dx, dy) = match vk {
                        x if x == VK_LEFT.0 as u32 => (-step, 0),
                        x if x == VK_RIGHT.0 as u32 => (step, 0),
                        x if x == VK_UP.0 as u32 => (0, -step),
                        x if x == VK_DOWN.0 as u32 => (0, step),
                        _ => (0, 0),
                    };
                    if (dx != 0 || dy != 0) && sidx < self.annotations.len() {
                        let before = self.annotations.clone();
                        self.annotations[sidx].translate(dx, dy);
                        self.push_undo_snapshot(before);
                        self.rebuild_post_bar_layout();
                        self.schedule_adjust_clipboard_sync();
                        self.invalidate_full();
                        return;
                    }
                }
            } else if self.freeform_pts.is_empty() {
                // Giữ `Ctrl + Mũi tên` để co giãn biên vùng chọn (giữ cố định góc trên-trái, không dịch chuyển cả vùng chọn)
                if let Some(mut r) = self.selection_local {
                    let mut resized = true;
                    match vk {
                        x if x == VK_LEFT.0 as u32 => r.right = (r.right - step).max(r.left + 2),
                        x if x == VK_RIGHT.0 as u32 => r.right = (r.right + step).min(self.vw),
                        x if x == VK_UP.0 as u32 => r.bottom = (r.bottom - step).max(r.top + 2),
                        x if x == VK_DOWN.0 as u32 => r.bottom = (r.bottom + step).min(self.vh),
                        _ => resized = false,
                    }
                    if resized {
                        if let Some(snap) = self.selected_window_snap {
                            if r != snap.rect_local {
                                self.selected_window_snap = None;
                            }
                        }
                        self.selection_local = Some(r);
                        self.rebuild_post_bar_layout();
                        self.schedule_adjust_clipboard_sync();
                        self.invalidate_full();
                    }
                }
            }
        }
    }

    fn on_key_up(&mut self, vk: u32) {
        if matches!(vk, x if x == VK_CONTROL.0 as u32 || x == 0xA2 || x == 0xA3) {
            if self.phase == OverlayPhase::AdjustingSelection && (self.hover_rect_local.is_some() || self.photo.is_some()) {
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
        } else if !self.is_ctrl_multi_hover_active() {
            self.wheel_size(delta);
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
                            | OverlayPhase::DraggingFreeform
                            | OverlayPhase::DrawingHighlight
                            | OverlayPhase::DrawingFreehand
                            | OverlayPhase::DrawingThinkingCloud
                | OverlayPhase::DrawingLine
                | OverlayPhase::PlacingNumber => IDC_CROSS,
                            OverlayPhase::InteractingAnnotation { kind, .. } => match kind {
                                AnnotationHitKind::DeleteBadge => IDC_HAND,
                                AnnotationHitKind::MoveBorder
                                | AnnotationHitKind::EditTextInterior => IDC_SIZEALL,
                                AnnotationHitKind::Resize(rh) => annot_resize_to_cursor(rh),
                                AnnotationHitKind::DragTailTip
                                | AnnotationHitKind::DragLineStart => IDC_HAND,
                            },
                            OverlayPhase::HandingOff => IDC_ARROW,
                            OverlayPhase::MovingOrResizing(h) => handle_to_cursor(h),
                            OverlayPhase::AdjustingSelection => {
                                if !self.annot_sub_buttons.is_empty()
                                    && pt_in_rect(self.cursor_local, &self.annot_subbar_rect)
                                {
                                    if self.hovered_annot_sub_idx.is_some() {
                                        IDC_HAND
                                    } else {
                                        IDC_ARROW
                                    }
                                } else if pt_in_rect(self.cursor_local, &self.post_bar_rect) {
                                    if let Some(idx) = self.hovered_post_idx {
                                        if self.post_buttons[idx].gate.enabled {
                                            IDC_HAND
                                        } else {
                                            IDC_NO
                                        }
                                    } else {
                                        IDC_SIZEALL
                                    }
                                } else if !self.video_mode
                                    && (0..self.annotations.len()).rev().any(|idx| {
                                        self.annotations[idx]
                                            .hit_test_with_selection(
                                                self.cursor_local,
                                                self.post_bar_scale,
                                                self.selected_annot_idx == Some(idx),
                                            )
                                            .is_some()
                                    })
                                {
                                    let (hit_idx, hit_k) = (0..self.annotations.len())
                                        .rev()
                                        .find_map(|idx| {
                                            self.annotations[idx]
                                                .hit_test_with_selection(
                                                    self.cursor_local,
                                                    self.post_bar_scale,
                                                    self.selected_annot_idx == Some(idx),
                                                )
                                                .map(|k| (idx, k))
                                        })
                                        .unwrap();
                                    match hit_k {
                                        AnnotationHitKind::DeleteBadge => IDC_HAND,
                                        AnnotationHitKind::Resize(rh) => annot_resize_to_cursor(rh),
                                        AnnotationHitKind::DragTailTip
                                        | AnnotationHitKind::DragLineStart => IDC_HAND,
                                        AnnotationHitKind::EditTextInterior => {
                                            if self.editing_annot_idx == Some(hit_idx) {
                                                IDC_IBEAM
                                            } else {
                                                IDC_HAND
                                            }
                                        }
                                        AnnotationHitKind::MoveBorder => IDC_SIZEALL,
                                    }
                                } else if self.freeform_pts.is_empty()
                                    && self.hit_test_selection_handles(self.cursor_local).is_some()
                                {
                                    handle_to_cursor(
                                        self.hit_test_selection_handles(self.cursor_local).unwrap(),
                                    )
                                } else if !self.video_mode
                                    && self.annot_tool == AnnotationTool::Text
                                {
                                    IDC_IBEAM
                                } else if !self.video_mode
                                    && self.annot_tool != AnnotationTool::None
                                {
                                    IDC_CROSS
                                } else {
                                    IDC_ARROW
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
        self.note_input = None;
        self.clipboard_sync_pending = false;
        self.stop_glow_timer();
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_CARET_BLINK);
            let _ = KillTimer(self.hwnd, TIMER_CLIPBOARD_SYNC);
        }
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

        if self.current_photo().is_some() && !self.is_ctrl_multi_hover_active() {
            if let Some(photo) = &self.photo {
                photo.paint(self.back_dib.as_mut_slice(), self.vw);
            }
        } else if !self.multi_window_snaps.is_empty() {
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
                | OverlayPhase::DrawingHighlight
                | OverlayPhase::DrawingFreehand
                | OverlayPhase::DrawingThinkingCloud
                | OverlayPhase::DrawingLine
                | OverlayPhase::PlacingNumber
                | OverlayPhase::InteractingAnnotation { .. }
        );

        // Kết xuất trực tiếp các đối tượng Ghi chú qua bộ đệm `AnnotationRenderCache` cắt theo `clip`:
        // Không tính lại SDF cho các đối tượng tĩnh -> tốc độ kéo vẽ & nhấp nháy đạt > 240 FPS trên màn hình 4K!
        if !self.video_mode && !self.annotations.is_empty() {
            let ph_txt = Tr(self.lang).ov_thinking_placeholder();
            let edit_vis = self.editing_annot_idx.map(|idx| ThinkingEditVisual {
                edit_idx: idx,
                caret_on: self.caret_visible,
                sel_byte_start: self.edit_sel_range.0,
                sel_byte_end: self.edit_sel_range.1,
                placeholder: ph_txt,
            });
            let vw = self.vw;
            let vh = self.vh;
            let scale = self.post_bar_scale;
            let sel_idx = self.selected_annot_idx;
            let buf = self.back_dib.as_mut_slice();
            render_annotations_cached_onto_bgra(
                &mut self.annot_cache,
                buf,
                vw,
                vh,
                clip,
                &self.annotations,
                0,
                0,
                scale,
                sel_idx,
                edit_vis,
            );
        }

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
                let wr = self.current_photo()
                    .filter(|_| !self.is_ctrl_multi_hover_active())
                    .and_then(|p| p.outline(*w)).unwrap_or(w.rect_local);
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
                // Cắt nhanh: nếu vùng bẩn `clip` nằm trọn sâu bên trong lòng vùng chọn (ví dụ đang kéo Ô khoanh / gõ Thinking Box),
                // không cần vẽ lại viền Glow 4K bên ngoài khung `r`!
                let inner_pad = ((16.0 * self.post_bar_scale).round() as i32).max(14);
                let strictly_inside_sel = clip.left > r.left + inner_pad
                    && clip.right < r.right - inner_pad
                    && clip.top > r.top + inner_pad
                    && clip.bottom < r.bottom - inner_pad;
                if !strictly_inside_sel {
                    self.draw_themed_selection_frame_and_handles(r);
                }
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
            OverlayPhase::AdjustingSelection
                | OverlayPhase::DraggingPostBar
                | OverlayPhase::DrawingHighlight
                | OverlayPhase::DrawingFreehand
                | OverlayPhase::DrawingThinkingCloud
                | OverlayPhase::DrawingLine
                | OverlayPhase::PlacingNumber
                | OverlayPhase::InteractingAnnotation { .. }
        ) && !self.post_buttons.is_empty()
        {
            let pb_reach = inflate_rect(self.post_bar_rect, 28, self.vw, self.vh);
            let pb_vis = intersect_rect(&clip, &pb_reach);
            if pb_vis.right > pb_vis.left && pb_vis.bottom > pb_vis.top {
                self.draw_themed_post_bar(hdc_back);
            }
            if !self.annot_sub_buttons.is_empty() {
                let sb_reach = inflate_rect(self.annot_subbar_rect, 24, self.vw, self.vh);
                let sb_vis = intersect_rect(&clip, &sb_reach);
                if sb_vis.right > sb_vis.left && sb_vis.bottom > sb_vis.top {
                    self.draw_annot_subbar(hdc_back);
                }
            }
        }

        // Kết xuất Tooltip độ trễ tự nhiên + hiệu ứng mờ dần (Fade-in / Fade-out) mượt chuẩn Windows 11!
        if self.notes_from_ocr && !self.unified() {
            self.draw_review_controls(hdc_back);
        }
        self.draw_context_guide(hdc_back);
        if self.guide_rect.right == 0 && self.tooltip_hover_start_ms > self.guide_start {
            self.draw_active_tooltip_faded(hdc_back);
        }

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
                let r5 = 5.0 * s;
                {
                    let buf = self.back_dib.as_mut_slice();
                    let split = self.post_divider3_x;
                    let ocr = RECT { right: split - sc(6), ..bar };
                    let snip = self.post_buttons.iter().find(|b| b.id == PostBarBtnId::OpenSnipOcr);
                    let editor = RECT {
                        left: split + sc(6),
                        right: snip.map_or(bar.right, |b| b.rect.left - sc(12)),
                        ..bar
                    };
                    for panel in [ocr, editor] {
                        toolbar::panel(buf, vw, vh, panel, s, th.flyout_bg, th.flyout_stroke);
                    }
                    let div_y0 = bar.top + sc(11);
                    let div_y1 = bar.bottom - sc(11);
                    draw_v_divider(buf, vw, vh, self.post_divider_x, div_y0, div_y1, th.divider);
                    draw_v_divider(buf, vw, vh, self.post_divider2_x, div_y0, div_y1, th.divider);
                    draw_v_divider(buf, vw, vh, self.post_close_divider_x, div_y0, div_y1, th.divider);
                    draw_v_divider(buf, vw, vh, self.post_group_divider_x, div_y0, div_y1, th.divider);

                    for (idx, b) in self.post_buttons.iter().enumerate() {
                        let is_hov = self.hovered_post_idx == Some(idx);
                        match b.visual {
                            PostBtnVisual::Win11IconBtn => {
                                if b.id == PostBarBtnId::CopyOnly && b.gate.enabled {
                                    toolbar::ok_fill(buf, vw, vh, b.rect, r5, is_hov);
                                } else if b.id == PostBarBtnId::ToggleEditor {
                                fill_round_rect_aa(buf, vw, vh, b.rect, r5, th.accent, None);
                            } else if b.is_active_toggle {
                                toolbar::underline(buf, vw, vh, b.rect, s, th.accent_indicator);
                            } else if is_hov && b.gate.enabled {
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
                                toolbar::panel(buf, vw, vh, b.rect, s, fill, th.flyout_stroke);
                            }
                            _ => {}
                        }
                    }
                }

                {
                    let buf = self.back_dib.as_mut_slice();
                    let gcx = (self.post_grip_rect.left + self.post_grip_rect.right) / 2;
                    let gcy = (self.post_grip_rect.top + self.post_grip_rect.bottom) / 2;
                    let grip_col = toolbar::grip_color(th.is_light, self.phase == OverlayPhase::DraggingPostBar);
                    draw_drag_grip_dots(buf, vw, vh, gcx, gcy, s, grip_col);
                }

                let f_icon = make_fluent_icon_font(sc(16));
                let f_txt = make_fluent_text_font(sc(13), FW_NORMAL.0 as i32);
                let old_f = SelectObject(hdc, f_icon);

                for idx in 0..self.post_buttons.len() {
                    let b=&self.post_buttons[idx];
                    match b.visual {
                        PostBtnVisual::Win11IconBtn => {
                            let fg = if !b.gate.enabled {
                                th.text_disabled
                            } else {
                                th.text_primary
                            };
                            if b.id == PostBarBtnId::CopyOnly {
                                SelectObject(hdc, f_txt);
                                let ink = if b.gate.enabled { Rgba::rgb(255, 255, 255) } else { fg };
                                toolbar::ok_button(hdc, b.rect, s, ink, b.text);
                                SelectObject(hdc, f_icon);
                                continue;
                            }
                            if let PostBarBtnId::Blur(mode) = b.id {
                                toolbar::mode_icon(hdc, self.back_dib.as_mut_slice(), vw, vh, b.rect, s, &th, mode);
                                continue;
                            }
                            let (id, rect) = (b.id, b.rect);
                            if matches!(id, PostBarBtnId::ToggleEditor | PostBarBtnId::Shape(_) | PostBarBtnId::Freehand | PostBarBtnId::Tool(_)) {
                                self.editor_icon(id, rect, fg);
                                continue;
                            }
                            if b.id == PostBarBtnId::ToggleToolThinking {
                                draw_thinking_cloud_button_glyph(
                                    self.back_dib.as_mut_slice(),
                                    vw,
                                    vh,
                                    b.rect,
                                    s,
                                    fg,
                                );
                            } else if b.id == PostBarBtnId::ToggleToolHighlight
                                && self.annot_tool == AnnotationTool::HighlightFreehand
                            {
                                draw_freehand_wave_glyph(
                                    self.back_dib.as_mut_slice(),
                                    vw,
                                    vh,
                                    b.rect,
                                    s,
                                    fg,
                                );
                            } else {
                                SelectObject(hdc, f_icon);
                                SetTextColor(hdc, fg.to_colorref());
                                draw_centered_glyph(hdc, b.glyph, b.rect);
                            }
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

                    if self.post_divider3_x > 0 {
                        draw_v_divider(
                            buf,
                            vw,
                            vh,
                            self.post_divider3_x,
                            bar.top + sc(10),
                            bar.bottom - sc(10),
                            Rgba::rgba(255, 255, 255, 32),
                        );
                    }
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
                                if b.id == PostBarBtnId::CopyOnly && b.gate.enabled {
                                    toolbar::ok_fill(buf, vw, vh, b.rect, 6.0 * s, is_hov);
                                } else if b.is_active_toggle {
                                    fill_round_rect_aa(
                                        buf,
                                        vw,
                                        vh,
                                        b.rect,
                                        6.0 * s,
                                        Rgba::rgba(255, 255, 255, 44),
                                        Some((1.0, Rgba::rgba(255, 255, 255, 62))),
                                    );
                                } else if is_hov && b.gate.enabled {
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
                            if b.text.is_empty() {
                                if b.id == PostBarBtnId::ToggleToolThinking {
                                    draw_thinking_cloud_button_glyph(
                                        self.back_dib.as_mut_slice(),
                                        vw,
                                        vh,
                                        b.rect,
                                        s,
                                        fg,
                                    );
                                } else {
                                    SelectObject(hdc, f_icon);
                                    draw_centered_glyph(hdc, b.glyph, b.rect);
                                }
                            } else {
                                let ic = RECT {
                                    left: b.rect.left + sc(8),
                                    top: b.rect.top,
                                    right: b.rect.left + sc(25),
                                    bottom: b.rect.bottom,
                                };
                                if b.id == PostBarBtnId::ToggleToolThinking {
                                    draw_thinking_cloud_button_glyph(
                                        self.back_dib.as_mut_slice(),
                                        vw,
                                        vh,
                                        ic,
                                        s * 0.92,
                                        fg,
                                    );
                                } else if b.id == PostBarBtnId::ToggleToolHighlight
                                    && self.annot_tool == AnnotationTool::HighlightFreehand
                                {
                                    draw_freehand_wave_glyph(
                                        self.back_dib.as_mut_slice(),
                                        vw,
                                        vh,
                                        ic,
                                        s * 0.92,
                                        fg,
                                    );
                                } else {
                                    SelectObject(hdc, f_icon);
                                    draw_centered_glyph(hdc, b.glyph, ic);
                                }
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
                                if b.is_active_toggle {
                                    fill_round_rect_aa(
                                        buf,
                                        vw,
                                        vh,
                                        b.rect,
                                        br,
                                        Rgba::rgb(53, 132, 228),
                                        None,
                                    );
                                } else if is_hov && b.gate.enabled {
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
                    if b.id == PostBarBtnId::ToggleToolThinking {
                        draw_thinking_cloud_button_glyph(
                            self.back_dib.as_mut_slice(),
                            vw,
                            vh,
                            b.rect,
                            s,
                            fg,
                        );
                    } else if b.id == PostBarBtnId::ToggleToolHighlight
                        && self.annot_tool == AnnotationTool::HighlightFreehand
                    {
                        draw_freehand_wave_glyph(
                            self.back_dib.as_mut_slice(),
                            vw,
                            vh,
                            b.rect,
                            s,
                            fg,
                        );
                    } else {
                        SetTextColor(hdc, fg.to_colorref());
                        draw_centered_glyph(hdc, b.glyph, b.rect);
                    }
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
                    if self.post_divider3_x > 0 {
                        draw_v_divider(
                            buf,
                            vw,
                            vh,
                            self.post_divider3_x,
                            bar.top + sc(11),
                            bar.bottom - sc(11),
                            Rgba::rgba(0, 0, 0, 24),
                        );
                    }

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
                                if b.is_active_toggle {
                                    fill_round_rect_aa(
                                        buf,
                                        vw,
                                        vh,
                                        b.rect,
                                        br,
                                        Rgba::rgba(10, 89, 247, 28),
                                        Some((1.1, Rgba::rgba(10, 89, 247, 155))),
                                    );
                                } else if is_hov && b.gate.enabled {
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
                            let fg = if !b.gate.enabled {
                                Rgba::rgb(172, 178, 188)
                            } else if b.is_active_toggle {
                                Rgba::rgb(10, 89, 247)
                            } else {
                                Rgba::rgb(28, 32, 38)
                            };
                            if b.id == PostBarBtnId::ToggleToolThinking {
                                draw_thinking_cloud_button_glyph(
                                    self.back_dib.as_mut_slice(),
                                    vw,
                                    vh,
                                    b.rect,
                                    s,
                                    fg,
                                );
                            } else if b.id == PostBarBtnId::ToggleToolHighlight
                                && self.annot_tool == AnnotationTool::HighlightFreehand
                            {
                                draw_freehand_wave_glyph(
                                    self.back_dib.as_mut_slice(),
                                    vw,
                                    vh,
                                    b.rect,
                                    s,
                                    fg,
                                );
                            } else {
                                SelectObject(hdc, f_icon);
                                SetTextColor(hdc, fg.to_colorref());
                                draw_centered_glyph(hdc, b.glyph, b.rect);
                            }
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

    /// Thanh phụ chọn nhanh Hình dáng (`Khung chữ nhật` / `Khung elip`) & Bảng màu cho `Khoanh vùng` và `Thinking Box`.
    unsafe fn draw_annot_subbar(&mut self, hdc: HDC) {
        if self.video_mode || self.annot_sub_buttons.is_empty() {
            return;
        }
        let s = self.post_bar_scale;
        let sc = |px: i32| ((px as f32) * s).round() as i32;
        let vw = self.vw;
        let vh = self.vh;
        let th = self.theme;
        let sub_rc = self.annot_subbar_rect;
        let rad = match self.post_theme {
            PostCaptureTheme::Win11Fluent => 7.0 * s,
            PostCaptureTheme::MacOs => 8.0 * s,
            PostCaptureTheme::LinuxGnome | PostCaptureTheme::HuaweiHarmony => {
                ((sub_rc.bottom - sub_rc.top) as f32) * 0.5
            }
        };
        let (bg_col, stroke_col, div_col, icon_fg, hover_bg, active_card_bg) = match self.post_theme
        {
            PostCaptureTheme::Win11Fluent => (
                th.flyout_bg,
                th.flyout_stroke,
                th.divider,
                th.text_primary,
                th.item_hover,
                th.card_bg,
            ),
            PostCaptureTheme::MacOs | PostCaptureTheme::LinuxGnome => (
                Rgba::rgba(32, 32, 36, 232),
                Rgba::rgba(255, 255, 255, 32),
                Rgba::rgba(255, 255, 255, 30),
                Rgba::rgb(244, 244, 248),
                Rgba::rgba(255, 255, 255, 24),
                Rgba::rgba(255, 255, 255, 44),
            ),
            PostCaptureTheme::HuaweiHarmony => (
                Rgba::rgba(250, 250, 252, 244),
                Rgba::rgba(0, 0, 0, 22),
                Rgba::rgba(0, 0, 0, 24),
                Rgba::rgb(28, 32, 38),
                Rgba::rgba(0, 0, 0, 14),
                Rgba::rgba(10, 89, 247, 26),
            ),
        };

        let buf = self.back_dib.as_mut_slice();
        draw_soft_shadow(buf, vw, vh, sub_rc, rad, 12.0 * s, 3.0 * s, 40);
        fill_round_rect_aa(buf, vw, vh, sub_rc, rad, bg_col, Some((1.0, stroke_col)));
        for &x in &self.annot_sub_dividers {
            draw_v_divider(buf, vw, vh, x, sub_rc.top + sc(7), sub_rc.bottom - sc(7), div_col);
        }

        for (idx, sb) in self.annot_sub_buttons.iter().enumerate() {
            let is_hov = self.hovered_annot_sub_idx == Some(idx);
            match sb.action {
                AnnotSubAction::SelectHighlightShape(sh) => {
                    let br = 5.0 * s;
                    if sb.selected {
                        fill_round_rect_aa(
                            buf,
                            vw,
                            vh,
                            sb.rect,
                            br,
                            active_card_bg,
                            Some((1.1, th.accent_indicator)),
                        );
                    } else if is_hov {
                        fill_round_rect_aa(buf, vw, vh, sb.rect, br, hover_bg, None);
                    }
                    let gx_pad = sc(6).max(4);
                    let gy_pad = sc(5).max(4);
                    let grc = RECT {
                        left: sb.rect.left + gx_pad,
                        top: sb.rect.top + gy_pad,
                        right: sb.rect.right - gx_pad,
                        bottom: sb.rect.bottom - gy_pad,
                    };
                    let shape_rad = match sh {
                        HighlightShape::RoundedRect => 2.5 * s,
                        HighlightShape::Ellipse => ((grc.bottom - grc.top) as f32) * 0.5,
                    };
                    fill_round_rect_aa(
                        buf,
                        vw,
                        vh,
                        grc,
                        shape_rad,
                        Rgba(0, 0, 0, 0),
                        Some(((1.7 * s).max(1.3), icon_fg)),
                    );
                }
                AnnotSubAction::SelectHighlightFreehand => {
                    let br = 5.0 * s;
                    if sb.selected {
                        fill_round_rect_aa(
                            buf,
                            vw,
                            vh,
                            sb.rect,
                            br,
                            active_card_bg,
                            Some((1.1, th.accent_indicator)),
                        );
                    } else if is_hov {
                        fill_round_rect_aa(buf, vw, vh, sb.rect, br, hover_bg, None);
                    }
                    draw_freehand_wave_glyph(buf, vw, vh, sb.rect, s, icon_fg);
                }
                AnnotSubAction::SelectTool(tool) => {
                    let br = 5.0 * s;
                    if sb.selected {
                        let edge = Some((1.1, th.accent_indicator));
                        fill_round_rect_aa(buf, vw, vh, sb.rect, br, active_card_bg, edge);
                    } else if is_hov {
                        fill_round_rect_aa(buf, vw, vh, sb.rect, br, hover_bg, None);
                    }
                    draw_mark_glyph(buf, vw, vh, sb.rect, s, icon_fg, self.marker_rgb, tool);
                }
                AnnotSubAction::SelectSize(_) => {} // Drawn below, together with its label.
                AnnotSubAction::SelectHighlightColor(rgb_hex) => {
                    let cr = ((rgb_hex >> 16) & 0xFF) as u8;
                    let cg = ((rgb_hex >> 8) & 0xFF) as u8;
                    let cb = (rgb_hex & 0xFF) as u8;
                    let inset = if sb.selected { sc(1) } else { sc(2) };
                    let drc = RECT {
                        left: sb.rect.left + inset,
                        top: sb.rect.top + inset,
                        right: sb.rect.right - inset,
                        bottom: sb.rect.bottom - inset,
                    };
                    let dr = ((drc.bottom - drc.top) as f32) * 0.5;
                    fill_round_rect_aa(
                        buf,
                        vw,
                        vh,
                        drc,
                        dr,
                        Rgba::rgb(cr, cg, cb),
                        Some((1.0, Rgba::rgba(0, 0, 0, 42))),
                    );
                    if sb.selected {
                        let ring_rc = RECT {
                            left: sb.rect.left - sc(1),
                            top: sb.rect.top - sc(1),
                            right: sb.rect.right + sc(1),
                            bottom: sb.rect.bottom + sc(1),
                        };
                        let rr = ((ring_rc.bottom - ring_rc.top) as f32) * 0.5;
                        fill_round_rect_aa(
                            buf,
                            vw,
                            vh,
                            ring_rc,
                            rr,
                            Rgba(0, 0, 0, 0),
                            Some(((1.8 * s).max(1.4), icon_fg)),
                        );
                    }
                }
                AnnotSubAction::SelectThinkingStyle(st_idx) => {
                    let (fill_hex, border_hex, _) =
                        THINKING_CLOUD_STYLES[st_idx.min(THINKING_CLOUD_STYLES.len() - 1)];
                    let fill_c = Rgba::rgb(
                        ((fill_hex >> 16) & 0xFF) as u8,
                        ((fill_hex >> 8) & 0xFF) as u8,
                        (fill_hex & 0xFF) as u8,
                    );
                    let border_c = Rgba::rgb(
                        ((border_hex >> 16) & 0xFF) as u8,
                        ((border_hex >> 8) & 0xFF) as u8,
                        (border_hex & 0xFF) as u8,
                    );
                    let inset = if sb.selected { sc(1) } else { sc(2) };
                    let drc = RECT {
                        left: sb.rect.left + inset,
                        top: sb.rect.top + inset,
                        right: sb.rect.right - inset,
                        bottom: sb.rect.bottom - inset,
                    };
                    let dr = ((drc.bottom - drc.top) as f32) * 0.5;
                    fill_round_rect_aa(
                        buf,
                        vw,
                        vh,
                        drc,
                        dr,
                        fill_c,
                        Some(((1.4 * s).max(1.1), border_c)),
                    );
                    if sb.selected {
                        let ring_rc = RECT {
                            left: sb.rect.left - sc(1),
                            top: sb.rect.top - sc(1),
                            right: sb.rect.right + sc(1),
                            bottom: sb.rect.bottom + sc(1),
                        };
                        let rr = ((ring_rc.bottom - ring_rc.top) as f32) * 0.5;
                        fill_round_rect_aa(
                            buf,
                            vw,
                            vh,
                            ring_rc,
                            rr,
                            Rgba(0, 0, 0, 0),
                            Some(((1.8 * s).max(1.4), th.accent_indicator)),
                        );
                    }
                }
                AnnotSubAction::DeleteSelectedAnnotation => {
                    let br = 5.0 * s;
                    let del_fg = if is_hov {
                        fill_round_rect_aa(
                            buf,
                            vw,
                            vh,
                            sb.rect,
                            br,
                            Rgba::rgba(239, 68, 68, 38),
                            Some((1.0, Rgba::rgba(239, 68, 68, 120))),
                        );
                        Rgba::rgb(239, 68, 68)
                    } else {
                        Rgba::rgb(239, 68, 68)
                    };
                    draw_trash_delete_glyph(buf, vw, vh, sb.rect, s, del_fg);
                }
            }
        }
        self.draw_size_controls(hdc, icon_fg, active_card_bg, hover_bg);
    }

    unsafe fn draw_win11_top_bar(&mut self, hdc: HDC, scale: f32) {
        let sc = |px: i32| ((px as f32) * scale).round() as i32;
        let th = self.theme;
        let vw = self.vw;
        let vh = self.vh;
        let bar = self.top_bar_rect;
        let seg_track = self.top_seg_track_rect;
        let (red, green, blue) = self.active_border_rgb_tuple();
        let r8 = 8.0 * scale;
        let r5 = 5.0 * scale;

        {
            let buf = self.back_dib.as_mut_slice();
            draw_soft_shadow(buf, vw, vh, bar, r8, 16.0 * scale, 4.0 * scale, 34);
            // Keep the stroke outside the toolbar without moving its hit targets.
            let edge = (1.15 * scale).round().max(1.0) as i32;
            let outer = inflate_rect(bar, edge, vw, vh);
            let radius = r8 + edge as f32;
            crate::fluent_gfx::draw_bar_glow(buf, vw, vh, outer, radius, scale, (red, green, blue));
            fill_round_rect_aa(buf, vw, vh, outer, radius, Rgba::rgb(red, green, blue), None);
            fill_round_rect_aa(buf, vw, vh, bar, r8, th.flyout_bg, None);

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
                let mode = self.top_buttons[2].rect;
                for group in [mode, self.top_buttons[3].rect, self.top_buttons[4].rect] {
                    fill_round_rect_aa(buf,vw,vh,group,r5,th.subtle_track,None);
                }
                let div2_x = mode.right + sc(6);
                let div3_x = (self.top_buttons[4].rect.right + self.top_buttons[5].rect.left) / 2;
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
                if self.video_mode || !(self.instant_ocr_mode || self.config.freeze_and_adjust) {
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

                if b.id == TopBarBtnId::ToggleAdjust {
                    let selected = self.config.freeze_and_adjust && !self.instant_ocr_mode
                        && !self.color_picker_active && b.gate.enabled;
                    let (ink, bg) = if selected {
                        fill_round_rect_aa(buf, vw, vh, b.rect, r5, th.accent, None);
                        (th.text_on_accent, th.accent)
                    } else {
                        (if b.gate.enabled { th.text_primary } else { th.text_disabled }, th.subtle_track)
                    };
                    toolbar::edit_icon(buf, vw, vh, b.rect, scale, ink, bg);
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
                TopBarBtnId::ToggleAdjust => {},
                TopBarBtnId::ColorPicker => draw_centered_glyph(hdc, "\u{EF3C}", b.rect),
                TopBarBtnId::TextExtractor => toolbar::mode_icon(hdc, self.back_dib.as_mut_slice(), vw, vh, b.rect, scale, &th, BlurMode::Auto),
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

            // Tạo ô nhập Win32 `"EDIT"` ẩn ngoài khung nhìn để nhận 100% tổ hợp gõ Tiếng Việt IME (UniKey Telex / VNI)
            // mà không lộ khung trắng thô trên lớp phủ đồ họa SDF đám mây `Thinking Box`!
            let hinst = GetModuleHandleW(None).unwrap_or_default();
            let edit_cls: Vec<u16> = "EDIT".encode_utf16().chain(std::iter::once(0)).collect();
            let empty_txt: [u16; 1] = [0];
            let edit_style = WINDOW_STYLE(
                WS_CHILD.0 | WS_VISIBLE.0 | (ES_MULTILINE as u32) | (ES_AUTOVSCROLL as u32),
            );
            if let Ok(edit_hwnd) = CreateWindowExW(
                Default::default(),
                PCWSTR(edit_cls.as_ptr()),
                PCWSTR(empty_txt.as_ptr()),
                edit_style,
                -3200,
                -3200,
                260,
                90,
                hwnd,
                None,
                hinst,
                None,
            ) {
                SetWindowLongPtrW(edit_hwnd, GWLP_USERDATA, ptr as isize);
                let orig = SetWindowLongPtrW(
                    edit_hwnd,
                    GWLP_WNDPROC,
                    annot_edit_subclass_proc as *const () as isize,
                );
                (*ptr).text_edit_hwnd = edit_hwnd;
                (*ptr).orig_edit_wndproc = orig;
            }
        }
        return LRESULT(0);
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlaySession;
    #[cfg(test)]
    if msg == windows::Win32::UI::WindowsAndMessaging::WM_NCDESTROY {
        LIVE_AT_FINAL_DESTROY.set(!ptr.is_null());
    }
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    if msg == windows::Win32::UI::WindowsAndMessaging::WM_CLOSE {
        let _ = DestroyWindow(hwnd);
        return LRESULT(0);
    }
    use windows::Win32::UI::WindowsAndMessaging::WM_NCDESTROY;
    if (*ptr).closing && !matches!(msg, WM_DESTROY | WM_NCDESTROY) {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let sess = &mut *ptr;
    // Text services can update the EDIT directly, without a keyboard message.
    if msg == windows::Win32::UI::WindowsAndMessaging::WM_COMMAND
        && (wparam.0 >> 16) & 0xffff == 0x0300 // EN_CHANGE
        && lparam.0 != 0 && lparam.0 == sess.text_edit_hwnd.0 as isize
    {
        sess.pull_text_from_edit_hwnd();
        return LRESULT(0);
    }
    if msg == WM_TIMER && wparam.0 == toolbar::TIMER_GUIDE {
        sess.guide_tick();
        return LRESULT(0);
    }
    if let Some(result) = sess.review_input(msg, wparam, lparam) {
        return result;
    }

    match msg {
        // A normal ReleaseCapture has a null successor. A different owner
        // interrupts selection and must never trigger an implicit handoff.
        windows::Win32::UI::WindowsAndMessaging::WM_CAPTURECHANGED
        | windows::Win32::UI::WindowsAndMessaging::WM_CANCELMODE
            if (lparam.0 != 0 || msg == windows::Win32::UI::WindowsAndMessaging::WM_CANCELMODE)
                && matches!(sess.phase, OverlayPhase::PendingPress
                    | OverlayPhase::DraggingRect | OverlayPhase::DraggingFreeform) =>
        {
            sess.selection_local = None;
            sess.selected_window_snap = None;
            sess.freeform_pts.clear();
            sess.phase = OverlayPhase::Hovering;
            if lparam.0 == 0 { let _ = ReleaseCapture(); }
            sess.refresh_hover_at_cursor();
            sess.invalidate_full();
            LRESULT(0)
        }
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
            if sess.review.is_some() && !sess.notes_from_ocr {
                sess.paint_review(hdc);
            } else {
                sess.paint(hdc, ps.rcPaint);
            }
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
                if sess.notes_from_ocr { return LRESULT(0); }
                sess.config.post_bar_anchor = None;
                persist_bar_positions_only(sess.config.top_bar_anchor, sess.config.post_bar_anchor);
                sess.rebuild_post_bar_layout();
                sess.invalidate_full();
            } else if sess.phase == OverlayPhase::AdjustingSelection
                && !sess.video_mode
                && (0..sess.annotations.len()).rev().any(|idx| {
                    sess.annotations[idx].note_text().is_some()
                        && sess.annotations[idx]
                            .hit_test_for_context_menu(pt, sess.post_bar_scale)
                })
            {
                if let Some(cidx) = (0..sess.annotations.len()).rev().find(|&idx| {
                    sess.annotations[idx].note_text().is_some()
                        && sess.annotations[idx]
                            .hit_test_for_context_menu(pt, sess.post_bar_scale)
                }) {
                    sess.start_editing_thinking_cloud(cidx, true);
                }
            } else if sess.phase == OverlayPhase::AdjustingSelection
                && !sess.video_mode
                && matches!(sess.annot_tool, AnnotationTool::Text | AnnotationTool::Number)
                && !pt_in_rect(pt, &sess.post_bar_rect)
                && !pt_in_rect(pt, &sess.annot_subbar_rect)
            {
                // Two quick clicks place two marks; they must not finish the capture.
                sess.on_lbutton_down(pt);
            } else if sess.has_valid_selection()
                && !sess.pointer_over_top_chrome(pt)
                && !pt_in_rect(pt, &sess.post_bar_rect)
                && !pt_in_rect(pt, &sess.annot_subbar_rect)
            {
                sess.commit_active_thinking_edit();
                sess.execute_default_confirm();
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_GLOW_PULSE {
                // Tạm nghỉ nhấp nháy Glow trong lúc người dùng đang nhấn kéo vẽ Ô khoanh / Thinking Box để dồn 100% băng thông cho nét vẽ!
                if sess.phase == OverlayPhase::AdjustingSelection
                    && sess.config.smart_border_glow
                    && sess.config.smart_border_glow_size > 0
                {
                    sess.glow_phase += 0.18;
                    if sess.glow_phase > std::f32::consts::TAU {
                        sess.glow_phase -= std::f32::consts::TAU;
                    }
                    if let Some(sel) = sess.selection_local {
                        let pad = ((38.0 * sess.post_bar_scale).round() as i32).max(32);
                        let glow_dirty = inflate_rect(sel, pad, sess.vw, sess.vh);
                        let _ = InvalidateRect(hwnd, Some(&glow_dirty), false);
                    }
                }
            } else if wparam.0 == TIMER_CLIPBOARD_SYNC {
                sess.flush_pending_adjust_clipboard_sync();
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
                        // Wide enough for the longest text, or its ends would lag behind the fade.
                        let half_dip = (spec.text.chars().count() as f32 * 4.0 + 30.0).max(210.0);
                        let half_w = ((half_dip * s).round() as i32).max(180);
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
            } else if wparam.0 == typing::TIMER_NOTE_INPUT {
                sess.poll_note_input();
            } else if wparam.0 == TIMER_CARET_BLINK {
                if let Some(eidx) = sess.editing_annot_idx {
                    sess.caret_visible = !sess.caret_visible;
                    if let Some(item) = sess.annotations.get(eidx) {
                        let vb = inflate_rect(
                            item.visual_bounds_local(sess.post_bar_scale),
                            12,
                            sess.vw,
                            sess.vh,
                        );
                        let _ = InvalidateRect(hwnd, Some(&vb), false);
                    }
                } else {
                    let _ = KillTimer(hwnd, TIMER_CARET_BLINK);
                }
            }
            LRESULT(0)
        }
        WM_RBUTTONDOWN => LRESULT(0),
        WM_RBUTTONUP => {
            let pt = unpack_point(lparam);
            sess.on_rbutton_up(pt);
            if !sess.closing {
                sess.update_cursor_shape();
            }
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
            sess.closing = true;
            crate::hotkey_hook::HotkeyManager::set_active_overlay_hwnd(None);
            let _ = KillTimer(hwnd, TIMER_GLOW_PULSE);
            let _ = KillTimer(hwnd, TIMER_RECORD_SWITCH);
            let _ = KillTimer(hwnd, toolbar::TIMER_GUIDE);
            let _ = KillTimer(hwnd, TIMER_TOOLTIP_ANIM);
            let _ = KillTimer(hwnd, TIMER_CARET_BLINK);
            let _ = KillTimer(hwnd, typing::TIMER_NOTE_INPUT);
            let _ = KillTimer(hwnd, TIMER_CLIPBOARD_SYNC);
            LRESULT(0)
        }
        WM_NCDESTROY => {
            // WM_DESTROY precedes child destruction. The subclassed EDIT still
            // reads its parent session until its own final native callback.
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            if !(*ptr).window_owns_session {
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            }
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
                video_request: boxed.pending_video_request,
                outcome: boxed.last_outcome,
            };
            let report_ptr = Box::into_raw(Box::new(report));
            if windows::Win32::UI::WindowsAndMessaging::PostMessageW(notify_hwnd, WM_APP_OVERLAY_FINISHED, WPARAM(0),
                LPARAM(report_ptr as isize)).is_err()
            {
                drop(Box::from_raw(report_ptr));
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// A Vietnamese IME may replace the preceding syllable without sending
// another WM_CHAR. Sync the Unicode EDIT buffer after the native procedure.
fn note_edit_changed(msg: u32) -> bool {
    matches!(msg, WM_CHAR | WM_KEYDOWN | WM_KEYUP | WM_PASTE | WM_CUT | WM_CLEAR
        | 0x000C | 0x00C2 | 0x0304 | 0x00C7 // WM_SETTEXT, EM_REPLACESEL, WM_UNDO, EM_UNDO
        | 0x010E | 0x010F | 0x0286) // IME end/composition/char
}

unsafe extern "system" fn annot_edit_subclass_proc(
    edit_hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(edit_hwnd, GWLP_USERDATA) as *mut OverlaySession;
    if ptr.is_null() {
        return DefWindowProcW(edit_hwnd, msg, wparam, lparam);
    }
    let sess = &mut *ptr;
    let orig_proc: WNDPROC = if sess.orig_edit_wndproc != 0 {
        std::mem::transmute::<isize, WNDPROC>(sess.orig_edit_wndproc)
    } else {
        None
    };

    match msg {
        0x010D => sess.composing_note = true, // WM_IME_STARTCOMPOSITION
        0x010E | 0x0008 => sess.composing_note = false, // end or focus lost
        _ => {}
    }
    if msg == WM_MOUSEWHEEL {
        sess.on_mouse_wheel(((wparam.0 >> 16) & 0xFFFF) as i16);
        return LRESULT(0);
    }
    if msg == WM_KEYDOWN && !sess.composing_note {
        let vk = wparam.0 as u32;
        if vk == VK_ESCAPE.0 as u32 {
            sess.commit_active_thinking_edit();
            return LRESULT(0);
        }
        if vk == VK_RETURN.0 as u32 && !is_vk_down(VK_SHIFT.0 as i32) {
            sess.commit_active_thinking_edit();
            return LRESULT(0);
        }
        if vk == 0x5A && is_vk_down(VK_CONTROL.0 as i32) {
            // Classic EDIT has a single undo slot: a second WM_UNDO would
            // toggle redo instead of reaching the annotation history.
            sess.undo_while_editing();
            return LRESULT(0);
        }
        if vk == 0x41 && is_vk_down(VK_CONTROL.0 as i32) {
            let _ = SendMessageW(edit_hwnd, EM_SETSEL_MSG, WPARAM(0), LPARAM(-1));
            if !sess.closing {
                sess.pull_text_from_edit_hwnd();
            }
            return LRESULT(0);
        }
    } else if msg == WM_CHAR && !sess.composing_note {
        let ch = wparam.0 as u32;
        if ch == 0x1A || ch == 0x1B || ch == 0x01 || (ch == 0x0D && !is_vk_down(VK_SHIFT.0 as i32)) {
            return LRESULT(0);
        }
    }

    let res = if orig_proc.is_some() {
        CallWindowProcW(orig_proc, edit_hwnd, msg, wparam, lparam)
    } else {
        DefWindowProcW(edit_hwnd, msg, wparam, lparam)
    };

    // Native EDIT processing may dispatch nested messages and destroy the window.
    if note_edit_changed(msg) && GetWindowLongPtrW(edit_hwnd, GWLP_USERDATA) == ptr as isize
        && !(*ptr).closing
    {
        (*ptr).pull_text_from_edit_hwnd();
    }

    res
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

fn annot_resize_to_cursor(rh: AnnotResizeHandle) -> PCWSTR {
    match rh {
        AnnotResizeHandle::TopLeft | AnnotResizeHandle::BottomRight => IDC_SIZENWSE,
        AnnotResizeHandle::BottomLeft => IDC_SIZENESW,
        AnnotResizeHandle::Left | AnnotResizeHandle::Right => IDC_SIZEWE,
        AnnotResizeHandle::Top | AnnotResizeHandle::Bottom => IDC_SIZENS,
    }
}

fn handle_to_cursor(h: ResizeHandle) -> PCWSTR {
    match h {
        ResizeHandle::TopLeft | ResizeHandle::BottomRight => IDC_SIZENWSE,
        ResizeHandle::TopRight | ResizeHandle::BottomLeft => IDC_SIZENESW,
        ResizeHandle::Top | ResizeHandle::Bottom => IDC_SIZENS,
        ResizeHandle::Left | ResizeHandle::Right => IDC_SIZEWE,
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

#[test]
fn embedded_ocr_reads_synthetic_capture() {
    unsafe {
        let dc = CreateCompatibleDC(HDC::default());
        let mut dib = DibBuffer::new(dc, 400, 100).unwrap();
        let old = SelectObject(dc, dib.hbitmap);
        dib.as_mut_slice().fill(255);
        let font = make_fluent_text_font(42, FW_SEMIBOLD.0 as i32);
        let prev = SelectObject(dc, font);
        draw_centered_glyph(dc, "Secret 1234", RECT{left:0,top:0,right:400,bottom:100});
        let _ = windows::Win32::Graphics::Gdi::GdiFlush();
        SelectObject(dc, prev);
        SelectObject(dc, old);
        let _ = DeleteObject(font);
        let _ = DeleteDC(dc);
        let boxes = crate::text_blur::recognize(crate::config::OcrEngine::Auto,dib.as_slice(),400,100).unwrap();
        assert!(boxes.iter().any(|r| r.left < 170 && r.right > 115));
        assert!(boxes.iter().all(|r| r.left > 10 && r.right < 390));
        let tiny=crate::text_blur::recognize(crate::config::OcrEngine::ViSynth,dib.as_slice(),400,100).unwrap();
        assert!(tiny.iter().any(|r|r.left<170 && r.right>115));
    }
}


#[test]
fn note_edit_syncs_unicode_replacements_and_undo() {
    for msg in [0x00C2,0x000C,0x0304,0x010F,0x010E,0x0286,WM_CHAR,WM_PASTE] {
        assert!(note_edit_changed(msg));
    }
    let text="Ghi chú: Đã sửa tiếng Việt";
    let (out,_,end)=map_crlf_utf16_sel_to_lf_bytes(text,0,text.encode_utf16().count());
    assert_eq!(out,text);
    assert_eq!(end,text.len());
    assert!(!note_edit_changed(EM_GETSEL_MSG));
}


#[test]
fn unicode_edit_accepts_vietnamese_and_yields_to_object_undo() {
    unsafe {
        let cls: Vec<u16> = "EDIT".encode_utf16().chain([0]).collect();
        let edit = CreateWindowExW(
            Default::default(), PCWSTR(cls.as_ptr()), PCWSTR::null(),
            WINDOW_STYLE(WS_POPUP.0 | ES_MULTILINE as u32), 0, 0, 260, 90,
            HWND::default(), None, GetModuleHandleW(None).unwrap(), None,
        ).unwrap();
        let vi = "Tiếng Việt: đường, ở, ắ, ễ, ộ";
        let wide: Vec<u16> = vi.encode_utf16().chain([0]).collect();
        SendMessageW(edit, 0x00C2, WPARAM(1), LPARAM(wide.as_ptr() as isize));
        let mut buf = [0u16; 100];
        let len = GetWindowTextW(edit, &mut buf);
        let text = String::from_utf16_lossy(&buf[..len as usize]);
        let undone = crate::note_input::undo_edit(edit);
        let empty = GetWindowTextLengthW(edit) == 0;
        let yields = !crate::note_input::undo_edit(edit);
        let _ = DestroyWindow(edit);
        assert_eq!(text, vi);
        assert!(undone && empty && yields);
    }
}

#[test]
fn guide_holds_for_five_seconds_then_fades() {
    assert_eq!(toolbar::opacity(5000), 1.0);
    assert!((0.1..0.9).contains(&toolbar::opacity(5150)));
    assert_eq!(toolbar::opacity(5350), 0.0);
}


#[cfg(test)]
thread_local! { static LIVE_AT_FINAL_DESTROY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

#[cfg(test)]
mod core_checks;

#[cfg(test)]
fn exercise_overlay_close(rounds: usize) {
    exercise_overlay_with(rounds, |_| {});
}

#[cfg(test)]
fn exercise_overlay_with(rounds: usize, check: impl Fn(&mut OverlaySession)) -> Option<VideoRequest> {
    use windows::Win32::UI::WindowsAndMessaging::{PeekMessageW, DispatchMessageW, MSG, PM_REMOVE, WM_CLOSE, IsWindow, SetWindowTextW};
    register_overlay_class();
    let mut video = None;
    for n in 0..rounds {
        LIVE_AT_FINAL_DESTROY.set(false);
        let hwnd = OverlaySession::launch(HWND::default(), &[], AppConfig::default(), false,
            Some(CaptureHotkeySlot::Rectangle)).unwrap();
        unsafe {
            let raw = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlaySession;
            assert!(!raw.is_null());
            let top = &(*raw).top_buttons;
            let index = |id| top.iter().position(|b| b.id == id).unwrap();
            assert!(index(TopBarBtnId::TextExtractor) < index(TopBarBtnId::ToggleAdjust));
            let edit = (*raw).text_edit_hwnd;
            assert!(IsWindow(edit).as_bool());
            if n % 2 == 0 {
                SetWindowTextW(edit, windows::core::w!("Ghi chú tiếng Việt")).unwrap();
            }
            (*raw).selection_local = Some(RECT { left: 8, top: 8, right: 328, bottom: 188 });
            if n == 0 {
                let session = &mut *raw;
                session.post_theme = PostCaptureTheme::Win11Fluent;
                session.phase = OverlayPhase::AdjustingSelection;
                session.rebuild_post_bar_layout();
                let button = |id| session.post_buttons.iter().find(|b| b.id == id).unwrap().rect;
                let gap = (6. * session.post_bar_scale).round() as i32;
                let image = button(PostBarBtnId::Blur(BlurMode::Image));
                assert!(button(PostBarBtnId::Blur(BlurMode::Manual)).right <= image.left);
                assert!(image.right < session.post_divider3_x - gap);
                let unblur = [BlurMode::Unblur, BlurMode::ImageUnblur].map(PostBarBtnId::Blur);
                assert!(session.post_buttons.iter().all(|b| !unblur.contains(&b.id)));
                assert!(button(PostBarBtnId::ToggleEditor).left > session.post_divider3_x + gap);
                let snip = button(PostBarBtnId::OpenSnipOcr);
                assert!(snip.left - button(PostBarBtnId::Cancel).right >= 2 * gap);
                let close_gap = button(PostBarBtnId::Cancel).left - button(PostBarBtnId::Reselect).right;
                assert!(close_gap >= gap, "no space for close divider");
                assert!(session.post_close_divider_x > button(PostBarBtnId::Reselect).right);
                assert!(session.post_close_divider_x < button(PostBarBtnId::Cancel).left);
                assert_eq!(snip.right, session.post_bar_rect.right);
                assert_eq!(snip.bottom - snip.top, (34. * session.post_bar_scale).round() as i32);
                assert_eq!(snip.top, session.post_bar_rect.top);
                assert_eq!(snip.bottom, session.post_bar_rect.bottom);
                check(session);
            }
            let (w,h,pixels) = (*raw).extract_final_selection_bgra().unwrap();
            assert_eq!((w,h,pixels.len()), (320,180,320*180*4));
            (*raw).close_overlay();
            let mut msg = MSG::default();
            assert!(PeekMessageW(&mut msg, hwnd, WM_CLOSE, WM_CLOSE, PM_REMOVE).as_bool());
            DispatchMessageW(&msg);
            assert!(!IsWindow(hwnd).as_bool() && !IsWindow(edit).as_bool());
            assert!(PeekMessageW(&mut msg, HWND::default(), WM_APP_OVERLAY_FINISHED, WM_APP_OVERLAY_FINISHED, PM_REMOVE).as_bool());
            video = Box::from_raw(msg.lParam.0 as *mut OverlayFinishReport).video_request;
            assert!(LIVE_AT_FINAL_DESTROY.get(), "session dropped before child shutdown at {n}");
        }
    }
    eprintln!("overlay cycles completed: {rounds}");
    video
}

#[test]
fn overlay_outlives_child_edit() { exercise_overlay_close(1); }

#[test]
#[ignore = "500 hidden Win32 overlay captures"]
fn stress_overlay_close_500() { exercise_overlay_close(500); }

#[cfg(test)]
pub(crate) use photo::check_native_photo;
