use std::collections::HashSet;
use std::mem::size_of;
use windows::Win32::Foundation::{BOOL, COLORREF, HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
    DWMWA_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, CreateRectRgn, DeleteObject, EnumDisplayMonitors, GetMonitorInfoW,
    GetWindowRgn, MonitorFromWindow, PtInRegion, HDC, HMONITOR, MONITORINFO,
    MONITOR_DEFAULTTONEAREST, RGN_ERROR,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, EnumWindows, GetClassNameW, GetClientRect, GetLayeredWindowAttributes,
    GetSystemMetrics, GetWindowLongW, GetWindowRect, GetWindowTextW, IsIconic, IsWindowVisible,
    IsZoomed, GWL_EXSTYLE, GWL_STYLE, LAYERED_WINDOW_ATTRIBUTES_FLAGS, LWA_ALPHA,
    SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, WS_CAPTION, WS_DISABLED, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_THICKFRAME,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapLayerKind {
    ChildRegion,
    ClientArea,
    WindowFrame,
    MonitorFull,
}

#[allow(dead_code)]
impl SnapLayerKind {
    pub fn label_vi(&self) -> &'static str {
        match self {
            SnapLayerKind::ChildRegion => "Khung con",
            SnapLayerKind::ClientArea => "Lòng cửa sổ",
            SnapLayerKind::WindowFrame => "Cửa sổ",
            SnapLayerKind::MonitorFull => "Màn hình",
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct SnapCandidate {
    pub hwnd: isize,
    pub rect: RECT,
    pub title: String,
    pub kind: SnapLayerKind,
    /// Thứ bậc cửa sổ cấp cao nhất theo Z-order (0 là cửa sổ nằm trên cùng).
    /// Bảo đảm không bao giờ bắt xuyên qua cửa sổ phía trên xuống cửa sổ chìm bên dưới!
    pub top_window_z: usize,
    pub dpi_scale: f32,
    pub corner_radius_px: f32,
}

impl SnapCandidate {
    pub fn width(&self) -> i32 {
        (self.rect.right - self.rect.left).max(0)
    }

    pub fn height(&self) -> i32 {
        (self.rect.bottom - self.rect.top).max(0)
    }

    pub fn contains_screen_pt(&self, x: i32, y: i32) -> bool {
        if x < self.rect.left || x >= self.rect.right || y < self.rect.top || y >= self.rect.bottom {
            return false;
        }
        // Nếu cửa sổ có cắt vùng hình học đặc biệt (`SetWindowRgn`), kiểm tra điểm thực sự nằm trong vùng hiển thị
        if self.hwnd != 0 && self.kind == SnapLayerKind::WindowFrame {
            unsafe {
                let hrgn = CreateRectRgn(0, 0, 0, 0);
                if !hrgn.is_invalid() {
                    let rgn_type = GetWindowRgn(HWND(self.hwnd as *mut _), hrgn);
                    let inside = if rgn_type != RGN_ERROR && rgn_type.0 != 0 {
                        // Tọa độ của WindowRgn tính từ góc trên-trái của GetWindowRect gốc
                        let mut raw_wr = RECT::default();
                        if GetWindowRect(HWND(self.hwnd as *mut _), &mut raw_wr).is_ok() {
                            PtInRegion(hrgn, x - raw_wr.left, y - raw_wr.top).as_bool()
                        } else {
                            true
                        }
                    } else {
                        true
                    };
                    let _ = DeleteObject(hrgn);
                    if !inside {
                        return false;
                    }
                }
            }
        }
        true
    }
}

struct EnumCtx {
    ignore_hwnds: HashSet<isize>,
    candidates: Vec<SnapCandidate>,
    current_z: usize,
    vw: i32,
    vh: i32,
}

/// Danh sách các lớp cửa sổ hệ thống / lớp phủ vô hình trên Windows 10/11 cần loại bỏ (chuẩn ShareX & Snagit).
const IGNORE_CLASSES: &[&str] = &[
    "Progman",
    "WorkerW",
    "CEF-OSC-WIDGET",
    "Windows.UI.Core.CoreWindow",
    "XamlExplorerHostIslandWindow",
    "Shell_InputSwitchTopLevelWindow",
    "DummyDWMListenerWindow",
    "EdgeUiInputTopWndClass",
    "EdgeUiInputWndClass",
    "ApplicationManager_DesktopShellWindow",
    "ForegroundStaging",
    "MSCTFIME UI",
    "IME",
    "NarratorHelperWindow",
    "ShadowWindow",
    "SysShadow",
    "PitroyWpeBootFeedbackClear",
    "PitroySmartSnipOverlayWnd",
];

/// Quét toàn bộ cửa sổ đang hiển thị thực tế theo đúng thứ tự Z-order (từ trên xuống dưới) chuẩn ShareX / Snagit.
pub fn enumerate_snap_candidates(exclude_hwnds: &[HWND]) -> Vec<SnapCandidate> {
    let vw = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1) };
    let vh = unsafe { GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1) };

    let mut ctx = EnumCtx {
        ignore_hwnds: exclude_hwnds.iter().map(|h| h.0 as isize).collect(),
        candidates: Vec::with_capacity(128),
        current_z: 0,
        vw,
        vh,
    };

    unsafe {
        let _ = EnumWindows(
            Some(enum_top_window_proc),
            LPARAM(&mut ctx as *mut EnumCtx as isize),
        );

        // Bổ sung các màn hình vật lý ở cuối danh sách (tầng rộng nhất khi lăn con lăn chuột)
        let mut monitors: Vec<RECT> = Vec::new();
        let _ = EnumDisplayMonitors(
            HDC::default(),
            None,
            Some(enum_monitor_proc),
            LPARAM(&mut monitors as *mut Vec<RECT> as isize),
        );
        for (idx, mrect) in monitors.into_iter().enumerate() {
            if rect_valid(&mrect, 64, 64) {
                ctx.candidates.push(SnapCandidate {
                    hwnd: 0,
                    rect: mrect,
                    title: format!("Monitor #{}", idx + 1),
                    kind: SnapLayerKind::MonitorFull,
                    top_window_z: usize::MAX,
                    dpi_scale: 1.0,
                    corner_radius_px: 0.0,
                });
            }
        }
    }

    ctx.candidates
}

