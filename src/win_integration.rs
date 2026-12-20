use std::ffi::c_void;
use std::fs::{self, File};
use std::io::BufWriter;
use std::mem::size_of;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, OnceLock};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows::core::{HSTRING, PCWSTR, PWSTR};
use windows::Data::Xml::Dom::XmlDocument;
use windows::UI::Notifications::{ToastNotification, ToastNotificationManager, ToastNotifier};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, LUID, WPARAM};
use windows::Win32::Security::{
    AdjustTokenPrivileges, DuplicateTokenEx, GetTokenInformation, LookupPrivilegeValueW,
    SecurityImpersonation, TokenElevation, TokenPrimary, SE_PRIVILEGE_ENABLED, TOKEN_ACCESS_MASK,
    TOKEN_ADJUST_PRIVILEGES, TOKEN_DUPLICATE, TOKEN_ELEVATION, TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW,
    RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_ENUMERATE_SUB_KEYS, KEY_READ, KEY_SET_VALUE,
    KEY_WRITE, REG_BINARY, REG_DWORD, REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_BINARY,
    RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
};
use windows::Win32::System::Threading::{
    CreateProcessW, GetCurrentProcess, OpenProcess, OpenProcessToken, WaitForSingleObject,
    CREATE_NO_WINDOW, PROCESS_INFORMATION, PROCESS_QUERY_INFORMATION,
    PROCESS_QUERY_LIMITED_INFORMATION, STARTF_FORCEOFFFEEDBACK, STARTUPINFOW,
};
use windows::Win32::UI::Shell::{
    ShellExecuteExW, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, FindWindowW, GetShellWindow, GetWindowThreadProcessId,
    SendMessageTimeoutW, SMTO_ABORTIFHUNG, SW_SHOWNORMAL, WM_COPYDATA,
};

use crate::config::{app_data_root, SaveNameFormat};
use crate::fluent_gfx::{fill_round_rect_aa, Rgba};
use crate::i18n::{Tr, UiLang};
use crate::snipping_bridge::{
    launch_in_snipping_tool, next_permanent_png_path, wait_until_nonempty_media_file,
    write_bgra_png_atomic, STORAGE_FILE_BROKER_KEEPALIVE,
};

const AUMID_ID: &str = "PitroyTech.WinPrintScreenEnhance";
const TOAST_TAG_SHOT: &str = "wpe_shot";
const TOAST_TAG_VID: &str = "wpe_vid";
const TOAST_GROUP: &str = "wpe_group";
pub const COPYDATA_TOAST_OPEN_FILE: usize = 0x5750_4501;
const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const STARTUP_APPROVED_SUBKEY: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run";
const RUN_VALUE_NAME: &str = "WinPrintScreenEnhance";
const LEGACY_RUN_VALUE_NAME: &str = "SmartSnip";
const SCHED_TASK_NAME: &str = "PitroyTech_WinPrintScreenEnhance";

#[link(name = "advapi32")]
extern "system" {
    fn CreateProcessWithTokenW(
        hToken: HANDLE,
        dwLogonFlags: u32,
        lpApplicationName: PCWSTR,
        lpCommandLine: PWSTR,
        dwCreationFlags: u32,
        lpEnvironment: *const c_void,
        lpCurrentDirectory: PCWSTR,
        lpStartupInfo: *const STARTUPINFOW,
        lpProcessInformation: *mut PROCESS_INFORMATION,
    ) -> i32;
}

/// Kiểm tra tiến trình hiện tại đã chạy ở quyền `Administrator` (`High Integrity`) hay chưa.
pub fn is_current_process_elevated() -> bool {
    unsafe {
        let mut h_tok = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut h_tok).is_err() {
            return false;
        }
        let mut elev = TOKEN_ELEVATION::default();
        let mut ret_len: u32 = 0;
        let ok = GetTokenInformation(
            h_tok,
            TokenElevation,
            Some(&mut elev as *mut TOKEN_ELEVATION as *mut c_void),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        )
        .is_ok();
        let _ = CloseHandle(h_tok);
        ok && elev.TokenIsElevated != 0
    }
}

/// Kiểm tra xem tiến trình `pid` đang chạy ngầm đã có quyền `Administrator` (`High Integrity`) hay chưa.
pub fn is_process_pid_elevated(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    unsafe {
        let Ok(hp) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            // Nếu tiến trình hiện tại là Medium Integrity mà bị chặn mở process đích -> đích có Integrity cao hơn (Elevated)
            return !is_current_process_elevated();
        };
        let mut h_tok = HANDLE::default();
        if OpenProcessToken(hp, TOKEN_QUERY, &mut h_tok).is_err() {
            let _ = CloseHandle(hp);
            return !is_current_process_elevated();
        }
        let mut elev = TOKEN_ELEVATION::default();
        let mut ret_len: u32 = 0;
        let ok = GetTokenInformation(
            h_tok,
            TokenElevation,
            Some(&mut elev as *mut TOKEN_ELEVATION as *mut c_void),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        )
        .is_ok();
        let _ = CloseHandle(h_tok);
        let _ = CloseHandle(hp);
        ok && elev.TokenIsElevated != 0
    }
}

/// Tự nâng quyền lên `Administrator` (`ShellExecuteExW` `"runas"`, giống hệt hành vi mặc định của `CrystalDiskInfo`)
/// để bắt trọn `PrintScreen` / `Win + Shift + S` / phím tắt riêng ngay cả khi người dùng đang đứng trong cửa sổ Admin!
pub fn relaunch_self_as_administrator(extra_args: &[String]) -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let exe_w: Vec<u16> = format!("{}\0", exe.to_string_lossy()).encode_utf16().collect();
    let verb_w: Vec<u16> = "runas\0".encode_utf16().collect();

    let joined_params = extra_args
        .iter()
        .filter(|a| *a != "--elevated-relaunch")
        .map(|a| {
            if a.contains(' ') || a.contains('\t') || a.is_empty() {
                format!("\"{}\"", a.replace('"', "\\\""))
            } else {
                a.clone()
            }
        })
        .chain(std::iter::once("--elevated-relaunch".to_string()))
        .collect::<Vec<_>>()
        .join(" ");
    let params_w: Vec<u16> = format!("{}\0", joined_params).encode_utf16().collect();

    unsafe {
        let mut sei = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOASYNC,
            lpVerb: PCWSTR(verb_w.as_ptr()),
            lpFile: PCWSTR(exe_w.as_ptr()),
            lpParameters: PCWSTR(params_w.as_ptr()),
            nShow: SW_SHOWNORMAL.0 as i32,
            ..Default::default()
        };
        ShellExecuteExW(&mut sei).is_ok()
    }
}

