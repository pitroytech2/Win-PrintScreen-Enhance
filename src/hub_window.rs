use std::ffi::c_void;
use std::mem::size_of;
use std::time::{SystemTime, UNIX_EPOCH};

use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_WRITE,
    REG_OPTION_NON_VOLATILE, REG_SZ,
};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWINDOWATTRIBUTE, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, DrawTextW,
    EndPaint, GetMonitorInfoW, HDC, IntersectClipRect, InvalidateRect, MONITORINFO,
    MONITOR_DEFAULTTONEAREST, MonitorFromPoint, PAINTSTRUCT, RestoreDC, SRCCOPY, SaveDC,
    SelectObject, SetBkMode, SetTextColor, TRANSPARENT, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    DIB_RGB_COLORS, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER,
    FW_NORMAL, FW_SEMIBOLD,
};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
    VK_BACK, VK_CONTROL, VK_DELETE, VK_ESCAPE, VK_MENU, VK_SHIFT,
};
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, IShellItem, SHCreateItemFromParsingName, ShellExecuteW,
    Shell_NotifyIconW, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, NIF_ICON, NIF_MESSAGE, NIF_TIP,
    NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DestroyWindow, DrawIconEx, GetClientRect, GetCursorPos, GetSystemMetrics, GetWindowLongPtrW,
    IsIconic, IsWindow, LoadCursorW, LoadImageW, PostMessageW, PostQuitMessage, RegisterClassExW,
    RegisterWindowMessageW, SetCursor, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, TrackPopupMenu, CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW, DI_NORMAL, GWLP_USERDATA,
    HICON, ICONINFO, IDC_ARROW, IDC_HAND, IDC_NO, IMAGE_ICON, LR_SHARED, MF_CHECKED, MF_GRAYED,
    MF_SEPARATOR, MF_STRING, MF_UNCHECKED, SIZE_MINIMIZED, SM_CXICON, SM_CXSMICON, SM_CYICON,
    SM_CYSMICON, SWP_HIDEWINDOW, SWP_NOACTIVATE, SWP_NOZORDER, SW_HIDE, SW_RESTORE, SW_SHOW,
    SW_SHOWNORMAL, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WM_CLOSE, WM_COMMAND, WM_COPYDATA, WM_CREATE,
    WM_DESTROY, WM_DPICHANGED, WM_ENDSESSION, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT, WM_QUERYENDSESSION, WM_RBUTTONUP,
    WM_SETCURSOR, WM_SETTINGCHANGE, WM_SIZE, WM_SYSKEYDOWN, WNDCLASSEXW, WS_CAPTION,
    WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU,
};

use crate::capture_overlay::{
    measure_text_px, OverlayFinishReport, OverlaySession, WM_APP_OVERLAY_FINISHED,
};
use crate::config::{
    config_file_path, load_config, persist_bar_positions_only, save_config, AfterScreenshotAction,
    AfterSelection, AfterVideoAction, AppConfig, AppThemeMode, CaptureHotkeySlot, HotkeyBinding, HubTab,
    PostCaptureTheme, SaveNameFormat, SmartBorderStyle, SnipMode, WindowCornerBg,
    CONFIG_REGISTRY_SUBKEY, HK_MOD_ALT, HK_MOD_CTRL, HK_MOD_SHIFT, SMART_BORDER_PRESETS,
};
use crate::fluent_gfx::{
    draw_h_line, draw_soft_shadow, draw_v_divider, fill_round_rect_aa, make_fluent_icon_font,
    make_fluent_text_font, sync_win32_immersive_menu_theme, FluentTheme, Rgba,
};
use crate::hotkey_hook::{HotkeyManager, WM_APP_SHOW_HUB, WM_APP_TRIGGER_CAPTURE};
use crate::i18n::{AppLang, Tr, UiLang};
use crate::screen_recorder::{
    start_native_video_recording, ActiveRecorderHandle, RecorderFinishReport,
    WM_APP_RECORDER_FINISHED,
};
use crate::snipping_bridge::detect_snipping_tool_installed;
use crate::ui_gates::{compute_hub_ui_gates, ControlGate, HubRuntimeState, HubUiGates};
use crate::updater::{
    apply_staged_update_and_spawn_new, current_version_str, start_manual_check_and_download,
    UpdateEventPayload, UpdateStatus, WM_APP_UPDATE_STATE,
};
use crate::win_integration::{
    is_autostart_enabled_in_registry, promote_tray_icon_visibility, sync_autostart_registry,
};

#[repr(C)]
struct Win32ChooseColorW {
    l_struct_size: u32,
    hwnd_owner: HWND,
    h_instance: HWND,
    rgb_result: u32,
    lp_cust_colors: *mut [u32; 16],
    flags: u32,
    l_cust_data: isize,
    lpfn_hook: usize,
    lp_template_name: PCWSTR,
}

const CC_RGBINIT: u32 = 0x0000_0001;
const CC_FULLOPEN: u32 = 0x0000_0002;

#[link(name = "comdlg32")]
extern "system" {
    fn ChooseColorW(lpcc: *mut Win32ChooseColorW) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn ChangeWindowMessageFilterEx(
        hwnd: HWND,
        message: u32,
        action: u32,
        pchangefilterstruct: *mut c_void,
    ) -> i32;
}

const MSGFLT_ALLOW_ACTION: u32 = 1;

/// Mở bộ lọc UIPI trên `hub_hwnd` (khi chạy quyền Administrator / High Integrity) để:
/// 1. `explorer.exe` (`Medium Integrity`) gửi được `TaskbarCreated` khi khởi động lại Windows Explorer,
/// 2. Nhấp đúp mở lại `.exe` hoặc `--toast-open` ở `Medium Integrity` đánh thức ngay cửa sổ Cài đặt (`WM_APP_SHOW_HUB` / `WM_COPYDATA`) mà KHÔNG hiện lại hộp thoại UAC!
unsafe fn allow_uipi_ipc_messages(hwnd: HWND, taskbar_created_msg: u32) {
    for msg in [
        WM_COPYDATA,
        WM_APP_TRIGGER_CAPTURE,
        WM_APP_SHOW_HUB,
        WM_APP_QUIT_NOW,
    ] {
        let _ = ChangeWindowMessageFilterEx(hwnd, msg, MSGFLT_ALLOW_ACTION, std::ptr::null_mut());
    }
    if taskbar_created_msg != 0 {
        let _ = ChangeWindowMessageFilterEx(
            hwnd,
            taskbar_created_msg,
            MSGFLT_ALLOW_ACTION,
            std::ptr::null_mut(),
        );
    }
}

pub const HUB_WINDOW_CLASS: &str = "PitroySmartSnipHubWnd";
const WM_APP_TRAY_ICON: u32 = 0x8020;
pub const WM_APP_QUIT_NOW: u32 = 0x8021;
const TRAY_ICON_UID: u32 = 1001;

const CMD_TRAY_CAPTURE: usize = 4001;
const CMD_TRAY_SHOW_HUB: usize = 4002;
const CMD_TRAY_TOGGLE_AUTOSTART: usize = 4003;
const CMD_TRAY_EXIT: usize = 4004;
const CMD_TRAY_TOGGLE_PAUSE: usize = 4005;
const CMD_TRAY_STOP_RECORDING: usize = 4006;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HubDropdownKind {
    DefaultSnipMode,
    SaveNameFormat,
    VideoSaveNameFormat,
    ThemeMode,
    Language,
}

#[derive(Debug, Clone)]
struct HubDropdownItem {
    rect: RECT,
    icon: &'static str,
    label: String,
    selected: bool,
    snip_mode: Option<SnipMode>,
    save_format: Option<SaveNameFormat>,
    video_save_format: Option<SaveNameFormat>,
    theme_mode: Option<AppThemeMode>,
    app_lang: Option<AppLang>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HubControlId {
    NavTab(HubTab),
    // Tab 1: Phím tắt / Shortcuts
    TglInterceptPrtScn,
    TglInterceptWinShiftS,
    BtnRecordSlot(CaptureHotkeySlot),
    // Tab 2: Chụp ảnh / Screenshot
    ComboDefaultSnipMode,
    SegFlowCaptureNow,
    SegFlowBlur,
    SegFlowQuickNotes,
    TglCtrlClickMultiWin,
    TglCaptureShowCursor,
    OcrEngine(crate::config::OcrEngine),
    OcrPixel(u32),
    OcrBlock(bool),
    OcrDefault,
    OcrHint,
    SegCornerTransparent,
    SegCornerWhite,
    SegShadowRemove,
    SegShadowKeep,
    RadioAfterScreenshot(AfterScreenshotAction),
    ComboSaveNameFormat,
    BtnPickSaveDir,
    BtnOpenSaveDir,
    // Tab 3: Quay phim / ScreenRecord
    TglRecordSysAudio,
    TglRecordMicAudio,
    TglRecordShowCursor,
    RadioAfterVideo(AfterVideoAction),
    ComboVideoSaveNameFormat,
    BtnPickVideoSaveDir,
    BtnOpenVideoSaveDir,
    // Tab 4: Giao diện / Appearance
    SwatchSmartColor(u32),
    BtnPickCustomSmartColor,
    SwatchVideoColor(u32),
    BtnPickCustomVideoColor,
    SegSmartBorderSolid,
    SegSmartBorderDashed,
    TglSmartBorderGlow,
    SliderSmartGlowSize,
    SegTheme(PostCaptureTheme),
    SegPosResetEach,
    SegPosRememberLast,
    // Tab 5: Chung / General (gồm cả Giới thiệu) + Cụm 3 nút đáy Sidebar
    TglStartWithWindows,
    TglStartMinimized,
    TglCloseToTray,
    ComboThemeMode,
    ComboLanguage,
    BtnOpenConfigJson,
    BtnOpenConfigRegistry,
    BtnOpenGitHubRepo,
    BtnOpenGitHubReleases,
    BtnOpenGitHubIssues,
    BtnCheckUpdate,
    BtnCycleLanguage,
    BtnCycleThemeMode,
    // Footer
    BtnResetDefaults,
    BtnQuitApp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ControlVisualKind {
    SidebarNavItem { icon: &'static str },
    SidebarUpdateBtn,
    SidebarLangBtn,
    SidebarThemeBtn { icon: &'static str },
    SegmentChoiceItem,
    DropdownComboBtn { icon: &'static str },
    ThemeCardChoice(PostCaptureTheme),
    ColorSwatchItem { rgb: u32 },
    FluentSlider { value_pct: u8 },
    InlineHyperlink,
    InlineToggleSwitch,
    InlineRadioChoice,
    InlineOutlineBtn,
    FooterStandardBtn,
    FooterQuitBtn,
}

#[derive(Debug, Clone)]
struct HubHitControl {
    id: HubControlId,
    hit_rect: RECT,
    gate: ControlGate,
    visual: ControlVisualKind,
    selected_or_checked: bool,
    label: String,
    in_scroll_pane: bool,
}

#[derive(Debug, Clone)]
struct SectionCardSpec {
    title: String,
    title_rect: RECT,
    card_rect: RECT,
}

#[derive(Debug, Clone)]
struct SheetRowSpec {
    row_rect: RECT,
    icon: &'static str,
    title: String,
    value_subtext: String,
    right_reserve_px: i32,
    is_section_header_only: bool,
    show_bottom_divider: bool,
}

pub struct HubAppController {
    pub hwnd: HWND,
    app_hicon: HICON,
    app_hicon_big: HICON,
    theme: FluentTheme,
    compact_mode: bool,
    active_tab: HubTab,
    runtime: HubRuntimeState,
    gates: HubUiGates,
    hotkey_mgr: Option<HotkeyManager>,
    active_overlay_hwnd: Option<HWND>,
    active_recorder: Option<ActiveRecorderHandle>,
    status_line_vi: String,
    sidebar_width: i32,
    section_cards: Vec<SectionCardSpec>,
    seg_track_rects: Vec<RECT>,
    sheet_rows: Vec<SheetRowSpec>,
    controls: Vec<HubHitControl>,
    hovered_idx: Option<usize>,

    scroll_y: i32,
    max_scroll_y: i32,
    last_valid_client_size: (i32, i32),
    content_viewport_rect: RECT,
    scrollbar_track_rect: RECT,
    scrollbar_thumb_rect: RECT,
    dragging_scrollbar: bool,
    scrollbar_grab_dy: i32,

    open_dropdown: Option<HubDropdownKind>,
    dropdown_anchor_rect: RECT,
    dropdown_popup_rect: RECT,
    dropdown_items: Vec<HubDropdownItem>,
    hovered_dropdown_idx: Option<usize>,

    tracking_mouse: bool,
    dragging_glow_slider: bool,
    glow_slider_track_rect: RECT,
    last_tray_click_ms: u64,
    taskbar_created_msg: u32,
    update_status: UpdateStatus,
    custom_color_palette: [u32; 16],
}

unsafe fn create_fluent_app_icon() -> HICON {
    let sz: i32 = 32;
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: sz,
            biHeight: -sz,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let hdc = windows::Win32::Graphics::Gdi::GetDC(HWND::default());
    let mut color_bits: *mut c_void = std::ptr::null_mut();
    let hbm_color = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut color_bits, None, 0)
        .unwrap_or_default();
    let mut mask_bits: *mut c_void = std::ptr::null_mut();
    let hbm_mask = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut mask_bits, None, 0)
        .unwrap_or_default();
    let _ = windows::Win32::Graphics::Gdi::ReleaseDC(HWND::default(), hdc);

    if !color_bits.is_null() {
        let px = std::slice::from_raw_parts_mut(color_bits as *mut u8, (sz * sz * 4) as usize);
        px.fill(0);
        fill_round_rect_aa(
            px,
            sz,
            sz,
            RECT {
                left: 2,
                top: 2,
                right: 30,
                bottom: 30,
            },
            7.0,
            Rgba::rgb(0, 103, 192),
            None,
        );
        fill_round_rect_aa(
            px,
            sz,
            sz,
            RECT {
                left: 8,
                top: 9,
                right: 24,
                bottom: 23,
            },
            3.0,
            Rgba(0, 0, 0, 0),
            Some((2.0, Rgba::rgb(255, 255, 255))),
        );
        fill_round_rect_aa(
            px,
            sz,
            sz,
            RECT {
                left: 13,
                top: 13,
                right: 19,
                bottom: 19,
            },
            3.0,
            Rgba::rgb(255, 255, 255),
            None,
        );
    }

    let ii = ICONINFO {
        fIcon: true.into(),
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: hbm_mask,
        hbmColor: hbm_color,
    };
    let hicon = CreateIconIndirect(&ii).unwrap_or_default();
    let _ = DeleteObject(hbm_color);
    let _ = DeleteObject(hbm_mask);
    hicon
}

/// Nạp trực tiếp biểu tượng đa độ phân giải (`16, 20, 24, 32, 40, 48, 64, 256`) nhúng trong `.exe` (`IDI_ICON = 1` từ `winres`).
unsafe fn load_embedded_fluent_icons(
    hinst: windows::Win32::Foundation::HMODULE,
) -> (HICON, HICON) {
    let sm_w = GetSystemMetrics(SM_CXSMICON).max(16);
    let sm_h = GetSystemMetrics(SM_CYSMICON).max(16);
    let lg_w = GetSystemMetrics(SM_CXICON).max(32);
    let lg_h = GetSystemMetrics(SM_CYICON).max(32);

    let res_id = PCWSTR(1usize as *const u16);
    let h_sm = LoadImageW(hinst, res_id, IMAGE_ICON, sm_w, sm_h, LR_SHARED)
        .map(|h| HICON(h.0))
        .unwrap_or_default();
    let h_lg = LoadImageW(hinst, res_id, IMAGE_ICON, lg_w, lg_h, LR_SHARED)
        .map(|h| HICON(h.0))
        .unwrap_or_default();

    if h_sm.0 as isize != 0 && h_lg.0 as isize != 0 {
        (h_sm, h_lg)
    } else {
        let fb = create_fluent_app_icon();
        (fb, fb)
    }
}

impl HubAppController {
    pub fn create_and_show(start_hidden: bool, just_updated: bool) -> Result<HWND, String> {
        unsafe {
            let hinst = GetModuleHandleW(None).unwrap_or_default();
            let (app_hicon, app_hicon_big) = load_embedded_fluent_icons(hinst);
            let cls_utf16: Vec<u16> = HUB_WINDOW_CLASS
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();

            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(hub_wnd_proc),
                hInstance: hinst.into(),
                hIcon: app_hicon_big,
                hIconSm: app_hicon,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: PCWSTR(cls_utf16.as_ptr()),
                ..Default::default()
            };
            let _ = RegisterClassExW(&wc);

            let mut saved_cfg = load_config();
            let live_autostart = is_autostart_enabled_in_registry();
            if saved_cfg.start_with_windows != live_autostart {
                saved_cfg.start_with_windows = live_autostart;
                let _ = save_config(&saved_cfg);
            }
            let init_lang = saved_cfg.ui_lang();
            let init_status = if just_updated {
                Tr(init_lang).status_post_updated(current_version_str())
            } else {
                String::new()
            };
            let init_tab = if just_updated {
                HubTab::General
            } else {
                HubTab::Hotkeys
            };
            let snip_avail = detect_snipping_tool_installed();
            let runtime = HubRuntimeState {
                saved_config: saved_cfg.clone(),
                draft_config: saved_cfg,
                app_paused: false,
                overlay_active: false,
                video_recording_active: false,
                handoff_busy: false,
                recording_slot: None,
                folder_dialog_open: false,
                update_busy: false,
                snipping_tool_available: snip_avail,
            };
            let gates = compute_hub_ui_gates(&runtime);
            let tb_msg_name: Vec<u16> = "TaskbarCreated\0".encode_utf16().collect();
            let taskbar_created_msg = RegisterWindowMessageW(PCWSTR(tb_msg_name.as_ptr()));
            sync_win32_immersive_menu_theme(runtime.draft_config.theme_mode);
            let theme = FluentTheme::resolve(runtime.draft_config.theme_mode);

            let controller = Box::new(HubAppController {
                hwnd: HWND::default(),
                app_hicon,
                app_hicon_big,
                theme,
                compact_mode: false,
                active_tab: init_tab,
                runtime,
                gates,
                hotkey_mgr: None,
                active_overlay_hwnd: None,
                active_recorder: None,
                status_line_vi: init_status,
                sidebar_width: 210,
                section_cards: Vec::new(),
                seg_track_rects: Vec::new(),
                sheet_rows: Vec::new(),
                controls: Vec::new(),
                hovered_idx: None,
                scroll_y: 0,
                max_scroll_y: 0,
                last_valid_client_size: (820, 826),
                content_viewport_rect: RECT::default(),
                scrollbar_track_rect: RECT::default(),
                scrollbar_thumb_rect: RECT::default(),
                dragging_scrollbar: false,
                scrollbar_grab_dy: 0,
                open_dropdown: None,
                dropdown_anchor_rect: RECT::default(),
                dropdown_popup_rect: RECT::default(),
                dropdown_items: Vec::new(),
                hovered_dropdown_idx: None,
                tracking_mouse: false,
                dragging_glow_slider: false,
                glow_slider_track_rect: RECT::default(),
                last_tray_click_ms: 0,
                taskbar_created_msg,
                update_status: if just_updated {
                    UpdateStatus::UpToDate {
                        version: format!("v{}", current_version_str()),
                    }
                } else {
                    UpdateStatus::Idle
                },
                custom_color_palette: [0x00FF_FFFF; 16],
            });

            let raw_ptr = Box::into_raw(controller);
            let title_utf16: Vec<u16> = "Win PrintScreen Enhance\0".encode_utf16().collect();

            let mut cur = POINT::default();
            let _ = GetCursorPos(&mut cur);
            let hmon = MonitorFromPoint(cur, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let (mon_x, mon_y, mon_w, mon_h) = if GetMonitorInfoW(hmon, &mut mi).as_bool() {
                (
                    mi.rcWork.left,
                    mi.rcWork.top,
                    mi.rcWork.right - mi.rcWork.left,
                    mi.rcWork.bottom - mi.rcWork.top,
                )
            } else {
                (0, 0, 1920, 1040)
            };

            let base_style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;

            let hwnd = CreateWindowExW(
                Default::default(),
                PCWSTR(cls_utf16.as_ptr()),
                PCWSTR(title_utf16.as_ptr()),
                base_style,
                mon_x + 32,
                mon_y + 32,
                820,
                660,
                None,
                None,
                hinst,
                Some(raw_ptr as *const c_void),
            )
            .map_err(|e| {
                let _ = Box::from_raw(raw_ptr);
                format!("CreateWindowExW failed: {}", e)
            })?;

            let app_ref = &mut *(GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HubAppController);
            allow_uipi_ipc_messages(hwnd, app_ref.taskbar_created_msg);
            app_ref.fit_window_to_monitor(mon_x, mon_y, mon_w, mon_h, base_style, start_hidden);
            apply_win11_window_chrome(hwnd, app_ref.theme.is_light);
            app_ref.init_tray_and_hotkeys();
            app_ref.rebuild_control_layout();

            if start_hidden {
                let _ = ShowWindow(hwnd, SW_HIDE);
            } else {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = SetForegroundWindow(hwnd);
            }

            Ok(hwnd)
        }
    }

    unsafe fn fit_window_to_monitor(
        &mut self,
        mon_x: i32,
        mon_y: i32,
        mon_w: i32,
        mon_h: i32,
        style: windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE,
        keep_hidden: bool,
    ) {
        let dpi = GetDpiForWindow(self.hwnd).max(96);
        let scale = (dpi as f32) / 96.0;
        let logical_work_h = (mon_h as f32) / scale;
        let logical_work_w = (mon_w as f32) / scale;

        self.compact_mode = logical_work_h < 720.0;
        let want_logical_w = if logical_work_w < 870.0 {
            (logical_work_w - 28.0).max(660.0)
        } else {
            820.0
        };
        let want_logical_h = if self.compact_mode { 744.0 } else { 826.0 };

        let client_w = (want_logical_w * scale).round() as i32;
        let client_h = (want_logical_h * scale).round() as i32;
        let mut wr = RECT {
            left: 0,
            top: 0,
            right: client_w,
            bottom: client_h,
        };
        let _ = AdjustWindowRectExForDpi(&mut wr, style, false, Default::default(), dpi);
        let full_w = (wr.right - wr.left).min(mon_w - 12);
        let full_h = (wr.bottom - wr.top).min(mon_h - 8);
        let cx = mon_x + ((mon_w - full_w) / 2).max(6);
        let cy = mon_y + ((mon_h - full_h) / 2).max(4);
        let mut flags = SWP_NOZORDER | SWP_NOACTIVATE;
        if keep_hidden {
            flags |= SWP_HIDEWINDOW;
        }
        let _ = SetWindowPos(self.hwnd, None, cx, cy, full_w, full_h, flags);
        let mut cr = RECT::default();
        if !IsIconic(self.hwnd).as_bool() && GetClientRect(self.hwnd, &mut cr).is_ok() {
            let rw = cr.right - cr.left;
            let rh = cr.bottom - cr.top;
            if rw >= 480 && rh >= 360 {
                self.last_valid_client_size = (rw, rh);
            }
        }
    }

    pub fn sync_hub_action_availability(&mut self) {
        self.gates = compute_hub_ui_gates(&self.runtime);
        HotkeyManager::set_paused(self.runtime.app_paused);
        HotkeyManager::set_active_overlay_hwnd(self.active_overlay_hwnd);
        HotkeyManager::set_recording_hotkey(self.runtime.recording_slot.is_some());
        self.rebuild_control_layout();
        self.invalidate();
    }

    fn scale(&self) -> f32 {
        let dpi = unsafe { GetDpiForWindow(self.hwnd) };
        if dpi == 0 {
            1.0
        } else {
            (dpi as f32) / 96.0
        }
    }

    fn sc(&self, px: i32) -> i32 {
        ((px as f32) * self.scale()).round() as i32
    }

    fn current_ui_lang(&self) -> UiLang {
        self.runtime.draft_config.ui_lang()
    }

    fn refresh_theme_and_chrome(&mut self) {
        let mode = self.runtime.draft_config.theme_mode;
        sync_win32_immersive_menu_theme(mode);
        self.theme = FluentTheme::resolve(mode);
        unsafe {
            apply_win11_window_chrome(self.hwnd, self.theme.is_light);
        }
    }

    fn rebuild_control_layout(&mut self) {
        let mut cr = RECT::default();
        let is_iconic = unsafe {
            let _ = GetClientRect(self.hwnd, &mut cr);
            IsIconic(self.hwnd).as_bool()
        };
        let raw_w = cr.right - cr.left;
        let raw_h = cr.bottom - cr.top;
        let (cw, ch) = if !is_iconic && raw_w >= 480 && raw_h >= 360 {
            self.last_valid_client_size = (raw_w, raw_h);
            (raw_w, raw_h)
        } else {
            (
                self.last_valid_client_size.0.max(480),
                self.last_valid_client_size.1.max(360),
            )
        };
        let compact = self.compact_mode;
        let lang = self.current_ui_lang();
        let t = Tr(lang);

        self.controls.clear();
        self.sheet_rows.clear();
        self.section_cards.clear();
        self.seg_track_rects.clear();
        self.glow_slider_track_rect = RECT::default();
        self.scrollbar_track_rect = RECT::default();
        self.scrollbar_thumb_rect = RECT::default();

        let g = self.gates.clone();
        let cfg = self.runtime.draft_config.clone();

        // 1. CỘT ĐIỀU HƯỚNG 6 TAB: Phím tắt -> Chụp ảnh -> Quay phim -> Giao diện -> Chung
        let sb_w = self.sc(if compact { 188 } else { 206 });
        self.sidebar_width = sb_w;
        let sb_pad = self.sc(12);

        let mut nav_y = self.sc(if compact { 60 } else { 68 });
        let nav_h = self.sc(if compact { 36 } else { 39 });
        let nav_gap = self.sc(4);
        for tab in HubTab::ALL {
            let tab_gate = match tab {
                HubTab::Hotkeys => g.nav_tab_hotkeys.clone(),
                HubTab::Screenshot | HubTab::Ocr => g.nav_tab_screenshot.clone(),
                HubTab::ScreenRecord => g.nav_tab_screen_record.clone(),
                HubTab::Appearance => g.nav_tab_appearance.clone(),
                HubTab::General => g.nav_tab_general.clone(),
            };
            self.controls.push(HubHitControl {
                id: HubControlId::NavTab(tab),
                hit_rect: RECT {
                    left: sb_pad,
                    top: nav_y,
                    right: sb_w - sb_pad,
                    bottom: nav_y + nav_h,
                },
                gate: tab_gate,
                visual: ControlVisualKind::SidebarNavItem {
                    icon: tab.nav_icon(),
                },
                selected_or_checked: self.active_tab == tab,
                label: tab.nav_label(lang).to_string(),
                in_scroll_pane: false,
            });
            nav_y += nav_h + nav_gap;
        }

        // Cụm 3 nút ngang đáy Sidebar trái: [ Cập nhật ] + [ VI / EN ] + [ ◐ / ☀ / 🌙 ]
        let upd_sb_h = self.sc(34);
        let upd_sb_bot = ch - self.sc(16);
        let theme_btn_w = self.sc(34);
        let lang_btn_w = self.sc(38);
        let sb_btn_gap = self.sc(5);
        let theme_btn_left = sb_w - sb_pad - theme_btn_w;
        let lang_btn_right = theme_btn_left - sb_btn_gap;
        let lang_btn_left = lang_btn_right - lang_btn_w;
        let upd_btn_right = lang_btn_left - sb_btn_gap;

        let upd_sb_lbl = match &self.update_status {
            UpdateStatus::Checking | UpdateStatus::ReadyToRestart { .. } => {
                t.btn_checking_update().to_string()
            }
            UpdateStatus::Downloading { percent, .. } => t.btn_downloading_pct(*percent),
            UpdateStatus::Idle | UpdateStatus::UpToDate { .. } | UpdateStatus::Error { .. } => {
                t.btn_check_update().to_string()
            }
        };
        self.controls.push(HubHitControl {
            id: HubControlId::BtnCheckUpdate,
            hit_rect: RECT {
                left: sb_pad,
                top: upd_sb_bot - upd_sb_h,
                right: upd_btn_right,
                bottom: upd_sb_bot,
            },
            gate: g.btn_check_update.clone(),
            visual: ControlVisualKind::SidebarUpdateBtn,
            selected_or_checked: self.runtime.update_busy,
            label: upd_sb_lbl,
            in_scroll_pane: false,
        });
        self.controls.push(HubHitControl {
            id: HubControlId::BtnCycleLanguage,
            hit_rect: RECT {
                left: lang_btn_left,
                top: upd_sb_bot - upd_sb_h,
                right: lang_btn_right,
                bottom: upd_sb_bot,
            },
            gate: g.btn_cycle_language.clone(),
            visual: ControlVisualKind::SidebarLangBtn,
            selected_or_checked: false,
            label: cfg.language.short_badge().to_string(),
            in_scroll_pane: false,
        });
        self.controls.push(HubHitControl {
            id: HubControlId::BtnCycleThemeMode,
            hit_rect: RECT {
                left: theme_btn_left,
                top: upd_sb_bot - upd_sb_h,
                right: sb_w - sb_pad,
                bottom: upd_sb_bot,
            },
            gate: g.btn_cycle_theme_mode.clone(),
            visual: ControlVisualKind::SidebarThemeBtn {
                icon: cfg.theme_mode.fluent_glyph(),
            },
            selected_or_checked: false,
            label: cfg.theme_mode.label(lang).to_string(),
            in_scroll_pane: false,
        });

        // 2. KHUNG NỘI DUNG BÊN PHẢI (hỗ trợ cuộn dọc mượt khi Tab có nhiều thẻ)
        let pane_pad = self.sc(if compact { 18 } else { 24 });
        let pane_left = sb_w + pane_pad;
        let pane_right = cw - pane_pad;
        let sheet_top = self.sc(if compact { 52 } else { 58 });

        let footer_btn_h = self.sc(32);
        let footer_bot = ch - self.sc(16);
        let footer_top = footer_bot - footer_btn_h;

        let quit_w = self.sc(132);
        let reset_w = self.sc(144);
        let quit_left = pane_right - quit_w;
        let reset_right = quit_left - self.sc(8);

        self.controls.push(HubHitControl {
            id: HubControlId::BtnResetDefaults,
            hit_rect: RECT {
                left: reset_right - reset_w,
                top: footer_top,
                right: reset_right,
                bottom: footer_bot,
            },
            gate: g.btn_reset_defaults.clone(),
            visual: ControlVisualKind::FooterStandardBtn,
            selected_or_checked: false,
            label: t.btn_reset_defaults().to_string(),
            in_scroll_pane: false,
        });
        self.controls.push(HubHitControl {
            id: HubControlId::BtnQuitApp,
            hit_rect: RECT {
                left: quit_left,
                top: footer_top,
                right: pane_right,
                bottom: footer_bot,
            },
            gate: g.btn_quit_app.clone(),
            visual: ControlVisualKind::FooterQuitBtn,
            selected_or_checked: false,
            label: t.btn_quit_app().to_string(),
            in_scroll_pane: false,
        });

        let single_row_h = self.sc(if compact { 42 } else { 46 });
        let hk_row_h = self.sc(if compact { 41 } else { 45 });
        let path_row_h = self.sc(if compact { 50 } else { 54 });
        let sec_gap = self.sc(if compact { 10 } else { 13 });
        let mut ry = sheet_top;
        self.glow_slider_track_rect = RECT::default();

        match self.active_tab {
            HubTab::Hotkeys => {
                // Thẻ 1 (Quan trọng nhất): Phím chụp chính của Windows
                let r1 = RECT {
                    left: pane_left,
                    top: ry,
                    right: pane_right,
                    bottom: ry + hk_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r1,
                    icon: "\u{E765}",
                    title: t.row_use_printscreen().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 76,
                    is_section_header_only: false,
                    show_bottom_divider: true,
                });
                self.push_inline_toggle(
                    HubControlId::TglInterceptPrtScn,
                    r1,
                    g.tgl_intercept_prtscn,
                    cfg.intercept_print_screen,
                );
                ry += hk_row_h;

                let r2 = RECT {
                    left: pane_left,
                    top: ry,
                    right: pane_right,
                    bottom: ry + hk_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r2,
                    icon: "\u{F406}",
                    title: t.row_use_win_shift_s().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 76,
                    is_section_header_only: false,
                    show_bottom_divider: false,
                });
                self.push_inline_toggle(
                    HubControlId::TglInterceptWinShiftS,
                    r2,
                    g.tgl_intercept_win_shift_s,
                    cfg.intercept_win_shift_s,
                );
                ry += hk_row_h;

                self.section_cards.push(SectionCardSpec {
                    title: String::new(),
                    title_rect: RECT::default(),
                    card_rect: RECT {
                        left: pane_left,
                        top: sheet_top,
                        right: pane_right,
                        bottom: ry,
                    },
                });

                // Thẻ 2 (Ít dùng hơn): Phím tắt gọi nhanh từng chế độ
                let sec2_top = ry + sec_gap;
                let sec2_bot = sec2_top + self.sc(20);
                let s2_top = sec2_bot + self.sc(4);
                let mut r2y = s2_top;
                let hk_w = self.sc(146);
                let hk_h = self.sc(28);

                for (i, slot) in CaptureHotkeySlot::ALL.iter().copied().enumerate() {
                    let is_last = i + 1 == CaptureHotkeySlot::ALL.len();
                    let rr = RECT {
                        left: pane_left,
                        top: r2y,
                        right: pane_right,
                        bottom: r2y + hk_row_h,
                    };
                    self.sheet_rows.push(SheetRowSpec {
                        row_rect: rr,
                        icon: slot.fluent_glyph(),
                        title: slot.row_label(lang).to_string(),
                        value_subtext: String::new(),
                        right_reserve_px: 170,
                        is_section_header_only: false,
                        show_bottom_divider: !is_last,
                    });

                    let is_rec = self.runtime.recording_slot == Some(slot);
                    let hk_label = if is_rec {
                        t.hk_recording_btn().to_string()
                    } else {
                        cfg.hotkey_for_slot(slot).format_label(lang)
                    };
                    let hk_y = (rr.top + rr.bottom - hk_h) / 2;
                    self.controls.push(HubHitControl {
                        id: HubControlId::BtnRecordSlot(slot),
                        hit_rect: RECT {
                            left: rr.right - self.sc(16) - hk_w,
                            top: hk_y,
                            right: rr.right - self.sc(16),
                            bottom: hk_y + hk_h,
                        },
                        gate: g.btn_hk_slots[i].clone(),
                        visual: ControlVisualKind::InlineOutlineBtn,
                        selected_or_checked: is_rec,
                        label: hk_label,
                        in_scroll_pane: true,
                    });
                    r2y += hk_row_h;
                }

                self.section_cards.push(SectionCardSpec {
                    title: t.sec_hk_custom_modes().to_string(),
                    title_rect: RECT {
                        left: pane_left + self.sc(2),
                        top: sec2_top,
                        right: pane_right,
                        bottom: sec2_bot,
                    },
                    card_rect: RECT {
                        left: pane_left,
                        top: s2_top,
                        right: pane_right,
                        bottom: r2y,
                    },
                });
            }

            HubTab::Screenshot => {
                let row_h = self.sc(if compact { 40 } else { 44 });
                let dd_h = self.sc(30);

                // Thẻ 1 (Quan trọng nhất): Chế độ chụp mặc định & Thao tác sau khi chọn vùng chụp
                let r1 = RECT {
                    left: pane_left,
                    top: ry,
                    right: pane_right,
                    bottom: ry + row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r1,
                    icon: "\u{EF20}",
                    title: t.row_default_capture_mode().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 224,
                    is_section_header_only: false,
                    show_bottom_divider: true,
                });
                let dd_w = self.sc(202);
                let dd_y = (r1.top + r1.bottom - dd_h) / 2;
                self.controls.push(HubHitControl {
                    id: HubControlId::ComboDefaultSnipMode,
                    hit_rect: RECT {
                        left: r1.right - self.sc(16) - dd_w,
                        top: dd_y,
                        right: r1.right - self.sc(16),
                        bottom: dd_y + dd_h,
                    },
                    gate: g.combo_default_mode,
                    visual: ControlVisualKind::DropdownComboBtn {
                        icon: cfg.default_snip_mode.fluent_glyph(),
                    },
                    selected_or_checked: self.open_dropdown == Some(HubDropdownKind::DefaultSnipMode),
                    label: cfg.default_snip_mode.label(lang).to_string(),
                    in_scroll_pane: true,
                });
                ry += row_h;

                let r_flow = RECT {
                    left: pane_left,
                    top: ry,
                    right: pane_right,
                    bottom: ry + row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r_flow,
                    icon: "\u{E7A8}",
                    title: t.row_after_area_selected().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 16,
                    is_section_header_only: false,
                    show_bottom_divider: false,
                });
                // Give the three localized labels a full row at narrow widths.
                let track = RECT {
                    left: pane_left + self.sc(16),
                    right: pane_right - self.sc(16),
                    top: r_flow.bottom - self.sc(4),
                    bottom: r_flow.bottom + self.sc(26),
                };
                self.seg_track_rects.push(track);
                let choices = [
                    (HubControlId::SegFlowCaptureNow, AfterSelection::Capture, t.seg_flow_capture_now(), g.seg_flow_capture_now),
                    (HubControlId::SegFlowBlur, AfterSelection::Blur, t.seg_flow_blur(), g.seg_flow_blur),
                    (HubControlId::SegFlowQuickNotes, AfterSelection::Notes, t.seg_flow_open_notes(), g.seg_flow_quick_notes),
                ];
                let inset = self.sc(2);
                let edge = |i: i32| track.left + (track.right - track.left) * i / 3;
                for (i, (id, action, label, gate)) in choices.into_iter().enumerate() {
                    self.controls.push(HubHitControl {
                        id,
                        hit_rect: RECT {
                            left: edge(i as i32) + inset,
                            right: edge(i as i32 + 1) - inset,
                            top: track.top + inset,
                            bottom: track.bottom - inset,
                        },
                        gate,
                        visual: ControlVisualKind::SegmentChoiceItem,
                        selected_or_checked: cfg.after_selection() == action,
                        label: label.to_string(),
                        in_scroll_pane: true,
                    });
                }
                ry = track.bottom + self.sc(12);

                self.section_cards.push(SectionCardSpec {
                    title: String::new(),
                    title_rect: RECT::default(),
                    card_rect: RECT {
                        left: pane_left,
                        top: sheet_top,
                        right: pane_right,
                        bottom: ry,
                    },
                });

                // Thẻ 2 (Ở giữa): Chi tiết khi chụp ảnh (Đa cửa sổ Ctrl+Click, Con trỏ chuột, Bo góc & Đổ bóng cửa sổ)
                let sec2_top = ry + sec_gap;
                let sec2_bot = sec2_top + self.sc(20);
                let s2_top = sec2_bot + self.sc(4);
                let mut r2y = s2_top;

                let multi_h = self.sc(if compact { 48 } else { 52 });
                let r_multi = RECT {
                    left: pane_left,
                    top: r2y,
                    right: pane_right,
                    bottom: r2y + multi_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r_multi,
                    icon: "\u{E762}",
                    title: t.row_ctrl_click_multi_win().to_string(),
                    value_subtext: t.sub_ctrl_click_multi_win().to_string(),
                    right_reserve_px: 76,
                    is_section_header_only: false,
                    show_bottom_divider: true,
                });
                self.push_inline_toggle(
                    HubControlId::TglCtrlClickMultiWin,
                    r_multi,
                    g.tgl_ctrl_click_multi_win,
                    cfg.ctrl_click_multi_window,
                );
                r2y += multi_h;

                let r_cur = RECT {
                    left: pane_left,
                    top: r2y,
                    right: pane_right,
                    bottom: r2y + row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r_cur,
                    icon: "\u{E8B0}",
                    title: t.row_capture_show_cursor().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 76,
                    is_section_header_only: false,
                    show_bottom_divider: true,
                });
                self.push_inline_toggle(
                    HubControlId::TglCaptureShowCursor,
                    r_cur,
                    g.tgl_capture_show_cursor,
                    cfg.capture_show_cursor,
                );
                r2y += row_h;

