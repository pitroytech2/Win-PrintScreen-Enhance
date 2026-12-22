use crate::capture_target::{SelectionTarget, WindowKey};
use crate::window_capture::{Availability, WindowCapture};
use std::collections::VecDeque;
use std::ffi::c_void;
use std::fs;
use std::mem::size_of;
use std::path::PathBuf;
use std::ptr::{copy_nonoverlapping, read_unaligned};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows::core::{GUID, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleDC, CreateDIBSection, CreateSolidBrush, DeleteDC,
    DeleteObject, DrawTextW, EndPaint, FillRect, GetDC, GetMonitorInfoW, HDC, InvalidateRect,
    MonitorFromPoint, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DT_CENTER, DT_LEFT,
    DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, FW_NORMAL, FW_SEMIBOLD, MONITORINFO,
    MONITOR_DEFAULTTONEAREST, PAINTSTRUCT, ReleaseDC, SRCCOPY, SelectObject, SetBkMode,
    SetTextColor, TRANSPARENT,
};
use windows::Win32::Media::Audio::{
    eCapture, eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator,
    MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_LOOPBACK,
};
use windows::Win32::Media::MediaFoundation::{
    IMFAttributes, IMFSinkWriter, MFAudioFormat_AAC, MFAudioFormat_PCM, MFCreateAttributes,
    MFCreateMediaType, MFCreateMemoryBuffer, MFCreateSample, MFCreateSinkWriterFromURL,
    MFMediaType_Audio, MFMediaType_Video, MFShutdown, MFStartup, MFTranscodeContainerType_MPEG4,
    MFVideoFormat_H264, MFVideoFormat_RGB32, MFVideoInterlace_Progressive, MFSTARTUP_NOSOCKET,
    MF_MT_AUDIO_AVG_BYTES_PER_SECOND, MF_MT_AUDIO_BITS_PER_SAMPLE, MF_MT_AUDIO_BLOCK_ALIGNMENT,
    MF_MT_AUDIO_NUM_CHANNELS, MF_MT_AUDIO_SAMPLES_PER_SECOND, MF_MT_AVG_BITRATE, MF_MT_FRAME_RATE,
    MF_MT_FRAME_SIZE, MF_MT_INTERLACE_MODE, MF_MT_MAJOR_TYPE, MF_MT_PIXEL_ASPECT_RATIO,
    MF_MT_SUBTYPE, MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, MF_TRANSCODE_CONTAINERTYPE, MF_VERSION,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_MULTITHREADED,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForSystem, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DrawIconEx, GetCursorInfo, GetIconInfo,
    GetWindowLongPtrW, IsWindow, KillTimer, LoadCursorW, PostMessageW, RegisterClassExW, SetCursor,
    SetLayeredWindowAttributes, SetTimer, SetWindowDisplayAffinity, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, CREATESTRUCTW, CURSORINFO, CURSOR_SHOWING, CS_HREDRAW, CS_VREDRAW,
    DI_NORMAL, GWLP_USERDATA, HWND_TOPMOST, ICONINFO, IDC_ARROW, IDC_HAND, IDC_NO, IDC_SIZEALL,
    LWA_COLORKEY, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, SW_SHOWNOACTIVATE,
    WDA_EXCLUDEFROMCAPTURE, WM_CLOSE, WM_CREATE, WM_DESTROY, WM_ERASEBKGND, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_PAINT, WM_SETCURSOR, WM_SETTINGCHANGE, WM_TIMER, WNDCLASSEXW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::capture_overlay::measure_text_px;
use crate::config::{persist_audio_toggles_only, AppConfig, SmartBorderStyle};
use crate::fluent_gfx::{
    draw_drag_grip_dots, draw_soft_shadow, draw_v_divider, fill_round_rect_aa,
    make_fluent_icon_font, make_fluent_text_font, FluentTheme, Rgba,
};
use crate::i18n::{Tr, UiLang};
use crate::snipping_bridge::{copy_file_drop_to_clipboard, next_permanent_mp4_path};
use crate::ui_gates::{
    compute_recorder_hud_gates, ControlGate, RecorderHudGateInput, RecorderHudUiGates,
};
use crate::win_integration::{spawn_background_mta_video_handoff, MtaVideoHandoffJob};

const REC_FRAME_CLASS: &str = "PitroyWpeRecFrameWnd";
const REC_HUD_CLASS: &str = "PitroyWpeRecHudWnd";
const COLORKEY_TRANSPARENT: u32 = 0x00FF_00FF;

pub const WM_APP_RECORDER_FINISHED: u32 = 0x8012;
const WM_APP_HUD_REMOTE_STOP: u32 = 0x8031;
const WM_APP_HUD_REMOTE_DISCARD: u32 = 0x8032;
const WM_APP_WORKER_DONE: u32 = 0x8033;
const TIMER_HUD_TICK: usize = 910;
const TIMER_FOLLOW: usize = 911;

const STOP_NONE: u8 = 0;
const STOP_SAVE_FINISH: u8 = 1;
const STOP_DISCARD: u8 = 2;

const TARGET_FPS: u32 = 30;
const VIDEO_FRAME_DUR_HNS: i64 = 10_000_000 / (TARGET_FPS as i64);
const AUDIO_SAMPLE_RATE: u32 = 48_000;
const AUDIO_CHANNELS: u32 = 2;
const AUDIO_CHUNK_FRAMES: usize = 960; // 20ms @ 48kHz

pub struct RecorderFinishReport {
    pub outcome_status: String,
    pub updated_audio_prefs: (bool, bool),
}

#[derive(Clone)]
pub struct ActiveRecorderHandle {
    hud_hwnd: HWND,
}

impl ActiveRecorderHandle {
    pub fn is_alive(&self) -> bool {
        !self.hud_hwnd.0.is_null() && unsafe { IsWindow(self.hud_hwnd).as_bool() }
    }

    pub fn stop_and_save(&self) {
        if self.is_alive() {
            unsafe {
                let _ = PostMessageW(self.hud_hwnd, WM_APP_HUD_REMOTE_STOP, WPARAM(0), LPARAM(0));
            }
        }
    }

    pub fn discard_and_close(&self) {
        if self.is_alive() {
            unsafe {
                let _ =
                    PostMessageW(self.hud_hwnd, WM_APP_HUD_REMOTE_DISCARD, WPARAM(0), LPARAM(0));
            }
        }
    }
}

struct SharedRecordControl {
    stop_mode: AtomicU8,
    paused: AtomicBool,
    source_waiting: AtomicBool,
    sys_audio_on: AtomicBool,
    mic_audio_on: AtomicBool,
    show_cursor: AtomicBool,
    elapsed_ms: AtomicU64,
}

struct WorkerDonePayload {
    discarded: bool,
    final_mp4_path: Option<PathBuf>,
    saved_permanently: bool,
    vid_w: u32,
    vid_h: u32,
    duration_secs: u64,
    preview_bgra_top_down: Option<Vec<u8>>,
    err_msg: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HudBtnId {
    SysAudio,
    MicAudio,
    PauseResume,
    StopFinish,
    Discard,
}

#[derive(Debug, Clone)]
struct HudBtnBox {
    id: HudBtnId,
    rect: RECT,
    gate: ControlGate,
}

struct FrameIndicatorState {
    shared: Arc<SharedRecordControl>,
    border_px: i32,
    video_border_rgb: u32,
    dashed: bool,
}

struct HudWindowState {
    hwnd: HWND,
    frame_hwnd: HWND,
    target: Option<WindowKey>,
    last_bounds: Option<RECT>,
    frame_pad: i32,
    hud_pinned: bool,
    notify_hub_hwnd: HWND,
    config: AppConfig,
    lang: UiLang,
    theme: FluentTheme,
    scale: f32,
    shared: Arc<SharedRecordControl>,

    hud_w: i32,
    hud_h: i32,
    grip_rect: RECT,
    timer_rect: RECT,
    div1_x: i32,
    div2_x: i32,
    buttons: Vec<HudBtnBox>,
    gates: RecorderHudUiGates,

    hovered_idx: Option<usize>,
    tracking_mouse: bool,
    dragging_bar: bool,
    drag_offset: POINT,
    pulse_tick: u32,
    finalizing_busy: bool,
    closing: bool,
    outcome_status: String,
}

pub fn register_recorder_classes() {
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();

        let frame_cls: Vec<u16> = REC_FRAME_CLASS
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let wc_frame = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(rec_frame_wnd_proc),
            hInstance: hinst.into(),
            lpszClassName: PCWSTR(frame_cls.as_ptr()),
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc_frame);

        let hud_cls: Vec<u16> = REC_HUD_CLASS
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let wc_hud = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(rec_hud_wnd_proc),
            hInstance: hinst.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: PCWSTR(hud_cls.as_ptr()),
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc_hud);
    }
}