/// Mẫu chuẩn Microsoft (Raymond Chen): Khi Daemon đang chạy ở quyền `Administrator` (`High Integrity`),
/// ủy quyền mở các ứng dụng UWP (`Snipping Tool` / `Photos Video Trim`) hoặc gửi Toast ở đúng Token `Medium Integrity`
/// của `explorer.exe` để UWP Broker của Windows 11 không bao giờ từ chối kích hoạt!
pub fn spawn_unelevated_self_args(args: &[&str]) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("current_exe err: {}", e))?;
    let mut cmd = format!("\"{}\"", exe.to_string_lossy());
    for a in args {
        cmd.push(' ');
        if a.contains(' ') || a.contains('\t') || a.is_empty() {
            cmd.push('"');
            cmd.push_str(&a.replace('"', "\\\""));
            cmd.push('"');
        } else {
            cmd.push_str(a);
        }
    }
    let mut cmd_w: Vec<u16> = format!("{}\0", cmd).encode_utf16().collect();

    unsafe {
        let shell_hwnd: HWND = GetShellWindow();
        if shell_hwnd.0.is_null() {
            return Err("GetShellWindow null".to_string());
        }
        let mut explorer_pid: u32 = 0;
        let _ = GetWindowThreadProcessId(shell_hwnd, Some(&mut explorer_pid));
        if explorer_pid == 0 {
            return Err("explorer_pid == 0".to_string());
        }

        // Bật `SeIncreaseQuotaPrivilege` trên token hiện tại để `CreateProcessWithTokenW` luôn được phép chạy
        let mut h_self_tok = HANDLE::default();
        if OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &mut h_self_tok,
        )
        .is_ok()
        {
            let priv_name: Vec<u16> = "SeIncreaseQuotaPrivilege\0".encode_utf16().collect();
            let mut luid = LUID::default();
            if LookupPrivilegeValueW(PCWSTR::null(), PCWSTR(priv_name.as_ptr()), &mut luid).is_ok()
            {
                let mut tp = TOKEN_PRIVILEGES {
                    PrivilegeCount: 1,
                    ..Default::default()
                };
                tp.Privileges[0].Luid = luid;
                tp.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
                let _ = AdjustTokenPrivileges(h_self_tok, false, Some(&tp), 0, None, None);
            }
            let _ = CloseHandle(h_self_tok);
        }

        let h_exp = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, explorer_pid)
            .or_else(|_| OpenProcess(PROCESS_QUERY_INFORMATION, false, explorer_pid))
            .map_err(|e| format!("OpenProcess explorer err: {}", e))?;
        let mut h_exp_tok = HANDLE::default();
        if let Err(e) = OpenProcessToken(h_exp, TOKEN_DUPLICATE, &mut h_exp_tok) {
            let _ = CloseHandle(h_exp);
            return Err(format!("OpenProcessToken explorer err: {}", e));
        }

        let mut h_primary = HANDLE::default();
        let dup_res = DuplicateTokenEx(
            h_exp_tok,
            TOKEN_ACCESS_MASK(0x000F_01FF), // TOKEN_ALL_ACCESS
            None,
            SecurityImpersonation,
            TokenPrimary,
            &mut h_primary,
        );
        let _ = CloseHandle(h_exp_tok);
        let _ = CloseHandle(h_exp);
        dup_res.map_err(|e| format!("DuplicateTokenEx err: {}", e))?;

        let si = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            dwFlags: STARTF_FORCEOFFFEEDBACK,
            ..Default::default()
        };
        let mut pi = PROCESS_INFORMATION::default();
        let ok = CreateProcessWithTokenW(
            h_primary,
            0,
            PCWSTR::null(),
            PWSTR(cmd_w.as_mut_ptr()),
            CREATE_NO_WINDOW.0,
            std::ptr::null(),
            PCWSTR::null(),
            &si,
            &mut pi,
        );
        let _ = CloseHandle(h_primary);
        if ok != 0 {
            let _ = CloseHandle(pi.hThread);
            let _ = CloseHandle(pi.hProcess);
            Ok(())
        } else {
            Err("CreateProcessWithTokenW failed".to_string())
        }
    }
}

/// Mở ảnh `.png` trong **Snipping Tool** hoặc video `.mp4` trong **Video Trim**:
/// Khi tiến trình chính đang chạy quyền `Administrator`, tự chuyển sang tiến trình con `--shell-open` ở `Medium Integrity`
/// của `explorer.exe` (giữ sống `IStorageFile` 28s ở tiến trình nền); nếu chạy trực tiếp trong Daemon thì tách luồng giữ sống `IStorageFile` 28s.
pub fn launch_media_in_post_editor(media_path: &Path) -> Result<(), String> {
    if is_current_process_elevated() {
        let p_str = media_path.to_string_lossy();
        if spawn_unelevated_self_args(&["--shell-open", p_str.as_ref()]).is_ok() {
            return Ok(());
        }
    }
    let path_owned = media_path.to_path_buf();
    let (tx, rx) = mpsc::sync_channel::<Result<(), String>>(1);
    thread::Builder::new()
        .name("wpe-istorage-keepalive".to_string())
        .spawn(move || unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            match launch_in_snipping_tool(&path_owned) {
                Ok(_held_storage) => {
                    let _ = tx.send(Ok(()));
                    thread::sleep(STORAGE_FILE_BROKER_KEEPALIVE);
                }
                Err(e) => {
                    let _ = tx.send(Err(e));
                }
            }
            CoUninitialize();
        })
        .map_err(|e| format!("spawn keepalive thread err: {}", e))?;
    rx.recv()
        .map_err(|e| format!("keepalive channel err: {}", e))?
}

/// Trích xuất đường dẫn tệp `.exe` từ chuỗi lệnh lưu trong `HKCU\...\Run` (ví dụ `"\"C:\\Tools\\App.exe\" --startup"`).
pub fn extract_exe_from_run_cmd(raw_cmd: &str) -> Option<PathBuf> {
    let trimmed = raw_cmd.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(rest) = trimmed.strip_prefix('"') {
        let end_q = rest.find('"')?;
        let p = rest[..end_q].trim();
        if p.is_empty() {
            None
        } else {
            Some(PathBuf::from(p))
        }
    } else {
        let lower = trimmed.to_ascii_lowercase();
        if let Some(idx) = lower.find(".exe") {
            let p = trimmed[..idx + 4].trim();
            if p.is_empty() {
                None
            } else {
                Some(PathBuf::from(p))
            }
        } else {
            let p = trimmed.split_whitespace().next()?;
            Some(PathBuf::from(p))
        }
    }
}

fn norm_win_path_key(p: &Path) -> String {
    let raw = p.to_string_lossy().replace('/', "\\");
    raw.trim()
        .trim_start_matches(r"\\?\")
        .to_lowercase()
}

fn read_run_registry_raw_cmd() -> Option<String> {
    unsafe {
        let subkey: Vec<u16> = format!("{}\0", RUN_SUBKEY).encode_utf16().collect();
        let val_name: Vec<u16> = format!("{}\0", RUN_VALUE_NAME).encode_utf16().collect();
        let mut buf = [0u16; 520];
        let mut cb = (buf.len() * 2) as u32;
        if RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(val_name.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut c_void),
            Some(&mut cb),
        )
        .is_ok()
        {
            let len = ((cb as usize) / 2).saturating_sub(1);
            let s = String::from_utf16_lossy(&buf[..len]);
            if !s.trim().is_empty() {
                return Some(s);
            }
        }
        None
    }
}

/// Kiểm tra xem người dùng có tắt ứng dụng trong `Task Manager -> Startup apps` (`StartupApproved\Run`, byte đầu lẻ như `0x03`) hay không.
fn is_startup_approved_disabled_by_os() -> bool {
    unsafe {
        let subkey: Vec<u16> = format!("{}\0", STARTUP_APPROVED_SUBKEY)
            .encode_utf16()
            .collect();
        let val_name: Vec<u16> = format!("{}\0", RUN_VALUE_NAME).encode_utf16().collect();
        let mut buf = [0u8; 24];
        let mut cb = buf.len() as u32;
        if RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(val_name.as_ptr()),
            RRF_RT_REG_BINARY,
            None,
            Some(buf.as_mut_ptr() as *mut c_void),
            Some(&mut cb),
        )
        .is_ok()
            && cb >= 1
        {
            // Trên Windows 10/11: 0x02 / 0x06 = Enabled, 0x03 / 0x01 / số lẻ = Disabled
            (buf[0] & 1) == 1
        } else {
            false
        }
    }
}

/// Khi người dùng chủ động bật lại `Khởi động cùng Windows` trong ứng dụng, mở khóa luôn cờ `StartupApproved\Run` nếu trước đó từng tắt trong Task Manager.
unsafe fn ensure_startup_approved_enabled() {
    let subkey: Vec<u16> = format!("{}\0", STARTUP_APPROVED_SUBKEY)
        .encode_utf16()
        .collect();
    let val_name: Vec<u16> = format!("{}\0", RUN_VALUE_NAME).encode_utf16().collect();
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
        if is_startup_approved_disabled_by_os() {
            let enabled_bytes: [u8; 12] = [0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
            let _ = RegSetValueExW(
                hkey,
                PCWSTR(val_name.as_ptr()),
                0,
                REG_BINARY,
                Some(&enabled_bytes),
            );
        }
        let _ = RegCloseKey(hkey);
    }
}

fn system_scheduled_task_xml_path() -> PathBuf {
    let windir = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
    PathBuf::from(windir)
        .join("System32")
        .join("Tasks")
        .join(SCHED_TASK_NAME)
}

fn parse_scheduled_task_xml_content(xml: &str) -> Option<(bool, PathBuf)> {
    let lower = xml.to_ascii_lowercase();
    let enabled = !lower.contains("<enabled>false</enabled>");

    let cmd_open = lower.find("<command>")?;
    let after_open = cmd_open + "<command>".len();
    let cmd_close_rel = lower[after_open..].find("</command>")?;
    let raw_cmd = xml[after_open..after_open + cmd_close_rel]
        .trim()
        .trim_matches('"')
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&");
    if raw_cmd.is_empty() {
        return None;
    }
    Some((enabled, PathBuf::from(raw_cmd)))
}

