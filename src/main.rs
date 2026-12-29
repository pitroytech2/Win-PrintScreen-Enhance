#![cfg_attr(not(test), windows_subsystem = "windows")]

mod annotations;
mod capture_overlay;
mod capture_target;
mod text_blur;
mod config;
mod fluent_gfx;
mod hotkey_hook;
mod hub_window;
mod note_input;
mod i18n;
mod screen_recorder;
mod snipping_bridge;
mod ui_gates;
mod updater;
mod win_integration;
mod window_snap;
mod window_capture;

use std::ffi::c_void;
use std::mem::size_of;
use std::thread;

use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{
    CloseHandle, COLORREF, GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, WPARAM,
};
use windows::Win32::System::Com::{
    CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED,
};
use windows::Win32::System::Diagnostics::Debug::{
    SetErrorMode, SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SEM_NOOPENFILEERRORBOX,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    CreateMutexW, GetCurrentThreadId, OpenProcess, QueryFullProcessImageNameW,
    WaitForSingleObject, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE,
};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    FindWindowW, GetMessageW, GetWindowThreadProcessId, PeekMessageW, PostMessageW,
    RegisterClassExW, SetLayeredWindowAttributes, ShowWindow, TranslateMessage, LWA_ALPHA, MSG,
    PM_NOREMOVE, PM_REMOVE, SW_SHOWNOACTIVATE, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::capture_overlay::register_overlay_class;
use crate::config::load_config;
use crate::hotkey_hook::{
    heal_win11_printscreen_registry_if_stuck, WM_APP_SHOW_HUB, WM_APP_TRIGGER_CAPTURE,
};
use crate::hub_window::{HubAppController, HUB_WINDOW_CLASS, WM_APP_QUIT_NOW};
use crate::win_integration::{
    ensure_aumid_and_protocol_registered, handle_shell_toast_xml_file, handle_toast_protocol_uri,
    is_current_process_elevated, is_process_pid_elevated, prewarm_toast_mta_engine,
    reconcile_autostart_on_launch, relaunch_self_as_administrator,
};

const SINGLE_INSTANCE_MUTEX_PREFIX: &str = "Local\\PitroySmartSnipSingleInstance_";
const UOI_NAME_INDEX: i32 = 2;

#[link(name = "kernel32")]
extern "system" {
    fn SetUnhandledExceptionFilter(
        lpTopLevelExceptionFilter: Option<unsafe extern "system" fn(*const c_void) -> i32>,
    ) -> *const c_void;
}

#[link(name = "user32")]
extern "system" {
    fn GetThreadDesktop(dwThreadId: u32) -> isize;
    fn GetUserObjectInformationW(
        hObj: isize,
        nIndex: i32,
        pvInfo: *mut c_void,
        nLength: u32,
        lpnLengthNeeded: *mut u32,
    ) -> i32;
}

/// Tạo tên Mutex gắn theo đúng Win32 Desktop hiện tại (ví dụ `WinSta0\Default` -> `Local\PitroySmartSnipSingleInstance_Default`)
/// để các tiến trình chạy trong sandbox / desktop ảo không bao giờ khóa nhầm phiên làm việc thật của người dùng!
unsafe fn current_desktop_mutex_wide() -> Vec<u16> {
    let mut desk_tag = String::from("Default");
    let hdesk = GetThreadDesktop(GetCurrentThreadId());
    if hdesk != 0 {
        let mut buf = [0u16; 128];
        let mut needed: u32 = 0;
        if GetUserObjectInformationW(
            hdesk,
            UOI_NAME_INDEX,
            buf.as_mut_ptr() as *mut c_void,
            (buf.len() * 2) as u32,
            &mut needed,
        ) != 0
        {
            let nul_pos = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let raw = String::from_utf16_lossy(&buf[..nul_pos]);
            let clean: String = raw
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            if !clean.is_empty() {
                desk_tag = clean;
            }
        }
    }
    format!("{}{}\0", SINGLE_INSTANCE_MUTEX_PREFIX, desk_tag)
        .encode_utf16()
        .collect()
}