pub fn start_native_video_recording(
    notify_hub_hwnd: HWND,
    request: crate::capture_target::VideoRequest,
    config: AppConfig,
) -> Result<ActiveRecorderHandle, String> {
    register_recorder_classes();
    let key = match request.target {
        SelectionTarget::Region => None,
        SelectionTarget::Window(key) if key.valid() => Some(key),
        SelectionTarget::Window(_) => return Err(match config.ui_lang() {
            UiLang::Vi => "Cửa sổ đã đóng hoặc thay đổi. Hãy chọn lại.",
            UiLang::En => "The window closed or changed. Select it again.",
        }.into()),
    };
    let raw_screen_rect = request.bounds();

    // Chuẩn hóa kích thước chẵn (>= 64×64) để mọi bộ mã hóa phần cứng H.264 (NVENC / QuickSync / AMF) nhận 100%
    let raw_w = (raw_screen_rect.right - raw_screen_rect.left).max(64);
    let raw_h = (raw_screen_rect.bottom - raw_screen_rect.top).max(64);
    let even_w = if raw_w % 2 != 0 { raw_w - 1 } else { raw_w }.max(64);
    let even_h = if raw_h % 2 != 0 { raw_h - 1 } else { raw_h }.max(64);
    let cap_rect = RECT {
        left: raw_screen_rect.left,
        top: raw_screen_rect.top,
        right: raw_screen_rect.left + even_w,
        bottom: raw_screen_rect.top + even_h,
    };

    let center_pt = POINT {
        x: (cap_rect.left + cap_rect.right) / 2,
        y: (cap_rect.top + cap_rect.bottom) / 2,
    };
    let (mon_rc, scale) = query_screen_monitor_and_scale(center_pt);

    let shared = Arc::new(SharedRecordControl {
        stop_mode: AtomicU8::new(STOP_NONE),
        paused: AtomicBool::new(false),
        source_waiting: AtomicBool::new(false),
        sys_audio_on: AtomicBool::new(config.record_system_audio),
        mic_audio_on: AtomicBool::new(config.record_mic_audio),
        show_cursor: AtomicBool::new(config.record_show_cursor),
        elapsed_ms: AtomicU64::new(0),
    });

    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();

        // 1. Khung viền ngoài vùng quay (`WDA_EXCLUDEFROMCAPTURE` + `WS_EX_TRANSPARENT` xuyên chuột 100%)
        let border_px = ((2.0 * scale).round() as i32).max(2);
        let pad = border_px + 2;
        let frame_rc = RECT {
            left: cap_rect.left - pad,
            top: cap_rect.top - pad,
            right: cap_rect.right + pad,
            bottom: cap_rect.bottom + pad,
        };
        let frame_state = Box::into_raw(Box::new(FrameIndicatorState {
            shared: Arc::clone(&shared),
            border_px,
            video_border_rgb: config.video_border_rgb & 0x00FF_FFFF,
            dashed: config.smart_border_style == SmartBorderStyle::Dashed,
        }));
        let frame_cls: Vec<u16> = REC_FRAME_CLASS
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let frame_hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            PCWSTR(frame_cls.as_ptr()),
            PCWSTR::null(),
            WS_POPUP,
            frame_rc.left,
            frame_rc.top,
            frame_rc.right - frame_rc.left,
            frame_rc.bottom - frame_rc.top,
            None,
            None,
            hinst,
            Some(frame_state as *const c_void),
        )
        .unwrap_or_default();

        if !frame_hwnd.0.is_null() {
            let _ = SetLayeredWindowAttributes(
                frame_hwnd,
                COLORREF(COLORKEY_TRANSPARENT),
                0,
                LWA_COLORKEY,
            );
            let _ = SetWindowDisplayAffinity(frame_hwnd, WDA_EXCLUDEFROMCAPTURE);
            let _ = ShowWindow(frame_hwnd, SW_SHOWNOACTIVATE);
        }

        // 2. Thanh điều khiển quay nổi (`WDA_EXCLUDEFROMCAPTURE` — kéo vào giữa vùng quay cũng không bị lọt vào video!)
        let lang = config.ui_lang();
        let theme = FluentTheme::resolve(config.theme_mode);
        let init_gates = compute_recorder_hud_gates(RecorderHudGateInput {
            lang,
            sys_audio_on: config.record_system_audio,
            mic_audio_on: config.record_mic_audio,
            is_paused: false,
            finalizing_busy: false,
        });

        let mut boxed_hud = Box::new(HudWindowState {
            hwnd: HWND::default(),
            frame_hwnd,
            target: key,
            last_bounds: Some(cap_rect),
            frame_pad: pad,
            hud_pinned: false,
            notify_hub_hwnd,
            config: config.clone(),
            lang,
            theme,
            scale,
            shared: Arc::clone(&shared),
            hud_w: 360,
            hud_h: 76,
            grip_rect: RECT::default(),
            timer_rect: RECT::default(),
            div1_x: 0,
            div2_x: 0,
            buttons: Vec::new(),
            gates: init_gates,
            hovered_idx: None,
            tracking_mouse: false,
            dragging_bar: false,
            drag_offset: POINT::default(),
            pulse_tick: 0,
            finalizing_busy: false,
            closing: false,
            outcome_status: String::new(),
        });
        boxed_hud.rebuild_hud_layout();

        let hud_w = boxed_hud.hud_w;
        let hud_h = boxed_hud.hud_h;
        let (hud_x, hud_y) = hud_position(cap_rect, mon_rc, scale, hud_w, hud_h);

        let hud_ptr = Box::into_raw(boxed_hud);
        let hud_cls: Vec<u16> = REC_HUD_CLASS
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let hud_hwnd = match CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            PCWSTR(hud_cls.as_ptr()),
            PCWSTR::null(),
            WS_POPUP,
            hud_x,
            hud_y,
            hud_w,
            hud_h,
            None,
            None,
            hinst,
            Some(hud_ptr as *const c_void),
        ) {
            Ok(h) => h,
            Err(e) => {
                if !frame_hwnd.0.is_null() {
                    let _ = DestroyWindow(frame_hwnd);
                }
                let _ = Box::from_raw(hud_ptr);
                return Err(format!("CreateWindowExW HUD failed: {}", e));
            }
        };

        let corner = DWMWCP_ROUND.0;
        let _ = DwmSetWindowAttribute(
            hud_hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const i32 as *const c_void,
            size_of::<i32>() as u32,
        );
        let _ = SetWindowDisplayAffinity(hud_hwnd, WDA_EXCLUDEFROMCAPTURE);
        let _ = SetWindowPos(
            hud_hwnd,
            HWND_TOPMOST,
            hud_x,
            hud_y,
            hud_w,
            hud_h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        if key.is_some() {
            let _ = SetTimer(hud_hwnd, TIMER_FOLLOW, 40, None);
        }
        let _ = SetTimer(hud_hwnd, TIMER_HUD_TICK, 200, None);

        // 3. Khởi chạy luồng ghi hình phần cứng `Media Foundation H.264 + AAC` + `WASAPI Loopback/Mic`
        let worker_shared = Arc::clone(&shared);
        let worker_cfg = config;
        let hud_hwnd_raw = hud_hwnd.0 as usize;
        thread::Builder::new()
            .name("wpe-mp4-encoder".to_string())
            .spawn(move || {
                let done = run_mp4_recording_worker(cap_rect, key, worker_cfg, worker_shared);
                let raw = Box::into_raw(Box::new(done)) as isize;
                let _ = PostMessageW(
                    HWND(hud_hwnd_raw as *mut c_void),
                    WM_APP_WORKER_DONE,
                    WPARAM(0),
                    LPARAM(raw),
                );
            })
            .map_err(|e| format!("Spawn encoder thread error: {}", e))?;

        Ok(ActiveRecorderHandle { hud_hwnd })
    }
}

fn hud_position(cap_rect: RECT, mon_rc: RECT, scale: f32, hud_w: i32, hud_h: i32) -> (i32, i32) {
    let margin = ((10.0 * scale).round() as i32).max(8);
    let hud_x = ((cap_rect.left + cap_rect.right) / 2 - hud_w / 2)
        .clamp(mon_rc.left + margin, (mon_rc.right - hud_w - margin).max(mon_rc.left + margin));
    let hud_y = if cap_rect.top - hud_h - margin >= mon_rc.top + margin {
        cap_rect.top - hud_h - margin
    } else if cap_rect.bottom + margin + hud_h <= mon_rc.bottom - margin {
        cap_rect.bottom + margin
    } else {
        mon_rc.top + ((18.0 * scale).round() as i32)
    };
    (hud_x, hud_y)
}

