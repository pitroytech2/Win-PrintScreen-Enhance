use super::*;

/// Title bar and borders at 100%.
const FRAME: i32 = 31;

fn height(screen: i32, scale: f32) -> (i32, bool) {
    let taskbar = (48.0 * scale) as i32;
    window_height(screen, screen - taskbar, (FRAME as f32 * scale) as i32, scale)
}

#[test]
fn window_takes_at_most_70_percent_of_common_screens() {
    for screen in [1080, 1200, 1440, 1600, 2160] {
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
            let (h, _) = height(screen, scale);
            let floor = ((MIN_CLIENT_DIP + FRAME as f32) * scale) as i32 + 1;
            let limit = (screen as f32 * 0.70).round() as i32;
            assert!(h <= limit.max(floor), "{screen} at {scale}: {h}");
            assert!(h < screen, "{screen} at {scale}: {h}");
        }
    }
    assert_eq!(height(1080, 1.0), (756, true));
    assert_eq!(height(1080, 1.25), (756, true));
}

#[test]
fn a_window_that_already_fits_keeps_its_height() {
    // 4K at 150%, where the previous size was right.
    assert_eq!(height(2160, 1.5), (1239 + 46, false));
    assert_eq!(height(1440, 1.0), (826 + FRAME, false));
}

#[test]
fn small_screens_stay_usable_and_visible() {
    for (screen, scale) in [(768, 1.0), (720, 1.0), (1080, 2.0), (768, 1.25)] {
        let (h, compact) = height(screen, scale);
        assert!(compact);
        assert!(h <= screen - (48.0 * scale) as i32, "{screen} at {scale}: {h}");
    }
}

#[test]
fn moving_only_shifts_as_far_as_needed() {
    assert_eq!(clamp_origin(300, 756, 0, 1040), 284);
    assert_eq!(clamp_origin(100, 756, 0, 1040), 100);
    assert_eq!(clamp_origin(-50, 756, 0, 1040), 0);
    // A second screen above the main one has negative coordinates.
    assert_eq!(clamp_origin(-300, 756, -1080, 1040), -796);
}

fn hub(tab: HubTab) -> HubAppController {
    let config = AppConfig::default();
    let runtime = HubRuntimeState {
        saved_config: config.clone(),
        draft_config: config,
        app_paused: false,
        overlay_active: false,
        video_recording_active: false,
        handoff_busy: false,
        recording_slot: None,
        folder_dialog_open: false,
        update_busy: false,
        snipping_tool_available: true,
    };
    HubAppController::assemble(runtime, Default::default(), 0, (tab, String::new()), false)
}

/// Every tab in a hidden window of the given client height.
fn with_hub(tab: HubTab, client_h: i32, compact: bool, check: impl Fn(&mut HubAppController)) {
    let mut app = hub(tab);
    unsafe {
        app.hwnd = CreateWindowExW(
            Default::default(),
            windows::core::w!("STATIC"),
            None,
            windows::Win32::UI::WindowsAndMessaging::WS_POPUP,
            0,
            0,
            820,
            client_h,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        app.compact_mode = compact;
        app.rebuild_control_layout();
        check(&mut app);
        DestroyWindow(app.hwnd).unwrap();
    }
}

#[test]
fn every_tab_fits_or_scrolls_at_full_hd_heights() {
    // Client heights of Full HD at 100%, 125% and 150%, then the floor.
    for client_h in [725, 574, 473, 420] {
        for tab in HubTab::ALL {
            with_hub(tab, client_h, true, |app| {
                let fixed = || app.controls.iter().filter(|c| !c.in_scroll_pane);
                for c in fixed() {
                    let rc = c.hit_rect;
                    assert!(rc.top >= 0 && rc.bottom <= client_h, "{tab:?} {client_h} {:?}", c.id);
                }
                let nav = |c: &&HubHitControl| matches!(c.id, HubControlId::NavTab(_));
                let last_nav = fixed().filter(nav).map(|c| c.hit_rect.bottom).max().unwrap();
                let update = fixed().find(|c| c.id == HubControlId::BtnCheckUpdate).unwrap();
                assert!(last_nav <= update.hit_rect.top, "{tab:?} {client_h} sidebar overlaps");
                let view = app.content_viewport_rect;
                assert!(view.bottom - view.top >= 200, "{tab:?} {client_h} content too small");
                // Scrolled to the end, the last card must be fully visible.
                app.scroll_y = app.max_scroll_y;
                app.rebuild_control_layout();
                let end = app.section_cards.iter().map(|c| c.card_rect.bottom).max().unwrap();
                assert!(end <= app.content_viewport_rect.bottom, "{tab:?} {client_h} cut off");
            });
        }
    }
}

#[test]
fn toolbar_style_labels_are_not_cut() {
    for compact in [true, false] {
        with_hub(HubTab::Appearance, 725, compact, |app| {
            let is_card = |c: &&HubHitControl| matches!(c.id, HubControlId::SegTheme(_));
            let cards: Vec<_> = app.controls.iter().filter(is_card).map(|c| c.hit_rect).collect();
            assert_eq!(cards.len(), 4);
            // The label starts 32 px down and needs one 18 px line plus the margin.
            assert!(cards.iter().all(|r| r.bottom - r.top >= 54), "{cards:?}");
        });
    }
}

/// For a human look: set SS_HUB_SHEET to a PNG path outside the repo.
#[test]
#[ignore = "writes a preview image"]
fn hub_contact_sheet() {
    let Ok(path) = std::env::var("SS_HUB_SHEET") else {
        return;
    };
    for (n, client_h) in [725, 574].into_iter().enumerate() {
        for (k, tab) in [HubTab::Hotkeys, HubTab::Screenshot, HubTab::Appearance].into_iter().enumerate() {
            with_hub(tab, client_h, true, |app| unsafe {
                let screen = windows::Win32::Graphics::Gdi::GetDC(None);
                let dc = CreateCompatibleDC(screen);
                let bmi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: 820,
                        biHeight: -client_h,
                        biPlanes: 1,
                        biBitCount: 32,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let mut bits: *mut c_void = std::ptr::null_mut();
                let bitmap = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0).unwrap();
                let old = SelectObject(dc, bitmap);
                app.paint(dc);
                let _ = windows::Win32::Graphics::Gdi::GdiFlush();
                let pixels = std::slice::from_raw_parts_mut(bits as *mut u8, (820 * client_h * 4) as usize);
                for px in pixels.chunks_exact_mut(4) {
                    px.swap(0, 2);
                    px[3] = 255;
                }
                let file = std::fs::File::create(format!("{path}-{n}{k}.png")).unwrap();
                let mut enc = png::Encoder::new(file, 820, client_h as u32);
                enc.set_color(png::ColorType::Rgba);
                enc.write_header().unwrap().write_image_data(pixels).unwrap();
                SelectObject(dc, old);
                let _ = DeleteObject(bitmap);
                let _ = DeleteDC(dc);
                windows::Win32::Graphics::Gdi::ReleaseDC(None, screen);
            });
        }
    }
}
