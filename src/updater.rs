use std::ffi::c_void;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::mem::size_of;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::{
    CreateProcessW, OpenProcess, WaitForSingleObject, DETACHED_PROCESS, PROCESS_INFORMATION,
    PROCESS_SYNCHRONIZE, STARTF_FORCEOFFFEEDBACK, STARTUPINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

use crate::i18n::{Tr, UiLang};

pub const WM_APP_UPDATE_STATE: u32 = 0x8035;

const GITHUB_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/pitroytech2/Win-PrintScreen-Enhance/releases/latest";
const TARGET_EXE_ASSET_NAME: &str = "WinPrintScreenEnhance.exe";

static UPDATE_TASK_RUNNING: AtomicBool = AtomicBool::new(false);

/// Máy trạng thái cập nhật thủ công (Deterministic FSM — không bao giờ tự chạy nền khi khởi động).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate { version: String },
    Downloading { version: String, percent: u8 },
    ReadyToRestart { version: String, new_exe_ready: PathBuf },
    Error { message: String },
}

pub struct UpdateEventPayload {
    pub status: UpdateStatus,
}

#[repr(C)]
struct UrlComponentsW {
    dw_struct_size: u32,
    lpsz_scheme: *mut u16,
    dw_scheme_length: u32,
    n_scheme: i32,
    lpsz_host_name: *mut u16,
    dw_host_name_length: u32,
    n_port: u16,
    lpsz_user_name: *mut u16,
    dw_user_name_length: u32,
    lpsz_password: *mut u16,
    dw_password_length: u32,
    lpsz_url_path: *mut u16,
    dw_url_path_length: u32,
    lpsz_extra_info: *mut u16,
    dw_extra_info_length: u32,
}

const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
const WINHTTP_QUERY_CONTENT_LENGTH: u32 = 5;
const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;
const INTERNET_SCHEME_HTTPS: i32 = 2;
const MOVEFILE_REPLACE_EXISTING: u32 = 0x0000_0001;

#[link(name = "winhttp")]
extern "system" {
    fn WinHttpOpen(
        pszAgentW: PCWSTR,
        dwAccessType: u32,
        pszProxyW: PCWSTR,
        pszProxyBypassW: PCWSTR,
        dwFlags: u32,
    ) -> *mut c_void;
    fn WinHttpSetTimeouts(
        hInternet: *mut c_void,
        nResolveTimeout: i32,
        nConnectTimeout: i32,
        nSendTimeout: i32,
        nReceiveTimeout: i32,
    ) -> i32;
    fn WinHttpCrackUrl(
        pwszUrl: PCWSTR,
        dwUrlLength: u32,
        dwFlags: u32,
        lpUrlComponents: *mut UrlComponentsW,
    ) -> i32;
    fn WinHttpConnect(
        hSession: *mut c_void,
        pswzServerName: PCWSTR,
        nServerPort: u16,
        dwReserved: u32,
    ) -> *mut c_void;
    fn WinHttpOpenRequest(
        hConnect: *mut c_void,
        pwszVerb: PCWSTR,
        pwszObjectName: PCWSTR,
        pwszVersion: PCWSTR,
        pwszReferrer: PCWSTR,
        ppwszAcceptTypes: *const PCWSTR,
        dwFlags: u32,
    ) -> *mut c_void;
    fn WinHttpSendRequest(
        hRequest: *mut c_void,
        lpszHeaders: PCWSTR,
        dwHeadersLength: u32,
        lpOptional: *const c_void,
        dwOptionalLength: u32,
        dwTotalLength: u32,
        dwContext: usize,
    ) -> i32;
    fn WinHttpReceiveResponse(hRequest: *mut c_void, lpReserved: *mut c_void) -> i32;
    fn WinHttpQueryHeaders(
        hRequest: *mut c_void,
        dwInfoLevel: u32,
        pwszName: PCWSTR,
        lpBuffer: *mut c_void,
        lpdwBufferLength: *mut u32,
        lpdwIndex: *mut u32,
    ) -> i32;
    fn WinHttpQueryDataAvailable(hRequest: *mut c_void, lpdwNumberOfBytesAvailable: *mut u32)
        -> i32;
    fn WinHttpReadData(
        hRequest: *mut c_void,
        lpBuffer: *mut c_void,
        dwNumberOfBytesToRead: u32,
        lpdwNumberOfBytesRead: *mut u32,
    ) -> i32;
    fn WinHttpCloseHandle(hInternet: *mut c_void) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn MoveFileExW(lpExistingFileName: PCWSTR, lpNewFileName: PCWSTR, dwFlags: u32) -> i32;
}