/// Tìm danh sách ứng viên khớp tại điểm `(screen_x, screen_y)` không bị che khuất bởi cửa sổ nằm trên,
/// ưu tiên cửa sổ nổi chính xác tại Z-order cao nhất (chuẩn ShareX `WindowRectangle` / Snagit).
pub fn candidates_at_point<'a>(
    all: &'a [SnapCandidate],
    screen_x: i32,
    screen_y: i32,
) -> Vec<&'a SnapCandidate> {
    // 1. Xác định cửa sổ cấp cao nhất ĐẦU TIÊN thực sự hiển thị tại điểm trỏ chuột (Z-order nhỏ nhất)
    let top_hit_z = all
        .iter()
        .filter(|c| c.kind == SnapLayerKind::WindowFrame && c.contains_screen_pt(screen_x, screen_y))
        .map(|c| c.top_window_z)
        .min();

    let mut matched: Vec<&'a SnapCandidate> = Vec::new();

    if let Some(z) = top_hit_z {
        // Chỉ lấy WindowFrame / ClientArea / ChildRegion thuộc ĐÚNG cửa sổ nằm trên cùng tại điểm đó!
        // Tuyệt đối không bắt xuyên qua cửa sổ phía trên xuống cửa sổ lớn nằm chìm bên dưới!
        for c in all.iter() {
            if c.top_window_z == z && c.contains_screen_pt(screen_x, screen_y) {
                if !matched
                    .iter()
                    .any(|existing| rects_nearly_equal(&existing.rect, &c.rect, 4))
                {
                    matched.push(c);
                }
            }
        }
    }

    // Sắp xếp mặc định (`wheel_offset == 0`):
    // - Nấc 0: Chính cửa sổ đó (`WindowFrame`) — chuẩn trực quan như Snagit / ShareX khi rê vào cửa sổ!
    // - Nấc tiếp theo (khi lăn chuột): Lòng cửa sổ (`ClientArea`) -> Khung con từ lớn đến nhỏ (`ChildRegion`) -> Toàn màn hình (`MonitorFull`)
    matched.sort_by_key(|c| match c.kind {
        SnapLayerKind::WindowFrame => (0, -((c.width() as i64) * (c.height() as i64))),
        SnapLayerKind::ClientArea => (1, (c.width() as i64) * (c.height() as i64)),
        SnapLayerKind::ChildRegion => (2, (c.width() as i64) * (c.height() as i64)),
        SnapLayerKind::MonitorFull => (3, 0),
    });

    for m in all.iter() {
        if m.kind == SnapLayerKind::MonitorFull && m.contains_screen_pt(screen_x, screen_y) {
            if !matched
                .iter()
                .any(|existing| rects_nearly_equal(&existing.rect, &m.rect, 4))
            {
                matched.push(m);
            }
            break;
        }
    }

    matched
}