unsafe extern "system" fn seh_crash_restore_filter(_info: *const c_void) -> i32 {
    heal_win11_printscreen_registry_if_stuck();
    0 // EXCEPTION_CONTINUE_SEARCH
}

fn main() {
    unsafe {
        // Khởi tạo tức thì hàng đợi thông điệp GUI (< 0.05ms) để Kernel Windows đánh dấu `WaitForInputIdle` hoàn tất ngay!
        let mut boot_msg = MSG::default();
        let _ = PeekMessageW(&mut boot_msg, None, 0, 0, PM_NOREMOVE);

        let _ = SetErrorMode(
            SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX,
        );
        let _ = SetUnhandledExceptionFilter(Some(seh_crash_restore_filter));
    }

    std::panic::set_hook(Box::new(|info| {
        heal_win11_printscreen_registry_if_stuck();
        let log_dir = crate::config::app_data_root();
        let _ = std::fs::create_dir_all(&log_dir);
        let msg = format!("PANIC: {}\n", info);
        let _ = std::fs::write(log_dir.join("panic.log"), msg);
    }));

    unsafe {
        let args: Vec<String> = std::env::args().collect();

        // Tương thích ngược: nếu còn tham số `--restore-guard` gọi từ bản cũ thì tự chữa khóa Registry rồi thoát êm
        if args.iter().any(|a| a == "--restore-guard") {
            heal_win11_printscreen_registry_if_stuck();
            return;
        }

        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        // Ô gõ chữ quyền thường cho lớp phủ đang chạy quyền Admin: không UAC, không khay, không khóa một phiên bản.
        if let Some(pos) = args.iter().position(|a| a == crate::note_input::ARG) {
            let owner = args.get(pos + 2).and_then(|s| s.parse::<isize>().ok());
            if let (Some(token), Some(owner)) = (args.get(pos + 1), owner) {
                crate::note_input::run(token, HWND(owner as *mut c_void));
            }
            return;
        }

        // 1. Các nhánh trợ lý UWP Shell chạy ở `Medium Integrity` (`--toast-open`, `--shell-open`, `--shell-toast`):
        // Tuyệt đối không bật UAC, tắt xoay chuột ngay, dùng MTA cho WinRT `.get()` & giữ sống `IStorageFile` đủ `28s` (`Trap A55`)
        // để tiến trình AppContainer `SnippingToolSandbox` đọc xong luồng ảnh qua DCOM mà không bị kẹt xoay vòng!
        if let Some(pos) = args.iter().position(|a| a == "--shell-open") {
            dismiss_explorer_appstarting_cursor();
            if let Some(file_str) = args.get(pos + 1) {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                if let Ok(_held_storage) =
                    crate::snipping_bridge::launch_in_snipping_tool(std::path::Path::new(file_str))
                {
                    std::thread::sleep(crate::snipping_bridge::STORAGE_FILE_BROKER_KEEPALIVE);
                }
                CoUninitialize();
            }
            return;
        }
        if let Some(pos) = args.iter().position(|a| a == "--shell-toast") {
            dismiss_explorer_appstarting_cursor();
            if let (Some(xml_p), Some(tag_s)) = (args.get(pos + 1), args.get(pos + 2)) {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                handle_shell_toast_xml_file(xml_p, tag_s);
                CoUninitialize();
            }
            return;
        }
        if let Some(pos) = args.iter().position(|a| a == "--toast-open") {
            dismiss_explorer_appstarting_cursor();
            if let Some(uri) = args.get(pos + 1) {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                handle_toast_protocol_uri(uri);
                CoUninitialize();
            }
            return;
        }
        if let Some(uri) = args.iter().find(|a| a.starts_with("smartsnip:")) {
            dismiss_explorer_appstarting_cursor();
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            handle_toast_protocol_uri(uri);
            CoUninitialize();
            return;
        }

        let arg_capture_now = args.iter().any(|a| a == "--capture" || a == "-c");
        let arg_startup_bg = args
            .iter()
            .any(|a| a == "--startup" || a == "--tray" || a == "--silent");
        let arg_already_retried_elev = args.iter().any(|a| a == "--elevated-relaunch");
        let post_update_old_pid = args
            .iter()
            .position(|a| a == "--post-update")
            .and_then(|pos| args.get(pos + 1))
            .and_then(|s| s.parse::<u32>().ok());
        let just_updated = post_update_old_pid.is_some();

        // 1.5. Nếu đã có sẵn Daemon (quyền Admin) chạy ở CÙNG đường dẫn `.exe` dưới khay hệ thống:
        // Đánh thức ngay cửa sổ Cài đặt (`WM_APP_SHOW_HUB` qua `ChangeWindowMessageFilterEx`) trong 0.5ms mà KHÔNG hỏi lại UAC!
        if !just_updated && !is_current_process_elevated() {
            let cls_wide: Vec<u16> = HUB_WINDOW_CLASS
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            if let Ok(existing_hwnd) = FindWindowW(PCWSTR(cls_wide.as_ptr()), None) {
                if !existing_hwnd.0.is_null() {
                    let mut existing_pid: u32 = 0;
                    let _ = GetWindowThreadProcessId(existing_hwnd, Some(&mut existing_pid));
                    if !is_running_from_different_exe_path(existing_pid)
                        && is_process_pid_elevated(existing_pid)
                    {
                        dismiss_explorer_appstarting_cursor();
                        if !arg_startup_bg {
                            if existing_pid != 0 {
                                let _ = AllowSetForegroundWindow(existing_pid);
                            }
                            let msg = if arg_capture_now {
                                WM_APP_TRIGGER_CAPTURE
                            } else {
                                WM_APP_SHOW_HUB
                            };
                            let _ = PostMessageW(existing_hwnd, msg, WPARAM(0), LPARAM(0));
                        }
                        return;
                    }
                }
            }

            // Mặc định mở ứng dụng là chạy với quyền Administrator (giống CrystalDiskInfo)
            // để bắt trọn phím tắt chụp/quay ngay cả bên trong các cửa sổ Admin (CrystalDiskInfo, Task Manager, Regedit...)!
            if !arg_already_retried_elev {
                dismiss_explorer_appstarting_cursor();
                let _ = relaunch_self_as_administrator(&args[1..]);
                return;
            }
        }

        // Nếu vừa tự thay thế tệp cập nhật mới: đợi tiến trình cũ nhả khóa và dọn sạch tệp `.old` trước khi giữ Mutex!
        if just_updated {
            crate::updater::cleanup_old_replaced_binary(post_update_old_pid);
        }

        // 2. Single-Instance Mutex (cô lập theo từng Win32 Desktop + tự chuyển giao nếu người dùng dời tệp `.exe` sang đường dẫn mới!)
        let mutex_wide = current_desktop_mutex_wide();
        let mut mutex_handle = CreateMutexW(None, true, PCWSTR(mutex_wide.as_ptr())).ok();
        if GetLastError() == ERROR_ALREADY_EXISTS {
            // Xóa ngay cờ xoay vòng chuột của Explorer (< 0.3ms) để mở lần 2 không bao giờ quay con trỏ!
            dismiss_explorer_appstarting_cursor();

            let cls_wide: Vec<u16> = HUB_WINDOW_CLASS
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let mut found_hwnd = FindWindowW(PCWSTR(cls_wide.as_ptr()), None)
                .ok()
                .filter(|h| !h.0.is_null());
            if found_hwnd.is_none() {
                std::thread::sleep(std::time::Duration::from_millis(120));
                found_hwnd = FindWindowW(PCWSTR(cls_wide.as_ptr()), None)
                    .ok()
                    .filter(|h| !h.0.is_null());
            }

            if let Some(existing_hwnd) = found_hwnd {
                let mut existing_pid: u32 = 0;
                let _ = GetWindowThreadProcessId(existing_hwnd, Some(&mut existing_pid));

                // Kiểm tra xem người dùng có vừa di chuyển/chạy tệp `.exe` từ đường dẫn mới B khác với tiến trình cũ A đang chạy ngầm
                // (hoặc tiến trình cũ đang chạy quyền thường cần nhường chỗ cho tiến trình quyền Admin mới):
                let replace_existing = is_running_from_different_exe_path(existing_pid)
                    || (is_current_process_elevated() && !is_process_pid_elevated(existing_pid));

                if replace_existing {
                    if let Some(h) = mutex_handle.take() {
                        let _ = CloseHandle(h);
                    }
                    let h_old = if existing_pid != 0 {
                        OpenProcess(PROCESS_SYNCHRONIZE, false, existing_pid).ok()
                    } else {
                        None
                    };
                    let _ = PostMessageW(existing_hwnd, WM_APP_QUIT_NOW, WPARAM(0), LPARAM(0));
                    if let Some(hp) = h_old {
                        let _ = WaitForSingleObject(hp, 1200);
                        let _ = CloseHandle(hp);
                    } else {
                        std::thread::sleep(std::time::Duration::from_millis(200));
                    }
                    mutex_handle = CreateMutexW(None, true, PCWSTR(mutex_wide.as_ptr())).ok();
                } else {
                    if !arg_startup_bg {
                        if existing_pid != 0 {
                            let _ = AllowSetForegroundWindow(existing_pid);
                        }
                        let msg = if arg_capture_now {
                            WM_APP_TRIGGER_CAPTURE
                        } else {
                            WM_APP_SHOW_HUB
                        };
                        let _ = PostMessageW(existing_hwnd, msg, WPARAM(0), LPARAM(0));
                    }
                    if let Some(h) = mutex_handle {
                        let _ = CloseHandle(h);
                    }
                    return;
                }
            }
            // Nếu Mutex tồn tại nhưng không có cửa sổ cũ (hoặc vừa chuyển giao sang đường dẫn `.exe` mới):
            // tiếp tục khởi chạy bình thường và tự cập nhật lại khóa `Run` / `Protocol` sang đường dẫn mới!
        }

        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

        // Tự chữa lành `PrintScreenKeyForSnippingEnabled = 1` nếu từng bị kẹt ở `0` từ phiên cũ:
        // Kiến trúc mới bắt `VK_SNAPSHOT` thuần qua `WH_KEYBOARD_LL` (Zero-Eviction), không bao giờ ghi `0`
        // và không trục xuất `explorer.exe` nên chỉ chạy duy nhất 1 tiến trình sạch, tắt kiểu gì phím gốc cũng sống ngay!
        heal_win11_printscreen_registry_if_stuck();

        // Đối chiếu & tự chữa lành khóa `HKCU\...\Run\WinPrintScreenEnhance` ngay trước khi nạp cửa sổ Cài đặt:
        // - Nếu từng bật ở đường dẫn A rồi dời sang B -> tự động cập nhật `Run` sang B!
        // - Nếu bị tắt từ Task Manager -> trả về `false` chuẩn xác!
        let _ = reconcile_autostart_on_launch();

        let saved_cfg = load_config();
        let start_hidden = !just_updated
            && (arg_startup_bg || arg_capture_now || saved_cfg.start_minimized_to_tray);

        // Nếu khởi động ẩn vào System Tray: tắt cờ `W32PF_APPSTARTING` của Explorer ngay tức khắc (< 0.3ms)
        // để con trỏ chuột KHÔNG BAO GIỜ xoay vòng xanh 5 giây như bị treo!
        if start_hidden {
            dismiss_explorer_appstarting_cursor();
        }

        register_overlay_class();

        match HubAppController::create_and_show(start_hidden, just_updated) {
            Ok(hub_hwnd) => {
                // Đẩy toàn bộ tác vụ khởi tạo phụ (AUMID, làm nóng kênh Toast, dọn `.old`) sang luồng nền
                // sau khi biểu tượng Tray đã lên sóng để thời gian khởi động đạt < 3ms!
                let _ = thread::Builder::new()
                    .name("wpe-bg-init".to_string())
                    .spawn(move || {
                        crate::updater::cleanup_old_replaced_binary(None);
                        ensure_aumid_and_protocol_registered();
                        prewarm_toast_mta_engine();
                    });

                if arg_capture_now {
                    let _ = PostMessageW(hub_hwnd, WM_APP_TRIGGER_CAPTURE, WPARAM(0), LPARAM(0));
                }

                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            Err(err_msg) => {
                let log_dir = crate::config::app_data_root();
                let _ = std::fs::create_dir_all(&log_dir);
                let _ = std::fs::write(log_dir.join("startup_error.log"), &err_msg);
            }
        }

        CoUninitialize();
        if let Some(h) = mutex_handle {
            let _ = CloseHandle(h);
        }
    }
}

unsafe extern "system" fn boot_feedback_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

/// Xóa tức thì cờ `STARTF_FORCEONFEEDBACK` (`W32PF_APPSTARTING`) trong `win32kfull.sys!zzzCalcStartCursorHide`
/// khi ứng dụng khởi động ẩn vào System Tray (chuẩn kỹ thuật ShareX / Everything / Qt Tray Daemon):
/// Tạo một cửa sổ 1×1 độ trong suốt tuyệt đối (`alpha = 0`) ngoài màn hình, gọi `SW_SHOWNOACTIVATE` rồi hủy ngay trong 0.2ms!
unsafe fn dismiss_explorer_appstarting_cursor() {
    let hinst = GetModuleHandleW(None).unwrap_or_default();
    let cls_wide: Vec<u16> = "PitroyWpeBootFeedbackClear\0".encode_utf16().collect();
    let wc = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(boot_feedback_wndproc),
        hInstance: hinst.into(),
        lpszClassName: PCWSTR(cls_wide.as_ptr()),
        ..Default::default()
    };
    let _ = RegisterClassExW(&wc);

    if let Ok(hwnd) = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
        PCWSTR(cls_wide.as_ptr()),
        PCWSTR::null(),
        WS_POPUP,
        -32000,
        -32000,
        1,
        1,
        HWND::default(),
        None,
        hinst,
        None,
    ) {
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 0, LWA_ALPHA);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = DestroyWindow(hwnd);
    }
}

/// Kiểm tra xem tiến trình `existing_pid` đang chạy ngầm có nằm ở đường dẫn `.exe` khác với tệp hiện tại không.
unsafe fn is_running_from_different_exe_path(existing_pid: u32) -> bool {
    if existing_pid == 0 || existing_pid == std::process::id() {
        return false;
    }
    let Ok(cur_exe) = std::env::current_exe() else {
        return false;
    };
    let Ok(hp) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, existing_pid) else {
        return false;
    };
    let mut buf = [0u16; 520];
    let mut cch = buf.len() as u32;
    let query_ok =
        QueryFullProcessImageNameW(hp, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut cch)
            .is_ok();
    let _ = CloseHandle(hp);
    if !query_ok || cch == 0 {
        return false;
    }
    let other_raw = String::from_utf16_lossy(&buf[..cch as usize]);
    let norm = |s: &str| {
        s.replace('/', "\\")
            .trim()
            .trim_start_matches(r"\\?\")
            .to_lowercase()
    };
    let cur_s = cur_exe.to_string_lossy();
    let other_k = norm(&other_raw);
    let cur_k = norm(&cur_s);
    !other_k.is_empty() && !cur_k.is_empty() && other_k != cur_k
}