struct WinHttpGuard(*mut c_void);
impl Drop for WinHttpGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

pub fn current_version_str() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Phân tích chuỗi phiên bản `vX.Y.Z` hoặc `X.Y.Z-beta1` thành bộ 3 số `(major, minor, patch)`.
pub fn parse_semver_tuple(raw: &str) -> Option<(u32, u32, u32)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next()?.trim();
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    Some((major, minor, patch))
}

pub fn is_remote_newer(current: &str, remote: &str) -> bool {
    match (parse_semver_tuple(current), parse_semver_tuple(remote)) {
        (Some(cur), Some(rem)) => rem > cur,
        _ => false,
    }
}

/// Dọn tệp `.old` sau khi tiến trình cũ đã thoát hoàn toàn (`--post-update <old_pid>` hoặc khởi động thường).
pub fn cleanup_old_replaced_binary(wait_old_pid: Option<u32>) {
    if let Some(pid) = wait_old_pid {
        unsafe {
            if let Ok(h_proc) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
                let _ = WaitForSingleObject(h_proc, 5000);
                let _ = CloseHandle(h_proc);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(60));
    }

    if let Ok(cur_exe) = std::env::current_exe() {
        let old_path = sibling_exe_variant(&cur_exe, ".old");
        if old_path.exists() {
            for _ in 0..5 {
                if fs::remove_file(&old_path).is_ok() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(80));
            }
        }
    }
}

fn sibling_exe_variant(cur_exe: &Path, suffix: &str) -> PathBuf {
    let fname = cur_exe
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| TARGET_EXE_ASSET_NAME.to_string());
    cur_exe.with_file_name(format!("{}{}", fname, suffix))
}

fn post_update_event(notify_hwnd: HWND, status: UpdateStatus) {
    let boxed = Box::new(UpdateEventPayload { status });
    let ptr = Box::into_raw(boxed) as isize;
    unsafe {
        let _ = PostMessageW(notify_hwnd, WM_APP_UPDATE_STATE, WPARAM(0), LPARAM(ptr));
    }
}

/// Chỉ chạy khi người dùng chủ động nhấn nút "Kiểm tra cập nhật":
/// 1. Kiểm tra bản phát hành mới nhất trên GitHub Releases (`HTTPS TLS`).
/// 2. Nếu có phiên bản mới hơn, tự động tải tệp `.exe` mới kèm tiến độ `%`, kiểm tra chữ ký `MZ` & mã băm `SHA-256`.
/// 3. Báo về luồng giao diện chính để hoán đổi nguyên tử tệp `.exe` đang chạy và khởi động lại sang bản mới!
pub fn start_manual_check_and_download(notify_hwnd: HWND, lang: UiLang) {
    if UPDATE_TASK_RUNNING
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }

    post_update_event(notify_hwnd, UpdateStatus::Checking);
    let hwnd_raw = notify_hwnd.0 as isize;

    let _ = thread::Builder::new()
        .name("wpe-manual-update".to_string())
        .spawn(move || {
            let h = HWND(hwnd_raw as *mut c_void);
            let res = run_update_workflow(h, lang);
            UPDATE_TASK_RUNNING.store(false, Ordering::SeqCst);
            if let Err(err_msg) = res {
                post_update_event(h, UpdateStatus::Error { message: err_msg });
            }
        });
}