impl HudWindowState {
    fn follow_frame(&mut self) {
        let Some(key) = self.target else { return };
        if self.finalizing_busy || self.closing { return; }
        let hwnd = key.hwnd();
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindowVisible, SWP_NOZORDER};
            if !key.valid() || IsIconic(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
                if self.last_bounds.take().is_some() && !self.frame_hwnd.0.is_null() {
                    let _ = ShowWindow(self.frame_hwnd, SW_HIDE);
                }
                return;
            }
            let rc = crate::window_snap::get_accurate_window_rect(hwnd);
            if self.last_bounds == Some(rc) || !crate::window_snap::rect_valid(&rc, 1, 1) {
                return;
            }
            self.last_bounds = Some(rc);
            if !self.frame_hwnd.0.is_null() {
                let pad = self.frame_pad;
                let _ = SetWindowPos(self.frame_hwnd, HWND::default(), rc.left - pad, rc.top - pad,
                    rc.right - rc.left + 2 * pad, rc.bottom - rc.top + 2 * pad,
                    SWP_NOACTIVATE | SWP_NOZORDER | SWP_SHOWWINDOW);
            }
            if !self.hud_pinned && !self.dragging_bar {
                let (monitor, _) = query_screen_monitor_and_scale(POINT {
                    x: (rc.left + rc.right) / 2, y: (rc.top + rc.bottom) / 2,
                });
                let (x, y) = hud_position(rc, monitor, self.scale, self.hud_w, self.hud_h);
                let _ = SetWindowPos(self.hwnd, HWND::default(), x, y, self.hud_w, self.hud_h,
                    SWP_NOACTIVATE | SWP_NOZORDER);
            }
        }
    }

    fn sc(&self, px: i32) -> i32 {
        ((px as f32) * self.scale).round() as i32
    }

    fn sync_hud_gates_and_layout(&mut self) {
        self.gates = compute_recorder_hud_gates(RecorderHudGateInput {
            lang: self.lang,
            sys_audio_on: self.shared.sys_audio_on.load(Ordering::Relaxed),
            mic_audio_on: self.shared.mic_audio_on.load(Ordering::Relaxed),
            is_paused: self.shared.paused.load(Ordering::Relaxed),
            finalizing_busy: self.finalizing_busy,
        });
        self.rebuild_hud_layout();
        self.invalidate();
        if !self.frame_hwnd.0.is_null() {
            unsafe {
                let _ = InvalidateRect(self.frame_hwnd, None, false);
            }
        }
    }

    fn rebuild_hud_layout(&mut self) {
        let sc = |v: i32| ((v as f32) * self.scale).round() as i32;
        let t = Tr(self.lang);
        let bar_h = sc(42);
        let tip_band_h = sc(30);
        let btn_h = sc(32);
        let icon_w = sc(34);
        let grip_w = sc(16);
        let gap = sc(4);
        let div_gap = sc(6);
        let timer_w = sc(68);

        let stop_lbl = t.hud_btn_stop();
        let stop_pill_w = unsafe {
            let hdc = GetDC(HWND::default());
            let f_txt = make_fluent_text_font(sc(13), FW_SEMIBOLD.0 as i32);
            let old = SelectObject(hdc, f_txt);
            let w = measure_text_px(hdc, stop_lbl) + sc(34);
            SelectObject(hdc, old);
            let _ = DeleteObject(f_txt);
            let _ = ReleaseDC(HWND::default(), hdc);
            w
        };

        let bar_w = sc(6)
            + grip_w
            + sc(4)
            + timer_w
            + div_gap * 2
            + 1
            + icon_w * 2
            + gap
            + div_gap * 2
            + 1
            + icon_w
            + gap
            + stop_pill_w
            + gap
            + icon_w
            + sc(6);

        // Dành dải đệm 30px bên dưới để hiển thị hộp Tooltip tiếng Việt / Anh sắc nét!
        self.hud_w = bar_w.max(sc(310));
        self.hud_h = bar_h + tip_band_h;

        let y0 = (bar_h - btn_h) / 2;
        let y1 = y0 + btn_h;
        self.grip_rect = RECT {
            left: sc(6),
            top: y0,
            right: sc(6) + grip_w,
            bottom: y1,
        };
        let mut x = self.grip_rect.right + sc(4);

        self.timer_rect = RECT {
            left: x,
            top: 0,
            right: x + timer_w,
            bottom: bar_h,
        };
        x += timer_w + div_gap;
        self.div1_x = x;
        x += 1 + div_gap;

        self.buttons.clear();
        let g = self.gates.clone();

        self.buttons.push(HudBtnBox {
            id: HudBtnId::SysAudio,
            rect: RECT {
                left: x,
                top: y0,
                right: x + icon_w,
                bottom: y1,
            },
            gate: g.toggle_sys_audio,
        });
        x += icon_w + gap;

        self.buttons.push(HudBtnBox {
            id: HudBtnId::MicAudio,
            rect: RECT {
                left: x,
                top: y0,
                right: x + icon_w,
                bottom: y1,
            },
            gate: g.toggle_mic_audio,
        });
        x += icon_w + div_gap;
        self.div2_x = x;
        x += 1 + div_gap;

        self.buttons.push(HudBtnBox {
            id: HudBtnId::PauseResume,
            rect: RECT {
                left: x,
                top: y0,
                right: x + icon_w,
                bottom: y1,
            },
            gate: g.toggle_pause,
        });
        x += icon_w + gap;

        self.buttons.push(HudBtnBox {
            id: HudBtnId::StopFinish,
            rect: RECT {
                left: x,
                top: y0 + sc(1),
                right: x + stop_pill_w,
                bottom: y1 - sc(1),
            },
            gate: g.stop_and_finish,
        });
        x += stop_pill_w + gap;

        self.buttons.push(HudBtnBox {
            id: HudBtnId::Discard,
            rect: RECT {
                left: x,
                top: y0,
                right: x + icon_w,
                bottom: y1,
            },
            gate: g.discard_recording,
        });
    }

    fn request_stop(&mut self, mode: u8) {
        if self.finalizing_busy {
            return;
        }
        self.finalizing_busy = true;
        if !self.frame_hwnd.0.is_null() {
            unsafe {
                let _ = ShowWindow(self.frame_hwnd, SW_HIDE);
            }
        }
        self.shared.stop_mode.store(mode, Ordering::SeqCst);
        self.sync_hud_gates_and_layout();
    }

    fn on_button_click(&mut self, id: HudBtnId) {
        match id {
            HudBtnId::SysAudio => {
                let next = !self.shared.sys_audio_on.load(Ordering::SeqCst);
                self.shared.sys_audio_on.store(next, Ordering::SeqCst);
                self.config.record_system_audio = next;
                persist_audio_toggles_only(next, self.shared.mic_audio_on.load(Ordering::Relaxed));
                self.sync_hud_gates_and_layout();
            }
            HudBtnId::MicAudio => {
                let next = !self.shared.mic_audio_on.load(Ordering::SeqCst);
                self.shared.mic_audio_on.store(next, Ordering::SeqCst);
                self.config.record_mic_audio = next;
                persist_audio_toggles_only(self.shared.sys_audio_on.load(Ordering::Relaxed), next);
                self.sync_hud_gates_and_layout();
            }
            HudBtnId::PauseResume => {
                let next = !self.shared.paused.load(Ordering::SeqCst);
                self.shared.paused.store(next, Ordering::SeqCst);
                self.sync_hud_gates_and_layout();
            }
            HudBtnId::StopFinish => {
                self.request_stop(STOP_SAVE_FINISH);
            }
            HudBtnId::Discard => {
                self.request_stop(STOP_DISCARD);
            }
        }
    }

    fn on_worker_finished(&mut self, payload: WorkerDonePayload) {
        let t = Tr(self.lang);
        if payload.discarded {
            self.outcome_status = t.status_video_discarded().to_string();
        } else if let Some(final_path) = payload.final_mp4_path {
            let dur_str = format_mm_ss(payload.duration_secs);
            let copied = if self.config.auto_copy_clipboard {
                copy_file_drop_to_clipboard(self.hwnd, &final_path).is_ok()
            } else {
                false
            };

            let open_snip = self.config.after_video_action.auto_opens_video_trim();
            if open_snip {
                spawn_background_mta_video_handoff(MtaVideoHandoffJob {
                    lang: self.lang,
                    vid_w: payload.vid_w,
                    vid_h: payload.vid_h,
                    duration_str: dur_str.clone(),
                    preview_bgra_top_down: payload.preview_bgra_top_down,
                    final_mp4_path: final_path.clone(),
                    saved_permanently: payload.saved_permanently,
                    copied_to_clipboard: copied,
                    open_in_snipping_tool: true,
                    send_win_notification: false,
                });
            }

            if open_snip {
                self.outcome_status =
                    t.status_video_opened_snip(payload.vid_w, payload.vid_h, &dur_str);
            } else if payload.saved_permanently {
                let fname = final_path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "MP4".to_string());
                self.outcome_status = t.status_video_saved_named(&fname, &dur_str);
            } else if self.config.after_video_action.auto_saves_video() || !copied {
                self.outcome_status = format!("{}: {}", t.video_recovery(), final_path.display());
            } else {
                self.outcome_status =
                    t.status_video_copied_clipboard(payload.vid_w, payload.vid_h, &dur_str);
            }
            if let Some(err) = payload.err_msg {
                self.outcome_status.push_str(&format!(" (Windows Graphics Capture: {err})"));
            }
        } else if let Some(err) = payload.err_msg {
            self.outcome_status = format!("Recording error: {}", err);
        }

        self.closing = true;
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_HUD_TICK);
            let _ = KillTimer(self.hwnd, TIMER_FOLLOW);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
            if !self.frame_hwnd.0.is_null() {
                let _ = PostMessageW(self.frame_hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                self.frame_hwnd = HWND::default();
            }
            let _ = PostMessageW(self.hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }

    fn invalidate(&self) {
        if !self.hwnd.0.is_null() {
            unsafe {
                let _ = InvalidateRect(self.hwnd, None, false);
            }
        }
    }

    unsafe fn paint(&self, hdc_win: HDC) {
        let w = self.hud_w.max(1);
        let h = self.hud_h.max(1);
        let bar_h = self.sc(42);
        let s = self.scale;
        let th = self.theme;

        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut ptr_px: *mut c_void = std::ptr::null_mut();
        let Ok(hbm) = CreateDIBSection(hdc_win, &bmi, DIB_RGB_COLORS, &mut ptr_px, None, 0) else {
            return;
        };
        let hdc = CreateCompatibleDC(hdc_win);
        let old_bm = SelectObject(hdc, hbm);
        let _ = SetBkMode(hdc, TRANSPARENT);

        let buf = std::slice::from_raw_parts_mut(ptr_px as *mut u8, (w * h * 4) as usize);
        // Nền ColorKey hồng cánh sen cho phần ngoài viên thuốc để bóng/tooltip không hiện khung vuông
        for px in buf.chunks_exact_mut(4) {
            px[0] = 0xFF;
            px[1] = 0x00;
            px[2] = 0xFF;
            px[3] = 0xFF;
        }

        let bar_rc = RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: bar_h,
        };
        let r8 = 8.0 * s;
        let r5 = 5.0 * s;
        fill_round_rect_aa(
            buf,
            w,
            h,
            bar_rc,
            r8,
            th.flyout_bg,
            Some((1.0, th.flyout_stroke)),
        );

        let div_y0 = self.sc(10);
        let div_y1 = bar_h - self.sc(10);
        draw_v_divider(buf, w, h, self.div1_x, div_y0, div_y1, th.divider);
        draw_v_divider(buf, w, h, self.div2_x, div_y0, div_y1, th.divider);

        let gcx = (self.grip_rect.left + self.grip_rect.right) / 2;
        let gcy = (self.grip_rect.top + self.grip_rect.bottom) / 2;
        let grip_col = if th.is_light {
            Rgba::rgba(105, 110, 118, 125)
        } else {
            Rgba::rgba(210, 214, 224, 125)
        };
        draw_drag_grip_dots(buf, w, h, gcx, gcy, s, grip_col);

        // Chấm tròn trạng thái quay (Đỏ nhấp nháy khi Live · Vàng hổ phách khi Tạm dừng)
        let is_paused = self.shared.paused.load(Ordering::Relaxed)
            || self.shared.source_waiting.load(Ordering::Relaxed);
        let dot_r = self.sc(4).max(3);
        let dcx = self.timer_rect.left + self.sc(9);
        let dcy = bar_h / 2;
        let dot_col = if is_paused {
            Rgba::rgb(235, 168, 36)
        } else if (self.pulse_tick / 3) % 2 == 0 {
            Rgba::rgb(218, 54, 58)
        } else {
            Rgba::rgb(172, 42, 46)
        };
        fill_round_rect_aa(
            buf,
            w,
            h,
            RECT {
                left: dcx - dot_r,
                top: dcy - dot_r,
                right: dcx + dot_r,
                bottom: dcy + dot_r,
            },
            dot_r as f32,
            dot_col,
            None,
        );

        let sys_on = self.shared.sys_audio_on.load(Ordering::Relaxed);
        let mic_on = self.shared.mic_audio_on.load(Ordering::Relaxed);

        for (idx, b) in self.buttons.iter().enumerate() {
            let is_hov = self.hovered_idx == Some(idx);
            let is_audio_active =
                (b.id == HudBtnId::SysAudio && sys_on) || (b.id == HudBtnId::MicAudio && mic_on);
            match b.id {
                HudBtnId::StopFinish => {
                    let fill = if !b.gate.enabled {
                        th.disabled_bg
                    } else if is_hov {
                        Rgba::rgb(192, 42, 46)
                    } else {
                        Rgba::rgb(209, 52, 56)
                    };
                    fill_round_rect_aa(buf, w, h, b.rect, r5, fill, None);
                }
                _ => {
                    if is_audio_active {
                        fill_round_rect_aa(
                            buf,
                            w,
                            h,
                            b.rect,
                            r5,
                            th.card_bg,
                            Some((1.0, th.card_stroke)),
                        );
                        let iw = self.sc(12);
                        let ih = self.sc(3).max(2);
                        let bcx = (b.rect.left + b.rect.right) / 2;
                        fill_round_rect_aa(
                            buf,
                            w,
                            h,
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
                        fill_round_rect_aa(buf, w, h, b.rect, r5, th.item_hover, None);
                    }
                }
            }
        }

        let f_icon = make_fluent_icon_font(self.sc(15));
        let f_timer = make_fluent_text_font(self.sc(13), FW_SEMIBOLD.0 as i32);
        let f_txt = make_fluent_text_font(self.sc(13), FW_SEMIBOLD.0 as i32);
        let f_tip = make_fluent_text_font(self.sc(11), FW_NORMAL.0 as i32);
        let old_f = SelectObject(hdc, f_timer);

        // Đồng hồ MM:SS
        let secs = self.shared.elapsed_ms.load(Ordering::Relaxed) / 1000;
        let mm_ss = format_mm_ss(secs);
        SetTextColor(hdc, th.text_primary.to_colorref());
        let mut trc = RECT {
            left: self.timer_rect.left + self.sc(18),
            top: 0,
            right: self.timer_rect.right,
            bottom: bar_h,
        };
        let mut w_time: Vec<u16> = mm_ss.encode_utf16().chain(std::iter::once(0)).collect();
        DrawTextW(
            hdc,
            &mut w_time,
            &mut trc,
            DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
        );

        let stop_lbl = Tr(self.lang).hud_btn_stop();
        for b in &self.buttons {
            let fg = if !b.gate.enabled {
                th.text_disabled
            } else if b.id == HudBtnId::StopFinish {
                Rgba::rgb(255, 255, 255)
            } else if (b.id == HudBtnId::SysAudio && !sys_on)
                || (b.id == HudBtnId::MicAudio && !mic_on)
            {
                th.text_secondary
            } else {
                th.text_primary
            };
            SetTextColor(hdc, fg.to_colorref());

            match b.id {
                HudBtnId::SysAudio => {
                    SelectObject(hdc, f_icon);
                    let gl = if sys_on { "\u{E767}" } else { "\u{E74F}" };
                    draw_glyph_center(hdc, gl, b.rect);
                }
                HudBtnId::MicAudio => {
                    SelectObject(hdc, f_icon);
                    let gl = if mic_on { "\u{E720}" } else { "\u{F781}" };
                    draw_glyph_center(hdc, gl, b.rect);
                }
                HudBtnId::PauseResume => {
                    SelectObject(hdc, f_icon);
                    let gl = if is_paused { "\u{E768}" } else { "\u{E769}" };
                    draw_glyph_center(hdc, gl, b.rect);
                }
                HudBtnId::StopFinish => {
                    SelectObject(hdc, f_icon);
                    draw_glyph_center(
                        hdc,
                        "\u{E71A}",
                        RECT {
                            left: b.rect.left + self.sc(6),
                            top: b.rect.top,
                            right: b.rect.left + self.sc(24),
                            bottom: b.rect.bottom,
                        },
                    );
                    SelectObject(hdc, f_txt);
                    let mut st_rc = RECT {
                        left: b.rect.left + self.sc(25),
                        top: b.rect.top,
                        right: b.rect.right - self.sc(6),
                        bottom: b.rect.bottom,
                    };
                    let mut w_st: Vec<u16> =
                        stop_lbl.encode_utf16().chain(std::iter::once(0)).collect();
                    DrawTextW(
                        hdc,
                        &mut w_st,
                        &mut st_rc,
                        DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
                    );
                }
                HudBtnId::Discard => {
                    SelectObject(hdc, f_icon);
                    draw_glyph_center(hdc, "\u{E74D}", b.rect);
                }
            }
        }

        // Hộp Tooltip tự giải thích bên dưới thanh quay khi rê chuột vào bất kỳ nút nào
        if let Some(hidx) = self.hovered_idx {
            if let Some(b) = self.buttons.get(hidx) {
                if !b.gate.tooltip.is_empty() {
                    SelectObject(hdc, f_tip);
                    let tw = (measure_text_px(hdc, &b.gate.tooltip) + self.sc(18)).min(w - 4);
                    let bcx = (b.rect.left + b.rect.right) / 2;
                    let tl = (bcx - tw / 2).clamp(2, (w - tw - 2).max(2));
                    let tip_rc = RECT {
                        left: tl,
                        top: bar_h + self.sc(4),
                        right: tl + tw,
                        bottom: h - self.sc(2),
                    };
                    let buf_tip =
                        std::slice::from_raw_parts_mut(ptr_px as *mut u8, (w * h * 4) as usize);
                    draw_soft_shadow(buf_tip, w, h, tip_rc, 5.0 * s, 4.0 * s, 1.0 * s, 24);
                    fill_round_rect_aa(
                        buf_tip,
                        w,
                        h,
                        tip_rc,
                        5.0 * s,
                        th.flyout_bg,
                        Some((1.0, th.flyout_stroke)),
                    );
                    SetTextColor(hdc, th.text_primary.to_colorref());
                    let mut mut_tip = tip_rc;
                    let mut w_tip: Vec<u16> = b
                        .gate
                        .tooltip
                        .encode_utf16()
                        .chain(std::iter::once(0))
                        .collect();
                    DrawTextW(
                        hdc,
                        &mut w_tip,
                        &mut mut_tip,
                        DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
                    );
                }
            }
        }

        let _ = BitBlt(hdc_win, 0, 0, w, h, hdc, 0, 0, SRCCOPY);

        SelectObject(hdc, old_f);
        SelectObject(hdc, old_bm);
        let _ = DeleteObject(f_tip);
        let _ = DeleteObject(f_txt);
        let _ = DeleteObject(f_timer);
        let _ = DeleteObject(f_icon);
        let _ = DeleteDC(hdc);
        let _ = DeleteObject(hbm);
    }
}