unsafe extern "system" fn enum_top_window_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam.0 as *mut EnumCtx);
    let key = hwnd.0 as isize;
    if ctx.ignore_hwnds.contains(&key) {
        return BOOL(1);
    }
    if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
        return BOOL(1);
    }
    if is_window_cloaked(hwnd) {
        return BOOL(1);
    }

    let cls = get_class_name(hwnd);
    if IGNORE_CLASSES
        .iter()
        .any(|ig| cls.eq_ignore_ascii_case(ig))
    {
        return BOOL(1);
    }

    let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;

    let is_taskbar =
        cls.eq_ignore_ascii_case("Shell_TrayWnd") || cls.eq_ignore_ascii_case("Shell_SecondaryTrayWnd");
    let is_popup_menu = cls == "#32768"
        || cls.contains("DropDown")
        || cls.contains("PopupWindow")
        || cls.contains("Xaml_WindowedPopupClass");

    // Loại bỏ hoàn toàn các lớp phủ xuyên chuột (`WS_EX_LAYERED | WS_EX_TRANSPARENT`) như Discord/Steam/OSD/f.lux
    // để chúng không bao giờ chiếm Z-order số 0 che mất các cửa sổ thật bên dưới!
    if (ex_style & WS_EX_TRANSPARENT.0) != 0 && (ex_style & WS_EX_LAYERED.0) != 0 && !is_popup_menu {
        return BOOL(1);
    }

    // Loại bỏ các cửa sổ Layered nhưng độ mờ Alpha gần như bằng 0 (cửa sổ ẩn bằng Alpha thay vì SW_HIDE)
    if (ex_style & WS_EX_LAYERED.0) != 0 && is_layered_window_nearly_transparent(hwnd) {
        return BOOL(1);
    }

    // Loại bỏ cửa sổ nền `ApplicationFrameWindow` rỗng của UWP không chứa nội dung thực
    if cls.eq_ignore_ascii_case("ApplicationFrameWindow") && !uwp_frame_has_visible_core_child(hwnd) {
        return BOOL(1);
    }

    let both_tool_noact = WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0;
    if (ex_style & both_tool_noact) == both_tool_noact && !is_taskbar && !is_popup_menu {
        return BOOL(1);
    }

    let win_rect = get_accurate_window_rect(hwnd);
    if !rect_valid(&win_rect, 28, 22) {
        return BOOL(1);
    }

    let raw_title = get_window_title(hwnd);

    // Chặn các cửa sổ phụ không tên, bị vô hiệu hóa (`WS_DISABLED`) hoặc `WS_EX_NOACTIVATE` phủ tràn màn hình
    let covers_almost_screen =
        (win_rect.right - win_rect.left) >= (ctx.vw * 9) / 10 && (win_rect.bottom - win_rect.top) >= (ctx.vh * 9) / 10;
    if covers_almost_screen
        && raw_title.trim().is_empty()
        && !is_taskbar
        && ((ex_style & WS_EX_NOACTIVATE.0) != 0 || (style & WS_DISABLED.0) != 0)
    {
        return BOOL(1);
    }

    let display_title = if raw_title.trim().is_empty() {
        if is_taskbar {
            "Thanh Taskbar".to_string()
        } else if is_popup_menu {
            "Menu ngữ cảnh".to_string()
        } else {
            cls.clone()
        }
    } else {
        raw_title
    };

    let z_index = ctx.current_z;
    ctx.current_z += 1;

    let dpi = GetDpiForWindow(hwnd).max(96);
    let dpi_scale = (dpi as f32) / 96.0;
    let corner_radius_px = detect_win11_corner_radius_px(hwnd, style, &cls, is_taskbar, is_popup_menu, dpi_scale);

    // 1. Khung ngoài chuẩn DWM (`DWMWA_EXTENDED_FRAME_BOUNDS` đã cắt bỏ 7px bóng đổ vô hình của Windows 11
    // và kẹp gọn trong màn hình nếu cửa sổ đang phóng đại `IsZoomed`)
    ctx.candidates.push(SnapCandidate {
        hwnd: key,
        rect: win_rect,
        title: display_title.clone(),
        kind: SnapLayerKind::WindowFrame,
        top_window_z: z_index,
        dpi_scale,
        corner_radius_px,
    });

    // 2. Lòng cửa sổ (`ClientRect`) nếu chênh lệch với khung ngoài > 6px (ví dụ tách riêng không lấy thanh tiêu đề)
    if let Some(client_rect) = get_client_screen_rect(hwnd) {
        let clipped = intersect_rect(&client_rect, &win_rect);
        if rect_valid(&clipped, 32, 24) && !rects_nearly_equal(&clipped, &win_rect, 6) {
            ctx.candidates.push(SnapCandidate {
                hwnd: key,
                rect: clipped,
                title: format!("{} · Client", display_title),
                kind: SnapLayerKind::ClientArea,
                top_window_z: z_index,
                dpi_scale,
                corner_radius_px: 0.0,
            });
        }
    }

    // 3. Quét các khung điều khiển con hữu ích (tối đa 36 khung con mỗi cửa sổ để luôn < 1.5ms)
    struct ChildEnumCtx<'a> {
        parent_rect: RECT,
        parent_title: String,
        top_z: usize,
        dpi_scale: f32,
        out: &'a mut Vec<SnapCandidate>,
        count: usize,
    }

    unsafe extern "system" fn enum_child_proc(child: HWND, lp: LPARAM) -> BOOL {
        let cctx = &mut *(lp.0 as *mut ChildEnumCtx<'_>);
        if cctx.count >= 36 {
            return BOOL(0);
        }
        if !IsWindowVisible(child).as_bool() {
            return BOOL(1);
        }
        let mut r = RECT::default();
        if GetWindowRect(child, &mut r).is_ok() {
            let clipped = intersect_rect(&r, &cctx.parent_rect);
            if rect_valid(&clipped, 40, 28) && !rects_nearly_equal(&clipped, &cctx.parent_rect, 8) {
                let dup = cctx
                    .out
                    .iter()
                    .rev()
                    .take(36)
                    .any(|ex| ex.top_window_z == cctx.top_z && rects_nearly_equal(&ex.rect, &clipped, 4));
                if !dup {
                    cctx.out.push(SnapCandidate {
                        hwnd: child.0 as isize,
                        rect: clipped,
                        title: format!("{} · Region", cctx.parent_title),
                        kind: SnapLayerKind::ChildRegion,
                        top_window_z: cctx.top_z,
                        dpi_scale: cctx.dpi_scale,
                        corner_radius_px: 0.0,
                    });
                    cctx.count += 1;
                }
            }
        }
        BOOL(1)
    }

    let mut child_ctx = ChildEnumCtx {
        parent_rect: win_rect,
        parent_title: display_title,
        top_z: z_index,
        dpi_scale,
        out: &mut ctx.candidates,
        count: 0,
    };
    let _ = EnumChildWindows(
        hwnd,
        Some(enum_child_proc),
        LPARAM(&mut child_ctx as *mut ChildEnumCtx<'_> as isize),
    );

    BOOL(1)
}

unsafe fn detect_win11_corner_radius_px(
    hwnd: HWND,
    style: u32,
    cls: &str,
    is_taskbar: bool,
    is_popup_menu: bool,
    dpi_scale: f32,
) -> f32 {
    if is_taskbar || IsZoomed(hwnd).as_bool() {
        return 0.0;
    }
    let mut pref: i32 = 0;
    let _ = DwmGetWindowAttribute(
        hwnd,
        DWMWA_WINDOW_CORNER_PREFERENCE,
        &mut pref as *mut i32 as *mut _,
        size_of::<i32>() as u32,
    );
    // DWMWCP_DONOTROUND = 1, DWMWCP_ROUND = 2, DWMWCP_ROUNDSMALL = 3
    if pref == 1 {
        return 0.0;
    }
    if pref == 3 || is_popup_menu {
        return 4.0 * dpi_scale;
    }
    let has_std_frame = (style & (WS_CAPTION.0 | WS_THICKFRAME.0)) != 0;
    let is_modern_shell = cls.contains("Chrome_WidgetWin")
        || cls.contains("ApplicationFrameWindow")
        || cls.contains("WinUIDesktopWin32WindowClass")
        || cls.contains("Xaml");
    if pref == 2 || has_std_frame || is_modern_shell {
        8.0 * dpi_scale
    } else {
        0.0
    }
}

unsafe fn is_layered_window_nearly_transparent(hwnd: HWND) -> bool {
    let mut cr_key = COLORREF(0);
    let mut alpha: u8 = 255;
    let mut flags = LAYERED_WINDOW_ATTRIBUTES_FLAGS(0);
    if GetLayeredWindowAttributes(
        hwnd,
        Some(&mut cr_key),
        Some(&mut alpha),
        Some(&mut flags),
    )
    .is_ok()
    {
        if (flags.0 & LWA_ALPHA.0) != 0 && alpha < 15 {
            return true;
        }
    }
    false
}

unsafe fn uwp_frame_has_visible_core_child(hwnd: HWND) -> bool {
    unsafe extern "system" fn check_child(child: HWND, lp: LPARAM) -> BOOL {
        if IsWindowVisible(child).as_bool() && !is_window_cloaked(child) {
            let cls = get_class_name(child);
            if cls.contains("CoreWindow") || cls.contains("DesktopWindowXamlSource") {
                let found = &mut *(lp.0 as *mut bool);
                *found = true;
                return BOOL(0);
            }
        }
        BOOL(1)
    }
    let mut has_real_child = false;
    let _ = EnumChildWindows(
        hwnd,
        Some(check_child),
        LPARAM(&mut has_real_child as *mut bool as isize),
    );
    has_real_child
}

unsafe extern "system" fn enum_monitor_proc(
    hmon: HMONITOR,
    _hdc: HDC,
    _lprect: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    let list = &mut *(lparam.0 as *mut Vec<RECT>);
    let mut mi = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(hmon, &mut mi).as_bool() {
        list.push(mi.rcMonitor);
    }
    BOOL(1)
}

unsafe fn is_window_cloaked(hwnd: HWND) -> bool {
    let mut cloaked: u32 = 0;
    if DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED,
        &mut cloaked as *mut u32 as *mut _,
        size_of::<u32>() as u32,
    )
    .is_ok()
    {
        cloaked != 0
    } else {
        false
    }
}