fn run_update_workflow(notify_hwnd: HWND, lang: UiLang) -> Result<(), String> {
    let t = Tr(lang);
    let (status_code, body_bytes) = winhttp_get_bytes(
        GITHUB_LATEST_RELEASE_URL,
        Some("Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n"),
        |_, _| {},
    )
    .map_err(|_| t.upd_err_network().to_string())?;

    if status_code == 404 {
        return Err(t.upd_err_no_public_release().to_string());
    }
    if status_code != 200 {
        return Err(t.upd_err_http(status_code));
    }

    let json: serde_json::Value =
        serde_json::from_slice(&body_bytes).map_err(|_| t.upd_err_invalid_response().to_string())?;
    let raw_tag = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| t.upd_err_invalid_response().to_string())?;

    let cur_ver = current_version_str();
    if !is_remote_newer(cur_ver, raw_tag) {
        post_update_event(
            notify_hwnd,
            UpdateStatus::UpToDate {
                version: format!("v{}", cur_ver),
            },
        );
        return Ok(());
    }

    let assets = json
        .get("assets")
        .and_then(|v| v.as_array())
        .ok_or_else(|| t.upd_err_asset_missing().to_string())?;

    let exe_asset = assets
        .iter()
        .find(|a| {
            a.get("name")
                .and_then(|n| n.as_str())
                .map(|n| n.eq_ignore_ascii_case(TARGET_EXE_ASSET_NAME))
                .unwrap_or(false)
        })
        .ok_or_else(|| t.upd_err_asset_missing().to_string())?;

    let download_url = exe_asset
        .get("browser_download_url")
        .and_then(|u| u.as_str())
        .ok_or_else(|| t.upd_err_asset_missing().to_string())?;

    let expected_sha256 = asset_digest(exe_asset)
        .ok_or_else(|| t.upd_err_checksum_mismatch().to_string())?;

    let ver_display = if raw_tag.starts_with(['v', 'V']) {
        raw_tag.to_string()
    } else {
        format!("v{}", raw_tag)
    };

    post_update_event(
        notify_hwnd,
        UpdateStatus::Downloading {
            version: ver_display.clone(),
            percent: 0,
        },
    );

    let mut last_pct: u8 = 0;
    let ver_for_cb = ver_display.clone();
    let (dl_code, exe_bytes) = winhttp_get_bytes(download_url, None, |downloaded, total| {
        if total > 0 {
            let pct = ((downloaded.saturating_mul(100)) / total).min(99) as u8;
            if pct >= last_pct.saturating_add(4) {
                last_pct = pct;
                post_update_event(
                    notify_hwnd,
                    UpdateStatus::Downloading {
                        version: ver_for_cb.clone(),
                        percent: pct,
                    },
                );
            }
        }
    })
    .map_err(|_| t.upd_err_download_failed().to_string())?;

    if dl_code != 200 || exe_bytes.len() < 200_000 || &exe_bytes[0..2] != b"MZ" {
        return Err(t.upd_err_corrupt_binary().to_string());
    }

    if sha256_hex(&exe_bytes) != expected_sha256 {
        return Err(t.upd_err_checksum_mismatch().to_string());
    }

    let cur_exe = std::env::current_exe().map_err(|_| t.upd_err_write_denied().to_string())?;
    let staged_new = sibling_exe_variant(&cur_exe, ".new");
    {
        let f = File::create(&staged_new).map_err(|_| t.upd_err_write_denied().to_string())?;
        let mut w = BufWriter::new(f);
        w.write_all(&exe_bytes)
            .map_err(|_| t.upd_err_write_denied().to_string())?;
        w.flush().map_err(|_| t.upd_err_write_denied().to_string())?;
    }

    post_update_event(
        notify_hwnd,
        UpdateStatus::ReadyToRestart {
            version: ver_display,
            new_exe_ready: staged_new,
        },
    );
    Ok(())
}