/// Đọc trực tiếp tệp XML của Windows Task Scheduler (`0.03 ms`, không cần gọi tiến trình `schtasks.exe`)
/// để kiểm tra tác vụ tự khởi động quyền Admin có đang bật (`<Enabled>true</Enabled>`) và trỏ tới tệp `.exe` nào.
fn read_scheduled_task_target_exe() -> Option<(bool, PathBuf)> {
    let task_file = system_scheduled_task_xml_path();
    let bytes = fs::read(task_file).ok()?;
    let xml = if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        let u16s: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&u16s)
    } else {
        String::from_utf8_lossy(&bytes).into_owned()
    };
    parse_scheduled_task_xml_content(&xml)
}

fn run_schtasks_hidden(cmd_args: &str) -> bool {
    unsafe {
        let windir = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
        let schtasks = PathBuf::from(windir).join("System32").join("schtasks.exe");
        let mut full_cmd: Vec<u16> =
            format!("\"{}\" {}\0", schtasks.to_string_lossy(), cmd_args)
                .encode_utf16()
                .collect();
        let si = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            dwFlags: STARTF_FORCEOFFFEEDBACK,
            ..Default::default()
        };
        let mut pi = PROCESS_INFORMATION::default();
        if CreateProcessW(
            PCWSTR::null(),
            PWSTR(full_cmd.as_mut_ptr()),
            None,
            None,
            false,
            CREATE_NO_WINDOW,
            None,
            PCWSTR::null(),
            &si,
            &mut pi,
        )
        .is_ok()
        {
            let _ = WaitForSingleObject(pi.hProcess, 4000);
            let mut exit_code: u32 = 1;
            let _ = windows::Win32::System::Threading::GetExitCodeProcess(
                pi.hProcess,
                &mut exit_code,
            );
            let _ = CloseHandle(pi.hThread);
            let _ = CloseHandle(pi.hProcess);
            exit_code == 0
        } else {
            false
        }
    }
}

fn register_elevated_logon_scheduled_task(exe_path: &Path) -> Result<(), String> {
    let username = std::env::var("USERNAME").unwrap_or_default();
    let domain = std::env::var("USERDOMAIN").unwrap_or_default();
    let user_id = if !domain.is_empty() && !username.is_empty() {
        format!("{}\\{}", domain, username)
    } else if !username.is_empty() {
        username
    } else {
        return Err("Không xác định được tài khoản người dùng hiện tại.".to_string());
    };

    let xml_body = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\r\n\
<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\r\n\
  <Triggers>\r\n\
    <LogonTrigger>\r\n\
      <Enabled>true</Enabled>\r\n\
      <UserId>{user}</UserId>\r\n\
    </LogonTrigger>\r\n\
  </Triggers>\r\n\
  <Principals>\r\n\
    <Principal id=\"Author\">\r\n\
      <UserId>{user}</UserId>\r\n\
      <LogonType>InteractiveToken</LogonType>\r\n\
      <RunLevel>HighestAvailable</RunLevel>\r\n\
    </Principal>\r\n\
  </Principals>\r\n\
  <Settings>\r\n\
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>\r\n\
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>\r\n\
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>\r\n\
    <AllowHardTerminate>true</AllowHardTerminate>\r\n\
    <StartWhenAvailable>true</StartWhenAvailable>\r\n\
    <AllowStartOnDemand>true</AllowStartOnDemand>\r\n\
    <Enabled>true</Enabled>\r\n\
    <Hidden>false</Hidden>\r\n\
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>\r\n\
    <Priority>5</Priority>\r\n\
  </Settings>\r\n\
  <Actions Context=\"Author\">\r\n\
    <Exec>\r\n\
      <Command>{exe}</Command>\r\n\
      <Arguments>--startup</Arguments>\r\n\
    </Exec>\r\n\
  </Actions>\r\n\
</Task>\r\n",
        user = xml_escape(&user_id),
        exe = xml_escape(&exe_path.to_string_lossy()),
    );

    let mut utf16_bytes = Vec::with_capacity(2 + xml_body.len() * 2);
    utf16_bytes.extend_from_slice(&[0xFF, 0xFE]);
    for u in xml_body.encode_utf16() {
        utf16_bytes.extend_from_slice(&u.to_le_bytes());
    }

    let tmp_dir = app_data_root();
    let _ = fs::create_dir_all(&tmp_dir);
    let xml_file = tmp_dir.join("autostart_task.xml");
    fs::write(&xml_file, &utf16_bytes)
        .map_err(|e| format!("Không ghi được XML Task Scheduler: {}", e))?;

    let args = format!(
        "/Create /TN \"{}\" /XML \"{}\" /F",
        SCHED_TASK_NAME,
        xml_file.to_string_lossy()
    );
    let ok = run_schtasks_hidden(&args);
    let _ = fs::remove_file(&xml_file);
    if ok {
        Ok(())
    } else {
        Err("schtasks /Create thất bại.".to_string())
    }
}

fn delete_elevated_logon_scheduled_task() {
    if system_scheduled_task_xml_path().exists() {
        let args = format!("/Delete /TN \"{}\" /F", SCHED_TASK_NAME);
        let _ = run_schtasks_hidden(&args);
    }
}

fn clear_hkcu_run_entries() {
    unsafe {
        let subkey: Vec<u16> = format!("{}\0", RUN_SUBKEY).encode_utf16().collect();
        let val_name: Vec<u16> = format!("{}\0", RUN_VALUE_NAME).encode_utf16().collect();
        let legacy_name: Vec<u16> = format!("{}\0", LEGACY_RUN_VALUE_NAME).encode_utf16().collect();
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
            let _ = RegDeleteValueW(hkey, PCWSTR(legacy_name.as_ptr()));
            let _ = RegDeleteValueW(hkey, PCWSTR(val_name.as_ptr()));
            let _ = RegCloseKey(hkey);
        }
    }
}

/// Đồng bộ tự khởi động cùng Windows:
/// - Khi chạy quyền `Administrator` (mặc định mới): đăng ký **Windows Task Scheduler (`HighestAvailable` + `PT0S`)**
///   giống `CrystalDiskInfo` & `PowerToys` để khi bật máy phần mềm tự chạy ngầm dưới khay với quyền Admin mà KHÔNG bật bảng hỏi UAC!
/// - Dự phòng về khóa `HKCU\...\Run` nếu môi trường không có quyền Admin.
pub fn sync_autostart_registry(enable: bool) -> Result<(), String> {
    if is_current_process_elevated() {
        if enable {
            let exe = std::env::current_exe()
                .map_err(|e| format!("Không đọc được đường dẫn thực thi: {}", e))?;
            if !exe.exists() {
                delete_elevated_logon_scheduled_task();
                clear_hkcu_run_entries();
                return Err("Tệp thực thi hiện tại đã bị dời hoặc xóa.".to_string());
            }
            if register_elevated_logon_scheduled_task(&exe).is_ok() {
                clear_hkcu_run_entries();
                return Ok(());
            }
        } else {
            delete_elevated_logon_scheduled_task();
            clear_hkcu_run_entries();
            return Ok(());
        }
    }

    unsafe {
        let subkey: Vec<u16> = format!("{}\0", RUN_SUBKEY).encode_utf16().collect();
        let val_name: Vec<u16> = format!("{}\0", RUN_VALUE_NAME).encode_utf16().collect();
        let legacy_name: Vec<u16> = format!("{}\0", LEGACY_RUN_VALUE_NAME).encode_utf16().collect();
        let mut hkey = HKEY::default();

        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
        .ok()
        .map_err(|e| format!("Không mở được Registry khởi động: {}", e))?;

        let _ = RegDeleteValueW(hkey, PCWSTR(legacy_name.as_ptr()));
        let res = if enable {
            let exe = std::env::current_exe()
                .map_err(|e| format!("Không đọc được đường dẫn thực thi: {}", e))?;
            if !exe.exists() {
                let _ = RegDeleteValueW(hkey, PCWSTR(val_name.as_ptr()));
                let _ = RegCloseKey(hkey);
                return Err("Tệp thực thi hiện tại đã bị dời hoặc xóa.".to_string());
            }
            let cmd = format!("\"{}\" --startup", exe.to_string_lossy());
            let r = write_reg_sz(hkey, Some(&val_name), &cmd);
            ensure_startup_approved_enabled();
            r
        } else {
            let _ = RegDeleteValueW(hkey, PCWSTR(val_name.as_ptr()));
            Ok(())
        };

        let _ = RegCloseKey(hkey);
        res
    }
}