unsafe extern "system" fn rec_frame_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_CREATE {
        let cs = &*(lparam.0 as *const CREATESTRUCTW);
        if !cs.lpCreateParams.is_null() {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
        }
        return LRESULT(0);
    }
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut FrameIndicatorState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    if msg == WM_CLOSE {
        let _ = DestroyWindow(hwnd);
        return LRESULT(0);
    }
    if msg == WM_DESTROY {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        let _ = Box::from_raw(ptr);
        return LRESULT(0);
    }
    let st = &*ptr;
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT::default();
            let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc);
            let key_brush = CreateSolidBrush(COLORREF(COLORKEY_TRANSPARENT));
            let _ = FillRect(hdc, &rc, key_brush);
            let _ = DeleteObject(key_brush);

            let paused = st.shared.paused.load(Ordering::Relaxed);
            let col = if paused {
                COLORREF(0x0024_A8EB) // BGR cho Amber (235, 168, 36)
            } else {
                let rgb = st.video_border_rgb & 0x00FF_FFFF;
                let r = (rgb >> 16) & 0xFF;
                let g = (rgb >> 8) & 0xFF;
                let b_ch = rgb & 0xFF;
                let mut raw_bgr = (b_ch << 16) | (g << 8) | r;
                if raw_bgr == COLORKEY_TRANSPARENT {
                    raw_bgr = 0x00FE_00FF;
                }
                COLORREF(raw_bgr)
            };
            let br = CreateSolidBrush(col);
            let b = st.border_px.max(2);
            if st.dashed {
                let dash = (b * 4).max(8);
                let gap = (b * 3).max(6);
                let step = dash + gap;
                let mut x = 0;
                while x < rc.right {
                    let x_end = (x + dash).min(rc.right);
                    let _ = FillRect(
                        hdc,
                        &RECT {
                            left: x,
                            top: 0,
                            right: x_end,
                            bottom: b,
                        },
                        br,
                    );
                    let _ = FillRect(
                        hdc,
                        &RECT {
                            left: x,
                            top: rc.bottom - b,
                            right: x_end,
                            bottom: rc.bottom,
                        },
                        br,
                    );
                    x += step;
                }
                let mut y = b;
                let y_max = (rc.bottom - b).max(b);
                while y < y_max {
                    let y_end = (y + dash).min(y_max);
                    let _ = FillRect(
                        hdc,
                        &RECT {
                            left: 0,
                            top: y,
                            right: b,
                            bottom: y_end,
                        },
                        br,
                    );
                    let _ = FillRect(
                        hdc,
                        &RECT {
                            left: rc.right - b,
                            top: y,
                            right: rc.right,
                            bottom: y_end,
                        },
                        br,
                    );
                    y += step;
                }
            } else {
                let _ = FillRect(
                    hdc,
                    &RECT {
                        left: 0,
                        top: 0,
                        right: rc.right,
                        bottom: b,
                    },
                    br,
                );
                let _ = FillRect(
                    hdc,
                    &RECT {
                        left: 0,
                        top: rc.bottom - b,
                        right: rc.right,
                        bottom: rc.bottom,
                    },
                    br,
                );
                let _ = FillRect(
                    hdc,
                    &RECT {
                        left: 0,
                        top: b,
                        right: b,
                        bottom: rc.bottom - b,
                    },
                    br,
                );
                let _ = FillRect(
                    hdc,
                    &RECT {
                        left: rc.right - b,
                        top: b,
                        right: rc.right,
                        bottom: rc.bottom - b,
                    },
                    br,
                );
            }
            let _ = DeleteObject(br);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn rec_hud_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_CREATE {
        let cs = &*(lparam.0 as *const CREATESTRUCTW);
        let ptr = cs.lpCreateParams as *mut HudWindowState;
        if !ptr.is_null() {
            (*ptr).hwnd = hwnd;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, ptr as isize);
            let _ = SetLayeredWindowAttributes(
                hwnd,
                COLORREF(COLORKEY_TRANSPARENT),
                0,
                LWA_COLORKEY,
            );
            let cur_style = windows::Win32::UI::WindowsAndMessaging::GetWindowLongW(
                hwnd,
                windows::Win32::UI::WindowsAndMessaging::GWL_EXSTYLE,
            );
            let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowLongW(
                hwnd,
                windows::Win32::UI::WindowsAndMessaging::GWL_EXSTYLE,
                cur_style | (WS_EX_LAYERED.0 as i32),
            );
            let _ = SetLayeredWindowAttributes(
                hwnd,
                COLORREF(COLORKEY_TRANSPARENT),
                0,
                LWA_COLORKEY,
            );
        }
        return LRESULT(0);
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HudWindowState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    if msg == WM_CLOSE {
        let _ = DestroyWindow(hwnd);
        return LRESULT(0);
    }
    if msg == WM_DESTROY {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        let boxed = Box::from_raw(ptr);
        if !boxed.frame_hwnd.0.is_null() && IsWindow(boxed.frame_hwnd).as_bool() {
            let _ = DestroyWindow(boxed.frame_hwnd);
        }
        let report = Box::into_raw(Box::new(RecorderFinishReport {
            outcome_status: boxed.outcome_status,
            updated_audio_prefs: (
                boxed.shared.sys_audio_on.load(Ordering::Relaxed),
                boxed.shared.mic_audio_on.load(Ordering::Relaxed),
            ),
        })) as isize;
        let _ = PostMessageW(
            boxed.notify_hub_hwnd,
            WM_APP_RECORDER_FINISHED,
            WPARAM(0),
            LPARAM(report),
        );
        return LRESULT(0);
    }
    if (*ptr).closing {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }

    let st = &mut *ptr;
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_SETTINGCHANGE => {
            st.theme = FluentTheme::resolve(st.config.theme_mode);
            st.invalidate();
            LRESULT(0)
        }
        WM_SETCURSOR => {
            let cur = if st.dragging_bar {
                IDC_SIZEALL
            } else if let Some(idx) = st.hovered_idx {
                if st.buttons[idx].gate.enabled {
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
            st.paint(hdc);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_FOLLOW {
                st.follow_frame();
            } else if wparam.0 == TIMER_HUD_TICK {
                st.pulse_tick = st.pulse_tick.wrapping_add(1);
                st.invalidate();
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if !st.tracking_mouse {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                st.tracking_mouse = true;
            }
            if st.dragging_bar {
                let mut cur = POINT::default();
                let _ = windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut cur);
                st.hud_pinned = true;
                let nx = cur.x - st.drag_offset.x;
                let ny = cur.y - st.drag_offset.y;
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    nx,
                    ny,
                    st.hud_w,
                    st.hud_h,
                    SWP_NOACTIVATE,
                );
                return LRESULT(0);
            }
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let next_hov = st
                .buttons
                .iter()
                .position(|b| pt_in_rect_inclusive(x, y, &b.rect));
            if next_hov != st.hovered_idx {
                st.hovered_idx = next_hov;
                st.invalidate();
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            st.tracking_mouse = false;
            if st.hovered_idx.is_some() {
                st.hovered_idx = None;
                st.invalidate();
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let bar_h = st.sc(42);
            if y <= bar_h {
                if let Some(idx) = st
                    .buttons
                    .iter()
                    .position(|b| pt_in_rect_inclusive(x, y, &b.rect))
                {
                    let btn = st.buttons[idx].clone();
                    if btn.gate.enabled {
                        st.on_button_click(btn.id);
                    }
                } else if st.gates.drag_grip.enabled {
                    st.dragging_bar = true;
                    st.drag_offset = POINT { x, y };
                    SetCapture(hwnd);
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if st.dragging_bar {
                st.dragging_bar = false;
                let _ = ReleaseCapture();
            }
            LRESULT(0)
        }
        WM_APP_HUD_REMOTE_STOP => {
            st.request_stop(STOP_SAVE_FINISH);
            LRESULT(0)
        }
        WM_APP_HUD_REMOTE_DISCARD => {
            st.request_stop(STOP_DISCARD);
            LRESULT(0)
        }
        WM_APP_WORKER_DONE => {
            if lparam.0 != 0 {
                let done = *Box::from_raw(lparam.0 as *mut WorkerDonePayload);
                st.on_worker_finished(done);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// =========================================================================================
// LUỒNG GHI HÌNH PHẦN CỨNG MEDIA FOUNDATION (`H.264 + AAC MP4`) & THU ÂM WASAPI LOOPBACK/MIC
// =========================================================================================

struct WasapiCapturer {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    channels: usize,
    sample_rate: u32,
    is_float: bool,
    bits_per_sample: u16,
    block_align: usize,
    resample_phase: f64,
}

impl WasapiCapturer {
    unsafe fn open(loopback_system: bool) -> Option<Self> {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let flow = if loopback_system { eRender } else { eCapture };
        let dev = enumerator.GetDefaultAudioEndpoint(flow, eConsole).ok()?;
        let client: IAudioClient = dev.Activate::<IAudioClient>(CLSCTX_ALL, None).ok()?;
        let mix_ptr = client.GetMixFormat().ok()?;
        if mix_ptr.is_null() {
            return None;
        }

        let tag = (*mix_ptr).wFormatTag;
        let channels = ((*mix_ptr).nChannels as usize).max(1);
        let sample_rate = (*mix_ptr).nSamplesPerSec.max(8_000);
        let bits = (*mix_ptr).wBitsPerSample;
        let block_align = ((*mix_ptr).nBlockAlign as usize).max(channels * ((bits as usize) / 8).max(1));

        let is_float = if tag == 3 {
            true
        } else if tag == 0xFFFE && (*mix_ptr).cbSize >= 22 {
            let sub_guid: GUID = read_unaligned((mix_ptr as *const u8).add(24) as *const GUID);
            sub_guid.data1 == 3
        } else {
            false
        };

        let flags = if loopback_system {
            AUDCLNT_STREAMFLAGS_LOOPBACK
        } else {
            0
        };
        let init_ok = client
            .Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                flags,
                1_000_000, // Đệm 100ms
                0,
                mix_ptr,
                None,
            )
            .is_ok();
        CoTaskMemFree(Some(mix_ptr as *const c_void));
        if !init_ok {
            return None;
        }

        let capture: IAudioCaptureClient = client.GetService::<IAudioCaptureClient>().ok()?;
        client.Start().ok()?;

        Some(Self {
            client,
            capture,
            channels,
            sample_rate,
            is_float,
            bits_per_sample: bits,
            block_align,
            resample_phase: 0.0,
        })
    }

    unsafe fn drain_into_48k_stereo(&mut self, out_ring: &mut VecDeque<(f32, f32)>, enabled: bool) {
        while let Ok(pkt_frames) = self.capture.GetNextPacketSize() {
            if pkt_frames == 0 {
                break;
            }
            let mut data_ptr: *mut u8 = std::ptr::null_mut();
            let mut num_frames: u32 = 0;
            let mut flags: u32 = 0;
            if self
                .capture
                .GetBuffer(&mut data_ptr, &mut num_frames, &mut flags, None, None)
                .is_err()
            {
                break;
            }

            let silent = !enabled
                || data_ptr.is_null()
                || (flags & (AUDCLNT_BUFFERFLAGS_SILENT.0 as u32)) != 0;

            let step = (self.sample_rate as f64) / (AUDIO_SAMPLE_RATE as f64);
            let n = num_frames as usize;

            if silent {
                while self.resample_phase < (n as f64) {
                    if out_ring.len() < 48_000 * 2 {
                        out_ring.push_back((0.0, 0.0));
                    }
                    self.resample_phase += step;
                }
                self.resample_phase = (self.resample_phase - (n as f64)).max(0.0);
            } else {
                let raw_bytes = std::slice::from_raw_parts(data_ptr, n * self.block_align);
                while self.resample_phase < (n as f64) {
                    let idx = (self.resample_phase as usize).min(n.saturating_sub(1));
                    let frame_slice =
                        &raw_bytes[idx * self.block_align..(idx + 1) * self.block_align];
                    let (l, r) = decode_stereo_frame(
                        frame_slice,
                        self.channels,
                        self.is_float,
                        self.bits_per_sample,
                    );
                    if out_ring.len() < 48_000 * 2 {
                        out_ring.push_back((l, r));
                    }
                    self.resample_phase += step;
                }
                self.resample_phase = (self.resample_phase - (n as f64)).max(0.0);
            }

            let _ = self.capture.ReleaseBuffer(num_frames);
        }
    }
}

impl Drop for WasapiCapturer {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}

#[inline]
fn decode_stereo_frame(
    frame_bytes: &[u8],
    channels: usize,
    is_float: bool,
    bits_per_sample: u16,
) -> (f32, f32) {
    if is_float && bits_per_sample == 32 && frame_bytes.len() >= 4 {
        let l = f32::from_le_bytes([
            frame_bytes[0],
            frame_bytes[1],
            frame_bytes[2],
            frame_bytes[3],
        ]);
        let r = if channels >= 2 && frame_bytes.len() >= 8 {
            f32::from_le_bytes([
                frame_bytes[4],
                frame_bytes[5],
                frame_bytes[6],
                frame_bytes[7],
            ])
        } else {
            l
        };
        (l.clamp(-1.0, 1.0), r.clamp(-1.0, 1.0))
    } else if bits_per_sample == 16 && frame_bytes.len() >= 2 {
        let l = (i16::from_le_bytes([frame_bytes[0], frame_bytes[1]]) as f32) / 32768.0;
        let r = if channels >= 2 && frame_bytes.len() >= 4 {
            (i16::from_le_bytes([frame_bytes[2], frame_bytes[3]]) as f32) / 32768.0
        } else {
            l
        };
        (l, r)
    } else {
        (0.0, 0.0)
    }
}

fn run_mp4_recording_worker(
    cap_rect: RECT,
    key: Option<WindowKey>,
    config: AppConfig,
    shared: Arc<SharedRecordControl>,
) -> WorkerDonePayload {
    let vid_w = (cap_rect.right - cap_rect.left) as u32;
    let vid_h = (cap_rect.bottom - cap_rect.top) as u32;
    let failed = |message: String| WorkerDonePayload {
        discarded: false, final_mp4_path: None, saved_permanently: false,
        vid_w, vid_h, duration_secs: 0, preview_bgra_top_down: None, err_msg: Some(message),
    };
    unsafe {
        if let Err(e) = CoInitializeEx(None, COINIT_MULTITHREADED).ok() {
            return failed(e.to_string());
        }
    }
    // The capture session and GPU objects must be dropped before COM shutdown.
    let result = match key.map(|key| WindowCapture::start(key, config.record_show_cursor)).transpose() {
        Ok(source) => encode_recording(cap_rect, config, shared, source),
        Err(e) => {
            let hint = match config.ui_lang() {
                UiLang::Vi => "Không quay được cửa sổ. Kéo chọn vùng để quay cố định.",
                UiLang::En => "Cannot record this window. Drag a region for fixed capture.",
            };
            failed(format!("{hint} ({})", e.code()))
        }
    };
    unsafe { CoUninitialize() };
    result
}

fn encode_recording(
    cap_rect: RECT,
    config: AppConfig,
    shared: Arc<SharedRecordControl>,
    mut source: Option<WindowCapture>,
) -> WorkerDonePayload {
    let vid_w = (cap_rect.right - cap_rect.left) as u32;
    let vid_h = (cap_rect.bottom - cap_rect.top) as u32;

    unsafe {
        if let Err(e) = MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET) {
            return WorkerDonePayload {
                discarded: false,
                final_mp4_path: None,
                saved_permanently: false,
                vid_w,
                vid_h,
                duration_secs: 0,
                preview_bgra_top_down: None,
                err_msg: Some(format!("MFStartup failed: {}", e)),
            };
        }

        #[cfg(not(test))]
        let cache_dir = crate::config::app_data_root().join("Cache");
        #[cfg(test)]
        let cache_dir = PathBuf::from(std::env::var_os("SS_VIDEO_TEST_DIR").unwrap());
        let _ = fs::create_dir_all(&cache_dir);
        let ts_ns = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let temp_mp4 = cache_dir.join(format!(
            "recording_active_{}_{}.mp4",
            std::process::id(),
            ts_ns
        ));

        let writer_res = create_h264_aac_sink_writer(&temp_mp4, vid_w, vid_h, true)
            .or_else(|_| create_h264_aac_sink_writer(&temp_mp4, vid_w, vid_h, false));

        let (writer, vid_stream_idx, aud_stream_idx) = match writer_res {
            Ok(tup) => tup,
            Err(err_s) => {
                let _ = MFShutdown();
                return WorkerDonePayload {
                    discarded: false,
                    final_mp4_path: None,
                    saved_permanently: false,
                    vid_w,
                    vid_h,
                    duration_secs: 0,
                    preview_bgra_top_down: None,
                    err_msg: Some(err_s),
                };
            }
        };

        // Cấp phát bộ đệm GDI Bottom-Up (`biHeight = +vid_h`) khớp 1:1 stride dương của `MFVideoFormat_RGB32` (0ms lật dòng!)
        let hdc_screen = GetDC(HWND::default());
        let hdc_mem = CreateCompatibleDC(hdc_screen);
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: vid_w as i32,
                biHeight: vid_h as i32, // Bottom-Up!
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut dib_pixels: *mut c_void = std::ptr::null_mut();
        let Ok(hbm_cap) = CreateDIBSection(
            hdc_screen,
            &bmi,
            DIB_RGB_COLORS,
            &mut dib_pixels,
            None,
            0,
        ) else {
            let _ = DeleteDC(hdc_mem);
            let _ = ReleaseDC(HWND::default(), hdc_screen);
            let _ = MFShutdown();
            return WorkerDonePayload {
                discarded: false,
                final_mp4_path: None,
                saved_permanently: false,
                vid_w,
                vid_h,
                duration_secs: 0,
                preview_bgra_top_down: None,
                err_msg: Some("CreateDIBSection failed.".to_string()),
            };
        };
        let old_bm = SelectObject(hdc_mem, hbm_cap);
        let frame_byte_len = (vid_w as usize) * (vid_h as usize) * 4;

        let mut sys_capturer = if !cfg!(test) && aud_stream_idx.is_some() {
            WasapiCapturer::open(true)
        } else {
            None
        };
        // Chỉ mở Microphone (`eCapture`) khi người dùng thực sự BẬT `[🎙️]` để không bật đèn quyền riêng tư
        // hoặc làm tai nghe Bluetooth chuyển sang chế độ đàm thoại HFP khi không cần thu Mic!
        let mut mic_capturer: Option<WasapiCapturer> = if !cfg!(test) && aud_stream_idx.is_some()
            && shared.mic_audio_on.load(Ordering::Relaxed)
        {
            WasapiCapturer::open(false)
        } else {
            None
        };

        let mut sys_ring: VecDeque<(f32, f32)> = VecDeque::with_capacity(48_000);
        let mut mic_ring: VecDeque<(f32, f32)> = VecDeque::with_capacity(48_000);

        let mut preview_top_down: Option<Vec<u8>> = None;
        let mut active_hns: i64 = 0;
        let mut sample_failed = false;
        let mut window_ready = false;
        let mut reset_pool = false;
        let mut first_frame_since = Instant::now();
        let mut source_error = None;
        let mut next_video_hns: i64 = 0;
        let mut audio_frames_written: u64 = 0;
        let mut last_tick = Instant::now();
        let mut pcm_chunk_i16 = vec![0i16; AUDIO_CHUNK_FRAMES * (AUDIO_CHANNELS as usize)];

        loop {
            let stop_cmd = shared.stop_mode.load(Ordering::Acquire);
            if stop_cmd != STOP_NONE {
                break;
            }

            let now = Instant::now();
            let dt_hns = (now.duration_since(last_tick).as_nanos() / 100) as i64;
            last_tick = now;

            let sys_on = shared.sys_audio_on.load(Ordering::Relaxed);
            let mic_on = shared.mic_audio_on.load(Ordering::Relaxed);

            if aud_stream_idx.is_some() {
                if !cfg!(test) && mic_on && mic_capturer.is_none() {
                    mic_capturer = WasapiCapturer::open(false);
                } else if !mic_on && mic_capturer.is_some() {
                    mic_capturer = None;
                    mic_ring.clear();
                }
            }

            let user_paused = shared.paused.load(Ordering::Relaxed);
            let mut waiting = false;
            if let Some(window) = source.as_mut() {
                match window.state() {
                    Availability::Ended => break,
                    Availability::Hidden => waiting = true,
                    Availability::Live => {}
                }
                if waiting || user_paused {
                    reset_pool = true;
                    window_ready = false;
                } else {
                    if reset_pool {
                        // Discard frames queued while paused. Never encode a paused image.
                        if let Err(e) = window.reset() {
                            source_error = Some(e.to_string());
                            break;
                        }
                        reset_pool = false;
                        first_frame_since = now;
                    }
                    if !window_ready || active_hns + dt_hns >= next_video_hns {
                        let pixels = std::slice::from_raw_parts_mut(dib_pixels.cast::<u8>(), frame_byte_len);
                        match window.read(pixels, vid_w as usize, vid_h as usize) {
                            Ok(fresh) => window_ready |= fresh,
                            Err(e) => {
                                source_error = Some(e.to_string());
                                break;
                            }
                        }
                    }
                    waiting = !window_ready;
                    if waiting && first_frame_since.elapsed() > Duration::from_secs(5) {
                        source_error = Some("Windows Graphics Capture: frame timeout".into());
                        break;
                    }
                }
                shared.source_waiting.store(waiting, Ordering::Relaxed);
            }
            if user_paused || waiting {
                // Xả bỏ bộ đệm WASAPI trong lúc tạm dừng để khi bấm Tiếp tục âm thanh khớp tức thì
                if let Some(ref mut sc) = sys_capturer {
                    sc.drain_into_48k_stereo(&mut sys_ring, false);
                    sys_ring.clear();
                }
                if let Some(ref mut mc) = mic_capturer {
                    mc.drain_into_48k_stereo(&mut mic_ring, false);
                    mic_ring.clear();
                }
                thread::sleep(Duration::from_millis(15));
                continue;
            }

            active_hns += dt_hns.clamp(0, 2_500_000);
            shared
                .elapsed_ms
                .store((active_hns / 10_000) as u64, Ordering::Relaxed);

            // 1. Ghi khung hình Video (`30 FPS`)
            if active_hns >= next_video_hns {
                if source.is_none() {
                    let _ = BitBlt(
                        hdc_mem,
                        0,
                        0,
                        vid_w as i32,
                        vid_h as i32,
                        hdc_screen,
                        cap_rect.left,
                        cap_rect.top,
                        SRCCOPY,
                    );
                    if shared.show_cursor.load(Ordering::Relaxed) {
                        draw_live_cursor_onto_dc(hdc_mem, cap_rect.left, cap_rect.top);
                    }
                }

                let raw_bottom_up =
                    std::slice::from_raw_parts(dib_pixels as *const u8, frame_byte_len);

                if preview_top_down.is_none() {
                    preview_top_down = Some(flip_bottom_up_to_top_down(
                        raw_bottom_up,
                        vid_w as usize,
                        vid_h as usize,
                    ));
                }

                sample_failed |= write_mf_sample_bytes(
                    &writer,
                    vid_stream_idx,
                    raw_bottom_up,
                    next_video_hns,
                    VIDEO_FRAME_DUR_HNS,
                ).is_err();
                next_video_hns += VIDEO_FRAME_DUR_HNS;
                if active_hns - next_video_hns > VIDEO_FRAME_DUR_HNS * 3 {
                    next_video_hns = active_hns;
                }
            }

            // 2. Thu & Trộn Âm thanh (`48kHz Stereo AAC`, giữ nhịp `20ms` liên tục kể cả khi loa im lặng!)
            if let Some(a_idx) = aud_stream_idx {
                if let Some(ref mut sc) = sys_capturer {
                    sc.drain_into_48k_stereo(&mut sys_ring, sys_on);
                }
                if let Some(ref mut mc) = mic_capturer {
                    mc.drain_into_48k_stereo(&mut mic_ring, mic_on);
                }

                loop {
                    let next_aud_end_hns = ((audio_frames_written + (AUDIO_CHUNK_FRAMES as u64))
                        * 10_000_000)
                        / (AUDIO_SAMPLE_RATE as u64);
                    if (next_aud_end_hns as i64) > active_hns {
                        break;
                    }
                    let sample_pts_hns =
                        ((audio_frames_written * 10_000_000) / (AUDIO_SAMPLE_RATE as u64)) as i64;
                    let sample_dur_hns = (next_aud_end_hns as i64) - sample_pts_hns;

                    for i in 0..AUDIO_CHUNK_FRAMES {
                        let (sl, sr) = sys_ring.pop_front().unwrap_or((0.0, 0.0));
                        let (ml, mr) = mic_ring.pop_front().unwrap_or((0.0, 0.0));
                        let l = (sl + ml).clamp(-1.0, 1.0);
                        let r = (sr + mr).clamp(-1.0, 1.0);
                        pcm_chunk_i16[i * 2] = (l * 32767.0) as i16;
                        pcm_chunk_i16[i * 2 + 1] = (r * 32767.0) as i16;
                    }

                    let pcm_bytes = std::slice::from_raw_parts(
                        pcm_chunk_i16.as_ptr() as *const u8,
                        pcm_chunk_i16.len() * 2,
                    );
                    sample_failed |= write_mf_sample_bytes(
                        &writer,
                        a_idx,
                        pcm_bytes,
                        sample_pts_hns,
                        sample_dur_hns,
                    ).is_err();
                    audio_frames_written += AUDIO_CHUNK_FRAMES as u64;
                }
            }

            thread::sleep(Duration::from_millis(4));
        }

        // Đảm bảo có tối thiểu 1 khung hình nếu người dùng bấm Dừng quá nhanh (< 33ms)
        if next_video_hns == 0 && source.is_none() {
            let _ = BitBlt(
                hdc_mem,
                0,
                0,
                vid_w as i32,
                vid_h as i32,
                hdc_screen,
                cap_rect.left,
                cap_rect.top,
                SRCCOPY,
            );
            if shared.show_cursor.load(Ordering::Relaxed) {
                draw_live_cursor_onto_dc(hdc_mem, cap_rect.left, cap_rect.top);
            }
            let raw_bottom_up =
                std::slice::from_raw_parts(dib_pixels as *const u8, frame_byte_len);
            preview_top_down = Some(flip_bottom_up_to_top_down(
                raw_bottom_up,
                vid_w as usize,
                vid_h as usize,
            ));
            sample_failed |= write_mf_sample_bytes(
                &writer,
                vid_stream_idx,
                raw_bottom_up,
                0,
                VIDEO_FRAME_DUR_HNS,
            ).is_err();
        }

        drop(mic_capturer);
        drop(sys_capturer);
        SelectObject(hdc_mem, old_bm);
        let _ = DeleteObject(hbm_cap);
        let _ = DeleteDC(hdc_mem);
        let _ = ReleaseDC(HWND::default(), hdc_screen);

        let final_cmd = shared.stop_mode.load(Ordering::Acquire);
        let finalize_ok = writer.Finalize().is_ok();
        drop(writer);
        let _ = MFShutdown();

        if final_cmd == STOP_DISCARD {
            let _ = fs::remove_file(&temp_mp4);
            return WorkerDonePayload {
                discarded: true,
                final_mp4_path: None,
                saved_permanently: false,
                vid_w,
                vid_h,
                duration_secs: 0,
                preview_bgra_top_down: None,
                err_msg: None,
            };
        }

        if source.is_some() && next_video_hns == 0 {
            let _ = fs::remove_file(&temp_mp4);
            return WorkerDonePayload {
                discarded: false, final_mp4_path: None, saved_permanently: false,
                vid_w, vid_h, duration_secs: 0, preview_bgra_top_down: None,
                err_msg: Some(source_error.unwrap_or_else(|| match config.ui_lang() {
                    UiLang::Vi => "Không nhận được hình từ cửa sổ đã chọn.".into(),
                    UiLang::En => "No frame received from the selected window.".into(),
                })),
            };
        }
        if sample_failed || !finalize_ok || !temp_mp4.metadata().is_ok_and(|m| m.len() > 0) {
            return WorkerDonePayload {
                discarded: false,
                final_mp4_path: None,
                saved_permanently: false,
                vid_w,
                vid_h,
                duration_secs: 0,
                preview_bgra_top_down: None,
                err_msg: Some(format!("{} failed; check {}", if sample_failed { "WriteSample" } else { "Finalize" }, temp_mp4.display())),
            };
        }

        let autosave = config.after_video_action.auto_saves_video();
        let dest = autosave.then(|| next_permanent_mp4_path(
            &config.video_save_directory, config.video_save_name_format
        ).ok()).flatten();
        let prefix = if autosave { "recovery" } else { "rec" };
        let (final_dest, saved_perm) = persist_video(&temp_mp4, dest,
            cache_dir.join(format!("{prefix}_{ts_ns}.mp4")));

        let dur_secs = ((active_hns / 10_000_000) as u64).max(1);
        WorkerDonePayload {
            discarded: false,
            final_mp4_path: Some(final_dest),
            saved_permanently: saved_perm,
            vid_w,
            vid_h,
            duration_secs: dur_secs,
            preview_bgra_top_down: preview_top_down,
            err_msg: source_error,
        }
    }
}

unsafe fn create_h264_aac_sink_writer(
    out_path: &PathBuf,
    vid_w: u32,
    vid_h: u32,
    enable_hw_transforms: bool,
) -> Result<(IMFSinkWriter, u32, Option<u32>), String> {
    let mut attrs: Option<IMFAttributes> = None;
    MFCreateAttributes(&mut attrs, 3).map_err(|e| format!("MFCreateAttributes: {}", e))?;
    let attrs = attrs.ok_or_else(|| "Empty IMFAttributes".to_string())?;
    if enable_hw_transforms {
        let _ = attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1);
    }
    let _ = attrs.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_MPEG4);

    let url_wide: Vec<u16> = out_path
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let writer = MFCreateSinkWriterFromURL(PCWSTR(url_wide.as_ptr()), None, &attrs)
        .map_err(|e| format!("MFCreateSinkWriterFromURL: {}", e))?;

    // 1. Luồng Video H.264 đầu ra + RGB32 đầu vào
    let bitrate = (((vid_w as u64) * (vid_h as u64) * (TARGET_FPS as u64)) as f64 * 0.14)
        .clamp(2_500_000.0, 16_000_000.0) as u32;
    let pack_u64 = |hi: u32, lo: u32| -> u64 { ((hi as u64) << 32) | (lo as u64) };

    let v_out = MFCreateMediaType().map_err(|e| format!("MFCreateMediaType v_out: {}", e))?;
    v_out
        .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
        .map_err(|e| e.to_string())?;
    v_out
        .SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264)
        .map_err(|e| e.to_string())?;
    v_out
        .SetUINT32(&MF_MT_AVG_BITRATE, bitrate)
        .map_err(|e| e.to_string())?;
    v_out
        .SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)
        .map_err(|e| e.to_string())?;
    v_out
        .SetUINT64(&MF_MT_FRAME_SIZE, pack_u64(vid_w, vid_h))
        .map_err(|e| e.to_string())?;
    v_out
        .SetUINT64(&MF_MT_FRAME_RATE, pack_u64(TARGET_FPS, 1))
        .map_err(|e| e.to_string())?;
    v_out
        .SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_u64(1, 1))
        .map_err(|e| e.to_string())?;

    let v_stream = writer
        .AddStream(&v_out)
        .map_err(|e| format!("AddStream H264: {}", e))?;

    let v_in = MFCreateMediaType().map_err(|e| format!("MFCreateMediaType v_in: {}", e))?;
    v_in.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
        .map_err(|e| e.to_string())?;
    v_in.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)
        .map_err(|e| e.to_string())?;
    v_in.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)
        .map_err(|e| e.to_string())?;
    v_in.SetUINT64(&MF_MT_FRAME_SIZE, pack_u64(vid_w, vid_h))
        .map_err(|e| e.to_string())?;
    v_in.SetUINT64(&MF_MT_FRAME_RATE, pack_u64(TARGET_FPS, 1))
        .map_err(|e| e.to_string())?;
    v_in.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_u64(1, 1))
        .map_err(|e| e.to_string())?;

    writer
        .SetInputMediaType(v_stream, &v_in, None)
        .map_err(|e| format!("SetInputMediaType RGB32: {}", e))?;

    // 2. Luồng Âm thanh AAC 48kHz Stereo 192kbps (tự động bỏ qua êm nếu máy ảo/server không có codec AAC)
    let mut aud_stream_opt: Option<u32> = None;
    if let (Ok(a_out), Ok(a_in)) = (MFCreateMediaType(), MFCreateMediaType()) {
        let ok_out = a_out.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio).is_ok()
            && a_out.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_AAC).is_ok()
            && a_out
                .SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, AUDIO_SAMPLE_RATE)
                .is_ok()
            && a_out
                .SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, AUDIO_CHANNELS)
                .is_ok()
            && a_out.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16).is_ok()
            && a_out
                .SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 24_000)
                .is_ok();

        let ok_in = a_in.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio).is_ok()
            && a_in.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM).is_ok()
            && a_in
                .SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, AUDIO_SAMPLE_RATE)
                .is_ok()
            && a_in
                .SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, AUDIO_CHANNELS)
                .is_ok()
            && a_in.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16).is_ok()
            && a_in.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 4).is_ok()
            && a_in
                .SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, AUDIO_SAMPLE_RATE * 4)
                .is_ok();

        if ok_out && ok_in {
            if let Ok(a_idx) = writer.AddStream(&a_out) {
                if writer.SetInputMediaType(a_idx, &a_in, None).is_ok() {
                    aud_stream_opt = Some(a_idx);
                }
            }
        }
    }

    writer
        .BeginWriting()
        .map_err(|e| format!("IMFSinkWriter::BeginWriting: {}", e))?;

    Ok((writer, v_stream, aud_stream_opt))
}