/// Lấy khung hiển thị thực chuẩn pixel của cửa sổ (loại bỏ bóng đổ vô hình 7px của DWM,
/// đồng thời kẹp gọn theo khung màn hình nếu cửa sổ đang phóng đại `IsZoomed` để không tràn -8px ra ngoài).
unsafe fn get_accurate_window_rect(hwnd: HWND) -> RECT {
    let mut rect = RECT::default();
    let got_dwm = DwmGetWindowAttribute(
        hwnd,
        DWMWA_EXTENDED_FRAME_BOUNDS,
        &mut rect as *mut RECT as *mut _,
        size_of::<RECT>() as u32,
    )
    .is_ok()
        && rect_valid(&rect, 1, 1);

    if !got_dwm {
        let _ = GetWindowRect(hwnd, &mut rect);
    }

    if IsZoomed(hwnd).as_bool() {
        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            // Cắt bỏ phần viền âm (-8px) mà Windows cộng thêm khi cửa sổ ở chế độ Maximized
            let clamped = intersect_rect(&rect, &mi.rcMonitor);
            if rect_valid(&clamped, 32, 24) {
                rect = clamped;
            }
        }
    }

    rect
}

unsafe fn get_client_screen_rect(hwnd: HWND) -> Option<RECT> {
    let mut cr = RECT::default();
    if GetClientRect(hwnd, &mut cr).is_err() {
        return None;
    }
    let mut tl = POINT {
        x: cr.left,
        y: cr.top,
    };
    let mut br = POINT {
        x: cr.right,
        y: cr.bottom,
    };
    if !ClientToScreen(hwnd, &mut tl).as_bool() || !ClientToScreen(hwnd, &mut br).as_bool() {
        return None;
    }
    Some(RECT {
        left: tl.x,
        top: tl.y,
        right: br.x,
        bottom: br.y,
    })
}

unsafe fn get_class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let len = GetClassNameW(hwnd, &mut buf);
    if len <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

unsafe fn get_window_title(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let len = GetWindowTextW(hwnd, &mut buf);
    if len <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

pub fn rect_valid(r: &RECT, min_w: i32, min_h: i32) -> bool {
    (r.right - r.left) >= min_w && (r.bottom - r.top) >= min_h
}

pub fn intersect_rect(a: &RECT, b: &RECT) -> RECT {
    let left = a.left.max(b.left);
    let top = a.top.max(b.top);
    let right = a.right.min(b.right);
    let bottom = a.bottom.min(b.bottom);
    if right > left && bottom > top {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    } else {
        RECT::default()
    }
}

fn rects_nearly_equal(a: &RECT, b: &RECT, tol: i32) -> bool {
    (a.left - b.left).abs() <= tol
        && (a.top - b.top).abs() <= tol
        && (a.right - b.right).abs() <= tol
        && (a.bottom - b.bottom).abs() <= tol
}