/// Tự động đối chiếu, nâng cấp từ `HKCU\...\Run` cũ sang Task Scheduler `HighestAvailable` và chữa lành đường dẫn khi dời tệp `.exe` Portable!
pub fn reconcile_autostart_on_launch() -> bool {
    let Ok(cur_exe) = std::env::current_exe() else {
        return false;
    };
    if !cur_exe.exists() {
        let _ = sync_autostart_registry(false);
        return false;
    }

    if is_current_process_elevated() {
        if let Some((task_enabled, task_exe)) = read_scheduled_task_target_exe() {
            clear_hkcu_run_entries();
            if !task_enabled {
                return false;
            }
            if norm_win_path_key(&task_exe) != norm_win_path_key(&cur_exe) {
                let _ = sync_autostart_registry(true);
            }
            return true;
        }
        // Tự động di trú nếu người dùng đã bật `Khởi động cùng Windows` ở bản trước (`HKCU\...\Run`)!
        if let Some(raw_cmd) = read_run_registry_raw_cmd() {
            if !is_startup_approved_disabled_by_os() && extract_exe_from_run_cmd(&raw_cmd).is_some() {
                let _ = sync_autostart_registry(true);
                return true;
            }
        }
        return false;
    }

    let Some(raw_cmd) = read_run_registry_raw_cmd() else {
        return false;
    };
    if is_startup_approved_disabled_by_os() {
        return false;
    }
    if let Some(reg_exe) = extract_exe_from_run_cmd(&raw_cmd) {
        if norm_win_path_key(&reg_exe) != norm_win_path_key(&cur_exe) {
            let _ = sync_autostart_registry(true);
        }
        true
    } else {
        let _ = sync_autostart_registry(false);
        false
    }
}

/// Kiểm tra tức thì (`0.03 ms`, đọc trực tiếp tệp XML hệ thống hoặc Registry) xem `Khởi động cùng Windows` có đang bật hay không.
pub fn is_autostart_enabled_in_registry() -> bool {
    if is_current_process_elevated() {
        if let Some((task_enabled, task_exe)) = read_scheduled_task_target_exe() {
            if !task_enabled {
                return false;
            }
            if task_exe.exists() {
                return true;
            } else {
                let _ = sync_autostart_registry(false);
                return false;
            }
        }
    }

    let Some(raw_cmd) = read_run_registry_raw_cmd() else {
        return false;
    };
    if is_startup_approved_disabled_by_os() {
        return false;
    }
    if let Some(reg_exe) = extract_exe_from_run_cmd(&raw_cmd) {
        if reg_exe.exists() {
            true
        } else {
            let _ = sync_autostart_registry(false);
            false
        }
    } else {
        let _ = sync_autostart_registry(false);
        false
    }
}

/// Đăng ký `AppUserModelID` (kèm biểu tượng PNG sắc nét) và giao thức `smartsnip:` trong `HKCU\Software\Classes`
/// để thông báo Windows 11 Action Center hiển thị đúng tên `Win PrintScreen Enhance` & nhấp vào mở thẳng Snipping Tool!
pub fn ensure_aumid_and_protocol_registered() {
    let icon_path = ensure_app_icon_png();
    let Ok(exe_path) = std::env::current_exe() else {
        return;
    };
    let exe_str = exe_path.to_string_lossy();

    unsafe {
        // 1. HKCU\Software\Classes\AppUserModelId\PitroyTech.WinPrintScreenEnhance
        if let Ok(hk) = create_hkcu_key(&format!(
            "Software\\Classes\\AppUserModelId\\{}",
            AUMID_ID
        )) {
            let name_dn: Vec<u16> = "DisplayName\0".encode_utf16().collect();
            let _ = write_reg_sz(hk, Some(&name_dn), "Win PrintScreen Enhance");
            if let Some(ref ic) = icon_path {
                let name_ic: Vec<u16> = "IconUri\0".encode_utf16().collect();
                let _ = write_reg_sz(hk, Some(&name_ic), &ic.to_string_lossy());
            }
            let _ = RegCloseKey(hk);
        }

        // 2. HKCU\Software\Classes\smartsnip (Protocol Handler)
        if let Ok(hk_proto) = create_hkcu_key("Software\\Classes\\smartsnip") {
            let _ = write_reg_sz(hk_proto, None, "URL:SmartSnip Protocol");
            let url_proto: Vec<u16> = "URL Protocol\0".encode_utf16().collect();
            let _ = write_reg_sz(hk_proto, Some(&url_proto), "");
            let _ = RegCloseKey(hk_proto);
        }

        if let Ok(hk_cmd) = create_hkcu_key("Software\\Classes\\smartsnip\\shell\\open\\command") {
            let cmd = format!("\"{}\" --toast-open \"%1\"", exe_str);
            let _ = write_reg_sz(hk_cmd, None, &cmd);
            let _ = RegCloseKey(hk_cmd);
        }
    }
}

/// Xử lý khi người dùng nhấp vào thẻ Thông báo Windows 11 hoặc nút hành động:
/// Ưu tiên ủy quyền `WM_COPYDATA` sang tiến trình Daemon thường trực (kèm cấp quyền `AllowSetForegroundWindow`)
/// để `IStorageFile` COM không bao giờ bị hủy sớm trước khi `Photos.exe` / `SnippingTool.exe` nạp xong!
pub fn handle_toast_protocol_uri(raw_uri: &str) {
    unsafe {
        let _ = AllowSetForegroundWindow(u32::MAX);
    }
    let trimmed = raw_uri.trim().trim_matches('"');
    if let Some(idx) = trimmed.find("file=") {
        let encoded = &trimmed[idx + 5..];
        let path_str = percent_decode_utf8(encoded);
        let p = Path::new(&path_str);
        if wait_until_nonempty_media_file(p, 1500) {
            // Khi `--toast-open` được `explorer.exe` gọi ở `Medium Integrity` (giữ sẵn quyền Foreground từ cú nhấp thông báo!),
            // mở trực tiếp UWP `Snipping Tool` / `Photos Video Trim` ngay tại đây & giữ sống `IStorageFile` + căn hộ MTA đủ `28s` (`Trap A55`)
            // để `SnippingToolSandbox.SandboxedBackgroundTask` đọc xong luồng ảnh qua DCOM không bao giờ bị đứt giữa chừng!
            if !is_current_process_elevated() {
                if let Ok(_held_storage) = launch_in_snipping_tool(p) {
                    thread::sleep(STORAGE_FILE_BROKER_KEEPALIVE);
                    return;
                }
            }
            unsafe {
                let cls_wide: Vec<u16> = crate::hub_window::HUB_WINDOW_CLASS
                    .encode_utf16()
                    .chain(std::iter::once(0))
                    .collect();
                if let Ok(hub_hwnd) = FindWindowW(PCWSTR(cls_wide.as_ptr()), None) {
                    if !hub_hwnd.0.is_null() {
                        let mut hub_pid: u32 = 0;
                        let _ = GetWindowThreadProcessId(hub_hwnd, Some(&mut hub_pid));
                        if hub_pid != 0 {
                            let _ = AllowSetForegroundWindow(hub_pid);
                        }
                        let utf8 = path_str.as_bytes();
                        let cds = COPYDATASTRUCT {
                            dwData: COPYDATA_TOAST_OPEN_FILE,
                            cbData: utf8.len() as u32,
                            lpData: utf8.as_ptr() as *mut c_void,
                        };
                        let mut ack: usize = 0;
                        if SendMessageTimeoutW(
                            hub_hwnd,
                            WM_COPYDATA,
                            WPARAM(0),
                            LPARAM(&cds as *const COPYDATASTRUCT as isize),
                            SMTO_ABORTIFHUNG,
                            1500,
                            Some(&mut ack),
                        )
                        .0 != 0
                            && ack == 1
                        {
                            return;
                        }
                    }
                }
            }
            if let Ok(_held_storage) = launch_in_snipping_tool(p) {
                thread::sleep(STORAGE_FILE_BROKER_KEEPALIVE);
            }
        }
    }
}