/// Hoán đổi nguyên tử tệp thực thi hiện tại (`App.exe` -> `App.exe.old`, `App.exe.new` -> `App.exe`)
/// ngay khi ứng dụng đang chạy và khởi chạy tiến trình phiên bản mới để xóa `.old` sạch sẽ!
pub fn apply_staged_update_and_spawn_new(staged_new: &Path) -> Result<(), String> {
    let cur_exe =
        std::env::current_exe().map_err(|e| format!("Cannot read current exe path: {}", e))?;
    let old_exe = sibling_exe_variant(&cur_exe, ".old");
    let _ = fs::remove_file(&old_exe);

    let cur_w: Vec<u16> = cur_exe
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let old_w: Vec<u16> = old_exe
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let new_w: Vec<u16> = staged_new
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        if MoveFileExW(
            PCWSTR(cur_w.as_ptr()),
            PCWSTR(old_w.as_ptr()),
            MOVEFILE_REPLACE_EXISTING,
        ) == 0
        {
            let _ = fs::remove_file(staged_new);
            return Err("MoveFileExW current -> .old failed (check folder write permissions)."
                .to_string());
        }

        if MoveFileExW(
            PCWSTR(new_w.as_ptr()),
            PCWSTR(cur_w.as_ptr()),
            MOVEFILE_REPLACE_EXISTING,
        ) == 0
        {
            // Khôi phục nguyên tử tệp gốc nếu bước 2 gặp sự cố!
            restore_previous(&old_exe, &cur_exe)?;
            return Err("MoveFileExW .new -> current failed (rolled back safely).".to_string());
        }

        let my_pid = std::process::id();
        let mut cmd_wide: Vec<u16> = format!(
            "\"{}\" --post-update {}\0",
            cur_exe.to_string_lossy(),
            my_pid
        )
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
            PWSTR(cmd_wide.as_mut_ptr()),
            None,
            None,
            false,
            DETACHED_PROCESS,
            None,
            PCWSTR::null(),
            &si,
            &mut pi,
        )
        .is_ok()
        {
            let _ = CloseHandle(pi.hThread);
            let _ = CloseHandle(pi.hProcess);
        } else {
            restore_previous(&old_exe, &cur_exe)?;
            return Err("CreateProcessW failed; previous version restored.".into());
        }
    }

    Ok(())
}