                let seg_w = self.sc(220);
                let seg_h = self.sc(28);
                let half_seg = (seg_w - self.sc(6)) / 2;

                let row_c1 = RECT {
                    left: pane_left,
                    top: r2y,
                    right: pane_right,
                    bottom: r2y + row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: row_c1,
                    icon: "\u{F7ED}",
                    title: t.row_window_corner_bg().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 242,
                    is_section_header_only: false,
                    show_bottom_divider: true,
                });
                let seg1_y = (row_c1.top + row_c1.bottom - seg_h) / 2;
                let seg1_x0 = row_c1.right - self.sc(16) - seg_w;
                self.seg_track_rects.push(RECT {
                    left: seg1_x0,
                    top: seg1_y,
                    right: seg1_x0 + seg_w,
                    bottom: seg1_y + seg_h,
                });
                self.controls.push(HubHitControl {
                    id: HubControlId::SegCornerTransparent,
                    hit_rect: RECT {
                        left: seg1_x0 + self.sc(2),
                        top: seg1_y + self.sc(2),
                        right: seg1_x0 + self.sc(2) + half_seg,
                        bottom: seg1_y + seg_h - self.sc(2),
                    },
                    gate: g.seg_corner_transparent,
                    visual: ControlVisualKind::SegmentChoiceItem,
                    selected_or_checked: cfg.window_corner_bg == WindowCornerBg::Transparent,
                    label: t.seg_corner_transparent().to_string(),
                    in_scroll_pane: true,
                });
                self.controls.push(HubHitControl {
                    id: HubControlId::SegCornerWhite,
                    hit_rect: RECT {
                        left: seg1_x0 + self.sc(4) + half_seg,
                        top: seg1_y + self.sc(2),
                        right: seg1_x0 + seg_w - self.sc(2),
                        bottom: seg1_y + seg_h - self.sc(2),
                    },
                    gate: g.seg_corner_white,
                    visual: ControlVisualKind::SegmentChoiceItem,
                    selected_or_checked: cfg.window_corner_bg == WindowCornerBg::White,
                    label: t.seg_corner_white().to_string(),
                    in_scroll_pane: true,
                });
                r2y += row_h;

                let row_c2 = RECT {
                    left: pane_left,
                    top: r2y,
                    right: pane_right,
                    bottom: r2y + row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: row_c2,
                    icon: "\u{E81E}",
                    title: t.row_window_shadow().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 242,
                    is_section_header_only: false,
                    show_bottom_divider: false,
                });
                let seg2_y = (row_c2.top + row_c2.bottom - seg_h) / 2;
                let seg2_x0 = row_c2.right - self.sc(16) - seg_w;
                self.seg_track_rects.push(RECT {
                    left: seg2_x0,
                    top: seg2_y,
                    right: seg2_x0 + seg_w,
                    bottom: seg2_y + seg_h,
                });
                self.controls.push(HubHitControl {
                    id: HubControlId::SegShadowRemove,
                    hit_rect: RECT {
                        left: seg2_x0 + self.sc(2),
                        top: seg2_y + self.sc(2),
                        right: seg2_x0 + self.sc(2) + half_seg,
                        bottom: seg2_y + seg_h - self.sc(2),
                    },
                    gate: g.seg_shadow_remove,
                    visual: ControlVisualKind::SegmentChoiceItem,
                    selected_or_checked: !cfg.window_shadow,
                    label: t.seg_shadow_remove().to_string(),
                    in_scroll_pane: true,
                });
                self.controls.push(HubHitControl {
                    id: HubControlId::SegShadowKeep,
                    hit_rect: RECT {
                        left: seg2_x0 + self.sc(4) + half_seg,
                        top: seg2_y + self.sc(2),
                        right: seg2_x0 + seg_w - self.sc(2),
                        bottom: seg2_y + seg_h - self.sc(2),
                    },
                    gate: g.seg_shadow_keep,
                    visual: ControlVisualKind::SegmentChoiceItem,
                    selected_or_checked: cfg.window_shadow,
                    label: t.seg_shadow_keep().to_string(),
                    in_scroll_pane: true,
                });
                r2y += row_h;

                self.section_cards.push(SectionCardSpec {
                    title: t.sec_screenshot_details().to_string(),
                    title_rect: RECT {
                        left: pane_left + self.sc(2),
                        top: sec2_top,
                        right: pane_right,
                        bottom: sec2_bot,
                    },
                    card_rect: RECT {
                        left: pane_left,
                        top: s2_top,
                        right: pane_right,
                        bottom: r2y,
                    },
                });

                // Thẻ 3: Sau khi chụp ảnh xong (4 dòng chọn 1)
                let sec3_top = r2y + sec_gap;
                let sec3_bot = sec3_top + self.sc(20);
                let s3_top = sec3_bot + self.sc(4);
                let mut r3y = s3_top;
                let radio_row_h = self.sc(if compact { 38 } else { 41 });

                for (i, act) in AfterScreenshotAction::ALL.iter().copied().enumerate() {
                    let is_last = i + 1 == AfterScreenshotAction::ALL.len();
                    let rr = RECT {
                        left: pane_left,
                        top: r3y,
                        right: pane_right,
                        bottom: r3y + radio_row_h,
                    };
                    self.sheet_rows.push(SheetRowSpec {
                        row_rect: rr,
                        icon: act.fluent_glyph(),
                        title: act.label(lang).to_string(),
                        value_subtext: String::new(),
                        right_reserve_px: 56,
                        is_section_header_only: false,
                        show_bottom_divider: !is_last,
                    });
                    self.push_inline_radio(
                        HubControlId::RadioAfterScreenshot(act),
                        rr,
                        g.radio_after_screenshot[i].clone(),
                        cfg.after_screenshot_action == act,
                    );
                    r3y += radio_row_h;
                }

                self.section_cards.push(SectionCardSpec {
                    title: t.sec_after_screenshot_only().to_string(),
                    title_rect: RECT {
                        left: pane_left + self.sc(2),
                        top: sec3_top,
                        right: pane_right,
                        bottom: sec3_bot,
                    },
                    card_rect: RECT {
                        left: pane_left,
                        top: s3_top,
                        right: pane_right,
                        bottom: r3y,
                    },
                });

                // Thẻ 4 (Tách riêng dưới cùng): Lưu trữ ảnh (.png)
                let sec4_top = r3y + sec_gap;
                let sec4_bot = sec4_top + self.sc(20);
                let s4_top = sec4_bot + self.sc(4);
                let mut r4y = s4_top;

                let r_fmt = RECT {
                    left: pane_left,
                    top: r4y,
                    right: pane_right,
                    bottom: r4y + path_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r_fmt,
                    icon: cfg.save_name_format.fluent_glyph(),
                    title: t.row_image_save_name_format().to_string(),
                    value_subtext: cfg.save_name_format.preview_png_text(lang),
                    right_reserve_px: 236,
                    is_section_header_only: false,
                    show_bottom_divider: true,
                });
                let dd_fmt_w = self.sc(214);
                let dd_fmt_y = (r_fmt.top + r_fmt.bottom - dd_h) / 2;
                self.controls.push(HubHitControl {
                    id: HubControlId::ComboSaveNameFormat,
                    hit_rect: RECT {
                        left: r_fmt.right - self.sc(16) - dd_fmt_w,
                        top: dd_fmt_y,
                        right: r_fmt.right - self.sc(16),
                        bottom: dd_fmt_y + dd_h,
                    },
                    gate: g.combo_save_name_format,
                    visual: ControlVisualKind::DropdownComboBtn {
                        icon: cfg.save_name_format.fluent_glyph(),
                    },
                    selected_or_checked: self.open_dropdown == Some(HubDropdownKind::SaveNameFormat),
                    label: cfg.save_name_format.label(lang).to_string(),
                    in_scroll_pane: true,
                });
                r4y += path_row_h;

                let btn_h = self.sc(28);
                let open_w = self.sc(66);
                let pick_w = self.sc(82);
                let r_pdir = RECT {
                    left: pane_left,
                    top: r4y,
                    right: pane_right,
                    bottom: r4y + path_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r_pdir,
                    icon: "\u{E8B7}",
                    title: t.row_save_folder().to_string(),
                    value_subtext: cfg.save_directory.clone(),
                    right_reserve_px: 176,
                    is_section_header_only: false,
                    show_bottom_divider: false,
                });
                let p_btn_y = (r_pdir.top + r_pdir.bottom - btn_h) / 2;
                let p_open_rc = RECT {
                    left: r_pdir.right - self.sc(16) - open_w,
                    top: p_btn_y,
                    right: r_pdir.right - self.sc(16),
                    bottom: p_btn_y + btn_h,
                };
                let p_pick_rc = RECT {
                    left: p_open_rc.left - self.sc(6) - pick_w,
                    top: p_btn_y,
                    right: p_open_rc.left - self.sc(6),
                    bottom: p_btn_y + btn_h,
                };
                self.controls.push(HubHitControl {
                    id: HubControlId::BtnPickSaveDir,
                    hit_rect: p_pick_rc,
                    gate: g.btn_pick_save_dir,
                    visual: ControlVisualKind::InlineOutlineBtn,
                    selected_or_checked: false,
                    label: t.btn_browse_folder().to_string(),
                    in_scroll_pane: true,
                });
                self.controls.push(HubHitControl {
                    id: HubControlId::BtnOpenSaveDir,
                    hit_rect: p_open_rc,
                    gate: g.btn_open_save_dir,
                    visual: ControlVisualKind::InlineOutlineBtn,
                    selected_or_checked: false,
                    label: t.btn_open().to_string(),
                    in_scroll_pane: true,
                });
                r4y += path_row_h;

                self.section_cards.push(SectionCardSpec {
                    title: t.sec_image_storage().to_string(),
                    title_rect: RECT {
                        left: pane_left + self.sc(2),
                        top: sec4_top,
                        right: pane_right,
                        bottom: sec4_bot,
                    },
                    card_rect: RECT {
                        left: pane_left,
                        top: s4_top,
                        right: pane_right,
                        bottom: r4y,
                    },
                });
            }

            HubTab::ScreenRecord => {
                let row_h = self.sc(if compact { 40 } else { 45 });
                let dd_h = self.sc(30);

                // Thẻ 1 (Quan trọng nhất): Nguồn thu âm thanh & con trỏ khi quay
                let row_sys = RECT {
                    left: pane_left,
                    top: ry,
                    right: pane_right,
                    bottom: ry + row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: row_sys,
                    icon: "\u{E767}",
                    title: t.row_record_sys_audio().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 76,
                    is_section_header_only: false,
                    show_bottom_divider: true,
                });
                self.push_inline_toggle(
                    HubControlId::TglRecordSysAudio,
                    row_sys,
                    g.tgl_record_sys_audio,
                    cfg.record_system_audio,
                );
                ry += row_h;

                let row_mic = RECT {
                    left: pane_left,
                    top: ry,
                    right: pane_right,
                    bottom: ry + row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: row_mic,
                    icon: "\u{E720}",
                    title: t.row_record_mic_audio().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 76,
                    is_section_header_only: false,
                    show_bottom_divider: true,
                });
                self.push_inline_toggle(
                    HubControlId::TglRecordMicAudio,
                    row_mic,
                    g.tgl_record_mic_audio,
                    cfg.record_mic_audio,
                );
                ry += row_h;

                let row_cursor = RECT {
                    left: pane_left,
                    top: ry,
                    right: pane_right,
                    bottom: ry + row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: row_cursor,
                    icon: "\u{E8B0}",
                    title: t.row_record_show_cursor().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 76,
                    is_section_header_only: false,
                    show_bottom_divider: false,
                });
                self.push_inline_toggle(
                    HubControlId::TglRecordShowCursor,
                    row_cursor,
                    g.tgl_record_show_cursor,
                    cfg.record_show_cursor,
                );
                ry += row_h;

                self.section_cards.push(SectionCardSpec {
                    title: String::new(),
                    title_rect: RECT::default(),
                    card_rect: RECT {
                        left: pane_left,
                        top: sheet_top,
                        right: pane_right,
                        bottom: ry,
                    },
                });

                // Thẻ 2: Sau khi quay xong (2 dòng chọn 1)
                let sec2_top = ry + sec_gap;
                let sec2_bot = sec2_top + self.sc(20);
                let s2_top = sec2_bot + self.sc(4);
                let mut r2y = s2_top;
                let radio_row_h = self.sc(if compact { 40 } else { 44 });

                for (i, act) in AfterVideoAction::ALL.iter().copied().enumerate() {
                    let is_last = i + 1 == AfterVideoAction::ALL.len();
                    let rr = RECT {
                        left: pane_left,
                        top: r2y,
                        right: pane_right,
                        bottom: r2y + radio_row_h,
                    };
                    self.sheet_rows.push(SheetRowSpec {
                        row_rect: rr,
                        icon: act.fluent_glyph(),
                        title: act.label(lang).to_string(),
                        value_subtext: String::new(),
                        right_reserve_px: 56,
                        is_section_header_only: false,
                        show_bottom_divider: !is_last,
                    });
                    self.push_inline_radio(
                        HubControlId::RadioAfterVideo(act),
                        rr,
                        g.radio_after_video[i].clone(),
                        cfg.after_video_action == act,
                    );
                    r2y += radio_row_h;
                }

                self.section_cards.push(SectionCardSpec {
                    title: t.sec_after_recording_only().to_string(),
                    title_rect: RECT {
                        left: pane_left + self.sc(2),
                        top: sec2_top,
                        right: pane_right,
                        bottom: sec2_bot,
                    },
                    card_rect: RECT {
                        left: pane_left,
                        top: s2_top,
                        right: pane_right,
                        bottom: r2y,
                    },
                });

                // Thẻ 3 (Tách riêng dưới cùng): Lưu trữ video (.mp4)
                let sec3_top = r2y + sec_gap;
                let sec3_bot = sec3_top + self.sc(20);
                let s3_top = sec3_bot + self.sc(4);
                let mut r3y = s3_top;

                let r_vfmt = RECT {
                    left: pane_left,
                    top: r3y,
                    right: pane_right,
                    bottom: r3y + path_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r_vfmt,
                    icon: cfg.video_save_name_format.fluent_glyph(),
                    title: t.row_video_save_name_format().to_string(),
                    value_subtext: cfg.video_save_name_format.preview_mp4_text(lang),
                    right_reserve_px: 236,
                    is_section_header_only: false,
                    show_bottom_divider: true,
                });
                let dd_vfmt_w = self.sc(214);
                let dd_vfmt_y = (r_vfmt.top + r_vfmt.bottom - dd_h) / 2;
                self.controls.push(HubHitControl {
                    id: HubControlId::ComboVideoSaveNameFormat,
                    hit_rect: RECT {
                        left: r_vfmt.right - self.sc(16) - dd_vfmt_w,
                        top: dd_vfmt_y,
                        right: r_vfmt.right - self.sc(16),
                        bottom: dd_vfmt_y + dd_h,
                    },
                    gate: g.combo_video_save_name_format,
                    visual: ControlVisualKind::DropdownComboBtn {
                        icon: cfg.video_save_name_format.fluent_glyph(),
                    },
                    selected_or_checked: self.open_dropdown
                        == Some(HubDropdownKind::VideoSaveNameFormat),
                    label: cfg.video_save_name_format.label(lang).to_string(),
                    in_scroll_pane: true,
                });
                r3y += path_row_h;

                let btn_h = self.sc(28);
                let open_w = self.sc(66);
                let pick_w = self.sc(82);
                let r_vdir = RECT {
                    left: pane_left,
                    top: r3y,
                    right: pane_right,
                    bottom: r3y + path_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r_vdir,
                    icon: "\u{E8B7}",
                    title: t.row_video_save_folder().to_string(),
                    value_subtext: cfg.video_save_directory.clone(),
                    right_reserve_px: 176,
                    is_section_header_only: false,
                    show_bottom_divider: false,
                });
                let v_btn_y = (r_vdir.top + r_vdir.bottom - btn_h) / 2;
                let v_open_rc = RECT {
                    left: r_vdir.right - self.sc(16) - open_w,
                    top: v_btn_y,
                    right: r_vdir.right - self.sc(16),
                    bottom: v_btn_y + btn_h,
                };
                let v_pick_rc = RECT {
                    left: v_open_rc.left - self.sc(6) - pick_w,
                    top: v_btn_y,
                    right: v_open_rc.left - self.sc(6),
                    bottom: v_btn_y + btn_h,
                };
                self.controls.push(HubHitControl {
                    id: HubControlId::BtnPickVideoSaveDir,
                    hit_rect: v_pick_rc,
                    gate: g.btn_pick_video_save_dir,
                    visual: ControlVisualKind::InlineOutlineBtn,
                    selected_or_checked: false,
                    label: t.btn_browse_folder().to_string(),
                    in_scroll_pane: true,
                });
                self.controls.push(HubHitControl {
                    id: HubControlId::BtnOpenVideoSaveDir,
                    hit_rect: v_open_rc,
                    gate: g.btn_open_video_save_dir,
                    visual: ControlVisualKind::InlineOutlineBtn,
                    selected_or_checked: false,
                    label: t.btn_open().to_string(),
                    in_scroll_pane: true,
                });
                r3y += path_row_h;

                self.section_cards.push(SectionCardSpec {
                    title: t.sec_video_storage().to_string(),
                    title_rect: RECT {
                        left: pane_left + self.sc(2),
                        top: sec3_top,
                        right: pane_right,
                        bottom: sec3_bot,
                    },
                    card_rect: RECT {
                        left: pane_left,
                        top: s3_top,
                        right: pane_right,
                        bottom: r3y,
                    },
                });
            }

            HubTab::Ocr => {
                let vi = lang == UiLang::Vi;
                let gate = g.tgl_capture_show_cursor.clone();
                let first = ry;
                let choices = [
                    ("\u{EE6F}", if vi {"Nhận diện chữ"} else {"Text recognition"},
                     [("Auto",crate::config::OcrEngine::Auto),
                      ("RustO Tiny",crate::config::OcrEngine::Tiny),
                      ("VI Synth",crate::config::OcrEngine::ViSynth)]
                         .into_iter().map(|(label,v)|(label,HubControlId::OcrEngine(v),cfg.ocr_engine==v)).collect::<Vec<_>>()),
                    ("\u{E8A9}", if vi {"Vùng làm mờ"} else {"Blur area"},
                     vec![(if vi {"Từng từ"} else {"Words"},HubControlId::OcrBlock(false),!cfg.ocr_block),
                          (if vi {"Liền khối"} else {"Blocks"},HubControlId::OcrBlock(true),cfg.ocr_block)]),
                    ("\u{E80A}", if vi {"Kích thước pixel"} else {"Pixel size"},
                     [0,4,8,12,16].into_iter().zip([if vi {"Mịn"} else {"Blur"},"4","8","12","16"])
                       .map(|(v,label)|(label,HubControlId::OcrPixel(v),cfg.ocr_pixel==v)).collect()),
                ];
                for (icon,title,items) in choices {
                    let row = RECT{left:pane_left,right:pane_right,top:ry,bottom:ry+single_row_h};
                    self.sheet_rows.push(SheetRowSpec{row_rect:row,icon,title:title.into(),value_subtext:String::new(),
                        right_reserve_px:if items.len()==3 {284} else {236},is_section_header_only:false,show_bottom_divider:true});
                    let right = row.right-self.sc(14);
                    let left = right-self.sc(if items.len()==3 { 264 } else { 214 });
                    let top = ry+(single_row_h-self.sc(30))/2;
                    let bottom = top+self.sc(30);
                    self.seg_track_rects.push(RECT{left,top,right,bottom});
                    let n=items.len() as i32;
                    for (i,(label,id,selected)) in items.into_iter().enumerate(){
                        let x=|k:i32|left+(right-left)*k/n;
                        self.controls.push(HubHitControl{
                            id,hit_rect:RECT{left:x(i as i32)+self.sc(1),right:x(i as i32+1)-self.sc(1),
                                top:top+self.sc(2),bottom:bottom-self.sc(2)},
                            gate:gate.clone(),visual:ControlVisualKind::SegmentChoiceItem,
                            selected_or_checked:selected,label:label.into(),in_scroll_pane:true,
                        });
                    }
                    ry=row.bottom;
                }
                for (id,icon,title,checked) in [
                    (HubControlId::OcrDefault,"\u{E722}",if vi {"Bật OCR khi bắt đầu chụp"} else {"Start captures in OCR mode"},cfg.ocr_default),
                    (HubControlId::OcrHint,"\u{E946}",if vi {"Hiện hướng dẫn OCR"} else {"Show OCR tips"},cfg.ocr_hint),
                ]{
                    let row=RECT{left:pane_left,right:pane_right,top:ry,bottom:ry+single_row_h};
                    self.sheet_rows.push(SheetRowSpec{row_rect:row,icon,title:title.into(),value_subtext:String::new(),
                        right_reserve_px:76,is_section_header_only:false,show_bottom_divider:id!=HubControlId::OcrHint});
                    self.push_inline_toggle(id,row,gate.clone(),checked);
                    ry=row.bottom;
                }
                self.section_cards.push(SectionCardSpec{title:String::new(),title_rect:RECT::default(),
                    card_rect:RECT{left:pane_left,top:first,right:pane_right,bottom:ry}});
                ry+=sec_gap;
                let guide_top=ry;
                if let Some((w,h,_)) = ocr_guide() {
                    let (_,_,visible) = guide_layout(lang,self.sc(GUIDE_WIDTH_DIP),pane_right-pane_left-self.sc(24),*w,*h);
                    ry += visible + self.sc(8);
                }
                let steps=if vi {[
                    ("\u{E7C9}", "Có 2 chế độ chọn gồm Auto: Tự động làm mờ chữ. Tự xóa: Làm mờ bằng cọ."),
                    ("\u{E70F}", "Quét nhiều lần để tăng độ mờ (tối đa 5 lần)."),
                    ("\u{E7A7}", "Ctrl+Z hoàn tác   ·   Ctrl+Shift+Z làm lại."),
                    ("\u{E765}", "Enter hoàn tất   ·   Esc hủy."),
                ]} else {[
                    ("\u{E7C9}", "Two modes: Auto blurs text automatically. Manual lets you use a brush."),
                    ("\u{E70F}", "Repeat to increase blur strength (up to 5 times)."),
                    ("\u{E7A7}", "Ctrl+Z Undo   ·   Ctrl+Shift+Z Redo."),
                    ("\u{E765}", "Enter Finish   ·   Esc Cancel."),
                ]};
                for (index,(icon,title)) in steps.into_iter().enumerate() {
                    // Keep both mode descriptions readable on narrow displays.
                    let wrap = index == 0 && pane_right - pane_left < self.sc(530);
                    let (first,second) = title.find(". ").filter(|_| wrap)
                        .map_or((title,None), |i| (&title[..=i],Some(&title[i+2..])));
                    for (line,text) in std::iter::once(first).chain(second).enumerate() {
                        let row=RECT{left:pane_left,right:pane_right,top:ry,bottom:ry+self.sc(26)};
                        self.sheet_rows.push(SheetRowSpec{row_rect:row,icon:if line==0 {icon} else {""},
                            title:text.into(),value_subtext:String::new(),right_reserve_px:10,
                            is_section_header_only:false,show_bottom_divider:false});
                        ry=row.bottom;
                    }
                }
                self.section_cards.push(SectionCardSpec{title:String::new(),title_rect:RECT::default(),
                    card_rect:RECT{left:pane_left,top:guide_top,right:pane_right,bottom:ry+self.sc(9)}});
            }
            HubTab::Appearance => {
                let ap_row_h = self.sc(if compact { 40 } else { 44 });
                let ap_color_row_h = self.sc(if compact { 46 } else { 52 });

                // Thẻ 1 (Trên đầu): Khung viền vùng chọn (Chụp & Quay)
                let sec1_top = ry;
                let sec1_bot = sec1_top + self.sc(20);
                let s1_top = sec1_bot + self.sc(4);
                let mut r1y = s1_top;

                let cur_rgb = cfg.smart_border_rgb & 0x00FF_FFFF;
                let row_col = RECT {
                    left: pane_left,
                    top: r1y,
                    right: pane_right,
                    bottom: r1y + ap_color_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: row_col,
                    icon: "\u{E722}",
                    title: t.row_smart_border_color().to_string(),
                    value_subtext: format!("#{:06X}", cur_rgb),
                    right_reserve_px: 312,
                    is_section_header_only: false,
                    show_bottom_divider: true,
                });

                let custom_w = self.sc(92);
                let custom_h = self.sc(28);
                let custom_y = (row_col.top + row_col.bottom - custom_h) / 2;
                let custom_rc = RECT {
                    left: row_col.right - self.sc(16) - custom_w,
                    top: custom_y,
                    right: row_col.right - self.sc(16),
                    bottom: custom_y + custom_h,
                };
                let is_custom_active = !SMART_BORDER_PRESETS.contains(&cur_rgb);
                self.controls.push(HubHitControl {
                    id: HubControlId::BtnPickCustomSmartColor,
                    hit_rect: custom_rc,
                    gate: g.btn_smart_custom_color,
                    visual: ControlVisualKind::InlineOutlineBtn,
                    selected_or_checked: is_custom_active,
                    label: t.btn_custom_color().to_string(),
                    in_scroll_pane: true,
                });

                let sw_sz = self.sc(24);
                let sw_gap = self.sc(7);
                let total_sw_w = sw_sz * (SMART_BORDER_PRESETS.len() as i32)
                    + sw_gap * ((SMART_BORDER_PRESETS.len() as i32) - 1);
                let mut sw_x = custom_rc.left - self.sc(10) - total_sw_w;
                let sw_y = (row_col.top + row_col.bottom - sw_sz) / 2;
                for (i, preset_rgb) in SMART_BORDER_PRESETS.iter().copied().enumerate() {
                    self.controls.push(HubHitControl {
                        id: HubControlId::SwatchSmartColor(preset_rgb),
                        hit_rect: RECT {
                            left: sw_x,
                            top: sw_y,
                            right: sw_x + sw_sz,
                            bottom: sw_y + sw_sz,
                        },
                        gate: g.swatch_smart_colors[i].clone(),
                        visual: ControlVisualKind::ColorSwatchItem { rgb: preset_rgb },
                        selected_or_checked: cur_rgb == preset_rgb,
                        label: format!("#{:06X}", preset_rgb),
                        in_scroll_pane: true,
                    });
                    sw_x += sw_sz + sw_gap;
                }
                r1y += ap_color_row_h;

                let vid_rgb = cfg.video_border_rgb & 0x00FF_FFFF;
                let row_vcol = RECT {
                    left: pane_left,
                    top: r1y,
                    right: pane_right,
                    bottom: r1y + ap_color_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: row_vcol,
                    icon: "\u{E714}",
                    title: t.row_video_border_color().to_string(),
                    value_subtext: format!("#{:06X}", vid_rgb),
                    right_reserve_px: 312,
                    is_section_header_only: false,
                    show_bottom_divider: true,
                });

                let vcustom_y = (row_vcol.top + row_vcol.bottom - custom_h) / 2;
                let vcustom_rc = RECT {
                    left: row_vcol.right - self.sc(16) - custom_w,
                    top: vcustom_y,
                    right: row_vcol.right - self.sc(16),
                    bottom: vcustom_y + custom_h,
                };
                let is_vcustom_active = !SMART_BORDER_PRESETS.contains(&vid_rgb);
                self.controls.push(HubHitControl {
                    id: HubControlId::BtnPickCustomVideoColor,
                    hit_rect: vcustom_rc,
                    gate: g.btn_video_custom_color,
                    visual: ControlVisualKind::InlineOutlineBtn,
                    selected_or_checked: is_vcustom_active,
                    label: t.btn_custom_color().to_string(),
                    in_scroll_pane: true,
                });

                let mut vsw_x = vcustom_rc.left - self.sc(10) - total_sw_w;
                let vsw_y = (row_vcol.top + row_vcol.bottom - sw_sz) / 2;
                for (i, preset_rgb) in SMART_BORDER_PRESETS.iter().copied().enumerate() {
                    self.controls.push(HubHitControl {
                        id: HubControlId::SwatchVideoColor(preset_rgb),
                        hit_rect: RECT {
                            left: vsw_x,
                            top: vsw_y,
                            right: vsw_x + sw_sz,
                            bottom: vsw_y + sw_sz,
                        },
                        gate: g.swatch_video_colors[i].clone(),
                        visual: ControlVisualKind::ColorSwatchItem { rgb: preset_rgb },
                        selected_or_checked: vid_rgb == preset_rgb,
                        label: format!("#{:06X}", preset_rgb),
                        in_scroll_pane: true,
                    });
                    vsw_x += sw_sz + sw_gap;
                }
                r1y += ap_color_row_h;

                let row_style = RECT {
                    left: pane_left,
                    top: r1y,
                    right: pane_right,
                    bottom: r1y + ap_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: row_style,
                    icon: "\u{EF20}",
                    title: t.row_smart_border_style().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 236,
                    is_section_header_only: false,
                    show_bottom_divider: true,
                });
                let bseg_w = self.sc(216);
                let bseg_h = self.sc(30);
                let bseg_y = (row_style.top + row_style.bottom - bseg_h) / 2;
                let bseg_x0 = row_style.right - self.sc(16) - bseg_w;
                self.seg_track_rects.push(RECT {
                    left: bseg_x0,
                    top: bseg_y,
                    right: bseg_x0 + bseg_w,
                    bottom: bseg_y + bseg_h,
                });
                let half_bseg = (bseg_w - self.sc(6)) / 2;
                self.controls.push(HubHitControl {
                    id: HubControlId::SegSmartBorderSolid,
                    hit_rect: RECT {
                        left: bseg_x0 + self.sc(2),
                        top: bseg_y + self.sc(2),
                        right: bseg_x0 + self.sc(2) + half_bseg,
                        bottom: bseg_y + bseg_h - self.sc(2),
                    },
                    gate: g.seg_smart_border_solid,
                    visual: ControlVisualKind::SegmentChoiceItem,
                    selected_or_checked: cfg.smart_border_style == SmartBorderStyle::Solid,
                    label: t.seg_border_solid().to_string(),
                    in_scroll_pane: true,
                });
                self.controls.push(HubHitControl {
                    id: HubControlId::SegSmartBorderDashed,
                    hit_rect: RECT {
                        left: bseg_x0 + self.sc(4) + half_bseg,
                        top: bseg_y + self.sc(2),
                        right: bseg_x0 + bseg_w - self.sc(2),
                        bottom: bseg_y + bseg_h - self.sc(2),
                    },
                    gate: g.seg_smart_border_dashed,
                    visual: ControlVisualKind::SegmentChoiceItem,
                    selected_or_checked: cfg.smart_border_style == SmartBorderStyle::Dashed,
                    label: t.seg_border_dashed().to_string(),
                    in_scroll_pane: true,
                });
                r1y += ap_row_h;

                let row_glow = RECT {
                    left: pane_left,
                    top: r1y,
                    right: pane_right,
                    bottom: r1y + ap_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: row_glow,
                    icon: "\u{E706}",
                    title: t.row_smart_border_glow().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 76,
                    is_section_header_only: false,
                    show_bottom_divider: cfg.smart_border_glow,
                });
                self.push_inline_toggle(
                    HubControlId::TglSmartBorderGlow,
                    row_glow,
                    g.tgl_smart_border_glow,
                    cfg.smart_border_glow,
                );
                r1y += ap_row_h;

                if cfg.smart_border_glow {
                    let row_glow_sz = RECT {
                        left: pane_left,
                        top: r1y,
                        right: pane_right,
                        bottom: r1y + ap_row_h,
                    };
                    let glow_pct = cfg.smart_border_glow_size.min(100);
                    self.sheet_rows.push(SheetRowSpec {
                        row_rect: row_glow_sz,
                        icon: "\u{E9E9}",
                        title: t.row_smart_glow_thickness().to_string(),
                        value_subtext: String::new(),
                        right_reserve_px: 236,
                        is_section_header_only: false,
                        show_bottom_divider: false,
                    });
                    let sl_w = self.sc(168);
                    let sl_h = self.sc(28);
                    let sl_y = (row_glow_sz.top + row_glow_sz.bottom - sl_h) / 2;
                    let sl_rc = RECT {
                        left: row_glow_sz.right - self.sc(16) - sl_w,
                        top: sl_y,
                        right: row_glow_sz.right - self.sc(16),
                        bottom: sl_y + sl_h,
                    };
                    let thumb_r = self.sc(9);
                    self.glow_slider_track_rect = RECT {
                        left: sl_rc.left + thumb_r,
                        top: sl_rc.top,
                        right: sl_rc.right - thumb_r,
                        bottom: sl_rc.bottom,
                    };
                    self.controls.push(HubHitControl {
                        id: HubControlId::SliderSmartGlowSize,
                        hit_rect: sl_rc,
                        gate: g.slider_smart_glow_size,
                        visual: ControlVisualKind::FluentSlider {
                            value_pct: glow_pct,
                        },
                        selected_or_checked: self.dragging_glow_slider,
                        label: format!("{}%", glow_pct),
                        in_scroll_pane: true,
                    });
                    r1y += ap_row_h;
                }

                self.section_cards.push(SectionCardSpec {
                    title: t.sec_border_appearance().to_string(),
                    title_rect: RECT {
                        left: pane_left + self.sc(2),
                        top: sec1_top,
                        right: pane_right,
                        bottom: sec1_bot,
                    },
                    card_rect: RECT {
                        left: pane_left,
                        top: s1_top,
                        right: pane_right,
                        bottom: r1y,
                    },
                });

                // Thẻ 2 (Ở dưới): Thanh công cụ sau khi chụp
                let sec2_top = r1y + sec_gap;
                let sec2_bot = sec2_top + self.sc(20);
                let s2_top = sec2_bot + self.sc(4);
                let mut r2y = s2_top;

                let theme_block_h = self.sc(if compact { 90 } else { 98 });
                let r_post = RECT {
                    left: pane_left,
                    top: r2y,
                    right: pane_right,
                    bottom: r2y + theme_block_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r_post,
                    icon: "\u{E790}",
                    title: t.row_post_capture_toolbar().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 16,
                    is_section_header_only: true,
                    show_bottom_divider: true,
                });

                let cards_pad_x = self.sc(16);
                let cards_gap = self.sc(8);
                let cards_avail_w = (r_post.right - r_post.left) - cards_pad_x * 2;
                let card_w = (cards_avail_w - cards_gap * 3) / 4;
                let card_top = r_post.top + self.sc(36);
                let card_bot = r_post.bottom - self.sc(10);

                for (i, (th_enum, gate)) in [
                    (PostCaptureTheme::Win11Fluent, g.seg_theme_win11),
                    (PostCaptureTheme::MacOs, g.seg_theme_mac),
                    (PostCaptureTheme::LinuxGnome, g.seg_theme_gnome),
                    (PostCaptureTheme::HuaweiHarmony, g.seg_theme_huawei),
                ]
                .into_iter()
                .enumerate()
                {
                    let cx0 = r_post.left + cards_pad_x + (i as i32) * (card_w + cards_gap);
                    self.controls.push(HubHitControl {
                        id: HubControlId::SegTheme(th_enum),
                        hit_rect: RECT {
                            left: cx0,
                            top: card_top,
                            right: cx0 + card_w,
                            bottom: card_bot,
                        },
                        gate,
                        visual: ControlVisualKind::ThemeCardChoice(th_enum),
                        selected_or_checked: cfg.post_capture_theme == th_enum,
                        label: th_enum.short_label().to_string(),
                        in_scroll_pane: true,
                    });
                }
                r2y += theme_block_h;

                let r_pos = RECT {
                    left: pane_left,
                    top: r2y,
                    right: pane_right,
                    bottom: r2y + ap_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r_pos,
                    icon: "\u{E777}",
                    title: t.row_bar_position_memory().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 256,
                    is_section_header_only: false,
                    show_bottom_divider: false,
                });
                let seg_w = self.sc(238);
                let seg_h = self.sc(30);
                let seg_y = (r_pos.top + r_pos.bottom - seg_h) / 2;
                let seg_x0 = r_pos.right - self.sc(16) - seg_w;
                self.seg_track_rects.push(RECT {
                    left: seg_x0,
                    top: seg_y,
                    right: seg_x0 + seg_w,
                    bottom: seg_y + seg_h,
                });
                let half_seg = (seg_w - self.sc(6)) / 2;
                self.controls.push(HubHitControl {
                    id: HubControlId::SegPosResetEach,
                    hit_rect: RECT {
                        left: seg_x0 + self.sc(2),
                        top: seg_y + self.sc(2),
                        right: seg_x0 + self.sc(2) + half_seg,
                        bottom: seg_y + seg_h - self.sc(2),
                    },
                    gate: g.seg_pos_reset_each,
                    visual: ControlVisualKind::SegmentChoiceItem,
                    selected_or_checked: !cfg.remember_bar_positions,
                    label: t.seg_pos_reset().to_string(),
                    in_scroll_pane: true,
                });
                self.controls.push(HubHitControl {
                    id: HubControlId::SegPosRememberLast,
                    hit_rect: RECT {
                        left: seg_x0 + self.sc(4) + half_seg,
                        top: seg_y + self.sc(2),
                        right: seg_x0 + seg_w - self.sc(2),
                        bottom: seg_y + seg_h - self.sc(2),
                    },
                    gate: g.seg_pos_remember_last,
                    visual: ControlVisualKind::SegmentChoiceItem,
                    selected_or_checked: cfg.remember_bar_positions,
                    label: t.seg_pos_remember().to_string(),
                    in_scroll_pane: true,
                });
                r2y += ap_row_h;

                self.section_cards.push(SectionCardSpec {
                    title: t.sec_toolbar_appearance().to_string(),
                    title_rect: RECT {
                        left: pane_left + self.sc(2),
                        top: sec2_top,
                        right: pane_right,
                        bottom: sec2_bot,
                    },
                    card_rect: RECT {
                        left: pane_left,
                        top: s2_top,
                        right: pane_right,
                        bottom: r2y,
                    },
                });
            }

            HubTab::General => {
                // Thẻ 1 (Quan trọng): Khởi động & Khay hệ thống
                let r1 = RECT {
                    left: pane_left,
                    top: ry,
                    right: pane_right,
                    bottom: ry + single_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r1,
                    icon: "\u{E7E8}",
                    title: t.row_start_with_windows().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 76,
                    is_section_header_only: false,
                    show_bottom_divider: true,
                });
                self.push_inline_toggle(
                    HubControlId::TglStartWithWindows,
                    r1,
                    g.tgl_start_with_windows,
                    cfg.start_with_windows,
                );
                ry += single_row_h;

                let r2 = RECT {
                    left: pane_left,
                    top: ry,
                    right: pane_right,
                    bottom: ry + single_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r2,
                    icon: "\u{E70E}",
                    title: t.row_start_minimized().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 76,
                    is_section_header_only: false,
                    show_bottom_divider: true,
                });
                self.push_inline_toggle(
                    HubControlId::TglStartMinimized,
                    r2,
                    g.tgl_start_minimized,
                    cfg.start_minimized_to_tray,
                );
                ry += single_row_h;

                let r3 = RECT {
                    left: pane_left,
                    top: ry,
                    right: pane_right,
                    bottom: ry + single_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r3,
                    icon: "\u{E89F}",
                    title: t.row_close_to_tray().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 76,
                    is_section_header_only: false,
                    show_bottom_divider: false,
                });
                self.push_inline_toggle(
                    HubControlId::TglCloseToTray,
                    r3,
                    g.tgl_close_to_tray,
                    cfg.close_to_tray,
                );
                ry += single_row_h;

                self.section_cards.push(SectionCardSpec {
                    title: String::new(),
                    title_rect: RECT::default(),
                    card_rect: RECT {
                        left: pane_left,
                        top: sheet_top,
                        right: pane_right,
                        bottom: ry,
                    },
                });

                // Thẻ 2 (Đồng bộ 2 chiều với 2 nút nhanh dưới đáy Sidebar): Chế độ màu giao diện & Ngôn ngữ hiển thị
                let sec2_top = ry + sec_gap;
                let sec2_bot = sec2_top + self.sc(20);
                let s2_top = sec2_bot + self.sc(4);
                let mut r2y = s2_top;
                let dd_w = self.sc(196);
                let dd_h = self.sc(30);

                let r_tm = RECT {
                    left: pane_left,
                    top: r2y,
                    right: pane_right,
                    bottom: r2y + single_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r_tm,
                    icon: cfg.theme_mode.fluent_glyph(),
                    title: t.row_app_theme_mode().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 218,
                    is_section_header_only: false,
                    show_bottom_divider: true,
                });
                let dd_tm_y = (r_tm.top + r_tm.bottom - dd_h) / 2;
                self.controls.push(HubHitControl {
                    id: HubControlId::ComboThemeMode,
                    hit_rect: RECT {
                        left: r_tm.right - self.sc(16) - dd_w,
                        top: dd_tm_y,
                        right: r_tm.right - self.sc(16),
                        bottom: dd_tm_y + dd_h,
                    },
                    gate: g.combo_theme_mode,
                    visual: ControlVisualKind::DropdownComboBtn {
                        icon: cfg.theme_mode.fluent_glyph(),
                    },
                    selected_or_checked: self.open_dropdown == Some(HubDropdownKind::ThemeMode),
                    label: cfg.theme_mode.label(lang).to_string(),
                    in_scroll_pane: true,
                });
                r2y += single_row_h;

                let r_lg = RECT {
                    left: pane_left,
                    top: r2y,
                    right: pane_right,
                    bottom: r2y + single_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r_lg,
                    icon: "\u{E774}",
                    title: t.row_language().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 218,
                    is_section_header_only: false,
                    show_bottom_divider: false,
                });
                let dd_lg_y = (r_lg.top + r_lg.bottom - dd_h) / 2;
                self.controls.push(HubHitControl {
                    id: HubControlId::ComboLanguage,
                    hit_rect: RECT {
                        left: r_lg.right - self.sc(16) - dd_w,
                        top: dd_lg_y,
                        right: r_lg.right - self.sc(16),
                        bottom: dd_lg_y + dd_h,
                    },
                    gate: g.combo_language,
                    visual: ControlVisualKind::DropdownComboBtn {
                        icon: cfg.language.fluent_glyph(),
                    },
                    selected_or_checked: self.open_dropdown == Some(HubDropdownKind::Language),
                    label: cfg.language.dropdown_label(lang).to_string(),
                    in_scroll_pane: true,
                });
                r2y += single_row_h;

                self.section_cards.push(SectionCardSpec {
                    title: t.sec_app_theme_and_lang().to_string(),
                    title_rect: RECT {
                        left: pane_left + self.sc(2),
                        top: sec2_top,
                        right: pane_right,
                        bottom: sec2_bot,
                    },
                    card_rect: RECT {
                        left: pane_left,
                        top: s2_top,
                        right: pane_right,
                        bottom: r2y,
                    },
                });

                // Thẻ 3 (Tách riêng): Lưu cài đặt
                let sec3_top = r2y + sec_gap;
                let sec3_bot = sec3_top + self.sc(20);
                let s3_top = sec3_bot + self.sc(4);
                let mut r3y = s3_top;

                let r_cfg = RECT {
                    left: pane_left,
                    top: r3y,
                    right: pane_right,
                    bottom: r3y + path_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r_cfg,
                    icon: "\u{EE94}",
                    title: t.row_config_storage().to_string(),
                    value_subtext: format!("HKCU\\{} · config.json", CONFIG_REGISTRY_SUBKEY),
                    right_reserve_px: 202,
                    is_section_header_only: false,
                    show_bottom_divider: false,
                });
                let btn_h = self.sc(28);
                let btn_y = (r_cfg.top + r_cfg.bottom - btn_h) / 2;
                let reg_w = self.sc(84);
                let json_w = self.sc(86);
                let reg_rc = RECT {
                    left: r_cfg.right - self.sc(16) - reg_w,
                    top: btn_y,
                    right: r_cfg.right - self.sc(16),
                    bottom: btn_y + btn_h,
                };
                let json_rc = RECT {
                    left: reg_rc.left - self.sc(6) - json_w,
                    top: btn_y,
                    right: reg_rc.left - self.sc(6),
                    bottom: btn_y + btn_h,
                };
                self.controls.push(HubHitControl {
                    id: HubControlId::BtnOpenConfigJson,
                    hit_rect: json_rc,
                    gate: g.btn_open_config_json,
                    visual: ControlVisualKind::InlineOutlineBtn,
                    selected_or_checked: false,
                    label: t.btn_open_file().to_string(),
                    in_scroll_pane: true,
                });
                self.controls.push(HubHitControl {
                    id: HubControlId::BtnOpenConfigRegistry,
                    hit_rect: reg_rc,
                    gate: g.btn_open_config_reg,
                    visual: ControlVisualKind::InlineOutlineBtn,
                    selected_or_checked: false,
                    label: "Registry".to_string(),
                    in_scroll_pane: true,
                });
                r3y += path_row_h;

                self.section_cards.push(SectionCardSpec {
                    title: t.sec_settings_storage().to_string(),
                    title_rect: RECT {
                        left: pane_left + self.sc(2),
                        top: sec3_top,
                        right: pane_right,
                        bottom: sec3_bot,
                    },
                    card_rect: RECT {
                        left: pane_left,
                        top: s3_top,
                        right: pane_right,
                        bottom: r3y,
                    },
                });

                // Thẻ 4 (Tách riêng dưới cùng): Giới thiệu
                let sec4_top = r3y + sec_gap;
                let sec4_bot = sec4_top + self.sc(20);
                let s4_top = sec4_bot + self.sc(4);
                let mut r4y = s4_top;

                let r_ab0 = RECT {
                    left: pane_left,
                    top: r4y,
                    right: pane_right,
                    bottom: r4y + path_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r_ab0,
                    icon: "\u{E946}",
                    title: format!("Win PrintScreen Enhance · v{}", current_version_str()),
                    value_subtext: t.about_author_license_sub().to_string(),
                    right_reserve_px: 18,
                    is_section_header_only: false,
                    show_bottom_divider: true,
                });
                r4y += path_row_h;

                let r_ab1 = RECT {
                    left: pane_left,
                    top: r4y,
                    right: pane_right,
                    bottom: r4y + single_row_h,
                };
                self.sheet_rows.push(SheetRowSpec {
                    row_rect: r_ab1,
                    icon: "\u{E774}",
                    title: t.row_github_community().to_string(),
                    value_subtext: String::new(),
                    right_reserve_px: 266,
                    is_section_header_only: false,
                    show_bottom_divider: false,
                });
                let lnk_h = self.sc(28);
                let lnk_y = (r_ab1.top + r_ab1.bottom - lnk_h) / 2;
                let gap = self.sc(10);
                let iss_lbl = t.btn_report_issue();
                let rel_lbl = t.btn_open_releases();
                let gh_lbl = t.btn_open_github();

                let iss_w = self.sc(if lang == UiLang::Vi { 62 } else { 56 });
                let rel_w = self.sc(if lang == UiLang::Vi { 104 } else { 72 });
                let gh_w = self.sc(62);

                let iss_rc = RECT {
                    left: r_ab1.right - self.sc(14) - iss_w,
                    top: lnk_y,
                    right: r_ab1.right - self.sc(14),
                    bottom: lnk_y + lnk_h,
                };
                let rel_rc = RECT {
                    left: iss_rc.left - gap - rel_w,
                    top: lnk_y,
                    right: iss_rc.left - gap,
                    bottom: lnk_y + lnk_h,
                };
                let gh_rc = RECT {
                    left: rel_rc.left - gap - gh_w,
                    top: lnk_y,
                    right: rel_rc.left - gap,
                    bottom: lnk_y + lnk_h,
                };

                self.controls.push(HubHitControl {
                    id: HubControlId::BtnOpenGitHubRepo,
                    hit_rect: gh_rc,
                    gate: g.btn_open_github,
                    visual: ControlVisualKind::InlineHyperlink,
                    selected_or_checked: false,
                    label: gh_lbl.to_string(),
                    in_scroll_pane: true,
                });
                self.controls.push(HubHitControl {
                    id: HubControlId::BtnOpenGitHubReleases,
                    hit_rect: rel_rc,
                    gate: g.btn_open_releases,
                    visual: ControlVisualKind::InlineHyperlink,
                    selected_or_checked: false,
                    label: rel_lbl.to_string(),
                    in_scroll_pane: true,
                });
                self.controls.push(HubHitControl {
                    id: HubControlId::BtnOpenGitHubIssues,
                    hit_rect: iss_rc,
                    gate: g.btn_report_issue,
                    visual: ControlVisualKind::InlineHyperlink,
                    selected_or_checked: false,
                    label: iss_lbl.to_string(),
                    in_scroll_pane: true,
                });
                r4y += single_row_h;

                self.section_cards.push(SectionCardSpec {
                    title: t.sec_about_app().to_string(),
                    title_rect: RECT {
                        left: pane_left + self.sc(2),
                        top: sec4_top,
                        right: pane_right,
                        bottom: sec4_bot,
                    },
                    card_rect: RECT {
                        left: pane_left,
                        top: s4_top,
                        right: pane_right,
                        bottom: r4y,
                    },
                });
            }
        }

        // Tính toán khung cuộn dọc (`scroll_y` + thanh cuộn mảnh WinUI 3 bên mép phải)
        let vp_top = sheet_top - self.sc(4);
        let vp_bot = (footer_top - self.sc(10)).max(vp_top + self.sc(60));
        self.content_viewport_rect = RECT {
            left: sb_w + 1,
            top: vp_top,
            right: cw,
            bottom: vp_bot,
        };
        let raw_content_bot = self
            .section_cards
            .iter()
            .map(|c| c.card_rect.bottom)
            .max()
            .unwrap_or(sheet_top);
        let total_h = (raw_content_bot - sheet_top + self.sc(8)).max(0);
        let avail_h = (vp_bot - sheet_top).max(1);
        self.max_scroll_y = (total_h - avail_h).max(0);
        self.scroll_y = self.scroll_y.clamp(0, self.max_scroll_y);

        if self.scroll_y != 0 {
            let dy = self.scroll_y;
            for card in &mut self.section_cards {
                card.card_rect.top -= dy;
                card.card_rect.bottom -= dy;
                if !card.title.is_empty() {
                    card.title_rect.top -= dy;
                    card.title_rect.bottom -= dy;
                }
            }
            for row in &mut self.sheet_rows {
                row.row_rect.top -= dy;
                row.row_rect.bottom -= dy;
            }
            for tr in &mut self.seg_track_rects {
                tr.top -= dy;
                tr.bottom -= dy;
            }
            if (self.glow_slider_track_rect.right - self.glow_slider_track_rect.left) > 0 {
                self.glow_slider_track_rect.top -= dy;
                self.glow_slider_track_rect.bottom -= dy;
            }
            for ctrl in &mut self.controls {
                if ctrl.in_scroll_pane {
                    ctrl.hit_rect.top -= dy;
                    ctrl.hit_rect.bottom -= dy;
                }
            }
        }

        if self.max_scroll_y > 0 {
            let sb_track_top = vp_top + self.sc(6);
            let sb_track_bot = (vp_bot - self.sc(6)).max(sb_track_top + self.sc(32));
            let track_h = sb_track_bot - sb_track_top;
            let sb_right = cw - self.sc(5);
            let sb_left = sb_right - self.sc(6);
            self.scrollbar_track_rect = RECT {
                left: sb_left,
                top: sb_track_top,
                right: sb_right,
                bottom: sb_track_bot,
            };
            let thumb_h = (((avail_h as f32) / ((total_h.max(1)) as f32)) * (track_h as f32))
                .round()
                .clamp(self.sc(32) as f32, track_h as f32) as i32;
            let travel = (track_h - thumb_h).max(0);
            let thumb_top = sb_track_top
                + (((self.scroll_y as f32) / (self.max_scroll_y as f32)) * (travel as f32)).round()
                    as i32;
            self.scrollbar_thumb_rect = RECT {
                left: sb_left,
                top: thumb_top,
                right: sb_right,
                bottom: thumb_top + thumb_h,
            };
        }

        self.rebuild_dropdown_layout(cw, ch);
    }

    fn rebuild_dropdown_layout(&mut self, cw: i32, ch: i32) {
        self.dropdown_items.clear();
        self.dropdown_popup_rect = RECT::default();

        let Some(kind) = self.open_dropdown else {
            self.hovered_dropdown_idx = None;
            return;
        };

        let anchor_id = match kind {
            HubDropdownKind::DefaultSnipMode => HubControlId::ComboDefaultSnipMode,
            HubDropdownKind::SaveNameFormat => HubControlId::ComboSaveNameFormat,
            HubDropdownKind::VideoSaveNameFormat => HubControlId::ComboVideoSaveNameFormat,
            HubDropdownKind::ThemeMode => HubControlId::ComboThemeMode,
            HubDropdownKind::Language => HubControlId::ComboLanguage,
        };

        let Some(ctrl) = self.controls.iter().find(|c| c.id == anchor_id) else {
            self.open_dropdown = None;
            self.hovered_dropdown_idx = None;
            return;
        };
        self.dropdown_anchor_rect = ctrl.hit_rect;

        let lang = self.current_ui_lang();
        let pad = self.sc(5);
        let item_h = self.sc(36);
        let pop_w = (ctrl.hit_rect.right - ctrl.hit_rect.left).max(self.sc(224));
        let count = match kind {
            HubDropdownKind::DefaultSnipMode => SnipMode::ALL.len() as i32,
            HubDropdownKind::SaveNameFormat | HubDropdownKind::VideoSaveNameFormat => {
                SaveNameFormat::ALL.len() as i32
            }
            HubDropdownKind::ThemeMode => AppThemeMode::ALL.len() as i32,
            HubDropdownKind::Language => AppLang::ALL.len() as i32,
        };
        let pop_h = pad * 2 + item_h * count;
        let pop_left = (ctrl.hit_rect.right - pop_w)
            .clamp(self.sc(8), (cw - pop_w - self.sc(8)).max(self.sc(8)));
        let pop_top =
            (ctrl.hit_rect.bottom + self.sc(4)).min((ch - pop_h - self.sc(8)).max(self.sc(8)));

        self.dropdown_popup_rect = RECT {
            left: pop_left,
            top: pop_top,
            right: pop_left + pop_w,
            bottom: pop_top + pop_h,
        };

        match kind {
            HubDropdownKind::DefaultSnipMode => {
                let cur = self.runtime.draft_config.default_snip_mode;
                for (i, m) in SnipMode::ALL.iter().copied().enumerate() {
                    let iy = pop_top + pad + (i as i32) * item_h;
                    self.dropdown_items.push(HubDropdownItem {
                        rect: RECT {
                            left: pop_left + pad,
                            top: iy,
                            right: pop_left + pop_w - pad,
                            bottom: iy + item_h,
                        },
                        icon: m.fluent_glyph(),
                        label: m.label(lang).to_string(),
                        selected: cur == m,
                        snip_mode: Some(m),
                        save_format: None,
                        video_save_format: None,
                        theme_mode: None,
                        app_lang: None,
                    });
                }
            }
            HubDropdownKind::SaveNameFormat => {
                let cur = self.runtime.draft_config.save_name_format;
                for (i, sf) in SaveNameFormat::ALL.iter().copied().enumerate() {
                    let iy = pop_top + pad + (i as i32) * item_h;
                    self.dropdown_items.push(HubDropdownItem {
                        rect: RECT {
                            left: pop_left + pad,
                            top: iy,
                            right: pop_left + pop_w - pad,
                            bottom: iy + item_h,
                        },
                        icon: sf.fluent_glyph(),
                        label: sf.label(lang).to_string(),
                        selected: cur == sf,
                        snip_mode: None,
                        save_format: Some(sf),
                        video_save_format: None,
                        theme_mode: None,
                        app_lang: None,
                    });
                }
            }
            HubDropdownKind::VideoSaveNameFormat => {
                let cur = self.runtime.draft_config.video_save_name_format;
                for (i, sf) in SaveNameFormat::ALL.iter().copied().enumerate() {
                    let iy = pop_top + pad + (i as i32) * item_h;
                    self.dropdown_items.push(HubDropdownItem {
                        rect: RECT {
                            left: pop_left + pad,
                            top: iy,
                            right: pop_left + pop_w - pad,
                            bottom: iy + item_h,
                        },
                        icon: sf.fluent_glyph(),
                        label: sf.label(lang).to_string(),
                        selected: cur == sf,
                        snip_mode: None,
                        save_format: None,
                        video_save_format: Some(sf),
                        theme_mode: None,
                        app_lang: None,
                    });
                }
            }
            HubDropdownKind::ThemeMode => {
                let cur = self.runtime.draft_config.theme_mode;
                for (i, tm) in AppThemeMode::ALL.iter().copied().enumerate() {
                    let iy = pop_top + pad + (i as i32) * item_h;
                    self.dropdown_items.push(HubDropdownItem {
                        rect: RECT {
                            left: pop_left + pad,
                            top: iy,
                            right: pop_left + pop_w - pad,
                            bottom: iy + item_h,
                        },
                        icon: tm.fluent_glyph(),
                        label: tm.label(lang).to_string(),
                        selected: cur == tm,
                        snip_mode: None,
                        save_format: None,
                        video_save_format: None,
                        theme_mode: Some(tm),
                        app_lang: None,
                    });
                }
            }
            HubDropdownKind::Language => {
                let cur = self.runtime.draft_config.language;
                for (i, lg) in AppLang::ALL.iter().copied().enumerate() {
                    let iy = pop_top + pad + (i as i32) * item_h;
                    self.dropdown_items.push(HubDropdownItem {
                        rect: RECT {
                            left: pop_left + pad,
                            top: iy,
                            right: pop_left + pop_w - pad,
                            bottom: iy + item_h,
                        },
                        icon: lg.fluent_glyph(),
                        label: lg.dropdown_label(lang).to_string(),
                        selected: cur == lg,
                        snip_mode: None,
                        save_format: None,
                        video_save_format: None,
                        theme_mode: None,
                        app_lang: Some(lg),
                    });
                }
            }
        }
    }

    fn push_inline_toggle(
        &mut self,
        id: HubControlId,
        row_rect: RECT,
        gate: ControlGate,
        checked: bool,
    ) {
        self.controls.push(HubHitControl {
            id,
            hit_rect: RECT {
                left: row_rect.left + self.sc(8),
                top: row_rect.top + self.sc(2),
                right: row_rect.right - self.sc(16),
                bottom: row_rect.bottom - self.sc(2),
            },
            gate,
            visual: ControlVisualKind::InlineToggleSwitch,
            selected_or_checked: checked,
            label: String::new(),
            in_scroll_pane: true,
        });
    }

    fn push_inline_radio(
        &mut self,
        id: HubControlId,
        row_rect: RECT,
        gate: ControlGate,
        selected: bool,
    ) {
        self.controls.push(HubHitControl {
            id,
            hit_rect: RECT {
                left: row_rect.left + self.sc(8),
                top: row_rect.top + self.sc(2),
                right: row_rect.right - self.sc(16),
                bottom: row_rect.bottom - self.sc(2),
            },
            gate,
            visual: ControlVisualKind::InlineRadioChoice,
            selected_or_checked: selected,
            label: String::new(),
            in_scroll_pane: true,
        });
    }

    fn current_slot_bindings_array(cfg: &AppConfig) -> [HotkeyBinding; 6] {
        [
            cfg.hk_smart,
            cfg.hk_rectangle,
            cfg.hk_window,
            cfg.hk_fullscreen,
            cfg.hk_freeform,
            cfg.hk_video,
        ]
    }

    fn init_tray_and_hotkeys(&mut self) {
        self.ensure_tray_icon(true);
        let mut mgr = HotkeyManager::new(self.hwnd);
        let cfg = &self.runtime.saved_config;
        if let Err(e) = mgr.apply_config(
            cfg.intercept_print_screen,
            cfg.intercept_win_shift_s,
            Self::current_slot_bindings_array(cfg),
        ) {
            self.status_line_vi = e;
        }
        self.hotkey_mgr = Some(mgr);
        self.sync_hub_action_availability();
    }

    fn apply_live_hotkeys_from_draft(&mut self) {
        let cfg = &self.runtime.draft_config;
        let arr = Self::current_slot_bindings_array(cfg);
        if let Some(ref mut mgr) = self.hotkey_mgr {
            if let Err(e) = mgr.apply_config(
                cfg.intercept_print_screen,
                cfg.intercept_win_shift_s,
                arr,
            ) {
                self.status_line_vi = e;
            }
        }
    }

    fn ensure_tray_icon(&self, is_add: bool) {
        unsafe {
            let mut nid = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: self.hwnd,
                uID: TRAY_ICON_UID,
                uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
                uCallbackMessage: WM_APP_TRAY_ICON,
                hIcon: self.app_hicon,
                ..Default::default()
            };
            let tip = "Win PrintScreen Enhance";
            for (dst, src) in nid.szTip.iter_mut().take(127).zip(tip.encode_utf16()) {
                *dst = src;
            }
            let _ = Shell_NotifyIconW(if is_add { NIM_ADD } else { NIM_MODIFY }, &nid);
        }
        if is_add {
            promote_tray_icon_visibility();
        }
    }

    fn remove_tray_icon(&self) {
        unsafe {
            let nid = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: self.hwnd,
                uID: TRAY_ICON_UID,
                ..Default::default()
            };
            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        }
    }

    fn trigger_capture(&mut self, override_slot: Option<CaptureHotkeySlot>) {
        if let Some(ref rec) = self.active_recorder {
            if rec.is_alive() {
                if override_slot == Some(CaptureHotkeySlot::Video) {
                    rec.stop_and_save();
                }
                return;
            } else {
                self.active_recorder = None;
                self.runtime.video_recording_active = false;
            }
        }
        if let Some(ov) = self.active_overlay_hwnd {
            if !unsafe { IsWindow(ov).as_bool() } {
                self.active_overlay_hwnd = None;
                self.runtime.overlay_active = false;
                HotkeyManager::set_active_overlay_hwnd(None);
            }
        }
        if self.runtime.app_paused
            || self.runtime.overlay_active
            || self.runtime.video_recording_active
            || self.runtime.recording_slot.is_some()
        {
            return;
        }
        self.open_dropdown = None;
        self.runtime.overlay_active = true;
        self.sync_hub_action_availability();

        // KHÔNG loại trừ `self.hwnd`: khi cửa sổ Cài đặt đang mở trên màn hình, người dùng phải bắt và chụp được chính cửa sổ này!
        let active_cfg = self.runtime.draft_config.clone();
        match OverlaySession::launch(
            self.hwnd,
            &[],
            active_cfg,
            self.runtime.snipping_tool_available,
            override_slot,
        ) {
            Ok(ov_hwnd) => {
                self.active_overlay_hwnd = Some(ov_hwnd);
                HotkeyManager::set_active_overlay_hwnd(Some(ov_hwnd));
            }
            Err(e) => {
                self.active_overlay_hwnd = None;
                self.runtime.overlay_active = false;
                HotkeyManager::set_active_overlay_hwnd(None);
                self.status_line_vi = format!("Error: {}", e);
                self.sync_hub_action_availability();
            }
        }
    }

    fn on_overlay_finished(&mut self, report: Option<OverlayFinishReport>) {
        self.active_overlay_hwnd = None;
        self.runtime.overlay_active = false;
        self.runtime.handoff_busy = false;
        HotkeyManager::set_active_overlay_hwnd(None);

        if let Some(rep) = report {
            if self.runtime.draft_config.remember_bar_positions
                && (rep.top_bar_anchor != self.runtime.draft_config.top_bar_anchor
                    || rep.post_bar_anchor != self.runtime.draft_config.post_bar_anchor)
            {
                self.runtime.draft_config.top_bar_anchor = rep.top_bar_anchor;
                self.runtime.draft_config.post_bar_anchor = rep.post_bar_anchor;
                self.runtime.saved_config.top_bar_anchor = rep.top_bar_anchor;
                self.runtime.saved_config.post_bar_anchor = rep.post_bar_anchor;
                persist_bar_positions_only(rep.top_bar_anchor, rep.post_bar_anchor);
            }

            let (sys_a, mic_a) = rep.updated_audio_prefs;
            if self.runtime.draft_config.record_system_audio != sys_a
                || self.runtime.draft_config.record_mic_audio != mic_a
            {
                self.runtime.draft_config.record_system_audio = sys_a;
                self.runtime.draft_config.record_mic_audio = mic_a;
                self.runtime.saved_config.record_system_audio = sys_a;
                self.runtime.saved_config.record_mic_audio = mic_a;
            }

            if rep.updated_theme != self.runtime.draft_config.post_capture_theme {
                self.runtime.draft_config.post_capture_theme = rep.updated_theme;
                self.runtime.saved_config.post_capture_theme = rep.updated_theme;
                let _ = save_config(&self.runtime.saved_config);
            }

            if let Some(outcome) = rep.outcome {
                self.status_line_vi = outcome.status_line;
            }

            if let Some(vid_rc) = rep.start_video_rect_screen {
                match start_native_video_recording(
                    self.hwnd,
                    vid_rc,
                    self.runtime.draft_config.clone(),
                ) {
                    Ok(handle) => {
                        self.active_recorder = Some(handle);
                        self.runtime.video_recording_active = true;
                    }
                    Err(e) => {
                        self.active_recorder = None;
                        self.runtime.video_recording_active = false;
                        self.status_line_vi = format!("Recording error: {}", e);
                    }
                }
            }
        }

        self.sync_hub_action_availability();
    }

    fn on_recorder_finished(&mut self, report: Option<RecorderFinishReport>) {
        self.active_recorder = None;
        self.runtime.video_recording_active = false;
        if let Some(rep) = report {
            let (sys_a, mic_a) = rep.updated_audio_prefs;
            if self.runtime.draft_config.record_system_audio != sys_a
                || self.runtime.draft_config.record_mic_audio != mic_a
            {
                self.runtime.draft_config.record_system_audio = sys_a;
                self.runtime.draft_config.record_mic_audio = mic_a;
                self.runtime.saved_config.record_system_audio = sys_a;
                self.runtime.saved_config.record_mic_audio = mic_a;
            }
            if !rep.outcome_status.is_empty() {
                self.status_line_vi = rep.outcome_status;
            }
        }
        self.sync_hub_action_availability();
    }

    fn show_and_focus_hub(&mut self) {
        self.refresh_theme_and_chrome();
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_RESTORE);
            let _ = ShowWindow(self.hwnd, SW_SHOWNORMAL);
            let _ = SetForegroundWindow(self.hwnd);
        }
        self.sync_hub_action_availability();
    }

    fn commit_live_config_change(&mut self) {
        self.runtime.draft_config.auto_copy_clipboard = true;
        if !self.runtime.draft_config.remember_bar_positions {
            self.runtime.draft_config.top_bar_anchor = None;
            self.runtime.draft_config.post_bar_anchor = None;
        }
        let cfg = self.runtime.draft_config.clone();
        if cfg.start_with_windows != self.runtime.saved_config.start_with_windows {
            let _ = sync_autostart_registry(cfg.start_with_windows);
        }
        self.refresh_theme_and_chrome();
        let t = Tr(self.current_ui_lang());
        match save_config(&cfg) {
            Ok(()) => {
                self.runtime.saved_config = cfg;
                self.status_line_vi = t.status_saved_ok().to_string();
            }
            Err(e) => {
                self.status_line_vi = e;
            }
        }
        self.sync_hub_action_availability();
    }

    fn open_config_json_in_explorer(&self) {
        let cfg_path = config_file_path();
        if !cfg_path.exists() {
            let _ = save_config(&self.runtime.saved_config);
        }
        unsafe {
            let op: Vec<u16> = "open\0".encode_utf16().collect();
            let exe: Vec<u16> = "explorer.exe\0".encode_utf16().collect();
            let args: Vec<u16> = format!("/select,\"{}\"\0", cfg_path.to_string_lossy())
                .encode_utf16()
                .collect();
            let _ = ShellExecuteW(
                self.hwnd,
                PCWSTR(op.as_ptr()),
                PCWSTR(exe.as_ptr()),
                PCWSTR(args.as_ptr()),
                None,
                SW_SHOWNORMAL,
            );
        }
    }

    fn open_config_in_regedit(&self) {
        unsafe {
            let applet_key: Vec<u16> =
                "Software\\Microsoft\\Windows\\CurrentVersion\\Applets\\Regedit\0"
                    .encode_utf16()
                    .collect();
            let mut hk = HKEY::default();
            if RegCreateKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(applet_key.as_ptr()),
                0,
                None,
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                None,
                &mut hk,
                None,
            )
            .is_ok()
            {
                let name: Vec<u16> = "LastKey\0".encode_utf16().collect();
                let target_val: Vec<u16> = format!(
                    "Computer\\HKEY_CURRENT_USER\\{}\0",
                    CONFIG_REGISTRY_SUBKEY
                )
                .encode_utf16()
                .collect();
                let bytes = std::slice::from_raw_parts(
                    target_val.as_ptr() as *const u8,
                    target_val.len() * 2,
                );
                let _ = RegSetValueExW(hk, PCWSTR(name.as_ptr()), 0, REG_SZ, Some(bytes));
                let _ = RegCloseKey(hk);
            }

            let op: Vec<u16> = "open\0".encode_utf16().collect();
            let exe: Vec<u16> = "regedit.exe\0".encode_utf16().collect();
            let args: Vec<u16> = "-m\0".encode_utf16().collect();
            let _ = ShellExecuteW(
                self.hwnd,
                PCWSTR(op.as_ptr()),
                PCWSTR(exe.as_ptr()),
                PCWSTR(args.as_ptr()),
                None,
                SW_SHOWNORMAL,
            );
        }
    }

    fn on_control_clicked(&mut self, id: HubControlId) {
        match id {
            HubControlId::NavTab(tab) => {
                if self.active_tab != tab {
                    self.scroll_y = 0;
                }
                self.active_tab = tab;
                self.open_dropdown = None;
                self.hovered_idx = None;
                self.sync_hub_action_availability();
            }
            HubControlId::TglInterceptPrtScn => {
                self.runtime.draft_config.intercept_print_screen =
                    !self.runtime.draft_config.intercept_print_screen;
                self.apply_live_hotkeys_from_draft();
                self.commit_live_config_change();
            }
            HubControlId::TglInterceptWinShiftS => {
                self.runtime.draft_config.intercept_win_shift_s =
                    !self.runtime.draft_config.intercept_win_shift_s;
                self.apply_live_hotkeys_from_draft();
                self.commit_live_config_change();
            }
            HubControlId::TglCtrlClickMultiWin => {
                self.open_dropdown = None;
                self.runtime.draft_config.ctrl_click_multi_window =
                    !self.runtime.draft_config.ctrl_click_multi_window;
                self.commit_live_config_change();
            }
            HubControlId::BtnRecordSlot(slot) => {
                if self.runtime.recording_slot == Some(slot) {
                    self.runtime.recording_slot = None;
                    self.status_line_vi.clear();
                } else {
                    self.runtime.recording_slot = Some(slot);
                    self.status_line_vi =
                        Tr(self.current_ui_lang()).hk_recording_prompt().to_string();
                }
                self.sync_hub_action_availability();
            }
            HubControlId::ComboDefaultSnipMode => {
                if self.open_dropdown == Some(HubDropdownKind::DefaultSnipMode) {
                    self.open_dropdown = None;
                } else {
                    self.open_dropdown = Some(HubDropdownKind::DefaultSnipMode);
                }
                self.rebuild_control_layout();
                self.invalidate();
            }
            action @ (HubControlId::OcrEngine(_) | HubControlId::OcrBlock(_) | HubControlId::OcrPixel(_)
            | HubControlId::OcrDefault | HubControlId::OcrHint) => {
                self.open_dropdown = None;
                let cfg = &mut self.runtime.draft_config;
                match action {
                    HubControlId::OcrEngine(v) => cfg.ocr_engine = v,
                    HubControlId::OcrBlock(v) => cfg.ocr_block = v,
                    HubControlId::OcrPixel(v) => cfg.ocr_pixel = v,
                    HubControlId::OcrDefault => cfg.set_after_selection(if cfg.ocr_default {
                        AfterSelection::Capture
                    } else {
                        AfterSelection::Blur
                    }),
                    HubControlId::OcrHint => cfg.ocr_hint = !cfg.ocr_hint,
                    _ => unreachable!(),
                }
                self.commit_live_config_change();
            }
            HubControlId::TglCaptureShowCursor => {
                self.open_dropdown = None;
                self.runtime.draft_config.capture_show_cursor =
                    !self.runtime.draft_config.capture_show_cursor;
                self.commit_live_config_change();
            }
            HubControlId::BtnCycleLanguage => {
                self.open_dropdown = None;
                let next_lang = self.runtime.draft_config.language.toggle_en_vi();
                self.runtime.draft_config.language = next_lang;
                self.commit_live_config_change();
                let ui = self.current_ui_lang();
                self.status_line_vi =
                    Tr(ui).status_language_switched(next_lang.dropdown_label(ui));
                self.invalidate();
            }
            HubControlId::BtnCycleThemeMode => {
                self.open_dropdown = None;
                let next_mode = self.runtime.draft_config.theme_mode.next_cycle();
                self.runtime.draft_config.theme_mode = next_mode;
                self.commit_live_config_change();
                let lang = self.current_ui_lang();
                self.status_line_vi = Tr(lang).status_theme_switched(next_mode.label(lang));
                self.invalidate();
            }
            HubControlId::ComboThemeMode => {
                if self.open_dropdown == Some(HubDropdownKind::ThemeMode) {
                    self.open_dropdown = None;
                } else {
                    self.open_dropdown = Some(HubDropdownKind::ThemeMode);
                }
                self.rebuild_control_layout();
                self.invalidate();
            }
            HubControlId::ComboLanguage => {
                if self.open_dropdown == Some(HubDropdownKind::Language) {
                    self.open_dropdown = None;
                } else {
                    self.open_dropdown = Some(HubDropdownKind::Language);
                }
                self.rebuild_control_layout();
                self.invalidate();
            }
            HubControlId::SegFlowCaptureNow => {
                self.open_dropdown = None;
                self.runtime.draft_config.set_after_selection(AfterSelection::Capture);
                self.commit_live_config_change();
            }
            HubControlId::SegFlowBlur => {
                self.open_dropdown = None;
                self.runtime.draft_config.set_after_selection(AfterSelection::Blur);
                self.commit_live_config_change();
            }
            HubControlId::SegFlowQuickNotes => {
                self.open_dropdown = None;
                self.runtime.draft_config.set_after_selection(AfterSelection::Notes);
                self.commit_live_config_change();
            }
            HubControlId::SegCornerTransparent => {
                self.open_dropdown = None;
                self.runtime.draft_config.window_corner_bg = WindowCornerBg::Transparent;
                self.commit_live_config_change();
            }
            HubControlId::SegCornerWhite => {
                self.open_dropdown = None;
                self.runtime.draft_config.window_corner_bg = WindowCornerBg::White;
                self.commit_live_config_change();
            }
            HubControlId::SegShadowRemove => {
                self.open_dropdown = None;
                self.runtime.draft_config.window_shadow = false;
                self.commit_live_config_change();
            }
            HubControlId::SegShadowKeep => {
                self.open_dropdown = None;
                self.runtime.draft_config.window_shadow = true;
                self.commit_live_config_change();
            }
            HubControlId::TglRecordSysAudio => {
                self.open_dropdown = None;
                self.runtime.draft_config.record_system_audio =
                    !self.runtime.draft_config.record_system_audio;
                self.commit_live_config_change();
            }
            HubControlId::TglRecordMicAudio => {
                self.open_dropdown = None;
                self.runtime.draft_config.record_mic_audio =
                    !self.runtime.draft_config.record_mic_audio;
                self.commit_live_config_change();
            }
            HubControlId::TglRecordShowCursor => {
                self.open_dropdown = None;
                self.runtime.draft_config.record_show_cursor =
                    !self.runtime.draft_config.record_show_cursor;
                self.commit_live_config_change();
            }
            HubControlId::RadioAfterScreenshot(act) => {
                self.open_dropdown = None;
                self.runtime.draft_config.after_screenshot_action = act;
                self.commit_live_config_change();
            }
            HubControlId::RadioAfterVideo(act) => {
                self.open_dropdown = None;
                self.runtime.draft_config.after_video_action = act;
                self.commit_live_config_change();
            }
            HubControlId::ComboSaveNameFormat => {
                if self.open_dropdown == Some(HubDropdownKind::SaveNameFormat) {
                    self.open_dropdown = None;
                } else {
                    self.open_dropdown = Some(HubDropdownKind::SaveNameFormat);
                }
                self.rebuild_control_layout();
                self.invalidate();
            }
            HubControlId::ComboVideoSaveNameFormat => {
                if self.open_dropdown == Some(HubDropdownKind::VideoSaveNameFormat) {
                    self.open_dropdown = None;
                } else {
                    self.open_dropdown = Some(HubDropdownKind::VideoSaveNameFormat);
                }
                self.rebuild_control_layout();
                self.invalidate();
            }
            HubControlId::BtnPickSaveDir => {
                self.pick_save_folder(false);
            }
            HubControlId::BtnOpenSaveDir => {
                let dir = self.runtime.draft_config.save_directory.trim().to_string();
                let _ = std::fs::create_dir_all(&dir);
                unsafe {
                    let op: Vec<u16> = "open\0".encode_utf16().collect();
                    let p: Vec<u16> = dir.encode_utf16().chain(std::iter::once(0)).collect();
                    let _ = ShellExecuteW(
                        self.hwnd,
                        PCWSTR(op.as_ptr()),
                        PCWSTR(p.as_ptr()),
                        None,
                        None,
                        SW_SHOWNORMAL,
                    );
                }
                self.sync_hub_action_availability();
            }
            HubControlId::BtnPickVideoSaveDir => {
                self.pick_save_folder(true);
            }
            HubControlId::BtnOpenVideoSaveDir => {
                let dir = self
                    .runtime
                    .draft_config
                    .video_save_directory
                    .trim()
                    .to_string();
                let _ = std::fs::create_dir_all(&dir);
                unsafe {
                    let op: Vec<u16> = "open\0".encode_utf16().collect();
                    let p: Vec<u16> = dir.encode_utf16().chain(std::iter::once(0)).collect();
                    let _ = ShellExecuteW(
                        self.hwnd,
                        PCWSTR(op.as_ptr()),
                        PCWSTR(p.as_ptr()),
                        None,
                        None,
                        SW_SHOWNORMAL,
                    );
                }
                self.sync_hub_action_availability();
            }
            HubControlId::SegTheme(chosen) => {
                self.open_dropdown = None;
                self.runtime.draft_config.post_capture_theme = chosen;
                self.commit_live_config_change();
            }
            HubControlId::SegPosResetEach => {
                self.open_dropdown = None;
                self.runtime.draft_config.remember_bar_positions = false;
                self.runtime.draft_config.top_bar_anchor = None;
                self.runtime.draft_config.post_bar_anchor = None;
                self.commit_live_config_change();
            }
            HubControlId::SegPosRememberLast => {
                self.open_dropdown = None;
                self.runtime.draft_config.remember_bar_positions = true;
                self.commit_live_config_change();
            }
            HubControlId::SwatchSmartColor(rgb) => {
                self.open_dropdown = None;
                self.runtime.draft_config.smart_border_rgb = rgb & 0x00FF_FFFF;
                self.commit_live_config_change();
            }
            HubControlId::BtnPickCustomSmartColor => {
                self.open_dropdown = None;
                self.pick_custom_border_color(false);
            }
            HubControlId::SwatchVideoColor(rgb) => {
                self.open_dropdown = None;
                self.runtime.draft_config.video_border_rgb = rgb & 0x00FF_FFFF;
                self.commit_live_config_change();
            }
            HubControlId::BtnPickCustomVideoColor => {
                self.open_dropdown = None;
                self.pick_custom_border_color(true);
            }
            HubControlId::SegSmartBorderSolid => {
                self.open_dropdown = None;
                self.runtime.draft_config.smart_border_style = SmartBorderStyle::Solid;
                self.commit_live_config_change();
            }
            HubControlId::SegSmartBorderDashed => {
                self.open_dropdown = None;
                self.runtime.draft_config.smart_border_style = SmartBorderStyle::Dashed;
                self.commit_live_config_change();
            }
            HubControlId::TglSmartBorderGlow => {
                self.open_dropdown = None;
                self.runtime.draft_config.smart_border_glow =
                    !self.runtime.draft_config.smart_border_glow;
                self.commit_live_config_change();
            }
            HubControlId::SliderSmartGlowSize => {}
            HubControlId::BtnOpenGitHubRepo => {
                self.open_dropdown = None;
                self.open_external_url("https://github.com/pitroytech2/Win-PrintScreen-Enhance");
            }
            HubControlId::BtnOpenGitHubReleases => {
                self.open_dropdown = None;
                self.open_external_url(
                    "https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases",
                );
            }
            HubControlId::BtnOpenGitHubIssues => {
                self.open_dropdown = None;
                self.open_external_url(
                    "https://github.com/pitroytech2/Win-PrintScreen-Enhance/issues",
                );
            }
            HubControlId::BtnCheckUpdate => {
                self.open_dropdown = None;
                self.runtime.update_busy = true;
                self.sync_hub_action_availability();
                start_manual_check_and_download(self.hwnd, self.current_ui_lang());
            }
            HubControlId::TglStartWithWindows => {
                self.runtime.draft_config.start_with_windows =
                    !self.runtime.draft_config.start_with_windows;
                self.commit_live_config_change();
            }
            HubControlId::TglStartMinimized => {
                self.runtime.draft_config.start_minimized_to_tray =
                    !self.runtime.draft_config.start_minimized_to_tray;
                self.commit_live_config_change();
            }
            HubControlId::TglCloseToTray => {
                self.runtime.draft_config.close_to_tray =
                    !self.runtime.draft_config.close_to_tray;
                self.commit_live_config_change();
            }
            HubControlId::BtnOpenConfigJson => {
                self.open_config_json_in_explorer();
            }
            HubControlId::BtnOpenConfigRegistry => {
                self.open_config_in_regedit();
            }
            HubControlId::BtnResetDefaults => {
                self.open_dropdown = None;
                self.runtime.draft_config = AppConfig::factory_default();
                self.apply_live_hotkeys_from_draft();
                self.commit_live_config_change();
                self.status_line_vi =
                    Tr(self.current_ui_lang()).status_defaults_restored().to_string();
                self.invalidate();
            }
            HubControlId::BtnQuitApp => {
                self.open_dropdown = None;
                self.quit_entire_app();
            }
        }
    }

    fn update_glow_slider_from_x(&mut self, x: i32) {
        let tr = self.glow_slider_track_rect;
        let span = (tr.right - tr.left).max(1);
        let pct = (((x - tr.left) as f32 / (span as f32)) * 100.0)
            .round()
            .clamp(0.0, 100.0) as u8;
        if self.runtime.draft_config.smart_border_glow_size != pct {
            self.runtime.draft_config.smart_border_glow_size = pct;
            self.rebuild_control_layout();
            self.invalidate();
        }
    }

    fn open_external_url(&self, url: &str) {
        if !url.starts_with("https://") && !url.starts_with("http://") {
            return;
        }
        let verb: Vec<u16> = "open\0".encode_utf16().collect();
        let explorer_exe: Vec<u16> = "explorer.exe\0".encode_utf16().collect();
        let target: Vec<u16> = format!("{}\0", url).encode_utf16().collect();
        unsafe {
            let _ = ShellExecuteW(
                self.hwnd,
                PCWSTR(verb.as_ptr()),
                PCWSTR(explorer_exe.as_ptr()),
                PCWSTR(target.as_ptr()),
                None,
                SW_SHOWNORMAL,
            );
        }
    }

    fn pick_save_folder(&mut self, for_video: bool) {
        self.runtime.folder_dialog_open = true;
        self.sync_hub_action_availability();

        let cur_dir = if for_video {
            self.runtime.draft_config.video_save_directory.trim().to_string()
        } else {
            self.runtime.draft_config.save_directory.trim().to_string()
        };
        if !cur_dir.is_empty() {
            let _ = std::fs::create_dir_all(&cur_dir);
        }

        unsafe {
            if let Ok(dlg) =
                CoCreateInstance::<_, IFileOpenDialog>(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
            {
                if let Ok(opts) = dlg.GetOptions() {
                    let _ = dlg.SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM);
                }
                if !cur_dir.is_empty() {
                    let wcur: Vec<u16> = cur_dir.encode_utf16().chain(std::iter::once(0)).collect();
                    if let Ok(init_item) =
                        SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(wcur.as_ptr()), None)
                    {
                        let _ = dlg.SetFolder(&init_item);
                    }
                }
                if dlg.Show(self.hwnd).is_ok() {
                    if let Ok(item) = dlg.GetResult() {
                        let shell_item: IShellItem = item;
                        if let Ok(pwstr) = shell_item.GetDisplayName(SIGDN_FILESYSPATH) {
                            if let Ok(chosen) = pwstr.to_string() {
                                if for_video {
                                    self.runtime.draft_config.video_save_directory = chosen;
                                } else {
                                    self.runtime.draft_config.save_directory = chosen;
                                }
                            }
                            windows::Win32::System::Com::CoTaskMemFree(Some(
                                pwstr.0 as *const c_void,
                            ));
                        }
                    }
                }
            }
        }

        self.runtime.folder_dialog_open = false;
        self.commit_live_config_change();
    }

    fn pick_custom_border_color(&mut self, for_video: bool) {
        self.runtime.folder_dialog_open = true;
        self.sync_hub_action_availability();

        let cur = if for_video {
            self.runtime.draft_config.video_border_rgb
        } else {
            self.runtime.draft_config.smart_border_rgb
        } & 0x00FF_FFFF;
        let r = (cur >> 16) & 0xFF;
        let g = (cur >> 8) & 0xFF;
        let b = cur & 0xFF;
        let init_colorref = (b << 16) | (g << 8) | r;

        let mut cc = Win32ChooseColorW {
            l_struct_size: size_of::<Win32ChooseColorW>() as u32,
            hwnd_owner: self.hwnd,
            h_instance: HWND::default(),
            rgb_result: init_colorref,
            lp_cust_colors: &mut self.custom_color_palette,
            flags: CC_RGBINIT | CC_FULLOPEN,
            l_cust_data: 0,
            lpfn_hook: 0,
            lp_template_name: PCWSTR::null(),
        };

        let chosen_ok = unsafe { ChooseColorW(&mut cc) != 0 };
        self.runtime.folder_dialog_open = false;

        if chosen_ok {
            let cr = cc.rgb_result & 0xFF;
            let cg = (cc.rgb_result >> 8) & 0xFF;
            let cb = (cc.rgb_result >> 16) & 0xFF;
            let picked = (cr << 16) | (cg << 8) | cb;
            if for_video {
                self.runtime.draft_config.video_border_rgb = picked;
            } else {
                self.runtime.draft_config.smart_border_rgb = picked;
            }
            self.commit_live_config_change();
        } else {
            self.sync_hub_action_availability();
        }
    }

    fn on_update_event(&mut self, status: UpdateStatus) {
        let t = Tr(self.current_ui_lang());
        match status {
            UpdateStatus::Checking => {
                self.runtime.update_busy = true;
                self.status_line_vi = t.upd_sub_checking().to_string();
                self.update_status = status;
                self.sync_hub_action_availability();
            }
            UpdateStatus::Downloading {
                ref version,
                percent,
            } => {
                self.runtime.update_busy = true;
                self.status_line_vi = t.upd_sub_downloading(version, percent);
                self.update_status = status;
                self.sync_hub_action_availability();
            }
            UpdateStatus::UpToDate { ref version } => {
                self.runtime.update_busy = false;
                self.status_line_vi = t.upd_sub_uptodate(version);
                self.update_status = status;
                self.sync_hub_action_availability();
            }
            UpdateStatus::Error { ref message } => {
                self.runtime.update_busy = false;
                self.status_line_vi = message.clone();
                self.update_status = status;
                self.sync_hub_action_availability();
            }
            UpdateStatus::Idle => {
                self.runtime.update_busy = false;
                self.update_status = status;
                self.sync_hub_action_availability();
            }
            UpdateStatus::ReadyToRestart {
                version,
                new_exe_ready,
            } => {
                self.status_line_vi = t.upd_sub_restarting(&version);
                self.update_status = UpdateStatus::ReadyToRestart {
                    version: version.clone(),
                    new_exe_ready: new_exe_ready.clone(),
                };
                self.sync_hub_action_availability();
                match apply_staged_update_and_spawn_new(&new_exe_ready) {
                    Ok(()) => {
                        self.quit_entire_app();
                    }
                    Err(err_msg) => {
                        self.runtime.update_busy = false;
                        self.status_line_vi = err_msg.clone();
                        self.update_status = UpdateStatus::Error { message: err_msg };
                        self.sync_hub_action_availability();
                    }
                }
            }
        }
    }

    fn handle_hotkey_recording_keydown(&mut self, vk: u32) {
        let Some(slot) = self.runtime.recording_slot else {
            return;
        };
        let lang = self.current_ui_lang();
        let t = Tr(lang);

        if vk == VK_ESCAPE.0 as u32 {
            self.runtime.recording_slot = None;
            self.status_line_vi.clear();
            self.sync_hub_action_availability();
            return;
        }
        if vk == VK_DELETE.0 as u32 || vk == VK_BACK.0 as u32 {
            self.runtime
                .draft_config
                .set_hotkey_for_slot(slot, HotkeyBinding::none());
            self.runtime.recording_slot = None;
            self.apply_live_hotkeys_from_draft();
            self.commit_live_config_change();
            self.status_line_vi = t.hk_cleared_for(slot.row_label(lang));
            self.invalidate();
            return;
        }
        if matches!(vk, 0x10..=0x12 | 0x5B | 0x5C | 0xA0..=0xA5) {
            return;
        }

        let mut mods = 0u32;
        unsafe {
            if (GetAsyncKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0 {
                mods |= HK_MOD_CTRL;
            }
            if (GetAsyncKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0 {
                mods |= HK_MOD_ALT;
            }
            if (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0 {
                mods |= HK_MOD_SHIFT;
            }
        }

        if mods == 0 && !(0x70..=0x7B).contains(&vk) {
            self.status_line_vi = t.hk_need_modifier_hint().to_string();
            self.invalidate();
            return;
        }

        self.runtime
            .draft_config
            .set_hotkey_for_slot(slot, HotkeyBinding::new(mods, vk));
        self.runtime.recording_slot = None;
        self.apply_live_hotkeys_from_draft();
        self.commit_live_config_change();
    }

    fn show_tray_context_menu(&mut self) {
        let live_autostart = is_autostart_enabled_in_registry();
        if self.runtime.draft_config.start_with_windows != live_autostart {
            self.runtime.draft_config.start_with_windows = live_autostart;
            self.runtime.saved_config.start_with_windows = live_autostart;
            self.rebuild_control_layout();
            self.invalidate();
        }
        sync_win32_immersive_menu_theme(self.runtime.draft_config.theme_mode);
        let t = Tr(self.current_ui_lang());
        unsafe {
            let Ok(hmenu) = CreatePopupMenu() else {
                return;
            };
            let rec_alive = self
                .active_recorder
                .as_ref()
                .map(|r| r.is_alive())
                .unwrap_or(false);
            let first_label = if rec_alive {
                t.tray_stop_recording()
            } else {
                t.tray_take_screenshot()
            };
            let w_cap: Vec<u16> = format!("{}\0", first_label).encode_utf16().collect();
            let w_hub: Vec<u16> = format!("{}\0", t.tray_settings())
                .encode_utf16()
                .collect();
            let w_auto: Vec<u16> = format!("{}\0", t.tray_start_with_windows())
                .encode_utf16()
                .collect();
            let w_pause: Vec<u16> = format!("{}\0", t.tray_pause_app())
                .encode_utf16()
                .collect();
            let w_quit: Vec<u16> = format!("{}\0", t.tray_quit()).encode_utf16().collect();

            if rec_alive {
                let _ = AppendMenuW(
                    hmenu,
                    MF_STRING,
                    CMD_TRAY_STOP_RECORDING,
                    PCWSTR(w_cap.as_ptr()),
                );
            } else {
                let cap_flags = if self.runtime.app_paused || self.runtime.overlay_active {
                    MF_STRING | MF_GRAYED
                } else {
                    MF_STRING
                };
                let _ = AppendMenuW(hmenu, cap_flags, CMD_TRAY_CAPTURE, PCWSTR(w_cap.as_ptr()));
            }
            let _ = AppendMenuW(hmenu, MF_STRING, CMD_TRAY_SHOW_HUB, PCWSTR(w_hub.as_ptr()));
            let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, None);

            let auto_flag = if live_autostart {
                MF_STRING | MF_CHECKED
            } else {
                MF_STRING | MF_UNCHECKED
            };
            let _ = AppendMenuW(
                hmenu,
                auto_flag,
                CMD_TRAY_TOGGLE_AUTOSTART,
                PCWSTR(w_auto.as_ptr()),
            );

            let mut pause_flag = if self.runtime.app_paused {
                MF_STRING | MF_CHECKED
            } else {
                MF_STRING | MF_UNCHECKED
            };
            if rec_alive {
                pause_flag |= MF_GRAYED;
            }
            let _ = AppendMenuW(
                hmenu,
                pause_flag,
                CMD_TRAY_TOGGLE_PAUSE,
                PCWSTR(w_pause.as_ptr()),
            );

            let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, None);
            let _ = AppendMenuW(hmenu, MF_STRING, CMD_TRAY_EXIT, PCWSTR(w_quit.as_ptr()));

            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let _ = SetForegroundWindow(self.hwnd);
            let _ = TrackPopupMenu(
                hmenu,
                TPM_LEFTALIGN | TPM_BOTTOMALIGN,
                pt.x,
                pt.y,
                0,
                self.hwnd,
                None,
            );
            let _ = DestroyMenu(hmenu);
        }
    }

    fn quit_entire_app(&mut self) {
        if let Some(rec) = self.active_recorder.take() {
            rec.discard_and_close();
        }
        if let Some(ov) = self.active_overlay_hwnd.take() {
            unsafe {
                let _ = PostMessageW(ov, WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        self.remove_tray_icon();
        // Gỡ hook WH_KEYBOARD_LL + hủy RegisterHotKey + phát xung 0 -> 1 trả lại phím gốc cho Windows 11 ngay tức khắc!
        self.hotkey_mgr.take();
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
            let _ = PostMessageW(self.hwnd, WM_APP_QUIT_NOW, WPARAM(0), LPARAM(0));
        }
    }

    fn invalidate(&self) {
        unsafe {
            let _ = InvalidateRect(self.hwnd, None, false);
        }
    }

    unsafe fn paint(&self, hdc_win: HDC) {
        if IsIconic(self.hwnd).as_bool() {
            return;
        }
        let mut cr = RECT::default();
        let _ = GetClientRect(self.hwnd, &mut cr);
        let raw_w = cr.right - cr.left;
        let raw_h = cr.bottom - cr.top;
        if raw_w <= 0 || raw_h <= 0 {
            return;
        }
        let cw = raw_w;
        let ch = raw_h;
        let scale = self.scale();
        let th = self.theme;
        let compact = self.compact_mode;

        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: cw,
                biHeight: -ch,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let Ok(hbm) = CreateDIBSection(hdc_win, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
            return;
        };
        if bits.is_null() {
            let _ = DeleteObject(hbm);
            return;
        }

        let hdc = CreateCompatibleDC(hdc_win);
        let old_bm = SelectObject(hdc, hbm);
        let _ = SetBkMode(hdc, TRANSPARENT);

        let buf = std::slice::from_raw_parts_mut(bits as *mut u8, (cw * ch * 4) as usize);
        let bg_px = [th.window_bg.2, th.window_bg.1, th.window_bg.0, 255u8];
        for px in buf.chunks_exact_mut(4) {
            px.copy_from_slice(&bg_px);
        }

        let sb_w = self.sidebar_width;
        let pane_pad = self.sc(if compact { 18 } else { 24 });
        let pane_left = sb_w + pane_pad;
        let pane_right = cw - pane_pad;
        let vp = self.content_viewport_rect;

        let f_brand = make_fluent_text_font(self.sc(13), FW_SEMIBOLD.0 as i32);
        let f_ver = make_fluent_text_font(self.sc(11), FW_NORMAL.0 as i32);
        let f_h1 =
            make_fluent_text_font(self.sc(if compact { 18 } else { 20 }), FW_SEMIBOLD.0 as i32);
        let f_body = make_fluent_text_font(self.sc(13), FW_NORMAL.0 as i32);
        let f_med = make_fluent_text_font(self.sc(13), FW_SEMIBOLD.0 as i32);
        let f_sub = make_fluent_text_font(self.sc(12), FW_NORMAL.0 as i32);
        let f_icon = make_fluent_icon_font(self.sc(15));
        let f_chev = make_fluent_icon_font(self.sc(10));

        // 1. Vẽ vùng nội dung cuộn bên phải trước, sau đó cắt mặt nạ Header/Footer để không tràn mép
        for card in &self.section_cards {
            let card_rc = card.card_rect;
            if card_rc.bottom < vp.top - self.sc(16) || card_rc.top > vp.bottom + self.sc(16) {
                continue;
            }
            if (card_rc.right - card_rc.left) > 10 && (card_rc.bottom - card_rc.top) > 10 {
                draw_soft_shadow(
                    buf,
                    cw,
                    ch,
                    card_rc,
                    8.0 * scale,
                    10.0 * scale,
                    2.0 * scale,
                    16,
                );
                fill_round_rect_aa(
                    buf,
                    cw,
                    ch,
                    card_rc,
                    8.0 * scale,
                    th.card_bg,
                    Some((1.0, th.card_stroke)),
                );
            }
        }

        if self.active_tab == HubTab::Ocr {
            if let (Some(card), Some((w,h,src))) = (self.section_cards.get(1), ocr_guide()) {
                let r=card.card_rect;
                let (width,height,visible)=guide_layout(self.current_ui_lang(),self.sc(GUIDE_WIDTH_DIP),r.right-r.left-self.sc(24),*w,*h);
                let x0=(r.left+r.right-width)/2;
                let y0=r.top+self.sc(4);
                let render=|source:&[u8],dst:&mut [u8]| {
                    for y in y0.max(vp.top).max(0)..(y0+visible).min(vp.bottom).min(ch) {
                        let left=x0.max(0);
                        let right=(x0+width).min(cw);
                        if right<=left {continue;}
                        let i=((y-y0)*width+left-x0) as usize*4;
                        let j=(y*cw+left) as usize*4;
                        let len=(right-left) as usize*4;
                        dst[j..j+len].copy_from_slice(&source[i..i+len]);
                    }
                };
                if width==*w {
                    render(src,buf);
                } else {
                    use image::imageops::{resize,FilterType};
                    // Scaling channels independently also works for the BGRA backing store.
                    thread_local! { static CACHE: std::cell::RefCell<Option<image::RgbaImage>> = const { std::cell::RefCell::new(None) }; }
                    CACHE.with_borrow_mut(|cache| {
                        if cache.as_ref().is_none_or(|im| im.width()!=width as u32) {
                            if let Some(im)=image::RgbaImage::from_raw(*w as u32,*h as u32,src.clone()){
                                *cache=Some(resize(&im,width as u32,height as u32,FilterType::Lanczos3));
                            }
                        }
                        if let Some(im)=cache { render(im.as_raw(),buf); }
                    });
                }
            }
        }

        for row in &self.sheet_rows {
            if row.show_bottom_divider
                && row.row_rect.bottom >= vp.top
                && row.row_rect.bottom <= vp.bottom
            {
                draw_h_line(
                    buf,
                    cw,
                    ch,
                    row.row_rect.left + self.sc(44),
                    row.row_rect.right - self.sc(16),
                    row.row_rect.bottom,
                    th.divider,
                );
            }
        }

        for tr_rc in &self.seg_track_rects {
            if (tr_rc.right - tr_rc.left) > 10
                && tr_rc.bottom >= vp.top
                && tr_rc.top <= vp.bottom
            {
                fill_round_rect_aa(
                    buf,
                    cw,
                    ch,
                    *tr_rc,
                    6.0 * scale,
                    th.subtle_track,
                    None,
                );
            }
        }

        for (idx, ctrl) in self.controls.iter().enumerate() {
            if !ctrl.in_scroll_pane {
                continue;
            }
            if ctrl.hit_rect.bottom < vp.top - self.sc(8)
                || ctrl.hit_rect.top > vp.bottom + self.sc(8)
            {
                continue;
            }
            let hovered =
                self.open_dropdown.is_none() && self.hovered_idx == Some(idx) && ctrl.gate.enabled;
            self.draw_control_surface(buf, cw, ch, ctrl, hovered, scale);
        }

        let saved_dc = SaveDC(hdc);
        let _ = IntersectClipRect(hdc, sb_w + 1, vp.top, cw, vp.bottom);

        for card in &self.section_cards {
            if !card.title.is_empty()
                && card.title_rect.bottom >= vp.top
                && card.title_rect.top <= vp.bottom
            {
                SelectObject(hdc, f_med);
                SetTextColor(hdc, th.text_primary.to_colorref());
                draw_text(hdc, &card.title, card.title_rect, DT_LEFT);
            }
        }

        for row in &self.sheet_rows {
            let r = row.row_rect;
            if r.bottom < vp.top || r.top > vp.bottom {
                continue;
            }
            let text_right = r.right - self.sc(row.right_reserve_px);

            if row.is_section_header_only {
                SelectObject(hdc, f_icon);
                SetTextColor(hdc, th.text_primary.to_colorref());
                draw_text(
                    hdc,
                    row.icon,
                    RECT {
                        left: r.left + self.sc(14),
                        top: r.top + self.sc(10),
                        right: r.left + self.sc(40),
                        bottom: r.top + self.sc(34),
                    },
                    DT_CENTER,
                );
                SelectObject(hdc, f_body);
                draw_text(
                    hdc,
                    &row.title,
                    RECT {
                        left: r.left + self.sc(44),
                        top: r.top + self.sc(10),
                        right: text_right,
                        bottom: r.top + self.sc(34),
                    },
                    DT_LEFT,
                );
            } else if row.value_subtext.is_empty() {
                SelectObject(hdc, f_icon);
                SetTextColor(hdc, th.text_primary.to_colorref());
                draw_text(
                    hdc,
                    row.icon,
                    RECT {
                        left: r.left + self.sc(14),
                        top: r.top,
                        right: r.left + self.sc(40),
                        bottom: r.bottom,
                    },
                    DT_CENTER,
                );
                SelectObject(hdc, f_body);
                SetTextColor(hdc, th.text_primary.to_colorref());
                draw_text(
                    hdc,
                    &row.title,
                    RECT {
                        left: r.left + self.sc(44),
                        top: r.top,
                        right: text_right,
                        bottom: r.bottom,
                    },
                    DT_LEFT | DT_END_ELLIPSIS,
                );
            } else {
                SelectObject(hdc, f_icon);
                SetTextColor(hdc, th.text_primary.to_colorref());
                draw_text(
                    hdc,
                    row.icon,
                    RECT {
                        left: r.left + self.sc(14),
                        top: r.top,
                        right: r.left + self.sc(40),
                        bottom: r.bottom,
                    },
                    DT_CENTER,
                );
                SelectObject(hdc, f_body);
                SetTextColor(hdc, th.text_primary.to_colorref());
                draw_text(
                    hdc,
                    &row.title,
                    RECT {
                        left: r.left + self.sc(44),
                        top: r.top + self.sc(8),
                        right: text_right,
                        bottom: r.top + self.sc(29),
                    },
                    DT_LEFT,
                );
                SelectObject(hdc, f_sub);
                SetTextColor(hdc, th.text_secondary.to_colorref());
                draw_text(
                    hdc,
                    &row.value_subtext,
                    RECT {
                        left: r.left + self.sc(44),
                        top: r.top + self.sc(29),
                        right: text_right,
                        bottom: r.bottom - self.sc(7),
                    },
                    DT_LEFT | DT_END_ELLIPSIS,
                );
            }
        }

        for ctrl in &self.controls {
            if !ctrl.in_scroll_pane {
                continue;
            }
            if ctrl.hit_rect.bottom < vp.top || ctrl.hit_rect.top > vp.bottom {
                continue;
            }
            self.draw_control_foreground(
                hdc, buf, cw, ch, ctrl, scale, f_body, f_med, f_sub, f_icon, f_chev,
            );
        }

        let _ = RestoreDC(hdc, saved_dc);

        // Mặt nạ chắn sạch phần thẻ & bóng đổ cuộn ra ngoài ranh giới Header / Footer
        let stride = (cw as usize) * 4;
        let mask_x0 = (sb_w + 1).clamp(0, cw) as usize;
        let top_mask_y1 = vp.top.clamp(0, ch) as usize;
        for y in 0..top_mask_y1 {
            let row_off = y * stride;
            for x in mask_x0..(cw as usize) {
                let off = row_off + x * 4;
                buf[off..off + 4].copy_from_slice(&bg_px);
            }
        }
        let bot_mask_y0 = vp.bottom.clamp(0, ch) as usize;
        for y in bot_mask_y0..(ch as usize) {
            let row_off = y * stride;
            for x in mask_x0..(cw as usize) {
                let off = row_off + x * 4;
                buf[off..off + 4].copy_from_slice(&bg_px);
            }
        }

        // Vẽ thanh cuộn dọc mảnh chuẩn WinUI 3 nếu nội dung vượt chiều cao khung phải
        if self.max_scroll_y > 0
            && (self.scrollbar_thumb_rect.bottom - self.scrollbar_thumb_rect.top) > 4
        {
            let thumb_col = if self.dragging_scrollbar {
                th.accent
            } else if th.is_light {
                Rgba::rgba(0, 0, 0, 76)
            } else {
                Rgba::rgba(255, 255, 255, 86)
            };
            let tr = self.scrollbar_thumb_rect;
            let rad = ((tr.right - tr.left) as f32) * 0.5;
            fill_round_rect_aa(buf, cw, ch, tr, rad, thumb_col, None);
        }

        // 2. Vẽ khung cố định: Sidebar trái, Tiêu đề Tab H1 & Footer đáy
        let sb_bg = if th.is_light {
            Rgba::rgb(238, 240, 244)
        } else {
            Rgba::rgb(26, 26, 28)
        };
        fill_round_rect_aa(
            buf,
            cw,
            ch,
            RECT {
                left: 0,
                top: 0,
                right: sb_w,
                bottom: ch,
            },
            0.0,
            sb_bg,
            None,
        );
        draw_v_divider(buf, cw, ch, sb_w, 0, ch, th.divider);

        for (idx, ctrl) in self.controls.iter().enumerate() {
            if ctrl.in_scroll_pane {
                continue;
            }
            let hovered =
                self.open_dropdown.is_none() && self.hovered_idx == Some(idx) && ctrl.gate.enabled;
            self.draw_control_surface(buf, cw, ch, ctrl, hovered, scale);
        }

        let icon_sz = self.sc(28);
        let _ = DrawIconEx(
            hdc,
            self.sc(12),
            self.sc(16),
            self.app_hicon_big,
            icon_sz,
            icon_sz,
            0,
            None,
            DI_NORMAL,
        );
        SelectObject(hdc, f_brand);
        SetTextColor(hdc, th.text_primary.to_colorref());
        draw_text(
            hdc,
            "Win PrintScreen",
            RECT {
                left: self.sc(45),
                top: self.sc(15),
                right: sb_w - self.sc(8),
                bottom: self.sc(32),
            },
            DT_LEFT,
        );
        let lang = self.current_ui_lang();
        SelectObject(hdc, f_ver);
        SetTextColor(hdc, th.text_secondary.to_colorref());
        draw_text(
            hdc,
            concat!("Enhance · v", env!("CARGO_PKG_VERSION")),
            RECT {
                left: self.sc(45),
                top: self.sc(31),
                right: sb_w - self.sc(8),
                bottom: self.sc(46),
            },
            DT_LEFT,
        );

        SelectObject(hdc, f_h1);
        SetTextColor(hdc, th.text_primary.to_colorref());
        draw_text(
            hdc,
            self.active_tab.header_title(lang),
            RECT {
                left: pane_left,
                top: self.sc(if compact { 14 } else { 18 }),
                right: pane_right,
                bottom: self.sc(if compact { 42 } else { 48 }),
            },
            DT_LEFT,
        );

        for ctrl in &self.controls {
            if ctrl.in_scroll_pane {
                continue;
            }
            self.draw_control_foreground(
                hdc, buf, cw, ch, ctrl, scale, f_body, f_med, f_sub, f_icon, f_chev,
            );
        }

        let footer_text_rc = RECT {
            left: pane_left,
            top: ch - self.sc(48),
            right: pane_right - self.sc(292),
            bottom: ch - self.sc(16),
        };
        SelectObject(hdc, f_sub);
        SetTextColor(hdc, th.text_secondary.to_colorref());
        let idle_footer = Tr(lang).footer_autosave_idle();
        let footer_note = if !self.status_line_vi.is_empty() {
            self.status_line_vi.as_str()
        } else {
            idle_footer
        };
        draw_text(hdc, footer_note, footer_text_rc, DT_LEFT | DT_END_ELLIPSIS);

        // Vẽ Menu Dropdown nổi chuẩn WinUI 3 trên cùng nếu đang mở!
        if self.open_dropdown.is_some() && !self.dropdown_items.is_empty() {
            self.draw_open_dropdown_flyout(hdc, buf, cw, ch, scale, f_body, f_med, f_icon);
        } else if let Some(hidx) = self.hovered_idx {
            let hc = &self.controls[hidx];
            if !hc.gate.tooltip.is_empty() {
                self.draw_floating_hub_tooltip(hdc, buf, cw, ch, hc, f_sub, scale);
            }
        }

        let _ = BitBlt(hdc_win, 0, 0, cw, ch, hdc, 0, 0, SRCCOPY);

        SelectObject(hdc, old_bm);
        let _ = DeleteObject(f_chev);
        let _ = DeleteObject(f_icon);
        let _ = DeleteObject(f_sub);
        let _ = DeleteObject(f_med);
        let _ = DeleteObject(f_body);
        let _ = DeleteObject(f_h1);
        let _ = DeleteObject(f_ver);
        let _ = DeleteObject(f_brand);
        let _ = DeleteDC(hdc);
        let _ = DeleteObject(hbm);
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_open_dropdown_flyout(
        &self,
        hdc: HDC,
        buf: &mut [u8],
        cw: i32,
        ch: i32,
        scale: f32,
        f_body: windows::Win32::Graphics::Gdi::HGDIOBJ,
        f_med: windows::Win32::Graphics::Gdi::HGDIOBJ,
        f_icon: windows::Win32::Graphics::Gdi::HGDIOBJ,
    ) {
        let th = self.theme;
        let mr = self.dropdown_popup_rect;
        draw_soft_shadow(buf, cw, ch, mr, 8.0 * scale, 16.0 * scale, 5.0 * scale, 48);
        fill_round_rect_aa(
            buf,
            cw,
            ch,
            mr,
            8.0 * scale,
            th.flyout_bg,
            Some((1.0, th.flyout_stroke)),
        );

        for (idx, it) in self.dropdown_items.iter().enumerate() {
            let is_hov = self.hovered_dropdown_idx == Some(idx);
            if is_hov || it.selected {
                let fill = if is_hov {
                    th.item_hover
                } else if th.is_light {
                    Rgba::rgba(0, 0, 0, 7)
                } else {
                    Rgba::rgba(255, 255, 255, 10)
                };
                fill_round_rect_aa(buf, cw, ch, it.rect, 5.0 * scale, fill, None);
            }
            if it.selected {
                let pill_h = self.sc(16);
                let pill_w = self.sc(3).max(3);
                let cy = (it.rect.top + it.rect.bottom) / 2;
                fill_round_rect_aa(
                    buf,
                    cw,
                    ch,
                    RECT {
                        left: it.rect.left + self.sc(1),
                        top: cy - pill_h / 2,
                        right: it.rect.left + self.sc(1) + pill_w,
                        bottom: cy + pill_h / 2,
                    },
                    1.5 * scale,
                    th.accent_indicator,
                    None,
                );
            }
        }

        for it in &self.dropdown_items {
            SelectObject(hdc, f_icon);
            SetTextColor(hdc, th.text_primary.to_colorref());
            draw_text(
                hdc,
                it.icon,
                RECT {
                    left: it.rect.left + self.sc(8),
                    top: it.rect.top,
                    right: it.rect.left + self.sc(34),
                    bottom: it.rect.bottom,
                },
                DT_CENTER,
            );
            SelectObject(hdc, if it.selected { f_med } else { f_body });
            SetTextColor(hdc, th.text_primary.to_colorref());
            draw_text(
                hdc,
                &it.label,
                RECT {
                    left: it.rect.left + self.sc(38),
                    top: it.rect.top,
                    right: it.rect.right - self.sc(8),
                    bottom: it.rect.bottom,
                },
                DT_LEFT | DT_END_ELLIPSIS,
            );
        }
    }

    unsafe fn draw_floating_hub_tooltip(
        &self,
        hdc: HDC,
        buf: &mut [u8],
        cw: i32,
        ch: i32,
        ctrl: &HubHitControl,
        f_sub: windows::Win32::Graphics::Gdi::HGDIOBJ,
        scale: f32,
    ) {
        let th = self.theme;
        SelectObject(hdc, f_sub);
        let tw = (measure_text_px(hdc, &ctrl.gate.tooltip) + self.sc(20)).min(cw - self.sc(24));
        let th_px = self.sc(26);
        let bcx = (ctrl.hit_rect.left + ctrl.hit_rect.right) / 2;
        let left = (bcx - tw / 2).clamp(self.sc(12), (cw - tw - self.sc(12)).max(self.sc(12)));
        let top = if ctrl.hit_rect.top > th_px + self.sc(12) {
            ctrl.hit_rect.top - th_px - self.sc(6)
        } else {
            (ctrl.hit_rect.bottom + self.sc(6)).min(ch - th_px - self.sc(6))
        };
        let rc = RECT {
            left,
            top,
            right: left + tw,
            bottom: top + th_px,
        };
        draw_soft_shadow(buf, cw, ch, rc, 6.0 * scale, 10.0 * scale, 3.0 * scale, 30);
        fill_round_rect_aa(
            buf,
            cw,
            ch,
            rc,
            6.0 * scale,
            th.flyout_bg,
            Some((1.0, th.flyout_stroke)),
        );
        SetTextColor(hdc, th.text_primary.to_colorref());
        draw_text(
            hdc,
            &ctrl.gate.tooltip,
            RECT {
                left: rc.left + self.sc(8),
                top: rc.top,
                right: rc.right - self.sc(8),
                bottom: rc.bottom,
            },
            DT_CENTER | DT_END_ELLIPSIS,
        );
    }

    fn draw_control_surface(
        &self,
        buf: &mut [u8],
        cw: i32,
        ch: i32,
        ctrl: &HubHitControl,
        hovered: bool,
        scale: f32,
    ) {
        let th = self.theme;
        let r = ctrl.hit_rect;

        match ctrl.visual {
            ControlVisualKind::SidebarNavItem { .. } => {
                if ctrl.selected_or_checked {
                    fill_round_rect_aa(
                        buf,
                        cw,
                        ch,
                        r,
                        6.0 * scale,
                        th.card_bg,
                        Some((1.0, th.card_stroke)),
                    );
                    let ind_h = self.sc(16);
                    let cy = (r.top + r.bottom) / 2;
                    fill_round_rect_aa(
                        buf,
                        cw,
                        ch,
                        RECT {
                            left: r.left + self.sc(2),
                            top: cy - ind_h / 2,
                            right: r.left + self.sc(5),
                            bottom: cy + ind_h / 2,
                        },
                        1.5 * scale,
                        th.accent_indicator,
                        None,
                    );
                } else if hovered {
                    fill_round_rect_aa(buf, cw, ch, r, 6.0 * scale, th.item_hover, None);
                }
            }
            ControlVisualKind::SidebarUpdateBtn
            | ControlVisualKind::SidebarLangBtn
            | ControlVisualKind::SidebarThemeBtn { .. } => {
                let fill = if !ctrl.gate.enabled {
                    th.disabled_bg
                } else if hovered {
                    th.item_hover
                } else {
                    th.card_bg
                };
                fill_round_rect_aa(
                    buf,
                    cw,
                    ch,
                    r,
                    6.0 * scale,
                    fill,
                    Some((1.0, th.card_stroke)),
                );
            }
            ControlVisualKind::SegmentChoiceItem => {
                if ctrl.selected_or_checked {
                    fill_round_rect_aa(
                        buf,
                        cw,
                        ch,
                        r,
                        5.0 * scale,
                        th.card_bg,
                        Some((1.0, th.card_stroke)),
                    );
                    let iw = self.sc(16);
                    let ih = self.sc(3).max(2);
                    let cx = (r.left + r.right) / 2;
                    fill_round_rect_aa(
                        buf,
                        cw,
                        ch,
                        RECT {
                            left: cx - iw / 2,
                            top: r.bottom - ih - 1,
                            right: cx + iw / 2,
                            bottom: r.bottom - 1,
                        },
                        1.5 * scale,
                        th.accent_indicator,
                        None,
                    );
                } else if hovered {
                    fill_round_rect_aa(buf, cw, ch, r, 5.0 * scale, th.item_hover, None);
                }
            }
            ControlVisualKind::DropdownComboBtn { .. }
            | ControlVisualKind::InlineOutlineBtn
            | ControlVisualKind::FooterStandardBtn => {
                let fill = if !ctrl.gate.enabled {
                    th.disabled_bg
                } else if ctrl.gate.highlight_recommended {
                    if hovered {
                        th.accent_hover
                    } else {
                        th.accent
                    }
                } else if hovered || ctrl.selected_or_checked {
                    th.subtle_track
                } else {
                    th.card_bg
                };
                let stroke = if ctrl.gate.highlight_recommended && ctrl.gate.enabled {
                    None
                } else {
                    Some((1.0, th.card_stroke))
                };
                fill_round_rect_aa(buf, cw, ch, r, 5.0 * scale, fill, stroke);
            }
            ControlVisualKind::FooterQuitBtn => {
                let (fill, stroke) = if !ctrl.gate.enabled {
                    (th.disabled_bg, Some((1.0, th.card_stroke)))
                } else if hovered {
                    if th.is_light {
                        (
                            Rgba::rgba(196, 43, 28, 22),
                            Some((1.0, Rgba::rgba(196, 43, 28, 86))),
                        )
                    } else {
                        (
                            Rgba::rgba(255, 99, 92, 34),
                            Some((1.0, Rgba::rgba(255, 118, 110, 96))),
                        )
                    }
                } else {
                    (th.card_bg, Some((1.0, th.card_stroke)))
                };
                fill_round_rect_aa(buf, cw, ch, r, 5.0 * scale, fill, stroke);
            }
            ControlVisualKind::ThemeCardChoice(th_kind) => {
                let fill = if ctrl.selected_or_checked {
                    if th.is_light {
                        Rgba::rgb(244, 249, 255)
                    } else {
                        Rgba::rgb(35, 48, 64)
                    }
                } else if hovered {
                    th.subtle_track
                } else {
                    th.window_bg
                };
                let border = if ctrl.selected_or_checked {
                    (1.8 * scale, th.accent)
                } else {
                    (1.0, th.card_stroke)
                };
                fill_round_rect_aa(buf, cw, ch, r, 7.0 * scale, fill, Some(border));

                let prev_h = self.sc(20);
                let prev_rc = RECT {
                    left: r.left + self.sc(10),
                    top: r.top + self.sc(8),
                    right: r.right - self.sc(10),
                    bottom: r.top + self.sc(8) + prev_h,
                };
                match th_kind {
                    PostCaptureTheme::Win11Fluent => {
                        fill_round_rect_aa(
                            buf,
                            cw,
                            ch,
                            prev_rc,
                            4.0 * scale,
                            th.flyout_bg,
                            Some((1.0, th.card_stroke)),
                        );
                        fill_round_rect_aa(
                            buf,
                            cw,
                            ch,
                            RECT {
                                left: prev_rc.right - self.sc(34),
                                top: prev_rc.top + self.sc(4),
                                right: prev_rc.right - self.sc(5),
                                bottom: prev_rc.bottom - self.sc(4),
                            },
                            3.0 * scale,
                            th.accent,
                            None,
                        );
                    }
                    PostCaptureTheme::MacOs => {
                        fill_round_rect_aa(
                            buf,
                            cw,
                            ch,
                            prev_rc,
                            5.0 * scale,
                            Rgba::rgb(34, 34, 38),
                            None,
                        );
                        fill_round_rect_aa(
                            buf,
                            cw,
                            ch,
                            RECT {
                                left: prev_rc.right - self.sc(32),
                                top: prev_rc.top + self.sc(4),
                                right: prev_rc.right - self.sc(5),
                                bottom: prev_rc.bottom - self.sc(4),
                            },
                            3.0 * scale,
                            Rgba::rgba(255, 255, 255, 62),
                            None,
                        );
                    }
                    PostCaptureTheme::LinuxGnome => {
                        let rad = (prev_h as f32) * 0.5;
                        fill_round_rect_aa(
                            buf,
                            cw,
                            ch,
                            prev_rc,
                            rad,
                            Rgba::rgb(38, 38, 42),
                            None,
                        );
                        let cd = self.sc(12);
                        let cy = (prev_rc.top + prev_rc.bottom) / 2;
                        fill_round_rect_aa(
                            buf,
                            cw,
                            ch,
                            RECT {
                                left: prev_rc.right - self.sc(18),
                                top: cy - cd / 2,
                                right: prev_rc.right - self.sc(18) + cd,
                                bottom: cy + cd / 2,
                            },
                            (cd as f32) * 0.5,
                            Rgba::rgb(53, 132, 228),
                            None,
                        );
                    }
                    PostCaptureTheme::HuaweiHarmony => {
                        let rad = (prev_h as f32) * 0.5;
                        fill_round_rect_aa(
                            buf,
                            cw,
                            ch,
                            prev_rc,
                            rad,
                            Rgba::rgb(252, 252, 255),
                            Some((1.0, Rgba::rgba(10, 89, 247, 70))),
                        );
                        fill_round_rect_aa(
                            buf,
                            cw,
                            ch,
                            RECT {
                                left: prev_rc.right - self.sc(28),
                                top: prev_rc.top + self.sc(4),
                                right: prev_rc.right - self.sc(5),
                                bottom: prev_rc.bottom - self.sc(4),
                            },
                            6.0 * scale,
                            Rgba::rgb(10, 89, 247),
                            None,
                        );
                    }
                }
            }
            ControlVisualKind::ColorSwatchItem { rgb } => {
                let cr = ((rgb >> 16) & 0xFF) as u8;
                let cg = ((rgb >> 8) & 0xFF) as u8;
                let cb = (rgb & 0xFF) as u8;
                let sw_col = Rgba::rgb(cr, cg, cb);
                if ctrl.selected_or_checked {
                    let ring_rc = RECT {
                        left: r.left - self.sc(2),
                        top: r.top - self.sc(2),
                        right: r.right + self.sc(2),
                        bottom: r.bottom + self.sc(2),
                    };
                    let ring_rad = ((ring_rc.bottom - ring_rc.top) as f32) * 0.5;
                    fill_round_rect_aa(
                        buf,
                        cw,
                        ch,
                        ring_rc,
                        ring_rad,
                        Rgba(0, 0, 0, 0),
                        Some((1.8 * scale, th.text_primary)),
                    );
                } else if hovered {
                    let ring_rc = RECT {
                        left: r.left - self.sc(1),
                        top: r.top - self.sc(1),
                        right: r.right + self.sc(1),
                        bottom: r.bottom + self.sc(1),
                    };
                    let ring_rad = ((ring_rc.bottom - ring_rc.top) as f32) * 0.5;
                    fill_round_rect_aa(
                        buf,
                        cw,
                        ch,
                        ring_rc,
                        ring_rad,
                        Rgba(0, 0, 0, 0),
                        Some((1.2 * scale, th.text_secondary)),
                    );
                }
                let inset = if ctrl.selected_or_checked {
                    RECT {
                        left: r.left + self.sc(1),
                        top: r.top + self.sc(1),
                        right: r.right - self.sc(1),
                        bottom: r.bottom - self.sc(1),
                    }
                } else {
                    r
                };
                let inset_rad = ((inset.bottom - inset.top) as f32) * 0.5;
                fill_round_rect_aa(
                    buf,
                    cw,
                    ch,
                    inset,
                    inset_rad,
                    sw_col,
                    Some((1.0, Rgba::rgba(0, 0, 0, 38))),
                );
            }
            ControlVisualKind::FluentSlider { value_pct } => {
                let thumb_r = self.sc(9).max(7);
                let track_l = r.left + thumb_r;
                let track_r = (r.right - thumb_r).max(track_l + 4);
                let cy = (r.top + r.bottom) / 2;
                let th_half = self.sc(2).max(2);
                let track_rc = RECT {
                    left: track_l,
                    top: cy - th_half,
                    right: track_r,
                    bottom: cy + th_half,
                };
                let tr_col = if ctrl.gate.enabled {
                    if th.is_light {
                        Rgba::rgba(0, 0, 0, 42)
                    } else {
                        Rgba::rgba(255, 255, 255, 48)
                    }
                } else {
                    th.disabled_bg
                };
                fill_round_rect_aa(
                    buf,
                    cw,
                    ch,
                    track_rc,
                    th_half as f32,
                    tr_col,
                    None,
                );

                let thumb_x = track_l
                    + (((track_r - track_l) as f32) * ((value_pct.min(100) as f32) / 100.0)).round()
                        as i32;
                if thumb_x > track_l {
                    let fill_col = if ctrl.gate.enabled {
                        th.accent
                    } else {
                        th.text_disabled
                    };
                    fill_round_rect_aa(
                        buf,
                        cw,
                        ch,
                        RECT {
                            left: track_l,
                            top: cy - th_half,
                            right: thumb_x,
                            bottom: cy + th_half,
                        },
                        th_half as f32,
                        fill_col,
                        None,
                    );
                }

                let knob_rc = RECT {
                    left: thumb_x - thumb_r,
                    top: cy - thumb_r,
                    right: thumb_x + thumb_r,
                    bottom: cy + thumb_r,
                };
                if ctrl.gate.enabled {
                    draw_soft_shadow(
                        buf,
                        cw,
                        ch,
                        knob_rc,
                        thumb_r as f32,
                        4.0 * scale,
                        1.0 * scale,
                        28,
                    );
                }
                let knob_bg = if ctrl.gate.enabled {
                    if th.is_light {
                        Rgba::rgb(255, 255, 255)
                    } else {
                        Rgba::rgb(62, 64, 70)
                    }
                } else {
                    th.disabled_bg
                };
                fill_round_rect_aa(
                    buf,
                    cw,
                    ch,
                    knob_rc,
                    thumb_r as f32,
                    knob_bg,
                    Some((1.0, th.card_stroke)),
                );

                let inner_r = if (hovered || ctrl.selected_or_checked) && ctrl.gate.enabled {
                    self.sc(6).max(4)
                } else {
                    self.sc(5).max(3)
                };
                let dot_col = if ctrl.gate.enabled {
                    th.accent
                } else {
                    th.text_disabled
                };
                fill_round_rect_aa(
                    buf,
                    cw,
                    ch,
                    RECT {
                        left: thumb_x - inner_r,
                        top: cy - inner_r,
                        right: thumb_x + inner_r,
                        bottom: cy + inner_r,
                    },
                    inner_r as f32,
                    dot_col,
                    None,
                );
            }
            ControlVisualKind::InlineHyperlink => {
                if hovered && ctrl.gate.enabled {
                    fill_round_rect_aa(buf, cw, ch, r, 5.0 * scale, th.item_hover, None);
                }
            }
            ControlVisualKind::InlineToggleSwitch => {
                let sw_w = self.sc(40);
                let sw_h = self.sc(20);
                let cy = (r.top + r.bottom) / 2;
                let sw_rc = RECT {
                    left: r.right - sw_w,
                    top: cy - sw_h / 2,
                    right: r.right,
                    bottom: cy + sw_h / 2,
                };
                let r_pill = (sw_h as f32) * 0.5;
                if ctrl.selected_or_checked {
                    let fill = if !ctrl.gate.enabled {
                        th.disabled_bg
                    } else if hovered {
                        th.accent_hover
                    } else {
                        th.accent
                    };
                    fill_round_rect_aa(buf, cw, ch, sw_rc, r_pill, fill, None);
                    let kd = self.sc(12);
                    let kx = sw_rc.right - self.sc(4) - kd;
                    let knob_col = if ctrl.gate.enabled {
                        th.text_on_accent
                    } else {
                        th.text_disabled
                    };
                    fill_round_rect_aa(
                        buf,
                        cw,
                        ch,
                        RECT {
                            left: kx,
                            top: cy - kd / 2,
                            right: kx + kd,
                            bottom: cy + kd / 2,
                        },
                        (kd as f32) * 0.5,
                        knob_col,
                        None,
                    );
                } else {
                    let fill = if hovered { th.subtle_track } else { th.card_bg };
                    fill_round_rect_aa(
                        buf,
                        cw,
                        ch,
                        sw_rc,
                        r_pill,
                        fill,
                        Some((1.2 * scale, th.toggle_off_stroke)),
                    );
                    let kd = self.sc(12);
                    let kx = sw_rc.left + self.sc(4);
                    fill_round_rect_aa(
                        buf,
                        cw,
                        ch,
                        RECT {
                            left: kx,
                            top: cy - kd / 2,
                            right: kx + kd,
                            bottom: cy + kd / 2,
                        },
                        (kd as f32) * 0.5,
                        th.toggle_off_stroke,
                        None,
                    );
                }
            }
            ControlVisualKind::InlineRadioChoice => {
                if hovered && ctrl.gate.enabled {
                    fill_round_rect_aa(
                        buf,
                        cw,
                        ch,
                        RECT {
                            left: r.left - self.sc(4),
                            top: r.top,
                            right: r.right + self.sc(8),
                            bottom: r.bottom,
                        },
                        5.0 * scale,
                        th.item_hover,
                        None,
                    );
                }
                let d = self.sc(20);
                let cy = (r.top + r.bottom) / 2;
                let outer_rc = RECT {
                    left: r.right - d,
                    top: cy - d / 2,
                    right: r.right,
                    bottom: cy + d / 2,
                };
                let outer_rad = (d as f32) * 0.5;
                if ctrl.selected_or_checked {
                    let fill = if !ctrl.gate.enabled {
                        th.disabled_bg
                    } else if hovered {
                        th.accent_hover
                    } else {
                        th.accent
                    };
                    fill_round_rect_aa(buf, cw, ch, outer_rc, outer_rad, fill, None);
                    let inner_d = self.sc(8).max(4);
                    let cx = (outer_rc.left + outer_rc.right) / 2;
                    let dot_col = if ctrl.gate.enabled {
                        th.text_on_accent
                    } else {
                        th.text_disabled
                    };
                    fill_round_rect_aa(
                        buf,
                        cw,
                        ch,
                        RECT {
                            left: cx - inner_d / 2,
                            top: cy - inner_d / 2,
                            right: cx - inner_d / 2 + inner_d,
                            bottom: cy - inner_d / 2 + inner_d,
                        },
                        (inner_d as f32) * 0.5,
                        dot_col,
                        None,
                    );
                } else {
                    let fill = if hovered && ctrl.gate.enabled {
                        th.subtle_track
                    } else {
                        th.card_bg
                    };
                    fill_round_rect_aa(
                        buf,
                        cw,
                        ch,
                        outer_rc,
                        outer_rad,
                        fill,
                        Some((1.3 * scale, th.toggle_off_stroke)),
                    );
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_control_foreground(
        &self,
        hdc: HDC,
        _buf: &mut [u8],
        _cw: i32,
        _ch: i32,
        ctrl: &HubHitControl,
        _scale: f32,
        f_body: windows::Win32::Graphics::Gdi::HGDIOBJ,
        f_med: windows::Win32::Graphics::Gdi::HGDIOBJ,
        f_sub: windows::Win32::Graphics::Gdi::HGDIOBJ,
        f_icon: windows::Win32::Graphics::Gdi::HGDIOBJ,
        f_chev: windows::Win32::Graphics::Gdi::HGDIOBJ,
    ) {
        let th = self.theme;
        let r = ctrl.hit_rect;
        let fg = if ctrl.gate.enabled {
            th.text_primary
        } else {
            th.text_disabled
        };

        match ctrl.visual {
            ControlVisualKind::SidebarNavItem { icon } => {
                SelectObject(hdc, f_icon);
                SetTextColor(
                    hdc,
                    if ctrl.selected_or_checked {
                        th.accent
                    } else {
                        fg
                    }
                    .to_colorref(),
                );
                draw_text(
                    hdc,
                    icon,
                    RECT {
                        left: r.left + self.sc(10),
                        top: r.top,
                        right: r.left + self.sc(34),
                        bottom: r.bottom,
                    },
                    DT_CENTER,
                );
                SelectObject(
                    hdc,
                    if ctrl.selected_or_checked {
                        f_med
                    } else {
                        f_body
                    },
                );
                SetTextColor(hdc, fg.to_colorref());
                draw_text(
                    hdc,
                    &ctrl.label,
                    RECT {
                        left: r.left + self.sc(36),
                        top: r.top,
                        right: r.right - self.sc(6),
                        bottom: r.bottom,
                    },
                    DT_LEFT,
                );
            }
            ControlVisualKind::SidebarUpdateBtn => {
                let col = if ctrl.gate.enabled {
                    th.text_primary
                } else {
                    th.text_disabled
                };
                SelectObject(hdc, f_med);
                SetTextColor(hdc, col.to_colorref());
                draw_text(
                    hdc,
                    &ctrl.label,
                    RECT {
                        left: r.left + self.sc(4),
                        top: r.top,
                        right: r.right - self.sc(4),
                        bottom: r.bottom,
                    },
                    DT_CENTER | DT_END_ELLIPSIS,
                );
            }
            ControlVisualKind::SidebarLangBtn => {
                let col = if ctrl.gate.enabled {
                    th.text_primary
                } else {
                    th.text_disabled
                };
                SelectObject(hdc, f_med);
                SetTextColor(hdc, col.to_colorref());
                draw_text(hdc, &ctrl.label, r, DT_CENTER);
            }
            ControlVisualKind::SidebarThemeBtn { icon } => {
                let col = if ctrl.gate.enabled {
                    th.text_primary
                } else {
                    th.text_disabled
                };
                SelectObject(hdc, f_icon);
                SetTextColor(hdc, col.to_colorref());
                draw_text(hdc, icon, r, DT_CENTER);
            }
            ControlVisualKind::SegmentChoiceItem => {
                SelectObject(
                    hdc,
                    if ctrl.selected_or_checked {
                        f_med
                    } else {
                        f_sub
                    },
                );
                SetTextColor(
                    hdc,
                    if ctrl.selected_or_checked {
                        fg
                    } else {
                        th.text_secondary
                    }
                    .to_colorref(),
                );
                draw_text(
                    hdc,
                    &ctrl.label,
                    RECT {
                        left: r.left,
                        top: r.top,
                        right: r.right,
                        bottom: r.bottom - self.sc(3),
                    },
                    DT_CENTER,
                );
            }
            ControlVisualKind::DropdownComboBtn { icon } => {
                let icon_box = RECT {
                    left: r.left + self.sc(8),
                    top: r.top,
                    right: r.left + self.sc(30),
                    bottom: r.bottom,
                };
                SelectObject(hdc, f_icon);
                SetTextColor(hdc, fg.to_colorref());
                draw_text(hdc, icon, icon_box, DT_CENTER);
                SelectObject(hdc, f_body);
                SetTextColor(hdc, fg.to_colorref());
                draw_text(
                    hdc,
                    &ctrl.label,
                    RECT {
                        left: r.left + self.sc(32),
                        top: r.top,
                        right: r.right - self.sc(20),
                        bottom: r.bottom,
                    },
                    DT_LEFT | DT_END_ELLIPSIS,
                );
                SelectObject(hdc, f_chev);
                draw_text(
                    hdc,
                    "\u{E70D}",
                    RECT {
                        left: r.right - self.sc(20),
                        top: r.top + self.sc(1),
                        right: r.right - self.sc(5),
                        bottom: r.bottom,
                    },
                    DT_CENTER,
                );
            }
            ControlVisualKind::ThemeCardChoice(_) => {
                SelectObject(hdc, f_med);
                SetTextColor(hdc, fg.to_colorref());
                draw_text(
                    hdc,
                    &ctrl.label,
                    RECT {
                        left: r.left + self.sc(6),
                        top: r.top + self.sc(32),
                        right: r.right - self.sc(6),
                        bottom: r.bottom - self.sc(4),
                    },
                    DT_CENTER | DT_END_ELLIPSIS,
                );
            }
            ControlVisualKind::ColorSwatchItem { .. }
            | ControlVisualKind::InlineToggleSwitch
            | ControlVisualKind::InlineRadioChoice => {}
            ControlVisualKind::FluentSlider { .. } => {
                SelectObject(hdc, f_sub);
                let lbl_col = if ctrl.gate.enabled {
                    th.text_secondary
                } else {
                    th.text_disabled
                };
                SetTextColor(hdc, lbl_col.to_colorref());
                draw_text(
                    hdc,
                    &ctrl.label,
                    RECT {
                        left: r.left - self.sc(52),
                        top: r.top,
                        right: r.left - self.sc(8),
                        bottom: r.bottom,
                    },
                    windows::Win32::Graphics::Gdi::DT_RIGHT,
                );
            }
            ControlVisualKind::InlineHyperlink => {
                SelectObject(hdc, f_body);
                let link_col = if !ctrl.gate.enabled {
                    th.text_disabled
                } else if th.is_light {
                    Rgba::rgb(0, 103, 192)
                } else {
                    Rgba::rgb(96, 205, 255)
                };
                SetTextColor(hdc, link_col.to_colorref());
                draw_text(hdc, &ctrl.label, r, DT_CENTER);
                let tw = measure_text_px(hdc, &ctrl.label).min(r.right - r.left - self.sc(6));
                if tw > 4 {
                    let cx = (r.left + r.right) / 2;
                    let uy = r.bottom - self.sc(5);
                    let line_alpha = if self.hovered_idx.map(|i| self.controls[i].id) == Some(ctrl.id)
                    {
                        235
                    } else {
                        120
                    };
                    draw_h_line(
                        _buf,
                        _cw,
                        _ch,
                        cx - tw / 2,
                        cx + tw / 2,
                        uy,
                        Rgba::rgba(link_col.0, link_col.1, link_col.2, line_alpha),
                    );
                }
            }
            ControlVisualKind::FooterQuitBtn => {
                let hovered = self.hovered_idx.map(|i| self.controls[i].id) == Some(ctrl.id);
                let btn_fg = if !ctrl.gate.enabled {
                    th.text_disabled
                } else if hovered {
                    if th.is_light {
                        Rgba::rgb(178, 34, 24)
                    } else {
                        Rgba::rgb(255, 138, 132)
                    }
                } else {
                    fg
                };
                SelectObject(hdc, f_icon);
                SetTextColor(hdc, btn_fg.to_colorref());
                draw_text(
                    hdc,
                    "\u{E7E8}",
                    RECT {
                        left: r.left + self.sc(8),
                        top: r.top,
                        right: r.left + self.sc(26),
                        bottom: r.bottom,
                    },
                    DT_CENTER,
                );
                SelectObject(hdc, f_body);
                draw_text(
                    hdc,
                    &ctrl.label,
                    RECT {
                        left: r.left + self.sc(26),
                        top: r.top,
                        right: r.right - self.sc(8),
                        bottom: r.bottom,
                    },
                    DT_CENTER | DT_END_ELLIPSIS,
                );
            }
            ControlVisualKind::InlineOutlineBtn | ControlVisualKind::FooterStandardBtn => {
                SelectObject(hdc, f_body);
                let unassigned = Tr(self.current_ui_lang()).hk_unassigned();
                let btn_fg = if ctrl.gate.highlight_recommended && ctrl.gate.enabled {
                    th.text_on_accent
                } else if ctrl.label == unassigned && ctrl.gate.enabled {
                    th.text_secondary
                } else {
                    fg
                };
                SetTextColor(hdc, btn_fg.to_colorref());
                draw_text(hdc, &ctrl.label, r, DT_CENTER);
            }
        }
    }
}

fn pt_in_rc(x: i32, y: i32, r: &RECT) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

unsafe extern "system" fn hub_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_CREATE {
        let cs = &*(lparam.0 as *const CREATESTRUCTW);
        let ptr = cs.lpCreateParams as *mut HubAppController;
        if !ptr.is_null() {
            (*ptr).hwnd = hwnd;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, ptr as isize);
        }
        return LRESULT(0);
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HubAppController;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    if msg == WM_APP_QUIT_NOW {
        let _ = DestroyWindow(hwnd);
        return LRESULT(0);
    }
    if msg == WM_DESTROY {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        let mut boxed = Box::from_raw(ptr);
        boxed.remove_tray_icon();
        boxed.hotkey_mgr.take();
        PostQuitMessage(0);
        return LRESULT(0);
    }
    let app = &mut *ptr;

    if app.taskbar_created_msg != 0 && msg == app.taskbar_created_msg {
        app.ensure_tray_icon(true);
        return LRESULT(0);
    }

    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_SIZE => {
            if (wparam.0 as u32) != SIZE_MINIMIZED {
                app.open_dropdown = None;
                app.hovered_dropdown_idx = None;
                app.hovered_idx = None;
                app.rebuild_control_layout();
                app.invalidate();
            }
            LRESULT(0)
        }
        WM_SETTINGCHANGE => {
            app.refresh_theme_and_chrome();
            app.sync_hub_action_availability();
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let suggested = &*(lparam.0 as *const RECT);
            let hmon = MonitorFromPoint(
                POINT {
                    x: (suggested.left + suggested.right) / 2,
                    y: (suggested.top + suggested.bottom) / 2,
                },
                MONITOR_DEFAULTTONEAREST,
            );
            let mut mi = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(hmon, &mut mi).as_bool() {
                let base_style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
                app.fit_window_to_monitor(
                    mi.rcWork.left,
                    mi.rcWork.top,
                    mi.rcWork.right - mi.rcWork.left,
                    mi.rcWork.bottom - mi.rcWork.top,
                    base_style,
                    false,
                );
            } else {
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    Default::default(),
                );
            }
            app.rebuild_control_layout();
            app.invalidate();
            LRESULT(0)
        }
        WM_SETCURSOR => {
            let cur = if app.open_dropdown.is_some() && app.hovered_dropdown_idx.is_some() {
                IDC_HAND
            } else if let Some(idx) = app.hovered_idx {
                if app.controls[idx].gate.enabled {
                    IDC_HAND
                } else {
                    IDC_NO
                }
            } else {
                IDC_ARROW
            };
            if let Ok(hc) = LoadCursorW(None, cur) {
                SetCursor(hc);
            }
            LRESULT(1)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            app.paint(hdc);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if !app.tracking_mouse {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                app.tracking_mouse = true;
            }
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;

            if app.dragging_scrollbar {
                let tr = app.scrollbar_track_rect;
                let thumb_h = (app.scrollbar_thumb_rect.bottom - app.scrollbar_thumb_rect.top).max(1);
                let travel = ((tr.bottom - tr.top) - thumb_h).max(1);
                let new_thumb_top = (y - app.scrollbar_grab_dy).clamp(tr.top, tr.bottom - thumb_h);
                let ratio = ((new_thumb_top - tr.top) as f32) / (travel as f32);
                let next_scroll = ((ratio * (app.max_scroll_y as f32)).round() as i32)
                    .clamp(0, app.max_scroll_y);
                if next_scroll != app.scroll_y {
                    app.scroll_y = next_scroll;
                    app.rebuild_control_layout();
                    app.invalidate();
                }
                return LRESULT(0);
            }

            if app.dragging_glow_slider {
                app.update_glow_slider_from_x(x);
                return LRESULT(0);
            }

            if app.open_dropdown.is_some() {
                let new_dd = app
                    .dropdown_items
                    .iter()
                    .position(|it| pt_in_rc(x, y, &it.rect));
                if new_dd != app.hovered_dropdown_idx {
                    app.hovered_dropdown_idx = new_dd;
                    app.invalidate();
                }
                return LRESULT(0);
            }

            let vp = app.content_viewport_rect;
            let new_hov = app.controls.iter().position(|c| {
                pt_in_rc(x, y, &c.hit_rect) && (!c.in_scroll_pane || pt_in_rc(x, y, &vp))
            });
            if new_hov != app.hovered_idx {
                app.hovered_idx = new_hov;
                app.invalidate();
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            app.tracking_mouse = false;
            if app.hovered_idx.is_some() || app.hovered_dropdown_idx.is_some() {
                app.hovered_idx = None;
                app.hovered_dropdown_idx = None;
                app.invalidate();
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            app.dragging_glow_slider = false;
            app.dragging_scrollbar = false;

            if app.open_dropdown.is_some() {
                if let Some(didx) = app
                    .dropdown_items
                    .iter()
                    .position(|it| pt_in_rc(x, y, &it.rect))
                {
                    let chosen = app.dropdown_items[didx].clone();
                    app.open_dropdown = None;
                    app.hovered_dropdown_idx = None;
                    if let Some(m) = chosen.snip_mode {
                        app.runtime.draft_config.default_snip_mode = m;
                        app.commit_live_config_change();
                    } else if let Some(sf) = chosen.save_format {
                        app.runtime.draft_config.save_name_format = sf;
                        app.commit_live_config_change();
                    } else if let Some(vsf) = chosen.video_save_format {
                        app.runtime.draft_config.video_save_name_format = vsf;
                        app.commit_live_config_change();
                    } else if let Some(tm) = chosen.theme_mode {
                        app.runtime.draft_config.theme_mode = tm;
                        app.commit_live_config_change();
                    } else if let Some(lg) = chosen.app_lang {
                        app.runtime.draft_config.language = lg;
                        app.status_line_vi.clear();
                        app.commit_live_config_change();
                    }
                    return LRESULT(0);
                }

                // Nếu nhấp ra ngoài menu Dropdown: đóng menu (và nếu không nhấp vào đúng nút mở menu thì dừng tại đây)
                let clicked_anchor = pt_in_rc(x, y, &app.dropdown_anchor_rect);
                app.open_dropdown = None;
                app.hovered_dropdown_idx = None;
                app.rebuild_control_layout();
                app.invalidate();
                if clicked_anchor {
                    return LRESULT(0);
                }
            }

            if app.max_scroll_y > 0 {
                let mut sb_hit = app.scrollbar_track_rect;
                sb_hit.left -= app.sc(4);
                sb_hit.right += app.sc(3);
                if pt_in_rc(x, y, &sb_hit) {
                    if pt_in_rc(x, y, &app.scrollbar_thumb_rect) {
                        app.scrollbar_grab_dy = y - app.scrollbar_thumb_rect.top;
                    } else {
                        let thumb_h =
                            (app.scrollbar_thumb_rect.bottom - app.scrollbar_thumb_rect.top).max(1);
                        app.scrollbar_grab_dy = thumb_h / 2;
                        let tr = app.scrollbar_track_rect;
                        let travel = ((tr.bottom - tr.top) - thumb_h).max(1);
                        let new_thumb_top =
                            (y - app.scrollbar_grab_dy).clamp(tr.top, tr.bottom - thumb_h);
                        let ratio = ((new_thumb_top - tr.top) as f32) / (travel as f32);
                        app.scroll_y = ((ratio * (app.max_scroll_y as f32)).round() as i32)
                            .clamp(0, app.max_scroll_y);
                        app.rebuild_control_layout();
                    }
                    app.dragging_scrollbar = true;
                    SetCapture(hwnd);
                    app.invalidate();
                    return LRESULT(0);
                }
            }

            let vp = app.content_viewport_rect;
            if let Some(idx) = app.controls.iter().position(|c| {
                pt_in_rc(x, y, &c.hit_rect) && (!c.in_scroll_pane || pt_in_rc(x, y, &vp))
            }) {
                let ctrl = app.controls[idx].clone();
                if ctrl.gate.enabled {
                    if ctrl.id == HubControlId::SliderSmartGlowSize {
                        app.open_dropdown = None;
                        app.dragging_glow_slider = true;
                        SetCapture(hwnd);
                        app.update_glow_slider_from_x(x);
                        app.rebuild_control_layout();
                        app.invalidate();
                    } else {
                        app.on_control_clicked(ctrl.id);
                    }
                } else {
                    app.invalidate();
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if app.dragging_scrollbar {
                app.dragging_scrollbar = false;
                let _ = ReleaseCapture();
                app.invalidate();
            }
            if app.dragging_glow_slider {
                let x = (lparam.0 & 0xFFFF) as i16 as i32;
                app.update_glow_slider_from_x(x);
                app.dragging_glow_slider = false;
                let _ = ReleaseCapture();
                app.commit_live_config_change();
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as i16 as i32;
            if app.open_dropdown.is_some() {
                app.open_dropdown = None;
                app.hovered_dropdown_idx = None;
            }
            if app.max_scroll_y > 0 && delta != 0 {
                let step = app.sc(54);
                let next_scroll =
                    (app.scroll_y - (delta * step) / 120).clamp(0, app.max_scroll_y);
                if next_scroll != app.scroll_y {
                    app.scroll_y = next_scroll;
                    app.rebuild_control_layout();
                    let mut pt = POINT::default();
                    let _ = GetCursorPos(&mut pt);
                    let _ = windows::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut pt);
                    let vp = app.content_viewport_rect;
                    app.hovered_idx = app.controls.iter().position(|c| {
                        pt_in_rc(pt.x, pt.y, &c.hit_rect)
                            && (!c.in_scroll_pane || pt_in_rc(pt.x, pt.y, &vp))
                    });
                    app.invalidate();
                }
            } else {
                app.rebuild_control_layout();
                app.invalidate();
            }
            LRESULT(0)
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            if app.runtime.recording_slot.is_some() {
                app.handle_hotkey_recording_keydown(wparam.0 as u32);
                return LRESULT(0);
            }
            if wparam.0 as u32 == VK_ESCAPE.0 as u32 && app.open_dropdown.is_some() {
                app.open_dropdown = None;
                app.hovered_dropdown_idx = None;
                app.rebuild_control_layout();
                app.invalidate();
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_APP_TRIGGER_CAPTURE => {
            let override_slot = CaptureHotkeySlot::from_trigger_wparam(wparam.0);
            app.trigger_capture(override_slot);
            LRESULT(0)
        }
        WM_APP_SHOW_HUB => {
            app.show_and_focus_hub();
            LRESULT(0)
        }
        WM_COPYDATA => {
            if lparam.0 != 0 {
                let cds = &*(lparam.0 as *const COPYDATASTRUCT);
                if cds.dwData == crate::win_integration::COPYDATA_TOAST_OPEN_FILE
                    && !cds.lpData.is_null()
                    && cds.cbData > 0
                    && cds.cbData <= 16_384
                {
                    let bytes =
                        std::slice::from_raw_parts(cds.lpData as *const u8, cds.cbData as usize);
                    if let Ok(path_s) = std::str::from_utf8(bytes) {
                        let target_p = std::path::PathBuf::from(path_s.trim());
                        let _ = std::thread::Builder::new()
                            .name("wpe-toast-ipc-open".to_string())
                            .spawn(move || {
                                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                                let _ = crate::win_integration::launch_media_in_post_editor(&target_p);
                                std::thread::sleep(std::time::Duration::from_millis(320));
                                HotkeyManager::request_hook_refresh();
                                CoUninitialize();
                            });
                        return LRESULT(1);
                    }
                }
            }
            LRESULT(0)
        }
        WM_APP_OVERLAY_FINISHED => {
            let report = if lparam.0 != 0 {
                Some(*Box::from_raw(lparam.0 as *mut OverlayFinishReport))
            } else {
                None
            };
            app.on_overlay_finished(report);
            LRESULT(0)
        }
        WM_APP_RECORDER_FINISHED => {
            let report = if lparam.0 != 0 {
                Some(*Box::from_raw(lparam.0 as *mut RecorderFinishReport))
            } else {
                None
            };
            app.on_recorder_finished(report);
            LRESULT(0)
        }
        WM_APP_UPDATE_STATE => {
            if lparam.0 != 0 {
                let payload = *Box::from_raw(lparam.0 as *mut UpdateEventPayload);
                app.on_update_event(payload.status);
            }
            LRESULT(0)
        }
        WM_APP_TRAY_ICON => {
            let ev = (lparam.0 & 0xFFFF) as u32;
            if ev == WM_LBUTTONUP {
                let now = now_ms();
                if now.saturating_sub(app.last_tray_click_ms) >= 250 {
                    app.last_tray_click_ms = now;
                    app.show_and_focus_hub();
                }
            } else if ev == WM_RBUTTONUP {
                app.show_tray_context_menu();
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            let cmd = wparam.0 & 0xFFFF;
            match cmd {
                CMD_TRAY_CAPTURE => app.trigger_capture(None),
                CMD_TRAY_STOP_RECORDING => {
                    if let Some(ref rec) = app.active_recorder {
                        rec.stop_and_save();
                    }
                }
                CMD_TRAY_SHOW_HUB => app.show_and_focus_hub(),
                CMD_TRAY_TOGGLE_AUTOSTART => {
                    let t = Tr(app.current_ui_lang());
                    let next_auto = !is_autostart_enabled_in_registry();
                    if sync_autostart_registry(next_auto).is_ok() {
                        app.runtime.draft_config.start_with_windows = next_auto;
                        app.runtime.saved_config.start_with_windows = next_auto;
                        let _ = save_config(&app.runtime.saved_config);
                        app.status_line_vi = if next_auto {
                            t.status_autostart_on()
                        } else {
                            t.status_autostart_off()
                        }
                        .to_string();
                        app.sync_hub_action_availability();
                    }
                }
                CMD_TRAY_TOGGLE_PAUSE => {
                    let t = Tr(app.current_ui_lang());
                    app.runtime.app_paused = !app.runtime.app_paused;
                    if app.runtime.app_paused {
                        app.runtime.recording_slot = None;
                    }
                    HotkeyManager::set_paused(app.runtime.app_paused);
                    app.status_line_vi = if app.runtime.app_paused {
                        t.status_paused_restored_win()
                    } else {
                        t.status_resumed_active()
                    }
                    .to_string();
                    app.sync_hub_action_availability();
                }
                CMD_TRAY_EXIT => app.quit_entire_app(),
                _ => {}
            }
            LRESULT(0)
        }
        WM_QUERYENDSESSION => LRESULT(1),
        WM_ENDSESSION => {
            if wparam.0 != 0 {
                app.remove_tray_icon();
                app.hotkey_mgr.take();
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            app.open_dropdown = None;
            app.runtime.recording_slot = None;
            app.sync_hub_action_availability();
            if app.runtime.draft_config.close_to_tray {
                let _ = ShowWindow(hwnd, SW_HIDE);
            } else {
                app.quit_entire_app();
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn apply_win11_window_chrome(hwnd: HWND, is_light: bool) {
    let dark: i32 = if is_light { 0 } else { 1 };
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
        &dark as *const i32 as *const c_void,
        size_of::<i32>() as u32,
    );
    let corner = DWMWCP_ROUND.0;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_WINDOW_CORNER_PREFERENCE,
        &corner as *const i32 as *const c_void,
        size_of::<i32>() as u32,
    );
    // Cố định màu thanh tiêu đề Windows 11 (`DWMWA_CAPTION_COLOR = 35`, `DWMWA_TEXT_COLOR = 36`)
    // để kể cả khi cửa sổ mất tiêu điểm lúc đang mở Lớp phủ chụp, thanh tiêu đề vẫn giữ màu Sáng / Tối chuẩn!
    let caption_col: u32 = if is_light { 0x00F3F3F3 } else { 0x00202020 };
    let text_col: u32 = if is_light { 0x001A1A1A } else { 0x00F5F5F7 };
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWINDOWATTRIBUTE(35),
        &caption_col as *const u32 as *const c_void,
        size_of::<u32>() as u32,
    );
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWINDOWATTRIBUTE(36),
        &text_col as *const u32 as *const c_void,
        size_of::<u32>() as u32,
    );
}

unsafe fn draw_text(
    hdc: HDC,
    text: &str,
    mut rc: RECT,
    extra_flags: windows::Win32::Graphics::Gdi::DRAW_TEXT_FORMAT,
) {
    let mut wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    DrawTextW(
        hdc,
        &mut wide,
        &mut rc,
        DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | extra_flags,
    );
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[test]
fn ocr_guide_has_expected_dimensions() {
    let (w,h,data)=ocr_guide().unwrap();
    assert_eq!((*w,*h),(775,225));
    assert_eq!(data.len(),775*225*4);
    assert_eq!(guide_size(880,900,*w,*h),(775,225));
    assert_eq!(guide_size(660,810,*w,*h),(660,192));
    assert_eq!(guide_size(440,360,*w,*h),(360,105));
    assert_eq!(guide_layout(UiLang::Vi,660,810,*w,*h),(660,192,192));
    assert_eq!(guide_layout(UiLang::En,660,810,*w,*h),(660,192,136));
}

type GuidePixels = (i32,i32,Vec<u8>);
fn ocr_guide() -> Option<&'static GuidePixels> {
    static GUIDE:std::sync::OnceLock<Option<GuidePixels>>=std::sync::OnceLock::new();
    GUIDE.get_or_init(||{
        let mut decoder=png::Decoder::new(&include_bytes!("../assets/ocr-guide.png")[..]);
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader=decoder.read_info().ok()?;
        let mut data=vec![0;reader.output_buffer_size()];
        let info=reader.next_frame(&mut data).ok()?;
        if info.color_type.samples()<3{return None}
        let pixels=data[..info.buffer_size()].chunks_exact(info.color_type.samples())
            .flat_map(|p|[p[2],p[1],p[0],255]).collect();
        Some((info.width as i32,info.height as i32,pixels))
    }).as_ref()
}

const GUIDE_WIDTH_DIP: i32 = 440;

fn guide_layout(lang: UiLang, target: i32, available: i32, w: i32, h: i32) -> (i32,i32,i32) {
    let (width,height) = guide_size(target,available,w,h);
    // The Vietnamese caption starts below row 160. Clip only the viewport,
    // so both languages can share the same cached, aspect-correct image.
    let visible = if lang == UiLang::En { height * 160 / h } else { height };
    (width,height,visible)
}

fn guide_size(target:i32, available:i32, w:i32,h:i32)->(i32,i32){
    let width=target.min(available).clamp(1,w);
    (width,((width*h+w/2)/w).max(1))
}