/// Dọn bớt tệp đệm cũ sau khi thông báo đã hiển thị xong (ngoài đường găng độ trễ!).
fn prune_toast_cache_dir(cache_dir: &Path) {
    if let Ok(entries) = fs::read_dir(cache_dir) {
        let mut pngs: Vec<(u64, PathBuf)> = Vec::new();
        let mut mp4s: Vec<(u64, PathBuf)> = Vec::new();
        for e in entries.flatten() {
            let p = e.path();
            let ext = p
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let fname = p
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");
            if fname.starts_with("recovery_") || fname.starts_with("recording_active_") {
                continue;
            }
            let mtime = e
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            if ext == "png" {
                pngs.push((mtime, p));
            } else if ext == "mp4" {
                mp4s.push((mtime, p));
            }
        }
        if pngs.len() > 24 {
            pngs.sort_by_key(|k| k.0);
            for (_, old_p) in pngs.iter().take(pngs.len() - 24) {
                let _ = fs::remove_file(old_p);
            }
        }
        if mp4s.len() > 10 {
            mp4s.sort_by_key(|k| k.0);
            for (_, old_p) in mp4s.iter().take(mp4s.len() - 10) {
                let _ = fs::remove_file(old_p);
            }
        }
    }
}

/// Gửi Thông báo Windows 11 gốc (`Windows.UI.Notifications.ToastNotificationManager`)
/// hỗ trợ tách riêng `hero_image_file` (ảnh thu nhỏ siêu tốc <= 640px để Shell giải mã < 3ms)
/// và `launch_target_file` (ảnh 4K gốc 100% sắc nét để mở trong Snipping Tool OneOCR),
/// đồng thời tái sử dụng `ToastNotifier` đã khởi động sẵn và xóa hàng đợi cũ để hiện tức thì!
pub fn send_native_win11_hero_toast_fast(
    cached_notifier: Option<&ToastNotifier>,
    title: &str,
    subtitle: &str,
    hero_image_file: Option<&Path>,
    launch_target_file: Option<&Path>,
    open_snip_btn_label: Option<&str>,
) -> Result<(), String> {
    let launch_uri = if let Some(p) = launch_target_file {
        format!("smartsnip:ocr?file={}", percent_encode_path(&p.to_string_lossy()))
    } else {
        "smartsnip:noop".to_string()
    };

    let hero_xml = if let Some(p) = hero_image_file {
        let file_uri = path_to_file_uri(p);
        format!(
            "<image placement=\"hero\" src=\"{}\"/>",
            xml_escape(&file_uri)
        )
    } else {
        String::new()
    };

    let actions_xml = if let (Some(btn_lbl), Some(_)) = (open_snip_btn_label, launch_target_file) {
        format!(
            "<actions><action content=\"{}\" activationType=\"protocol\" arguments=\"{}\"/></actions>",
            xml_escape(btn_lbl),
            xml_escape(&launch_uri)
        )
    } else {
        String::new()
    };

    let xml_payload = format!(
        "<toast activationType=\"protocol\" launch=\"{}\"><visual><binding template=\"ToastGeneric\">{hero}<text>{t}</text><text>{s}</text></binding></visual>{act}</toast>",
        xml_escape(&launch_uri),
        hero = hero_xml,
        t = xml_escape(title),
        s = xml_escape(subtitle),
        act = actions_xml,
    );

    let is_video_toast = launch_target_file
        .and_then(|p| p.extension())
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("mp4"))
        .unwrap_or(false);
    let aumid_hs = HSTRING::from(AUMID_ID);
    let tag_hs = HSTRING::from(if is_video_toast {
        TOAST_TAG_VID
    } else {
        TOAST_TAG_SHOT
    });
    let grp_hs = HSTRING::from(TOAST_GROUP);

    let doc = XmlDocument::new().map_err(|e| format!("XmlDocument::new lỗi: {}", e))?;
    doc.LoadXml(&HSTRING::from(xml_payload.as_str()))
        .map_err(|e| format!("LoadXml lỗi: {}", e))?;

    let toast =
        ToastNotification::CreateToastNotification(&doc).map_err(|e| format!("Toast lỗi: {}", e))?;
    let _ = toast.SetTag(&tag_hs);
    let _ = toast.SetGroup(&grp_hs);

    // Xóa thẻ popup đang treo (nếu vừa chụp cách đó 1-4 giây) để Windows 11 không giữ thông báo mới trong hàng đợi 5s!
    if let Ok(hist) = ToastNotificationManager::History() {
        let _ = hist.RemoveGroupedTagWithId(&tag_hs, &grp_hs, &aumid_hs);
    }

    let show_res = if let Some(notifier) = cached_notifier {
        notifier
            .Show(&toast)
            .map_err(|e| format!("Notifier::Show lỗi: {}", e))
    } else {
        ToastNotificationManager::CreateToastNotifierWithId(&aumid_hs)
            .map_err(|e| format!("CreateToastNotifier lỗi: {}", e))
            .and_then(|notifier| {
                notifier
                    .Show(&toast)
                    .map_err(|e| format!("Notifier::Show lỗi: {}", e))
            })
    };

    // Nếu tiến trình đang chạy quyền `Administrator` mà UWP Notification Broker trên máy từ chối token High-Integrity:
    // Tự động chuyển tiếp XML sang tiến trình con `--shell-toast` chạy ở `Medium Integrity` của `explorer.exe`!
    if let Err(err) = show_res {
        if is_current_process_elevated() {
            let cache_dir = app_data_root().join("Cache");
            let _ = fs::create_dir_all(&cache_dir);
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let xml_p = cache_dir.join(format!("toast_payload_{}.xml", ts));
            if fs::write(&xml_p, xml_payload.as_bytes()).is_ok() {
                let tag_str = if is_video_toast {
                    TOAST_TAG_VID
                } else {
                    TOAST_TAG_SHOT
                };
                if spawn_unelevated_self_args(&[
                    "--shell-toast",
                    &xml_p.to_string_lossy(),
                    tag_str,
                ])
                .is_ok()
                {
                    return Ok(());
                }
                let _ = fs::remove_file(&xml_p);
            }
        }
        return Err(err);
    }

    Ok(())
}

/// Phát thông báo Toast từ tệp XML tạm khi được gọi ở ngữ cảnh `Medium Integrity` (`--shell-toast`).
pub fn handle_shell_toast_xml_file(xml_path_str: &str, tag_str: &str) {
    let xml_p = Path::new(xml_path_str);
    let Ok(xml_payload) = fs::read_to_string(xml_p) else {
        return;
    };
    let _ = fs::remove_file(xml_p);

    let aumid_hs = HSTRING::from(AUMID_ID);
    let tag_hs = HSTRING::from(tag_str);
    let grp_hs = HSTRING::from(TOAST_GROUP);

    if let Ok(doc) = XmlDocument::new() {
        if doc.LoadXml(&HSTRING::from(xml_payload)).is_ok() {
            if let Ok(toast) = ToastNotification::CreateToastNotification(&doc) {
                let _ = toast.SetTag(&tag_hs);
                let _ = toast.SetGroup(&grp_hs);
                if let Ok(hist) = ToastNotificationManager::History() {
                    let _ = hist.RemoveGroupedTagWithId(&tag_hs, &grp_hs, &aumid_hs);
                }
                if let Ok(notifier) = ToastNotificationManager::CreateToastNotifierWithId(&aumid_hs)
                {
                    let _ = notifier.Show(&toast);
                    thread::sleep(Duration::from_millis(120));
                }
            }
        }
    }
}

