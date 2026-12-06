use std::ffi::c_void;
use std::mem::size_of;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::sync::{mpsc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{SystemTime, UNIX_EPOCH};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{
    RegCloseKey, RegFlushKey, RegGetValueW, RegOpenKeyExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_SET_VALUE, REG_DWORD, RRF_RT_REG_DWORD,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, RegisterHotKey, SendInput, UnregisterHotKey, HOT_KEY_MODIFIERS, INPUT,
    INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    MOD_SHIFT, MOD_WIN, VIRTUAL_KEY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, EnumWindows,
    FindWindowExW, FindWindowW, GetMessageW, GetWindowThreadProcessId, IsWindow, KillTimer,
    PostMessageW, RegisterClassExW, SendMessageTimeoutW, SetTimer, SetWindowLongPtrW,
    SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, GWLP_USERDATA, HHOOK, HWND_MESSAGE,
    KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, SMTO_ABORTIFHUNG, WH_KEYBOARD_LL, WM_DESTROY, WM_HOTKEY,
    WM_KEYDOWN, WM_SETTINGCHANGE, WM_SYSKEYDOWN, WM_TIMER, WNDCLASSEXW,
};

use crate::config::{
    CaptureHotkeySlot, HotkeyBinding, HK_MOD_ALT, HK_MOD_CTRL, HK_MOD_SHIFT, HK_MOD_WIN,
};

pub const WM_APP_TRIGGER_CAPTURE: u32 = 0x8001;
pub const WM_APP_SHOW_HUB: u32 = 0x8002;

const WM_WORKER_RECONFIGURE: u32 = 0x8051;
const WM_WORKER_SHUTDOWN: u32 = 0x8052;
const WM_WORKER_REFRESH_HOOK: u32 = 0x8053;
const TIMER_HOOK_WATCHDOG: usize = 901;

pub const HOTKEY_ID_PRTSCN: i32 = 1002;
pub const HOTKEY_ID_ALT_PRTSCN: i32 = 1003;
pub const HOTKEY_ID_SLOT_BASE: i32 = 1010; // 1010..=1015 cho 6 kiểu chụp riêng biệt!

const VK_SNAPSHOT_CODE: u32 = 0x2C;
const VK_S_CODE: u32 = 0x53;
const VK_MENU_MASK_E8: u16 = 0xE8;

const VK_LWIN_CODE: i32 = 0x5B;
const VK_RWIN_CODE: i32 = 0x5C;
const VK_SHIFT_CODE: i32 = 0x10;
const VK_LSHIFT_CODE: i32 = 0xA0;
const VK_RSHIFT_CODE: i32 = 0xA1;
const VK_CONTROL_CODE: i32 = 0x11;
const VK_MENU_CODE: i32 = 0x12;

static HOOK_TARGET_HUB_HWND: AtomicIsize = AtomicIsize::new(0);
static WORKER_MSG_HWND_RAW: AtomicIsize = AtomicIsize::new(0);
static ACTIVE_OVERLAY_HWND_RAW: AtomicIsize = AtomicIsize::new(0);
static INTERCEPT_PRTSCN_ENABLED: AtomicBool = AtomicBool::new(true);
static INTERCEPT_WIN_SHIFT_S_ENABLED: AtomicBool = AtomicBool::new(true);
static APP_PAUSED_ACTIVE: AtomicBool = AtomicBool::new(false);
static EVER_CLAIMED_PRTSCN: AtomicBool = AtomicBool::new(false);
static RECORDING_HOTKEY_ACTIVE: AtomicBool = AtomicBool::new(false);
static DESIRED_SLOT_BINDINGS: Mutex<[HotkeyBinding; 6]> = Mutex::new([
    HotkeyBinding::new(HK_MOD_ALT, 0x53),
    HotkeyBinding::none(),
    HotkeyBinding::none(),
    HotkeyBinding::none(),
    HotkeyBinding::none(),
    HotkeyBinding::none(),
]);
static LAST_TRIGGER_MS: AtomicU64 = AtomicU64::new(0);

/// Quản lý luồng hệ điều hành riêng biệt (`HotkeyWorkerThread`) dành riêng cho `WH_KEYBOARD_LL` & `RegisterHotKey`.
/// Tách biệt 100% khỏi luồng giao diện GDI/WinRT nên không bao giờ bị Windows gỡ ngầm do `LowLevelHooksTimeout`!
pub struct HotkeyManager {
    worker_hwnd: HWND,
    join_handle: Option<JoinHandle<()>>,
}

impl HotkeyManager {
    pub fn new(hub_hwnd: HWND) -> Self {
        HOOK_TARGET_HUB_HWND.store(hub_hwnd.0 as isize, Ordering::SeqCst);
        let (tx, rx) = mpsc::channel::<isize>();

        let join_handle = thread::Builder::new()
            .name("wpe-hotkey-rt".to_string())
            .spawn(move || unsafe {
                run_dedicated_hotkey_loop(tx);
            })
            .ok();

        let worker_raw = rx.recv().unwrap_or(0);
        WORKER_MSG_HWND_RAW.store(worker_raw, Ordering::SeqCst);
        Self {
            worker_hwnd: HWND(worker_raw as *mut c_void),
            join_handle,
        }
    }

    pub fn apply_config(
        &mut self,
        intercept_prtscn: bool,
        intercept_win_shift_s: bool,
        slot_bindings: [HotkeyBinding; 6],
    ) -> Result<(), String> {
        INTERCEPT_PRTSCN_ENABLED.store(intercept_prtscn, Ordering::SeqCst);
        INTERCEPT_WIN_SHIFT_S_ENABLED.store(intercept_win_shift_s, Ordering::SeqCst);
        if let Ok(mut guard) = DESIRED_SLOT_BINDINGS.lock() {
            *guard = slot_bindings;
        }

        if self.worker_hwnd.0 as isize != 0 {
            unsafe {
                let _ = PostMessageW(
                    self.worker_hwnd,
                    WM_WORKER_RECONFIGURE,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }
        Ok(())
    }

    /// Gắn HWND thực của cửa sổ Overlay (0 khi đóng): tự động hết khóa ngay cả khi thông điệp đóng bị trễ!
    pub fn set_active_overlay_hwnd(ov_hwnd: Option<HWND>) {
        let raw = ov_hwnd.map(|h| h.0 as isize).unwrap_or(0);
        ACTIVE_OVERLAY_HWND_RAW.store(raw, Ordering::SeqCst);
    }

    /// Yêu cầu luồng thời gian thực làm mới `WH_KEYBOARD_LL` (0ms độ hở) để luôn nằm trên đỉnh chuỗi LIFO của Windows!
    pub fn request_hook_refresh() {
        let raw = WORKER_MSG_HWND_RAW.load(Ordering::Relaxed);
        if raw != 0 {
            unsafe {
                let _ = PostMessageW(
                    HWND(raw as *mut c_void),
                    WM_WORKER_REFRESH_HOOK,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }
    }

    pub fn set_recording_hotkey(recording: bool) {
        RECORDING_HOTKEY_ACTIVE.store(recording, Ordering::SeqCst);
    }

    /// Tạm dừng / Tiếp tục toàn bộ bắt phím của ứng dụng (`idempotent` — chỉ gửi tín hiệu khi đổi trạng thái):
    /// Khi `paused == true`, gỡ sạch `WH_KEYBOARD_LL` + `UnregisterHotKey` và xung `0 -> 1` trả ngay phím chụp gốc về cho Windows.
    pub fn set_paused(paused: bool) {
        let prev = APP_PAUSED_ACTIVE.swap(paused, Ordering::SeqCst);
        if prev == paused {
            return;
        }
        let raw = WORKER_MSG_HWND_RAW.load(Ordering::SeqCst);
        if raw != 0 {
            unsafe {
                let _ = PostMessageW(
                    HWND(raw as *mut c_void),
                    WM_WORKER_RECONFIGURE,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn is_paused() -> bool {
        APP_PAUSED_ACTIVE.load(Ordering::SeqCst)
    }

    pub fn check_debounce_ok() -> bool {
        let now = now_millis();
        let prev = LAST_TRIGGER_MS.load(Ordering::SeqCst);
        if now.saturating_sub(prev) < 220 {
            return false;
        }
        LAST_TRIGGER_MS.store(now, Ordering::SeqCst);
        true
    }
}

impl Drop for HotkeyManager {
    fn drop(&mut self) {
        WORKER_MSG_HWND_RAW.store(0, Ordering::SeqCst);
        if self.worker_hwnd.0 as isize != 0 {
            unsafe {
                let _ = PostMessageW(self.worker_hwnd, WM_WORKER_SHUTDOWN, WPARAM(0), LPARAM(0));
            }
        }
        // Chờ luồng Worker gỡ sạch `WH_KEYBOARD_LL`, `UnregisterHotKey(VK_SNAPSHOT)` và `DestroyWindow(worker_hwnd)` TRƯỚC,
        // rồi mới xung `0 -> 1` trả `PrintScreenKeyForSnippingEnabled` để `explorer.exe` (`twinui.pcshell.dll`) nhận lại phím gốc 100%!
        if let Some(jh) = self.join_handle.take() {
            let _ = jh.join();
        }
        if EVER_CLAIMED_PRTSCN.swap(false, Ordering::SeqCst)
            || INTERCEPT_PRTSCN_ENABLED.load(Ordering::SeqCst)
        {
            restore_win11_printscreen_registry_and_notify();
        }
    }
}

struct WorkerState {
    ll_hook: Option<HHOOK>,
    prtscn_registered: bool,
    alt_prtscn_registered: bool,
    slot_registered: [bool; 6],
    we_disabled_win11_reg: bool,
}

impl WorkerState {
    unsafe fn sync_hotkeys(&mut self, hwnd: HWND) {
        if self.prtscn_registered {
            let _ = UnregisterHotKey(hwnd, HOTKEY_ID_PRTSCN);
            self.prtscn_registered = false;
        }
        if self.alt_prtscn_registered {
            let _ = UnregisterHotKey(hwnd, HOTKEY_ID_ALT_PRTSCN);
            self.alt_prtscn_registered = false;
        }
        for i in 0..6 {
            if self.slot_registered[i] {
                let _ = UnregisterHotKey(hwnd, HOTKEY_ID_SLOT_BASE + (i as i32));
                self.slot_registered[i] = false;
            }
        }

        if APP_PAUSED_ACTIVE.load(Ordering::SeqCst) {
            if let Some(hk) = self.ll_hook.take() {
                let _ = UnhookWindowsHookEx(hk);
            }
            if self.we_disabled_win11_reg || EVER_CLAIMED_PRTSCN.swap(false, Ordering::SeqCst) {
                restore_win11_printscreen_registry_and_notify();
                self.we_disabled_win11_reg = false;
            }
            self.publish_health_bits(hwnd);
            return;
        }

        if self.ll_hook.is_none() {
            self.ll_hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(low_level_kbd_proc), None, 0).ok();
        } else {
            self.refresh_ll_hook_zero_gap();
        }

        if INTERCEPT_PRTSCN_ENABLED.load(Ordering::SeqCst) {
            ensure_win11_printscreen_registry_disabled();
            self.we_disabled_win11_reg = true;
            EVER_CLAIMED_PRTSCN.store(true, Ordering::SeqCst);
            if RegisterHotKey(hwnd, HOTKEY_ID_PRTSCN, MOD_NOREPEAT, VK_SNAPSHOT_CODE).is_ok() {
                self.prtscn_registered = true;
            } else {
                thread::sleep(std::time::Duration::from_millis(35));
                if RegisterHotKey(hwnd, HOTKEY_ID_PRTSCN, MOD_NOREPEAT, VK_SNAPSHOT_CODE).is_ok() {
                    self.prtscn_registered = true;
                }
            }
            if RegisterHotKey(
                hwnd,
                HOTKEY_ID_ALT_PRTSCN,
                MOD_ALT | MOD_NOREPEAT,
                VK_SNAPSHOT_CODE,
            )
            .is_ok()
            {
                self.alt_prtscn_registered = true;
            }
        } else if self.we_disabled_win11_reg || EVER_CLAIMED_PRTSCN.swap(false, Ordering::SeqCst) {
            restore_win11_printscreen_registry_and_notify();
            self.we_disabled_win11_reg = false;
        }

        let bindings = DESIRED_SLOT_BINDINGS
            .lock()
            .map(|g| *g)
            .unwrap_or_default();

        for (i, b) in bindings.iter().copied().enumerate() {
            if b.vk != 0 {
                let mut win_mods = MOD_NOREPEAT;
                if (b.mods & HK_MOD_ALT) != 0 {
                    win_mods |= MOD_ALT;
                }
                if (b.mods & HK_MOD_CTRL) != 0 {
                    win_mods |= MOD_CONTROL;
                }
                if (b.mods & HK_MOD_SHIFT) != 0 {
                    win_mods |= MOD_SHIFT;
                }
                if (b.mods & HK_MOD_WIN) != 0 {
                    win_mods |= MOD_WIN;
                }
                if RegisterHotKey(
                    hwnd,
                    HOTKEY_ID_SLOT_BASE + (i as i32),
                    HOT_KEY_MODIFIERS(win_mods.0),
                    b.vk,
                )
                .is_ok()
                {
                    self.slot_registered[i] = true;
                }
            }
        }
        self.publish_health_bits(hwnd);
    }

    unsafe fn publish_health_bits(&self, hwnd: HWND) {
        let mut mask: isize = 0;
        if self.ll_hook.is_some() {
            mask |= 0x01;
        }
        if self.prtscn_registered {
            mask |= 0x02;
        }
        if self.alt_prtscn_registered {
            mask |= 0x04;
        }
        if self.slot_registered.iter().any(|&r| r) {
            mask |= 0x08;
        }
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, mask);
    }

    /// Làm mới không độ hở (`SetWindowsHookExW` trước -> `UnhookWindowsHookEx` sau):
    /// Đảm bảo Hook luôn sống 100% và luôn đứng đầu chuỗi LIFO của Windows ngay cả sau khi SnippingTool khởi chạy!
    unsafe fn refresh_ll_hook_zero_gap(&mut self) {
        if let Ok(new_hk) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(low_level_kbd_proc), None, 0) {
            if let Some(old_hk) = self.ll_hook.replace(new_hk) {
                let _ = UnhookWindowsHookEx(old_hk);
            }
        }
    }

    /// Watchdog tự phục hồi: nếu `SnippingTool.exe` vừa mở/đóng làm bật lại cờ Registry hoặc tranh chấp `VK_SNAPSHOT`,
    /// tự động chiếm lại ngay và giữ `WH_KEYBOARD_LL` trên đỉnh chuỗi LIFO!
    unsafe fn watchdog_tick(&mut self, hwnd: HWND) {
        if APP_PAUSED_ACTIVE.load(Ordering::Relaxed) {
            return;
        }
        if INTERCEPT_PRTSCN_ENABLED.load(Ordering::Relaxed) {
            ensure_win11_printscreen_registry_disabled();
            if !self.prtscn_registered {
                if RegisterHotKey(hwnd, HOTKEY_ID_PRTSCN, MOD_NOREPEAT, VK_SNAPSHOT_CODE).is_ok() {
                    self.prtscn_registered = true;
                    EVER_CLAIMED_PRTSCN.store(true, Ordering::Relaxed);
                }
            }
        }
        self.refresh_ll_hook_zero_gap();
        self.publish_health_bits(hwnd);
    }

    unsafe fn cleanup(&mut self, hwnd: HWND) {
        if self.prtscn_registered {
            let _ = UnregisterHotKey(hwnd, HOTKEY_ID_PRTSCN);
            self.prtscn_registered = false;
        }
        if self.alt_prtscn_registered {
            let _ = UnregisterHotKey(hwnd, HOTKEY_ID_ALT_PRTSCN);
            self.alt_prtscn_registered = false;
        }
        for i in 0..6 {
            if self.slot_registered[i] {
                let _ = UnregisterHotKey(hwnd, HOTKEY_ID_SLOT_BASE + (i as i32));
                self.slot_registered[i] = false;
            }
        }
        if let Some(hk) = self.ll_hook.take() {
            let _ = UnhookWindowsHookEx(hk);
        }
    }
}

unsafe fn run_dedicated_hotkey_loop(ready_tx: mpsc::Sender<isize>) {
    let hinst = GetModuleHandleW(None).unwrap_or_default();
    let cls_wide: Vec<u16> = "PitroyWpeHotkeyMsgWnd\0".encode_utf16().collect();
    let wc = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(worker_wnd_proc),
        hInstance: hinst.into(),
        lpszClassName: PCWSTR(cls_wide.as_ptr()),
        ..Default::default()
    };
    let _ = RegisterClassExW(&wc);

    let Ok(hwnd) = CreateWindowExW(
        Default::default(),
        PCWSTR(cls_wide.as_ptr()),
        PCWSTR::null(),
        Default::default(),
        0,
        0,
        0,
        0,
        HWND_MESSAGE,
        None,
        hinst,
        None,
    ) else {
        let _ = ready_tx.send(0);
        return;
    };

    let ll_hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(low_level_kbd_proc), None, 0).ok();
    let mut state = WorkerState {
        ll_hook,
        prtscn_registered: false,
        alt_prtscn_registered: false,
        slot_registered: [false; 6],
        we_disabled_win11_reg: false,
    };
    // Trả về HWND tức thì (< 1ms) cho luồng chính trước khi đăng ký phím tắt
    let _ = ready_tx.send(hwnd.0 as isize);

    state.sync_hotkeys(hwnd);
    let _ = SetTimer(hwnd, TIMER_HOOK_WATCHDOG, 4000, None);

    let mut msg = MSG::default();
    while GetMessageW(&mut msg, None, 0, 0).as_bool() {
        match msg.message {
            WM_WORKER_RECONFIGURE => {
                state.sync_hotkeys(hwnd);
                continue;
            }
            WM_WORKER_REFRESH_HOOK => {
                if !APP_PAUSED_ACTIVE.load(Ordering::Relaxed) {
                    state.refresh_ll_hook_zero_gap();
                }
                state.publish_health_bits(hwnd);
                continue;
            }
            WM_WORKER_SHUTDOWN => {
                let _ = KillTimer(hwnd, TIMER_HOOK_WATCHDOG);
                state.cleanup(hwnd);
                let _ = DestroyWindow(hwnd);
                break;
            }
            WM_TIMER if msg.wParam.0 == TIMER_HOOK_WATCHDOG => {
                state.watchdog_tick(hwnd);
                continue;
            }
            WM_HOTKEY => {
                let hk_id = msg.wParam.0 as i32;
                let maybe_wparam = if hk_id == HOTKEY_ID_PRTSCN {
                    Some(0usize)
                } else if hk_id == HOTKEY_ID_ALT_PRTSCN {
                    Some(CaptureHotkeySlot::Window.trigger_wparam())
                } else if (HOTKEY_ID_SLOT_BASE..HOTKEY_ID_SLOT_BASE + 6).contains(&hk_id) {
                    let idx = (hk_id - HOTKEY_ID_SLOT_BASE) as usize;
                    Some(CaptureHotkeySlot::ALL[idx].trigger_wparam())
                } else {
                    None
                };

                if let Some(wp) = maybe_wparam {
                    if !APP_PAUSED_ACTIVE.load(Ordering::Relaxed)
                        && !is_overlay_really_alive()
                        && !RECORDING_HOTKEY_ACTIVE.load(Ordering::Relaxed)
                        && HotkeyManager::check_debounce_ok()
                    {
                        notify_hub_trigger_capture_with_wparam(wp);
                    }
                }
                continue;
            }
            _ => {}
        }
        let _ = TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }

    state.cleanup(hwnd);
}

unsafe extern "system" fn worker_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_DESTROY {
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

#[inline]
unsafe fn is_overlay_really_alive() -> bool {
    let raw = ACTIVE_OVERLAY_HWND_RAW.load(Ordering::Relaxed);
    if raw == 0 {
        return false;
    }
    if IsWindow(HWND(raw as *mut c_void)).as_bool() {
        true
    } else {
        ACTIVE_OVERLAY_HWND_RAW.store(0, Ordering::Relaxed);
        false
    }
}

#[inline]
unsafe fn notify_hub_trigger_capture_with_wparam(wp: usize) {
    let target = HOOK_TARGET_HUB_HWND.load(Ordering::Relaxed);
    if target != 0 {
        let _ = PostMessageW(
            HWND(target as *mut c_void),
            WM_APP_TRIGGER_CAPTURE,
            WPARAM(wp),
            LPARAM(0),
        );
    }
}

static KEYBOARD_SETTING_AREA: [u16; 9] = [
    b'K' as u16,
    b'e' as u16,
    b'y' as u16,
    b'b' as u16,
    b'o' as u16,
    b'a' as u16,
    b'r' as u16,
    b'd' as u16,
    0,
];

unsafe extern "system" fn notify_explorer_wnd_enum_proc(
    hwnd: HWND,
    lparam: LPARAM,
) -> windows::Win32::Foundation::BOOL {
    let explorer_pid = lparam.0 as u32;
    let mut wnd_pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut wnd_pid));
    if wnd_pid == explorer_pid {
        let mut _res: usize = 0;
        let _ = SendMessageTimeoutW(
            hwnd,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(KEYBOARD_SETTING_AREA.as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            40,
            Some(&mut _res),
        );
    }
    true.into()
}

/// Gửi `WM_SETTINGCHANGE ("Keyboard")` đồng bộ ĐÚNG TỚI các cửa sổ thuộc `explorer.exe` (< 2ms tổng cộng!):
/// Tránh hoàn toàn việc phát con trỏ cục bộ bất đồng bộ ra `HWND_BROADCAST` trước khi tiến trình thoát.
unsafe fn notify_explorer_keyboard_setting_changed() {
    let tray_cls: Vec<u16> = "Shell_TrayWnd\0".encode_utf16().collect();
    if let Ok(tray_hwnd) = FindWindowW(PCWSTR(tray_cls.as_ptr()), None) {
        if tray_hwnd.0 as isize != 0 {
            let mut explorer_pid: u32 = 0;
            GetWindowThreadProcessId(tray_hwnd, Some(&mut explorer_pid));
            if explorer_pid != 0 {
                let _ = EnumWindows(
                    Some(notify_explorer_wnd_enum_proc),
                    LPARAM(explorer_pid as isize),
                );
                let mut child = HWND::default();
                for _ in 0..256 {
                    let Ok(next) = FindWindowExW(HWND_MESSAGE, child, PCWSTR::null(), PCWSTR::null())
                    else {
                        break;
                    };
                    if next.0 as isize == 0 {
                        break;
                    }
                    child = next;
                    let mut wpid: u32 = 0;
                    GetWindowThreadProcessId(child, Some(&mut wpid));
                    if wpid == explorer_pid {
                        let mut _res: usize = 0;
                        let _ = SendMessageTimeoutW(
                            child,
                            WM_SETTINGCHANGE,
                            WPARAM(0),
                            LPARAM(KEYBOARD_SETTING_AREA.as_ptr() as isize),
                            SMTO_ABORTIFHUNG,
                            40,
                            Some(&mut _res),
                        );
                    }
                }
            }
        }
    }
}

/// Chỉ ghi Registry `0` khi giá trị hiện tại khác `0` và báo `explorer.exe` nhả `VK_SNAPSHOT` ngay lập tức.
fn ensure_win11_printscreen_registry_disabled() {
    unsafe {
        let subkey: Vec<u16> = "Control Panel\\Keyboard\0".encode_utf16().collect();
        let val_name: Vec<u16> = "PrintScreenKeyForSnippingEnabled\0".encode_utf16().collect();
        let mut cur_val: u32 = 99;
        let mut cb: u32 = size_of::<u32>() as u32;
        if RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(val_name.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut cur_val as *mut u32 as *mut c_void),
            Some(&mut cb),
        )
        .is_ok()
            && cur_val == 0
        {
            return;
        }

        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
        .is_ok()
        {
            let zero: u32 = 0;
            let bytes =
                std::slice::from_raw_parts(&zero as *const u32 as *const u8, size_of::<u32>());
            let _ = RegSetValueExW(hkey, PCWSTR(val_name.as_ptr()), 0, REG_DWORD, Some(bytes));
            let _ = RegFlushKey(hkey);
            let _ = RegCloseKey(hkey);
            notify_explorer_keyboard_setting_changed();
        }
    }
}

/// Khôi phục 100% phím `PrintScreen` gốc cho Windows 11 (`twinui.pcshell.dll` `MakePrintScreenKeyYieldable`):
/// Do `RegisterHotKey(VK_SNAPSHOT)` của ứng dụng đã gỡ bỏ mục đăng ký Yieldable của `explorer.exe` trong nhân `win32k`,
/// việc ghi thẳng `1` đè lên `1` sẽ không kích hoạt lại hàm đăng ký `0x28e08c` nếu khóa sẵn mang giá trị `1`.
/// Tạo xung chuyển trạng thái thật `0 -> (28ms) -> 1` sau khi đã nhả hết `VK_SNAPSHOT` để ép `RegNotifyChangeKeyValue`
/// của `explorer.exe` dọn sạch trạng thái cũ và đăng ký mới lại `PrintScreen` cho Snipping Tool!
pub fn restore_win11_printscreen_registry_and_notify() {
    unsafe {
        let subkey: Vec<u16> = "Control Panel\\Keyboard\0".encode_utf16().collect();
        let val_name: Vec<u16> = "PrintScreenKeyForSnippingEnabled\0".encode_utf16().collect();

        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
        .is_ok()
        {
            let zero: u32 = 0;
            let z_bytes =
                std::slice::from_raw_parts(&zero as *const u32 as *const u8, size_of::<u32>());
            let _ = RegSetValueExW(hkey, PCWSTR(val_name.as_ptr()), 0, REG_DWORD, Some(z_bytes));
            let _ = RegFlushKey(hkey);
            let _ = RegCloseKey(hkey);
        }

        thread::sleep(std::time::Duration::from_millis(28));

        let mut hkey2 = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            KEY_SET_VALUE,
            &mut hkey2,
        )
        .is_ok()
        {
            let one: u32 = 1;
            let o_bytes =
                std::slice::from_raw_parts(&one as *const u32 as *const u8, size_of::<u32>());
            let _ = RegSetValueExW(hkey2, PCWSTR(val_name.as_ptr()), 0, REG_DWORD, Some(o_bytes));
            let _ = RegFlushKey(hkey2);
            let _ = RegCloseKey(hkey2);
            notify_explorer_keyboard_setting_changed();
        }
    }
}

unsafe fn inject_menu_mask_key_0xe8() {
    let inputs = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(VK_MENU_MASK_E8),
                    wScan: 0,
                    dwFlags: Default::default(),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(VK_MENU_MASK_E8),
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
    ];
    let _ = SendInput(&inputs, size_of::<INPUT>() as i32);
}

unsafe extern "system" fn low_level_kbd_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let msg = wparam.0 as u32;
        if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
            let kb = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
            let is_injected = (kb.flags.0 & LLKHF_INJECTED.0) != 0;

            if !is_injected
                && !APP_PAUSED_ACTIVE.load(Ordering::Relaxed)
                && !is_overlay_really_alive()
                && !RECORDING_HOTKEY_ACTIVE.load(Ordering::Relaxed)
            {
                let win_down = is_down(VK_LWIN_CODE) || is_down(VK_RWIN_CODE);

                if kb.vkCode == VK_SNAPSHOT_CODE
                    && INTERCEPT_PRTSCN_ENABLED.load(Ordering::Relaxed)
                    && !win_down
                {
                    let alt_down = is_down(VK_MENU_CODE);
                    let wp = if alt_down {
                        CaptureHotkeySlot::Window.trigger_wparam()
                    } else {
                        0usize
                    };
                    if HotkeyManager::check_debounce_ok() {
                        notify_hub_trigger_capture_with_wparam(wp);
                    }
                    return LRESULT(1);
                }

                if kb.vkCode == VK_S_CODE && INTERCEPT_WIN_SHIFT_S_ENABLED.load(Ordering::Relaxed) {
                    let shift_down = is_down(VK_SHIFT_CODE)
                        || is_down(VK_LSHIFT_CODE)
                        || is_down(VK_RSHIFT_CODE);
                    let ctrl_down = is_down(VK_CONTROL_CODE);
                    let alt_down = is_down(VK_MENU_CODE);

                    if win_down && shift_down && !ctrl_down && !alt_down {
                        inject_menu_mask_key_0xe8();
                        if HotkeyManager::check_debounce_ok() {
                            notify_hub_trigger_capture_with_wparam(0);
                        }
                        return LRESULT(1);
                    }
                }
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

#[inline]
unsafe fn is_down(vk: i32) -> bool {
    (GetAsyncKeyState(vk) as u16 & 0x8000) != 0
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_toggle_is_atomic_and_idempotent() {
        HotkeyManager::set_paused(false);
        assert!(!HotkeyManager::is_paused());
        HotkeyManager::set_paused(true);
        assert!(HotkeyManager::is_paused());
        HotkeyManager::set_paused(true);
        assert!(HotkeyManager::is_paused());
        HotkeyManager::set_paused(false);
        assert!(!HotkeyManager::is_paused());
    }
}
