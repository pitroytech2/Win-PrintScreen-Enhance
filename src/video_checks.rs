use super::*;

// Throughput of the unchanged encoder, with generated pixels only. No screen/audio reads.
#[test]
#[ignore = "Writes a synthetic MP4 under SS_VIDEO_TEST_DIR"]
fn synthetic_mp4_bench() {
    let dir = PathBuf::from(std::env::var_os("SS_VIDEO_TEST_DIR").unwrap());
    let path = dir.join(format!("synthetic-{}.mp4", std::process::id()));
    assert!(!path.exists());
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap();
        MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET).unwrap();
        let (writer, stream, audio) = create_h264_aac_sink_writer(&path, 1280, 720, true)
            .or_else(|_| create_h264_aac_sink_writer(&path, 1280, 720, false))
            .unwrap();
        let mut frame = vec![0u8; 1280 * 720 * 4];
        let silence = vec![0u8; AUDIO_SAMPLE_RATE as usize / TARGET_FPS as usize * 4];
        let start = Instant::now();
        for n in 0..90 {
            if let Some(a) = audio {
                write_mf_sample_bytes(
                    &writer,
                    a,
                    &silence,
                    n as i64 * VIDEO_FRAME_DUR_HNS,
                    VIDEO_FRAME_DUR_HNS,
                )
                .unwrap();
            }
            frame[n * 4096..(n + 1) * 4096].fill(200);
            write_mf_sample_bytes(
                &writer,
                stream,
                &frame,
                n as i64 * VIDEO_FRAME_DUR_HNS,
                VIDEO_FRAME_DUR_HNS,
            )
            .unwrap();
        }
        writer.Finalize().unwrap();
        eprintln!(
            "MP4 90 frames {} ms, {} bytes",
            start.elapsed().as_millis(),
            path.metadata().unwrap().len()
        );
        drop(writer);
        MFShutdown().unwrap();
        CoUninitialize();
    }
}

// Only called from the opt-in fixture, never accesses real audio or the desktop.
pub(crate) fn verify_window_worker(key: WindowKey) {
    use windows::Win32::UI::WindowsAndMessaging::{SW_SHOWMINNOACTIVE, SW_SHOWNOACTIVATE};
    let shared = Arc::new(SharedRecordControl {
        stop_mode: AtomicU8::new(STOP_NONE),
        paused: AtomicBool::new(false),
        source_waiting: AtomicBool::new(false),
        sys_audio_on: AtomicBool::new(false),
        mic_audio_on: AtomicBool::new(false),
        show_cursor: AtomicBool::new(false),
        elapsed_ms: AtomicU64::new(0),
    });
    let control = shared.clone();
    let worker = thread::spawn(move || {
        let mut config = AppConfig::default();
        config.record_show_cursor = false;
        config.after_video_action = crate::config::AfterVideoAction::OpenVideoTrimNow;
        let bounds = RECT {
            left: 60,
            top: 60,
            right: 380,
            bottom: 240,
        };
        run_mp4_recording_worker(bounds, Some(key), config, control)
    });
    let wait_for = |ms| {
        let start = Instant::now();
        while shared.elapsed_ms.load(Ordering::Relaxed) < ms {
            assert!(
                !worker.is_finished() && start.elapsed() < Duration::from_secs(8),
                "worker stalled at {ms}"
            );
            thread::sleep(Duration::from_millis(20));
        }
    };
    wait_for(300);
    unsafe {
        SetWindowPos(key.hwnd(), HWND_TOPMOST, 80, 100, 320, 180, SWP_NOACTIVATE).unwrap();
    }
    wait_for(650);
    unsafe {
        let _ = ShowWindow(key.hwnd(), SW_SHOWMINNOACTIVE);
    }
    thread::sleep(Duration::from_millis(180));
    let stopped = shared.elapsed_ms.load(Ordering::Relaxed);
    assert!(shared.source_waiting.load(Ordering::Relaxed));
    thread::sleep(Duration::from_millis(150));
    assert_eq!(shared.elapsed_ms.load(Ordering::Relaxed), stopped);
    unsafe {
        let _ = ShowWindow(key.hwnd(), SW_SHOWNOACTIVATE);
    }
    wait_for(stopped + 400);
    unsafe {
        PostMessageW(key.hwnd(), WM_CLOSE, WPARAM(0), LPARAM(0)).unwrap();
    }
    let result = worker.join().unwrap();
    assert!(result.err_msg.is_none(), "{:?}", result.err_msg);
    let path = result.final_mp4_path.unwrap();
    assert!(path.metadata().unwrap().len() > 1000);
    eprintln!("Follow MP4: {}", path.display());
}