/// Tạo ảnh thu nhỏ Hero (chiều rộng tối đa 640px, RGB 24-bit, `NoFilter` + `Fast`) trong ~1.5ms
/// để Windows 11 Action Center nạp và bung thông báo tức thì ngay khi thả chuột!
fn write_fast_hero_thumbnail_png(
    out_path: &Path,
    src_w: u32,
    src_h: u32,
    bgra_top_down: &[u8],
) -> Result<(), String> {
    if src_w == 0 || src_h == 0 {
        return Err("Kích thước ảnh rỗng".to_string());
    }
    let max_hero_w: u32 = 640;
    let (dst_w, dst_h) = if src_w > max_hero_w {
        let dh = ((src_h as u64 * max_hero_w as u64) / (src_w as u64)).max(1) as u32;
        (max_hero_w, dh)
    } else {
        (src_w, src_h)
    };

    let src_stride = (src_w as usize) * 4;
    let mut rgb = Vec::with_capacity((dst_w as usize) * (dst_h as usize) * 3);
    for dy in 0..dst_h {
        let sy = (((dy as u64) * (src_h as u64)) / (dst_h as u64)) as usize;
        let row_off = sy * src_stride;
        for dx in 0..dst_w {
            let sx = (((dx as u64) * (src_w as u64)) / (dst_w as u64)) as usize;
            let px_off = row_off + sx * 4;
            if px_off + 3 < bgra_top_down.len() {
                let a = bgra_top_down[px_off + 3] as u32;
                let inv = 255 - a;
                // Pha vùng góc trong suốt / bóng đổ lên nền sáng trung tính để ảnh xem trước Hero Toast luôn sắc nét
                let r = ((bgra_top_down[px_off + 2] as u32 * a + 245 * inv + 127) / 255) as u8;
                let g = ((bgra_top_down[px_off + 1] as u32 * a + 246 * inv + 127) / 255) as u8;
                let b = ((bgra_top_down[px_off] as u32 * a + 248 * inv + 127) / 255) as u8;
                rgb.push(r);
                rgb.push(g);
                rgb.push(b);
            } else {
                rgb.extend_from_slice(&[245, 246, 248]);
            }
        }
    }

    let f = File::create(out_path).map_err(|e| format!("Lỗi tạo Hero PNG: {}", e))?;
    let mut enc = png::Encoder::new(BufWriter::new(f), dst_w, dst_h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::Fast);
    enc.set_filter(png::FilterType::NoFilter);
    let mut writer = enc.write_header().map_err(|e| format!("Lỗi header Hero PNG: {}", e))?;
    writer
        .write_image_data(&rgb)
        .map_err(|e| format!("Lỗi ghi Hero PNG: {}", e))?;
    writer.finish().map_err(|e| format!("Lỗi đóng Hero PNG: {}", e))?;
    Ok(())
}

/// Trích xuất khung PNG 64×64 khử răng cưa 4× MSAA trực tiếp từ tài nguyên nhúng `assets/app_icon.ico`
/// để biểu tượng trên thông báo Windows 11 Action Center luôn đồng bộ 100% với biểu tượng ứng dụng.
fn extract_png_frame_from_ico(ico_bytes: &[u8], target_width: u8) -> Option<&[u8]> {
    if ico_bytes.len() < 6 {
        return None;
    }
    let count = u16::from_le_bytes([ico_bytes[4], ico_bytes[5]]) as usize;
    let dir_end = 6usize.saturating_add(count.saturating_mul(16));
    if ico_bytes.len() < dir_end {
        return None;
    }
    for i in 0..count {
        let ent = 6 + i * 16;
        let w = ico_bytes[ent];
        let size = u32::from_le_bytes([
            ico_bytes[ent + 8],
            ico_bytes[ent + 9],
            ico_bytes[ent + 10],
            ico_bytes[ent + 11],
        ]) as usize;
        let offset = u32::from_le_bytes([
            ico_bytes[ent + 12],
            ico_bytes[ent + 13],
            ico_bytes[ent + 14],
            ico_bytes[ent + 15],
        ]) as usize;
        let end = offset.saturating_add(size);
        if w == target_width && size > 8 && end <= ico_bytes.len() {
            let slice = &ico_bytes[offset..end];
            if slice.starts_with(b"\x89PNG\r\n\x1a\n") {
                return Some(slice);
            }
        }
    }
    None
}

fn ensure_app_icon_png() -> Option<PathBuf> {
    const EMBEDDED_ICO: &[u8] = include_bytes!("../assets/app_icon.ico");
    let dir = app_data_root();
    let _ = fs::create_dir_all(&dir);
    let icon_file = dir.join("wpe_fluent2_aumid_icon.png");
    if let Ok(meta) = fs::metadata(&icon_file) {
        if meta.len() > 512 {
            return Some(icon_file);
        }
    }

    if let Some(png_bytes) = extract_png_frame_from_ico(EMBEDDED_ICO, 64)
        .or_else(|| extract_png_frame_from_ico(EMBEDDED_ICO, 48))
    {
        if fs::write(&icon_file, png_bytes).is_ok() {
            return Some(icon_file);
        }
    }

    let sz = 64i32;
    let mut bgra = vec![0u8; (sz * sz * 4) as usize];
    fill_round_rect_aa(
        &mut bgra,
        sz,
        sz,
        windows::Win32::Foundation::RECT {
            left: 4,
            top: 4,
            right: 60,
            bottom: 60,
        },
        14.0,
        Rgba::rgb(0, 103, 192),
        None,
    );
    fill_round_rect_aa(
        &mut bgra,
        sz,
        sz,
        windows::Win32::Foundation::RECT {
            left: 16,
            top: 18,
            right: 48,
            bottom: 46,
        },
        6.0,
        Rgba(0, 0, 0, 0),
        Some((3.5, Rgba::rgb(255, 255, 255))),
    );
    fill_round_rect_aa(
        &mut bgra,
        sz,
        sz,
        windows::Win32::Foundation::RECT {
            left: 26,
            top: 26,
            right: 38,
            bottom: 38,
        },
        6.0,
        Rgba::rgb(255, 255, 255),
        None,
    );

    if write_rgba_png_file(&icon_file, sz as u32, sz as u32, &bgra).is_ok() {
        Some(icon_file)
    } else {
        None
    }
}

fn write_rgba_png_file(
    out_path: &Path,
    width: u32,
    height: u32,
    bgra_top_down: &[u8],
) -> Result<(), String> {
    let mut rgba = Vec::with_capacity((width as usize) * (height as usize) * 4);
    for px in bgra_top_down.chunks_exact(4) {
        rgba.push(px[2]);
        rgba.push(px[1]);
        rgba.push(px[0]);
        rgba.push(px[3].max(if px[0] == 0 && px[1] == 0 && px[2] == 0 && px[3] == 0 { 0 } else { 255 }));
    }
    let f = File::create(out_path).map_err(|e| format!("Lỗi tạo PNG: {}", e))?;
    let mut enc = png::Encoder::new(BufWriter::new(f), width, height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::Fast);
    let mut writer = enc.write_header().map_err(|e| format!("Lỗi header PNG: {}", e))?;
    writer
        .write_image_data(&rgba)
        .map_err(|e| format!("Lỗi ghi PNG: {}", e))?;
    writer.finish().map_err(|e| format!("Lỗi đóng PNG: {}", e))?;
    Ok(())
}

fn path_to_file_uri(p: &Path) -> String {
    let raw = p.to_string_lossy().replace('\\', "/");
    let clean = raw.strip_prefix("//?/").unwrap_or(&raw);
    let mut out = String::from("file:///");
    for b in clean.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' | b':' => {
                out.push(b as char);
            }
            _ => {
                out.push_str(&format!("%{:02X}", b));
            }
        }
    }
    out
}

