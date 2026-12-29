//! Size and place the settings window on whichever screen it is on.
use super::*;
use windows::Win32::Graphics::Gdi::MonitorFromWindow;
use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, WINDOW_STYLE};

/// Tallest share of the screen the window may take.
const MAX_SCREEN_SHARE: f32 = 0.70;
/// Below this the sidebar buttons would run into each other. Content scrolls instead.
const MIN_CLIENT_DIP: f32 = 420.0;
const ROOMY_CLIENT_DIP: f32 = 826.0;
const COMPACT_CLIENT_DIP: f32 = 744.0;

pub(super) const HUB_STYLE: WINDOW_STYLE =
    WINDOW_STYLE(WS_OVERLAPPED.0 | WS_CAPTION.0 | WS_SYSMENU.0 | WS_MINIMIZEBOX.0);

/// Window height in pixels, title bar included, and whether rows must use the tight spacing.
/// The preferred height is kept whenever it fits: the cap only ever makes the window shorter.
fn window_height(screen_h: i32, work_h: i32, frame_h: i32, scale: f32) -> (i32, bool) {
    let px = |dip: f32| (dip * scale).round() as i32 + frame_h;
    let share = (screen_h as f32 * MAX_SCREEN_SHARE).round() as i32;
    let cap = share.max(px(MIN_CLIENT_DIP)).min(work_h - 8);
    let roomy = px(ROOMY_CLIENT_DIP);
    if roomy <= cap {
        (roomy, false)
    } else {
        (px(COMPACT_CLIENT_DIP).min(cap), true)
    }
}

/// Keep the window where the user put it, moved only as far as needed to be fully visible.
fn clamp_origin(pos: i32, size: i32, work_start: i32, work_size: i32) -> i32 {
    let last = (work_start + work_size - size).max(work_start);
    pos.clamp(work_start, last)
}

impl HubAppController {
    pub(super) unsafe fn fit_window_to_monitor(
        &mut self,
        mi: &MONITORINFO,
        center: bool,
        keep_hidden: bool,
    ) {
        let (work, screen) = (mi.rcWork, mi.rcMonitor);
        let (work_w, work_h) = (work.right - work.left, work.bottom - work.top);
        let dpi = GetDpiForWindow(self.hwnd).max(96);
        let scale = dpi as f32 / 96.0;
        let work_w_dip = work_w as f32 / scale;
        let want_w_dip = if work_w_dip < 870.0 {
            (work_w_dip - 28.0).max(660.0)
        } else {
            820.0
        };
        let mut frame = RECT::default();
        let _ = AdjustWindowRectExForDpi(&mut frame, HUB_STYLE, false, Default::default(), dpi);
        let (frame_w, frame_h) = (frame.right - frame.left, frame.bottom - frame.top);
        let full_w = ((want_w_dip * scale).round() as i32 + frame_w).min(work_w - 12);
        let (full_h, compact) = window_height(screen.bottom - screen.top, work_h, frame_h, scale);
        self.compact_mode = compact;

        let mut now = RECT::default();
        let (x, y) = if center || GetWindowRect(self.hwnd, &mut now).is_err() {
            (
                work.left + ((work_w - full_w) / 2).max(6),
                work.top + ((work_h - full_h) / 2).max(4),
            )
        } else {
            (
                clamp_origin(now.left, full_w, work.left, work_w),
                clamp_origin(now.top, full_h, work.top, work_h),
            )
        };
        let mut flags = SWP_NOZORDER | SWP_NOACTIVATE;
        if keep_hidden {
            flags |= SWP_HIDEWINDOW;
        }
        let _ = SetWindowPos(self.hwnd, None, x, y, full_w, full_h, flags);
        let mut client = RECT::default();
        if !IsIconic(self.hwnd).as_bool() && GetClientRect(self.hwnd, &mut client).is_ok() {
            let (w, h) = (client.right - client.left, client.bottom - client.top);
            if w >= 480 && h >= 360 {
                self.last_valid_client_size = (w, h);
            }
        }
    }

    /// Two screens with the same scaling send no DPI message, so the size is checked again
    /// after the window was moved, shown from the tray, or the screen setup changed.
    pub(super) unsafe fn refit_to_current_monitor(&mut self) {
        if IsIconic(self.hwnd).as_bool() {
            return;
        }
        let monitor = MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut mi).as_bool() {
            self.fit_window_to_monitor(&mi, false, false);
            self.rebuild_control_layout();
            self.invalidate();
        }
    }
}

#[cfg(test)]
#[path = "fit_checks.rs"]
mod checks;