unsafe fn write_mf_sample_bytes(
    writer: &IMFSinkWriter,
    stream_idx: u32,
    bytes: &[u8],
    pts_hns: i64,
    dur_hns: i64,
) -> Result<(), String> {
    let buf = MFCreateMemoryBuffer(bytes.len() as u32).map_err(|e| e.to_string())?;
    let mut dst_ptr: *mut u8 = std::ptr::null_mut();
    buf.Lock(&mut dst_ptr, None, None)
        .map_err(|e| e.to_string())?;
    if !dst_ptr.is_null() {
        copy_nonoverlapping(bytes.as_ptr(), dst_ptr, bytes.len());
    }
    buf.Unlock().map_err(|e| e.to_string())?;
    buf.SetCurrentLength(bytes.len() as u32)
        .map_err(|e| e.to_string())?;

    let sample = MFCreateSample().map_err(|e| e.to_string())?;
    sample.AddBuffer(&buf).map_err(|e| e.to_string())?;
    sample.SetSampleTime(pts_hns).map_err(|e| e.to_string())?;
    sample
        .SetSampleDuration(dur_hns)
        .map_err(|e| e.to_string())?;

    writer
        .WriteSample(stream_idx, &sample)
        .map_err(|e| e.to_string())
}

pub unsafe fn draw_live_cursor_onto_dc(hdc_mem: HDC, cap_left: i32, cap_top: i32) {
    let mut ci = CURSORINFO {
        cbSize: size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    if GetCursorInfo(&mut ci).is_ok() && (ci.flags.0 & CURSOR_SHOWING.0) != 0 && !ci.hCursor.0.is_null() {
        let mut ii = ICONINFO::default();
        let (hx, hy) = if GetIconInfo(ci.hCursor, &mut ii).is_ok() {
            if !ii.hbmMask.0.is_null() {
                let _ = DeleteObject(ii.hbmMask);
            }
            if !ii.hbmColor.0.is_null() {
                let _ = DeleteObject(ii.hbmColor);
            }
            (ii.xHotspot as i32, ii.yHotspot as i32)
        } else {
            (0, 0)
        };
        let dx = ci.ptScreenPos.x - cap_left - hx;
        let dy = ci.ptScreenPos.y - cap_top - hy;
        let _ = DrawIconEx(hdc_mem, dx, dy, ci.hCursor, 0, 0, 0, None, DI_NORMAL);
    }
}

fn flip_bottom_up_to_top_down(bottom_up: &[u8], w: usize, h: usize) -> Vec<u8> {
    let stride = w * 4;
    let mut out = vec![0u8; stride * h];
    for y in 0..h {
        let src_row = (h - 1 - y) * stride;
        let dst_row = y * stride;
        out[dst_row..dst_row + stride].copy_from_slice(&bottom_up[src_row..src_row + stride]);
        for px in out[dst_row..dst_row + stride].chunks_exact_mut(4) {
            px[3] = 255;
        }
    }
    out
}

fn query_screen_monitor_and_scale(pt: POINT) -> (RECT, f32) {
    unsafe {
        let hmon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let rc = if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            mi.rcWork
        } else {
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1040,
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
        (rc, scale)
    }
}

unsafe fn draw_glyph_center(hdc: HDC, glyph: &str, mut rc: RECT) {
    let mut wide: Vec<u16> = glyph.encode_utf16().chain(std::iter::once(0)).collect();
    DrawTextW(
        hdc,
        &mut wide,
        &mut rc,
        DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
    );
}

fn pt_in_rect_inclusive(x: i32, y: i32, r: &RECT) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

pub fn format_mm_ss(total_secs: u64) -> String {
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    format!("{:02}:{:02}", mins, secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mm_ss_formatter_and_pcm_decoder_behave_cleanly() {
        assert_eq!(format_mm_ss(0), "00:00");
        assert_eq!(format_mm_ss(65), "01:05");

        let mut f_bytes = Vec::new();
        f_bytes.extend_from_slice(&0.5f32.to_le_bytes());
        f_bytes.extend_from_slice(&(-0.25f32).to_le_bytes());
        let (l, r) = decode_stereo_frame(&f_bytes, 2, true, 32);
        assert!((l - 0.5).abs() < 1e-5);
        assert!((r + 0.25).abs() < 1e-5);
    }

    #[test]
    fn mf_sink_writer_encodes_valid_iso_bmff_mp4() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET).expect("MFStartup should succeed");

            let out_mp4 = std::env::temp_dir().join(format!(
                "wpe_unit_test_rec_{}.mp4",
                std::process::id()
            ));
            let _ = fs::remove_file(&out_mp4);

            let (writer, v_idx, a_idx_opt) = create_h264_aac_sink_writer(&out_mp4, 320, 240, true)
                .or_else(|_| create_h264_aac_sink_writer(&out_mp4, 320, 240, false))
                .expect("H.264/AAC SinkWriter should initialize");

            let mut frame = vec![0u8; 320 * 240 * 4];
            for (i, px) in frame.chunks_exact_mut(4).enumerate() {
                px[0] = (i % 255) as u8;
                px[1] = 120;
                px[2] = 60;
                px[3] = 255;
            }
            let silence_pcm = vec![0u8; AUDIO_CHUNK_FRAMES * 4];

            for f in 0..6i64 {
                write_mf_sample_bytes(
                    &writer,
                    v_idx,
                    &frame,
                    f * VIDEO_FRAME_DUR_HNS,
                    VIDEO_FRAME_DUR_HNS,
                )
                .expect("Video sample write");
            }
            if let Some(a_idx) = a_idx_opt {
                for c in 0..10i64 {
                    write_mf_sample_bytes(&writer, a_idx, &silence_pcm, c * 200_000, 200_000)
                        .expect("Audio sample write");
                }
            }

            writer.Finalize().expect("Finalize MP4");
            drop(writer);
            let _ = MFShutdown();
            CoUninitialize();

            let mp4_bytes = fs::read(&out_mp4).expect("MP4 file exists");
            let _ = fs::remove_file(&out_mp4);
            assert!(mp4_bytes.len() > 512, "MP4 size={} bytes", mp4_bytes.len());
            assert_eq!(&mp4_bytes[4..8], b"ftyp", "Valid ISO-BMFF ftyp box");
        }
    }
}