fn percent_encode_path(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    for b in s.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => out.push(*b as char),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn percent_decode_utf8(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex_str, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

unsafe fn create_hkcu_key(subkey_str: &str) -> Result<HKEY, String> {
    let subkey: Vec<u16> = format!("{}\0", subkey_str).encode_utf16().collect();
    let mut hk = HKEY::default();
    RegCreateKeyExW(
        HKEY_CURRENT_USER,
        PCWSTR(subkey.as_ptr()),
        0,
        None,
        REG_OPTION_NON_VOLATILE,
        KEY_WRITE,
        None,
        &mut hk,
        None,
    )
    .ok()
    .map_err(|e| format!("RegCreateKeyExW lỗi: {}", e))?;
    Ok(hk)
}

unsafe fn write_reg_sz(hkey: HKEY, name_wide: Option<&[u16]>, value: &str) -> Result<(), String> {
    let wide_val: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    let byte_slice = std::slice::from_raw_parts(wide_val.as_ptr() as *const u8, wide_val.len() * 2);
    let name_ptr = name_wide.map(|n| PCWSTR(n.as_ptr())).unwrap_or(PCWSTR::null());
    RegSetValueExW(hkey, name_ptr, 0, REG_SZ, Some(byte_slice))
        .ok()
        .map_err(|e| format!("RegSetValueExW lỗi: {}", e))
}

/// Bật `IsPromoted = 1` trong `HKCU\Control Panel\NotifyIconSettings` **DUY NHẤT LẦN ĐẦU TIÊN**
/// khi khóa của tệp `.exe` hiện tại chưa từng có giá trị `IsPromoted`.
/// Nếu người dùng đã tự kéo biểu tượng vào ngăn ẩn `^` (`IsPromoted = 0` đã tồn tại), TUYỆT ĐỐI giữ nguyên lựa chọn của người dùng!
pub fn promote_tray_icon_visibility() {
    if promote_tray_icon_visibility_once() {
        return;
    }
    let _ = thread::Builder::new()
        .name("wpe-tray-promote".to_string())
        .spawn(|| {
            thread::sleep(std::time::Duration::from_millis(450));
            let _ = promote_tray_icon_visibility_once();
        });
}

fn promote_tray_icon_visibility_once() -> bool {
    let Ok(cur_exe) = std::env::current_exe() else {
        return false;
    };
    let exe_norm = norm_win_path_key(&cur_exe);
    if exe_norm.is_empty() {
        return false;
    }

    let mut matched_cur_exe = false;

    unsafe {
        let root_subkey: Vec<u16> = "Control Panel\\NotifyIconSettings\0".encode_utf16().collect();
        let mut hroot = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(root_subkey.as_ptr()),
            0,
            KEY_ENUMERATE_SUB_KEYS | KEY_READ,
            &mut hroot,
        )
        .is_err()
        {
            return false;
        }

        let val_exec: Vec<u16> = "ExecutablePath\0".encode_utf16().collect();
        let val_prom: Vec<u16> = "IsPromoted\0".encode_utf16().collect();

        let mut index = 0u32;
        loop {
            let mut name_buf = [0u16; 128];
            let mut name_len = name_buf.len() as u32;
            if RegEnumKeyExW(
                hroot,
                index,
                windows::core::PWSTR(name_buf.as_mut_ptr()),
                &mut name_len,
                None,
                windows::core::PWSTR::null(),
                None,
                None,
            )
            .is_err()
            {
                break;
            }
            index += 1;

            let child_name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
            let child_path: Vec<u16> = format!(
                "Control Panel\\NotifyIconSettings\\{}\0",
                child_name
            )
            .encode_utf16()
            .collect();

            let mut path_buf = [0u16; 520];
            let mut cb = (path_buf.len() * 2) as u32;
            if RegGetValueW(
                HKEY_CURRENT_USER,
                PCWSTR(child_path.as_ptr()),
                PCWSTR(val_exec.as_ptr()),
                RRF_RT_REG_SZ,
                None,
                Some(path_buf.as_mut_ptr() as *mut c_void),
                Some(&mut cb),
            )
            .is_ok()
            {
                let char_len = ((cb as usize) / 2).saturating_sub(1);
                let found_raw = String::from_utf16_lossy(&path_buf[..char_len]);
                let found_norm = norm_win_path_key(Path::new(&found_raw));
                if found_norm == exe_norm {
                    matched_cur_exe = true;

                    // Kiểm tra xem `IsPromoted` đã tồn tại chưa:
                    // - Khi ứng dụng chạy lần đầu tiên trong đời, `explorer.exe` tạo khóa mà CHƯA CÓ `IsPromoted` -> ta đặt `1` một lần duy nhất.
                    // - Khi người dùng kéo icon vào ngăn ẩn `^`, Windows ghi `IsPromoted = 0` -> giá trị ĐÃ TỒN TẠI nên TUYỆT ĐỐI không ghi đè!
                    let mut existing_prom: u32 = 0;
                    let mut prom_cb = size_of::<u32>() as u32;
                    let already_configured = RegGetValueW(
                        HKEY_CURRENT_USER,
                        PCWSTR(child_path.as_ptr()),
                        PCWSTR(val_prom.as_ptr()),
                        RRF_RT_REG_DWORD,
                        None,
                        Some(&mut existing_prom as *mut u32 as *mut c_void),
                        Some(&mut prom_cb),
                    )
                    .is_ok();

                    if !already_configured {
                        let mut hchild = HKEY::default();
                        if RegOpenKeyExW(
                            HKEY_CURRENT_USER,
                            PCWSTR(child_path.as_ptr()),
                            0,
                            KEY_SET_VALUE,
                            &mut hchild,
                        )
                        .is_ok()
                        {
                            let one: u32 = 1;
                            let bytes = std::slice::from_raw_parts(
                                &one as *const u32 as *const u8,
                                size_of::<u32>(),
                            );
                            let _ = RegSetValueExW(
                                hchild,
                                PCWSTR(val_prom.as_ptr()),
                                0,
                                REG_DWORD,
                                Some(bytes),
                            );
                            let _ = RegCloseKey(hchild);
                        }
                    }
                }
            }
        }

        let _ = RegCloseKey(hroot);
    }

    matched_cur_exe
}

pub struct MtaHandoffJob {
    pub enqueued_at: Instant,
    pub lang: UiLang,
    pub img_w: u32,
    pub img_h: u32,
    pub bgra: Arc<Vec<u8>>,
    pub will_copy_to_clipboard: bool,
    pub save_permanent_png: bool,
    pub save_name_format: SaveNameFormat,
    pub save_directory: String,
    pub pre_allocated_save_path: Option<PathBuf>,
    pub already_written_on_disk: bool,
    pub open_in_snipping_tool: bool,
    pub send_win_notification: bool,
    pub snipping_tool_available: bool,
}

pub struct MtaVideoHandoffJob {
    pub lang: UiLang,
    pub vid_w: u32,
    pub vid_h: u32,
    pub duration_str: String,
    pub preview_bgra_top_down: Option<Vec<u8>>,
    pub final_mp4_path: PathBuf,
    pub saved_permanently: bool,
    pub copied_to_clipboard: bool,
    pub open_in_snipping_tool: bool,
    pub send_win_notification: bool,
}

enum FastMtaTask {
    Capture(MtaHandoffJob),
    VideoFinished(MtaVideoHandoffJob),
    TextToast { title: String, subtitle: String },
}

static FAST_MTA_TX: OnceLock<mpsc::Sender<FastMtaTask>> = OnceLock::new();

/// Khởi động sẵn luồng MTA (`COINIT_MULTITHREADED`) và mở sẵn kết nối RPC `ToastNotifier` ngay từ lúc bật app:
/// Nhờ đó khi người dùng thả chuột chụp, thông báo Windows 11 bắn ra tức thì (~5-12ms) mà không tốn 250ms khởi tạo lạnh!
pub fn prewarm_toast_mta_engine() {
    let _ = get_or_init_mta_sender();
}

fn get_or_init_mta_sender() -> &'static mpsc::Sender<FastMtaTask> {
    FAST_MTA_TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<FastMtaTask>();
        let _ = thread::Builder::new()
            .name("wpe-toast-mta".to_string())
            .spawn(move || unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);

                let cache_dir = app_data_root().join("Cache");
                let _ = fs::create_dir_all(&cache_dir);

                // Làm nóng sẵn COM Factory `XmlDocument` và kênh RPC `ToastNotifier` tới `wpnservice`!
                let _ = XmlDocument::new();
                let cached_notifier =
                    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(AUMID_ID))
                        .ok();

                while let Ok(task) = rx.recv() {
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        match task {
                            FastMtaTask::TextToast { title, subtitle } => {
                                let _ = send_native_win11_hero_toast_fast(
                                    cached_notifier.as_ref(),
                                    &title,
                                    &subtitle,
                                    None,
                                    None,
                                    None,
                                );
                            }
                            FastMtaTask::Capture(job) => {
                                handle_fast_capture_job(&cache_dir, cached_notifier.as_ref(), job);
                            }
                            FastMtaTask::VideoFinished(vjob) => {
                                handle_fast_video_job(&cache_dir, cached_notifier.as_ref(), vjob);
                            }
                        }
                    }));
                }

                CoUninitialize();
            });
        tx
    })
}