fn winhttp_get_bytes<F>(
    url: &str,
    extra_headers: Option<&str>,
    mut on_progress: F,
) -> Result<(u32, Vec<u8>), String>
where
    F: FnMut(u64, u64),
{
    unsafe {
        let url_w: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
        let mut host_buf = [0u16; 256];
        let mut path_buf = [0u16; 4096];
        let mut comp = UrlComponentsW {
            dw_struct_size: size_of::<UrlComponentsW>() as u32,
            lpsz_scheme: std::ptr::null_mut(),
            dw_scheme_length: 0,
            n_scheme: 0,
            lpsz_host_name: host_buf.as_mut_ptr(),
            dw_host_name_length: host_buf.len() as u32,
            n_port: 0,
            lpsz_user_name: std::ptr::null_mut(),
            dw_user_name_length: 0,
            lpsz_password: std::ptr::null_mut(),
            dw_password_length: 0,
            lpsz_url_path: path_buf.as_mut_ptr(),
            dw_url_path_length: path_buf.len() as u32,
            lpsz_extra_info: std::ptr::null_mut(),
            dw_extra_info_length: 0,
        };

        if WinHttpCrackUrl(PCWSTR(url_w.as_ptr()), 0, 0, &mut comp) == 0 {
            return Err("Invalid URL".to_string());
        }
        if comp.n_scheme != INTERNET_SCHEME_HTTPS {
            return Err("HTTPS required".to_string());
        }
        host_buf[comp.dw_host_name_length as usize] = 0;
        path_buf[comp.dw_url_path_length as usize] = 0;

        let agent: Vec<u16> = format!("WinPrintScreenEnhance/{}\0", current_version_str())
            .encode_utf16()
            .collect();
        let h_sess = WinHttpGuard(WinHttpOpen(
            PCWSTR(agent.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ));
        if h_sess.0.is_null() {
            return Err("WinHttpOpen failed".to_string());
        }
        let _ = WinHttpSetTimeouts(h_sess.0, 8000, 10000, 10000, 30000);

        let h_conn = WinHttpGuard(WinHttpConnect(
            h_sess.0,
            PCWSTR(host_buf.as_ptr()),
            comp.n_port,
            0,
        ));
        if h_conn.0.is_null() {
            return Err("WinHttpConnect failed".to_string());
        }

        let verb: Vec<u16> = "GET\0".encode_utf16().collect();
        let h_req = WinHttpGuard(WinHttpOpenRequest(
            h_conn.0,
            PCWSTR(verb.as_ptr()),
            PCWSTR(path_buf.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ));
        if h_req.0.is_null() {
            return Err("WinHttpOpenRequest failed".to_string());
        }

        let hdr_w: Option<Vec<u16>> =
            extra_headers.map(|h| h.encode_utf16().chain(std::iter::once(0)).collect());
        let (hdr_ptr, hdr_len) = match hdr_w {
            Some(ref v) => (PCWSTR(v.as_ptr()), u32::MAX),
            None => (PCWSTR::null(), 0),
        };

        if WinHttpSendRequest(h_req.0, hdr_ptr, hdr_len, std::ptr::null(), 0, 0, 0) == 0 {
            return Err("WinHttpSendRequest failed".to_string());
        }
        if WinHttpReceiveResponse(h_req.0, std::ptr::null_mut()) == 0 {
            return Err("WinHttpReceiveResponse failed".to_string());
        }

        let mut status_code: u32 = 0;
        let mut status_len = size_of::<u32>() as u32;
        if WinHttpQueryHeaders(
            h_req.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            &mut status_code as *mut u32 as *mut c_void,
            &mut status_len,
            std::ptr::null_mut(),
        ) == 0
        {
            return Err("WinHttpQueryHeaders status failed".to_string());
        }

        let mut content_len: u32 = 0;
        let mut cl_size = size_of::<u32>() as u32;
        let total_bytes = if WinHttpQueryHeaders(
            h_req.0,
            WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            &mut content_len as *mut u32 as *mut c_void,
            &mut cl_size,
            std::ptr::null_mut(),
        ) != 0
        {
            content_len as u64
        } else {
            0
        };

        let mut out: Vec<u8> = Vec::with_capacity((total_bytes as usize).min(16 * 1024 * 1024));
        let mut chunk = [0u8; 32 * 1024];
        loop {
            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(h_req.0, &mut avail) == 0 {
                return Err("WinHttpQueryDataAvailable failed".to_string());
            }
            if avail == 0 {
                break;
            }
            let to_read = (avail as usize).min(chunk.len()) as u32;
            let mut read_n: u32 = 0;
            if WinHttpReadData(
                h_req.0,
                chunk.as_mut_ptr() as *mut c_void,
                to_read,
                &mut read_n,
            ) == 0
            {
                return Err("WinHttpReadData failed".to_string());
            }
            if read_n == 0 {
                break;
            }
            out.extend_from_slice(&chunk[..read_n as usize]);
            if out.len() > 64 * 1024 * 1024 {
                return Err("Download exceeded 64 MB safety cap".to_string());
            }
            on_progress(out.len() as u64, total_bytes);
        }

        Ok((status_code, out))
    }
}

/// Hàm băm chuẩn FIPS 180-4 SHA-256 thuần Rust (0 phụ thuộc ngoài, kiểm chứng chữ ký tệp tải về).
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (data.len() as u64) * 8;
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0x00);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for block in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word_bytes) in block.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word_bytes[0], word_bytes[1], word_bytes[2], word_bytes[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = String::with_capacity(64);
    for word in h {
        out.push_str(&format!("{:08x}", word));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_handles_tags_cleanly() {
        assert!(is_remote_newer("0.9.0", "v0.9.1"));
        assert!(is_remote_newer("0.9.0", "v1.0.0"));
        assert!(!is_remote_newer("0.9.0", "v0.9.0"));
        assert!(!is_remote_newer("0.9.0", "v0.8.0"));
    }

    #[test]
    fn pure_rust_sha256_matches_nist_vectors() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}

#[test]
fn update_requires_valid_digest() {
    for d in ["", "sha256:bad", &format!("sha256:{}", "g".repeat(64))] {
        assert!(asset_digest(&serde_json::json!({"digest": d})).is_none());
    }
    assert!(asset_digest(&serde_json::json!({"digest":format!("sha256:{}", "a".repeat(64))})).is_some());
}

fn asset_digest(asset: &serde_json::Value) -> Option<String> {
    let hex = asset.get("digest")?.as_str()?.strip_prefix("sha256:")?;
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then(|| hex.to_ascii_lowercase())
}

#[test]
fn failed_launch_restores_previous_binary() {
    let dir = std::env::temp_dir().join(format!("ss-rollback-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let current = dir.join("current.bin");
    let backup = dir.join("backup.bin");
    fs::write(&current, b"bad").unwrap();
    fs::write(&backup, b"original").unwrap();
    restore_previous(&backup, &current).unwrap();
    assert_eq!(fs::read(&current).unwrap(), b"original");
    assert!(restore_previous(&backup, &current).is_err());
    assert_eq!(fs::read(&current).unwrap(), b"original");
    fs::remove_file(current).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn restore_previous(backup: &Path, current: &Path) -> Result<(), String> {
    fs::rename(backup, current)
        .map_err(|e| format!("Rollback failed; backup at {}: {e}", backup.display()))
}