#[test]
fn broken_destination_keeps_real_recording() {
    let p = std::env::temp_dir().join(format!("ss-recovery-{}.mp4",std::process::id()));
    use std::io::Write;
    std::fs::OpenOptions::new().write(true).create_new(true).open(&p).unwrap().write_all(b"recording").unwrap();
    let (path,saved) = persist_video(&p,Some(p.join("missing")),p.join("invalid"));
    assert!(!saved);
    assert_eq!(std::fs::read(path).unwrap(),b"recording");
    std::fs::remove_file(p).unwrap();
}

fn persist_video(src: &std::path::Path, dest: Option<std::path::PathBuf>, fallback: std::path::PathBuf)
    -> (std::path::PathBuf, bool) {
    if let Some(path) = dest {
        for _ in 0..4 {
            if fs::rename(src, &path).is_ok() {
                return (path, true);
            }
            thread::sleep(Duration::from_millis(15));
        }
        let expected = src.metadata().map(|m| m.len()).unwrap_or(0);
        if expected > 0 && fs::copy(src, &path).ok() == Some(expected)
            && path.metadata().is_ok_and(|m| m.len() == expected) {
            let _ = fs::remove_file(src);
            return (path, true);
        }
        // The caller reserved this placeholder exclusively with create_new.
        let _ = fs::remove_file(path);
    }
    if fs::rename(src, &fallback).is_ok() { (fallback, false) }
    else { (src.to_owned(), false) }
}

#[cfg(test)]
#[path = "video_checks.rs"]
pub(crate) mod video_checks;