fn handle_fast_capture_job(
    cache_dir: &Path,
    cached_notifier: Option<&ToastNotifier>,
    job: MtaHandoffJob,
) {
    let _ = fs::create_dir_all(cache_dir);
    let t = Tr(job.lang);
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);

    // 1. Dùng đường dẫn đã đặt chỗ trước (hoặc cấp phát mới < 0.05ms, chưa nén 4K!) để gắn sẵn vào URI thông báo!
    let planned_permanent = if let Some(existing) = job.pre_allocated_save_path.clone() {
        Some(existing)
    } else if job.save_permanent_png {
        next_permanent_png_path(&job.save_directory, job.save_name_format).ok()
    } else {
        None
    };

    let full_target_path = match planned_permanent.clone() {
        Some(p) => Some(p),
        None if job.open_in_snipping_tool || job.send_win_notification => {
            Some(cache_dir.join(format!("snip_{}.png", ts)))
        }
        None => None,
    };

    // 2. ƯU TIÊN SỐ 1 (ĐƯỜNG GĂNG < 8ms): Tạo ảnh thu nhỏ Hero <= 640px (~1.5ms) & BẮN THÔNG BÁO NGAY LẬP TỨC!
    if job.send_win_notification {
        let hero_thumb_path = cache_dir.join(format!("hero_{}.png", ts));
        let hero_ok = write_fast_hero_thumbnail_png(
            &hero_thumb_path,
            job.img_w,
            job.img_h,
            job.bgra.as_slice(),
        )
        .is_ok();

        let toast_title = if job.will_copy_to_clipboard {
            t.toast_copied_title()
        } else if planned_permanent.is_some() {
            t.toast_saved_title()
        } else {
            t.toast_captured_title()
        };

        let toast_sub = if let Some(ref pf) = planned_permanent {
            let fname = pf
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "PNG".to_string());
            t.toast_saved_file_sub(&fname)
        } else {
            t.toast_autosave_off_sub().to_string()
        };

        let btn_lbl = if job.snipping_tool_available && !job.open_in_snipping_tool {
            Some(t.toast_btn_open_snipping_tool())
        } else {
            None
        };

        let _ = send_native_win11_hero_toast_fast(
            cached_notifier,
            toast_title,
            &toast_sub,
            if hero_ok {
                Some(hero_thumb_path.as_path())
            } else {
                None
            },
            full_target_path.as_deref(),
            btn_lbl,
        );

        let elapsed_ms = (job.enqueued_at.elapsed().as_micros() as f64) / 1000.0;
        let _ = fs::write(
            app_data_root().join("last_toast_latency_ms.txt"),
            format!("{:.2}\n", elapsed_ms),
        );
    }

    // 3. HẬU KỲ NỀN (SAU KHI THÔNG BÁO ĐÃ HIỆN TRÊN MÀN HÌNH!): Ghi ảnh gốc 4K không suy hao
    if let Some(ref full_p) = full_target_path {
        let write_ok = if job.already_written_on_disk && planned_permanent.as_ref() == Some(full_p) {
            true
        } else {
            write_bgra_png_atomic(full_p, job.img_w, job.img_h, job.bgra.as_slice()).is_ok()
        };

        if write_ok && job.open_in_snipping_tool {
            let launch_p = full_p.clone();
            // Tách sang luồng con để luồng `wpe-toast-mta` luôn rảnh 100% cho lần chụp kế tiếp!
            let _ = thread::Builder::new()
                .name("wpe-snip-launch".to_string())
                .spawn(move || unsafe {
                    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                    let _ = launch_media_in_post_editor(&launch_p);
                    thread::sleep(Duration::from_millis(280));
                    crate::hotkey_hook::HotkeyManager::request_hook_refresh();
                    CoUninitialize();
                });
        }
    }

    // 4. Dọn bộ đệm Cache ở cuối cùng khi không còn bất kỳ tác vụ nào chờ
    prune_toast_cache_dir(cache_dir);
}

/// Đẩy công việc vào luồng MTA đã làm nóng sẵn (0.01ms, không cấp phát luồng mới!).
pub fn spawn_background_mta_handoff(job: MtaHandoffJob) {
    let _ = get_or_init_mta_sender().send(FastMtaTask::Capture(job));
}

/// Đẩy công việc hậu kỳ Video `.mp4` (Hero Toast + mở trình cắt Trim/GIF của Snipping Tool) sang luồng MTA làm nóng sẵn.
pub fn spawn_background_mta_video_handoff(job: MtaVideoHandoffJob) {
    let _ = get_or_init_mta_sender().send(FastMtaTask::VideoFinished(job));
}

fn handle_fast_video_job(
    cache_dir: &Path,
    cached_notifier: Option<&ToastNotifier>,
    job: MtaVideoHandoffJob,
) {
    let _ = fs::create_dir_all(cache_dir);
    let t = Tr(job.lang);
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);

    if job.send_win_notification {
        let hero_path = job.preview_bgra_top_down.as_ref().and_then(|bgra| {
            let hp = cache_dir.join(format!("hero_vid_{}.png", ts));
            if write_fast_hero_thumbnail_png(&hp, job.vid_w, job.vid_h, bgra.as_slice()).is_ok() {
                Some(hp)
            } else {
                None
            }
        });

        let toast_title = if job.saved_permanently {
            t.toast_video_saved_title(&job.duration_str)
        } else if job.copied_to_clipboard {
            t.toast_video_copied_title(&job.duration_str)
        } else {
            t.toast_video_saved_title(&job.duration_str)
        };

        let toast_sub = if job.saved_permanently {
            let fname = job
                .final_mp4_path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "MP4".to_string());
            t.toast_saved_file_sub(&fname)
        } else {
            t.toast_autosave_off_sub().to_string()
        };

        let btn_lbl = if !job.open_in_snipping_tool {
            Some(t.toast_btn_edit_video())
        } else {
            None
        };

        let _ = send_native_win11_hero_toast_fast(
            cached_notifier,
            &toast_title,
            &toast_sub,
            hero_path.as_deref(),
            Some(job.final_mp4_path.as_path()),
            btn_lbl,
        );
    }

    if job.open_in_snipping_tool && job.final_mp4_path.exists() {
        let launch_p = job.final_mp4_path.clone();
        let _ = thread::Builder::new()
            .name("wpe-snip-vid-launch".to_string())
            .spawn(move || unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                let _ = launch_media_in_post_editor(&launch_p);
                thread::sleep(Duration::from_millis(320));
                crate::hotkey_hook::HotkeyManager::request_hook_refresh();
                CoUninitialize();
            });
    }

    prune_toast_cache_dir(cache_dir);
}

/// Gửi thông báo văn bản ngắn (ví dụ Ống hút màu `#RRGGBB`) qua luồng MTA làm nóng sẵn.
pub fn spawn_background_text_toast(title: String, subtitle: String) {
    let _ = get_or_init_mta_sender().send(FastMtaTask::TextToast { title, subtitle });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_exe_from_run_cmd_parses_quoted_and_unquoted_paths() {
        let p1 = extract_exe_from_run_cmd("\"C:\\Program Files\\Tools\\WinPrintScreenEnhance.exe\" --startup")
            .unwrap();
        assert_eq!(
            norm_win_path_key(&p1),
            "c:\\program files\\tools\\winprintscreenenhance.exe"
        );

        let p2 = extract_exe_from_run_cmd("D:\\Apps\\WinPrintScreenEnhance.exe --startup").unwrap();
        assert_eq!(norm_win_path_key(&p2), "d:\\apps\\winprintscreenenhance.exe");

        assert!(extract_exe_from_run_cmd("   ").is_none());
        assert!(extract_exe_from_run_cmd("\"\"").is_none());
    }

    #[test]
    fn parse_scheduled_task_xml_extracts_enabled_and_command_path() {
        let xml_enabled = r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2">
  <Settings><Enabled>true</Enabled></Settings>
  <Actions><Exec><Command>C:\Apps &amp; Tools\WinPrintScreenEnhance.exe</Command><Arguments>--startup</Arguments></Exec></Actions>
</Task>"#;
        let (en, p) = parse_scheduled_task_xml_content(xml_enabled).unwrap();
        assert!(en);
        assert_eq!(
            norm_win_path_key(&p),
            "c:\\apps & tools\\winprintscreenenhance.exe"
        );

        let xml_disabled = r#"<Task><Settings><Enabled>false</Enabled></Settings><Actions><Exec><Command>D:\WinPrintScreenEnhance.exe</Command></Exec></Actions></Task>"#;
        let (en2, p2) = parse_scheduled_task_xml_content(xml_disabled).unwrap();
        assert!(!en2);
        assert_eq!(norm_win_path_key(&p2), "d:\\winprintscreenenhance.exe");

        assert!(parse_scheduled_task_xml_content("<Task></Task>").is_none());
    }
}
