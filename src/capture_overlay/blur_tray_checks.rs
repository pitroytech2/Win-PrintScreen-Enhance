use super::*;

const LANGS: [UiLang; 2] = [UiLang::Vi, UiLang::En];
const W: i32 = 60;
const H: i32 = 40;

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

fn every_layout() -> Vec<Shown> {
    let flags = [false, true];
    let mut out = Vec::new();
    for lang in LANGS {
        for brush in flags {
            for text_blurred in flags {
                for image_blurred in flags {
                    for image in flags {
                    out.extend(flags.map(|finish| Shown {
                        lang,
                        brush,
                        image,
                        text_blurred,
                        image_blurred,
                        finish,
                    }));
                    }
                }
            }
        }
    }
    out
}

fn has(tool: &eraser::Tool, mode: BlurMode) -> bool {
    tool.item_rect(Item::Mode(mode)).is_some()
}

#[test]
fn every_button_is_clickable_and_none_overlap() {
    for shown in every_layout() {
        for scale in [1., 1.5, 2.] {
            let bar = rect(40, 10, 40 + (shown.dip() as f32 * scale) as i32, 10 + (34. * scale) as i32);
            let mut tool = eraser::Tool::default();
            tool.image_brush = shown.brush;
            tool.set_mode(match (shown.image, shown.brush) {
                (true, _) => BlurMode::Image,
                (false, true) => BlurMode::Manual,
                (false, false) => BlurMode::Auto,
            });
            tool.shown = shown;
            tool.bar = bar;
            let slots = tool.shown().slots(bar);
            for pair in slots.items.windows(2) {
                assert!(pair[0].1.right <= pair[1].1.left, "{shown:?}");
            }
            for (item, r) in &slots.items {
                assert!(r.left >= eraser::grip(bar).right - 1 && r.right <= bar.right);
                let middle = POINT {
                    x: (r.left + r.right) / 2,
                    y: (r.top + r.bottom) / 2,
                };
                assert_eq!(tool.hit(middle), Some(*item));
            }
            assert_eq!(slots.items.last().unwrap().1.right, bar.right);
        }
    }
}

#[test]
fn order_is_text_line_image_notes_ok_snipping_tool() {
    let shown = Shown {
        text_blurred: true,
        image_blurred: true,
        ..Default::default()
    };
    let slots = shown.slots(rect(0, 0, shown.dip(), 34));
    let order: Vec<Item> = slots.items.iter().map(|(i, _)| *i).collect();
    let mut want = BlurMode::ALL.map(Item::Mode).to_vec();
    want.extend([Item::Notes, Item::Ok, Item::Snip]);
    assert_eq!(order, want);
    assert!(slots.items[2].1.right <= slots.line_x && slots.line_x <= slots.items[3].1.left);
}

#[test]
fn labels_fit_their_buttons_in_both_languages() {
    unsafe {
        let dc = CreateCompatibleDC(HDC::default());
        for scale in [1., 1.25, 1.5, 2.] {
            let font = make_fluent_text_font((13. * scale) as i32, FW_NORMAL.0 as i32);
            let old = SelectObject(dc, font);
            for lang in LANGS {
                for mode in BlurMode::ALL {
                    let text = measure_text_px(dc, mode.name(lang)) as f32;
                    let need = text + (toolbar::mode_icon_dip(mode) + 5. + 12.) * scale;
                    let room = mode.width(lang) as f32 * scale;
                    assert!(need <= room, "{} at {scale}: {need} > {room}", mode.name(lang));
                }
                let notes = measure_text_px(dc, Tr(lang).seg_flow_quick_notes()) as f32;
                assert!(notes + 43. * scale <= NOTES_DIP as f32 * scale);
                for (name, dip) in [(Tr(lang).image_frame(), FRAME_DIP), (Tr(lang).image_brush(), BRUSH_DIP)] {
                    let need = measure_text_px(dc, name) as f32 + 12. * scale;
                    assert!(need <= dip as f32 * scale, "{name}");
                }
            }
            SelectObject(dc, old);
            let _ = DeleteObject(font);
        }
        let _ = DeleteDC(dc);
    }
}

#[test]
fn full_toolbar_keeps_its_size_on_full_hd() {
    for lang in LANGS {
        let shown = Shown {
            lang,
            ..Default::default()
        };
        for scale in [1., 1.25, 1.5] {
            assert_eq!(shown.fitted_scale(rect(0, 0, 1920, 1080), scale), scale, "{lang:?}");
        }
    }
}

#[test]
fn toolbar_and_hint_centre_without_the_snipping_tool_button() {
    let mon = rect(0, 0, 3840, 2160);
    let area = rect(1000, 300, 3000, 1500);
    for (text, image, mode) in [
        (false, false, BlurMode::Auto),
        (true, true, BlurMode::Unblur),
        (false, true, BlurMode::Image),
    ] {
        for hint in [true, false] {
            for hint_width in [300, 2400] {
                let mut tool = eraser::Tool::default();
                tool.shown.text_blurred = text;
                tool.shown.image_blurred = image;
                tool.set_mode(mode);
                tool.arrange(mon, area, hint_width, 1.5, hint);
                let slots = tool.shown().slots(tool.bar);
                let middle = (slots.tools.left + slots.finish.right) / 2;
                assert!((middle - 2000).abs() <= 3, "{mode:?} {hint} {middle}");
                assert!(tool.item_rect(Item::Snip).unwrap().left > slots.finish.right);
                if let Some(h) = tool.hint {
                    assert!(((h.left + h.right) / 2 - 2000).abs() <= 1);
                }
            }
        }
    }
}

#[test]
fn note_toolbar_shares_the_centre_until_it_is_dragged() {
    with_blur_step(|s| {
        let mon = rect(0, 0, 3840, 2160);
        let sel = rect(1000, 300, 3000, 1500);
        s.config.post_bar_anchor = None;
        s.post_bar_scale = 1.5;
        let (total, h) = (1500, 51);
        let main = total - (toolbar::SNIP_TAIL_DIP as f32 * 1.5) as i32;
        let (left, _) = s.place_post_bar_near_selection(&sel, &mon, total, h, 15);
        assert_eq!(left + main / 2, 2000);

        // Opened from the blur step it keeps the same centre and height on screen.
        let r = s.review.as_mut().unwrap();
        r.tool.anchor = None;
        r.tool.arrange(mon, sel, 500, 1.5, true);
        let bar = r.tool.bar;
        s.notes_from_ocr = true;
        let (left, top) = s.place_post_bar_near_selection(&sel, &mon, total, h, 15);
        assert!((left + main / 2 - 2000).abs() <= 3, "{left}");
        assert!((top + h / 2 - (bar.top + bar.bottom) / 2).abs() <= 1);

        // Dragged: it stays exactly where it was put.
        s.review.as_mut().unwrap().move_editor(700, 900, h);
        let (left, top) = s.place_post_bar_near_selection(&sel, &mon, total, h, 15);
        assert!((left - 700).abs() <= 1 && (top - 900).abs() <= 1);
    });
}

#[test]
fn snipping_tool_label_fits_its_button() {
    unsafe {
        let dc = CreateCompatibleDC(HDC::default());
        for scale in [1., 1.25, 1.5, 2.] {
            let font = make_fluent_text_font((13. * scale) as i32, FW_NORMAL.0 as i32);
            let old = SelectObject(dc, font);
            // Icon and margins as the note toolbar draws them.
            let need = measure_text_px(dc, "Snipping Tool") as f32 + 38. * scale;
            assert!(need <= SNIP_DIP as f32 * scale, "{scale}: {need}");
            SelectObject(dc, old);
            let _ = DeleteObject(font);
        }
        let _ = DeleteDC(dc);
    }
}

#[test]
fn slider_shows_only_with_a_brush_and_sets_its_size() {
    let mon = rect(0, 0, 2560, 1440);
    let mut tool = eraser::Tool::default();
    tool.arrange(mon, mon, 600, 1.5, true);
    assert!(tool.item_rect(Item::Slider).is_none());
    assert!(!tool.begin_resize(POINT { x: tool.bar.right - 300, y: tool.bar.top + 10 }));
    tool.set_mode(BlurMode::Manual);
    tool.arrange(mon, mon, 600, 1.5, true);
    let slider = tool.item_rect(Item::Slider).unwrap();
    let y = slider.top + 10;
    assert_eq!(tool.radius(1.5), 15);
    assert!(tool.begin_resize(POINT { x: slider.left + 1, y }));
    assert_eq!(tool.radius(1.5), 6);
    tool.resize(slider.right + 500);
    assert_eq!(tool.radius(1.5), 48);
    tool.cancel();
    assert_eq!((tool.mode, tool.resizing), (BlurMode::Manual, false));
}

#[test]
fn unblur_buttons_follow_their_layer_and_hand_the_tool_back() {
    let mut tool = eraser::Tool::default();
    assert!(!has(&tool, BlurMode::Unblur) && !has(&tool, BlurMode::ImageUnblur));
    tool.sync_blurred(true, false);
    assert!(has(&tool, BlurMode::Unblur) && !has(&tool, BlurMode::ImageUnblur));
    tool.set_mode(BlurMode::Manual);
    tool.set_mode(BlurMode::Unblur);
    tool.sync_blurred(true, true);
    assert_eq!(tool.mode, BlurMode::Unblur);
    tool.sync_blurred(false, true);
    assert_eq!(tool.mode, BlurMode::Manual);
    tool.set_mode(BlurMode::ImageUnblur);
    tool.sync_blurred(true, false);
    assert_eq!(tool.mode, BlurMode::Image);
}

fn stripes() -> Vec<u8> {
    (0..W * H)
        .flat_map(|i| {
            let c = (i % W % 5 * 50) as u8;
            [c, 255 - c, c, 255]
        })
        .collect()
}

fn review(frame: &[u8], words: Vec<RECT>) -> Review {
    let area = rect(0, 0, W, H);
    Review {
        area,
        source: raw_crop(frame, W as usize, area),
        pending: None,
        words,
        sweeps: vec![],
        redo: vec![],
        masked: vec![],
        image_masked: vec![],
        soft: vec![],
        drag: None,
        tool: Default::default(),
        count: 0,
        block: false,
        pixel: 0,
    }
}

fn frame_sweep(area: RECT) -> Sweep {
    let mut drag = Drag::new(POINT { x: area.left, y: area.top }, 1., true);
    drag.current = POINT { x: area.right, y: area.bottom };
    drag.preview(rect(0, 0, W, H), &[], &[]).unwrap()
}

fn part(frame: &[u8], r: RECT) -> Vec<u8> {
    raw_crop(frame, W as usize, r)
}

#[test]
fn each_unblur_tool_leaves_the_other_layer_alone() {
    let mut frame = stripes();
    let clean = frame.clone();
    let word = rect(4, 6, 24, 16);
    let photo = rect(34, 6, 56, 30);
    let mut r = review(&frame, vec![word]);
    r.commit(Sweep::normal(word));
    r.commit(frame_sweep(photo));
    r.apply(&mut frame, W as usize);
    let blurred = frame.clone();
    assert_eq!((r.blurred(), r.count), ((true, true), 2));

    // The text brush runs over everything, the picture stays blurred.
    r.tool.set_mode(BlurMode::Unblur);
    r.tool.start_brush(WM_LBUTTONUP);
    r.erase_at(POINT { x: 0, y: 11 }, 12);
    r.erase_at(POINT { x: W - 1, y: 11 }, 12);
    r.preview_erase(&mut frame, W as usize);
    let preview = frame.clone();
    assert!(r.finish_erase());
    r.apply(&mut frame, W as usize);
    assert!(frame == preview);
    assert!(part(&frame, word) == part(&clean, word));
    assert!(part(&frame, photo) == part(&blurred, photo));
    assert_eq!((r.blurred(), r.tool.mode), ((false, true), BlurMode::Auto));

    // Undo brings the blurred text and its button back.
    assert!(r.history(false));
    r.apply(&mut frame, W as usize);
    assert!(frame == blurred);
    assert_eq!(r.blurred(), (true, true));

    // The image frame covers everything, the text stays blurred.
    r.tool.set_mode(BlurMode::ImageUnblur);
    let sweep = r.unblur_image(rect(0, 0, W, H)).unwrap();
    r.commit(sweep);
    r.apply(&mut frame, W as usize);
    assert!(part(&frame, photo) == part(&clean, photo));
    assert!(part(&frame, word) == part(&blurred, word));
    assert_eq!((r.blurred(), r.tool.mode), ((true, false), BlurMode::Image));
    assert!(r.unblur_image(rect(0, 0, W, H)).is_none(), "nothing left to restore");
}

#[test]
fn overlapping_layers_come_back_one_at_a_time() {
    let mut frame = stripes();
    let word = rect(10, 8, 40, 20);
    let mut r = review(&frame, vec![word]);
    r.commit(Sweep::normal(word));
    r.apply(&mut frame, W as usize);
    let text_only = frame.clone();
    let half = rect(20, 0, W, H);
    r.commit(frame_sweep(half));
    r.apply(&mut frame, W as usize);
    assert!(frame != text_only);
    // Half of the image area, then the rest: the blurred word below never shows through.
    for area in [rect(20, 0, 30, H), half] {
        let sweep = r.unblur_image(area).unwrap();
        r.commit(sweep);
        r.apply(&mut frame, W as usize);
        assert!(part(&frame, area) == part(&text_only, area));
    }
    assert_eq!(r.blurred(), (true, false));
    // Blurring the same area again hides it again.
    r.commit(frame_sweep(half));
    r.apply(&mut frame, W as usize);
    assert!(part(&frame, half) != part(&text_only, half));
    assert_eq!(r.blurred(), (true, true));
}

#[test]
fn image_areas_reach_the_full_size_export() {
    let mut frame = stripes();
    let photo = rect(10, 10, 30, 30);
    let mut r = review(&frame, vec![]);
    r.commit(frame_sweep(photo));
    r.apply(&mut frame, W as usize);
    assert!(r.masked_regions().any(|m| m == photo));
}

#[test]
fn names_and_tooltips_are_complete_and_differ_by_language() {
    for mode in BlurMode::ALL {
        let [vi, en] = LANGS.map(|l| mode.tip(l));
        assert_ne!(vi, en);
        for (lang, tip) in LANGS.into_iter().zip([vi, en]) {
            assert!(tip.starts_with(mode.name(lang)) && tip.contains(" · "), "{tip}");
        }
    }
}

unsafe fn send(s: &mut OverlaySession, msg: u32, p: POINT) {
    let packed = ((p.y as u32) << 16) | (p.x as u32 & 0xffff);
    s.review_input(msg, WPARAM(0), LPARAM(packed as isize));
}

unsafe fn center(s: &OverlaySession, item: Item) -> POINT {
    let r = s.review.as_ref().unwrap().tool.item_rect(item).expect("button is hidden");
    POINT {
        x: (r.left + r.right) / 2,
        y: (r.top + r.bottom) / 2,
    }
}

unsafe fn click(s: &mut OverlaySession, item: Item) {
    let p = center(s, item);
    send(s, WM_MOUSEMOVE, p);
    send(s, WM_LBUTTONDOWN, p);
    send(s, WM_LBUTTONUP, p);
    place_tray(s);
}

unsafe fn drag_frame(s: &mut OverlaySession, r: RECT) {
    send(s, WM_LBUTTONDOWN, POINT { x: r.left, y: r.top });
    send(s, WM_MOUSEMOVE, POINT { x: r.right, y: r.bottom });
    send(s, WM_LBUTTONUP, POINT { x: r.right, y: r.bottom });
    place_tray(s);
}

/// Painting lays the toolbar out; keep it below the frozen picture.
fn place_tray(s: &mut OverlaySession) {
    let Some(r) = &mut s.review else { return };
    let mon = rect(0, 0, 2000, 1000);
    r.tool.anchor = Some(POINT { x: 1000, y: 800 });
    let scale = r.tool.shown().fitted_scale(mon, 1.);
    r.tool.arrange(mon, r.area, 500, scale, true);
}

/// A real blur step on a hidden overlay, past text detection.
fn with_blur_step(check: impl Fn(&mut OverlaySession)) {
    exercise_overlay_with(1, |s| unsafe {
        s.post_theme = PostCaptureTheme::Win11Fluent;
        s.instant_ocr_mode = true;
        for (i, px) in s.full_dib.as_mut_slice().chunks_exact_mut(4).enumerate() {
            px.copy_from_slice(&[(i % 7 * 30) as u8, (i % 11 * 20) as u8, 90, 255]);
        }
        let clean = s.full_dib.as_slice().to_vec();
        s.start_review();
        let started = std::time::Instant::now();
        while s.review.as_ref().unwrap().pending.is_some() {
            assert!(started.elapsed().as_secs() < 20, "text detection never finished");
            std::thread::sleep(std::time::Duration::from_millis(10));
            s.review_input(WM_TIMER, WPARAM(TIMER_OCR), LPARAM(0));
        }
        s.review.as_mut().unwrap().words.clear();
        place_tray(s);
        check(s);
        s.review = None;
        s.notes_from_ocr = false;
        s.instant_ocr_mode = false;
        s.phase = OverlayPhase::AdjustingSelection;
        s.full_dib.as_mut_slice().copy_from_slice(&clean);
    });
}

#[test]
fn image_blur_works_with_the_mouse_and_reaches_the_note_toolbar() {
    with_blur_step(|s| unsafe {
        let clean = s.full_dib.as_slice().to_vec();
        let area = rect(40, 40, 140, 120);
        click(s, Item::Mode(BlurMode::Image));
        drag_frame(s, area);
        assert!(s.full_dib.as_slice() != clean);
        assert_eq!(s.review.as_ref().unwrap().blurred(), (false, true));

        click(s, Item::Notes);
        assert!(s.notes_from_ocr);
        let ids: Vec<_> = s.post_buttons.iter().map(|b| b.id).collect();
        assert!(ids.contains(&PostBarBtnId::Blur(BlurMode::ImageUnblur)));
        assert!(!ids.contains(&PostBarBtnId::Blur(BlurMode::Unblur)));
        s.execute_post_action(PostBarBtnId::Blur(BlurMode::ImageUnblur));
        assert!(!s.notes_from_ocr);
        place_tray(s);

        drag_frame(s, rect(20, 20, 200, 150));
        assert!(s.full_dib.as_slice() == clean);
        let tool = &s.review.as_ref().unwrap().tool;
        assert_eq!(tool.mode, BlurMode::Image);
        assert!(!has(tool, BlurMode::ImageUnblur));
    });
}

#[test]
fn every_button_has_its_tooltip_and_ok_needs_a_release_on_it() {
    with_blur_step(|s| unsafe {
        for lang in LANGS {
            s.lang = lang;
            s.review.as_mut().unwrap().tool.shown.lang = lang;
            place_tray(s);
            let t = Tr(lang);
            for (item, want) in [
                (Item::Mode(BlurMode::Auto), BlurMode::Auto.tip(lang)),
                (Item::Mode(BlurMode::Manual), BlurMode::Manual.tip(lang)),
                (Item::Mode(BlurMode::Image), BlurMode::Image.tip(lang)),
                (Item::Notes, t.tip_quick_notes().into()),
                (Item::Ok, t.tip_ok_copy().into()),
            ] {
                let p = center(s, item);
                send(s, WM_MOUSEMOVE, p);
                let spec = s.tooltip_active_spec.clone().expect("no tooltip");
                assert_eq!((spec.anchor, spec.text), (TooltipAnchorId::BlurTray(Some(item)), want));
            }
            send(s, WM_MOUSEMOVE, POINT { x: 60, y: 60 });
            assert!(s.tooltip_current_anchor.is_none());
        }
        // Pressing OK and letting go elsewhere must not finish the capture.
        let ok = center(s, Item::Ok);
        send(s, WM_LBUTTONDOWN, ok);
        assert_eq!(s.review.as_ref().unwrap().tool.pressing, Some(Item::Ok));
        send(s, WM_LBUTTONUP, POINT { x: 60, y: 60 });
        assert!(s.review.as_ref().unwrap().tool.pressing.is_none() && !s.closing);
    });
}

fn paint_stroke(r: &mut Review, frame: &mut [u8], from: POINT, to: POINT, radius: i32) -> bool {
    r.prepare_image_brush();
    r.tool.start_brush(WM_LBUTTONUP);
    r.erase_at(from, radius);
    r.erase_at(to, radius);
    r.preview_erase(frame, W as usize);
    let preview = frame.to_vec();
    let changed = r.finish_erase();
    r.apply(frame, W as usize);
    assert!(frame == preview, "the preview must match the result");
    changed
}

#[test]
fn image_brush_blurs_and_restores_only_its_own_stroke() {
    for pixel in [0, 8] {
        let mut frame = stripes();
        let clean = frame.clone();
        let word = rect(4, 26, 24, 36);
        let mut r = review(&frame, vec![word]);
        r.pixel = pixel;
        r.commit(Sweep::normal(word));
        r.commit(frame_sweep(rect(40, 20, 58, 38)));
        r.apply(&mut frame, W as usize);
        let before = frame.clone();
        r.tool.image_brush = true;
        r.tool.set_mode(BlurMode::Image);
        let (a, b) = (POINT { x: 10, y: 10 }, POINT { x: 45, y: 25 });
        assert!(paint_stroke(&mut r, &mut frame, a, b, 5));
        assert_eq!((r.blurred(), r.count), ((true, true), 3));
        let painted = frame.clone();
        let at = |x: i32, y: i32| ((y * W + x) * 4) as usize;
        assert_ne!(frame[at(10, 10)..at(16, 10)], clean[at(10, 10)..at(16, 10)]);
        // Far from the stroke nothing changes, and the export covers all that did.
        let regions: Vec<_> = r.masked_regions().collect();
        for y in 0..H {
            for x in 0..W {
                if frame[at(x, y)..at(x + 1, y)] != clean[at(x, y)..at(x + 1, y)] {
                    assert!(regions.iter().any(|m| pt_in_rect(POINT { x, y }, m)), "{x},{y}");
                }
            }
        }
        assert_eq!(part(&frame, rect(0, 0, 60, 4)), part(&clean, rect(0, 0, 60, 4)));

        // Brush the same way back, wide enough to clear the stroke but not the frame.
        r.tool.set_mode(BlurMode::ImageUnblur);
        assert!(paint_stroke(&mut r, &mut frame, a, POINT { x: 30, y: 19 }, 6));
        assert_eq!(part(&frame, rect(0, 0, 25, 24)), part(&clean, rect(0, 0, 25, 24)));
        assert!(part(&frame, word) == part(&before, word));
        assert_eq!(r.blurred(), (true, true));
        // Nothing blurred there any more: no empty Undo step.
        let steps = r.sweeps.len();
        assert!(!paint_stroke(&mut r, &mut frame, a, a, 3));
        assert_eq!(r.sweeps.len(), steps);

        assert!(r.history(false));
        r.apply(&mut frame, W as usize);
        assert!(frame == painted);
        assert!(r.history(false));
        r.apply(&mut frame, W as usize);
        assert!(frame == before);
    }
}

#[test]
fn image_brush_never_weakens_a_blurred_frame_or_adds_an_empty_step() {
    for pixel in [0, 8] {
        let mut frame = stripes();
        let mut r = review(&frame, vec![]);
        r.pixel = pixel;
        let photo = rect(10, 4, 40, 36);
        r.commit(frame_sweep(photo));
        r.apply(&mut frame, W as usize);
        let framed = frame.clone();
        r.tool.image_brush = true;
        r.tool.set_mode(BlurMode::Image);
        // Fully inside the frame: nothing to add.
        let inside = POINT { x: 25, y: 20 };
        assert!(!paint_stroke(&mut r, &mut frame, inside, inside, 5));
        assert_eq!(r.sweeps.len(), 1);
        // Half outside: only the outside changes.
        assert!(paint_stroke(&mut r, &mut frame, inside, POINT { x: 50, y: 20 }, 5));
        assert!(part(&frame, photo) == part(&framed, photo));
        assert!(frame != framed);
    }
}

#[test]
fn restoring_the_same_text_twice_adds_no_empty_step() {
    let mut frame = stripes();
    let (a, b) = (rect(4, 6, 16, 16), rect(34, 6, 50, 16));
    let mut r = review(&frame, vec![a, b]);
    r.commit(Sweep::normal(rect(0, 0, W, H)));
    r.apply(&mut frame, W as usize);
    r.tool.set_mode(BlurMode::Unblur);
    let p = POINT { x: 10, y: 11 };
    for (steps, changed) in [(2, true), (2, false)] {
        r.tool.start_brush(WM_LBUTTONUP);
        r.erase_at(p, 12);
        assert_eq!(r.finish_erase(), changed);
        r.apply(&mut frame, W as usize);
        assert_eq!((r.sweeps.len(), r.blurred()), (steps, (true, false)));
    }
}

#[test]
fn right_drag_still_blurs_text_while_an_image_brush_is_selected() {
    let mut tool = eraser::Tool::default();
    tool.set_mode(BlurMode::Image);
    assert!(!tool.uses_brush());
    tool.image_brush = true;
    assert_eq!((tool.uses_brush(), tool.brush_mode()), (true, BlurMode::Image));
    tool.start_brush(WM_RBUTTONUP);
    assert_eq!(tool.brush_mode(), BlurMode::Manual);
    tool.cancel();
    tool.set_mode(BlurMode::Auto);
    assert!(!tool.uses_brush(), "the choice only applies to the image tools");
}

#[test]
fn image_brush_works_with_the_mouse() {
    with_blur_step(|s| unsafe {
        let clean = s.full_dib.as_slice().to_vec();
        click(s, Item::Mode(BlurMode::Image));
        click(s, Item::Brush);
        assert!(s.review.as_ref().unwrap().tool.item_rect(Item::Slider).is_some());
        drag_frame(s, rect(60, 60, 140, 90));
        assert!(s.full_dib.as_slice() != clean);
        click(s, Item::Mode(BlurMode::ImageUnblur));
        click(s, Item::Frame);
        drag_frame(s, rect(10, 10, 320, 180));
        assert!(s.full_dib.as_slice() == clean);
        assert_eq!(s.review.as_ref().unwrap().tool.mode, BlurMode::Image);
    });
}

#[test]
fn text_below_a_blurred_image_stays_blurred() {
    let mut frame = stripes();
    let (seen, below) = (rect(4, 6, 16, 16), rect(30, 6, 50, 16));
    let mut r = review(&frame, vec![seen, below]);
    r.commit(Sweep::normal(rect(0, 0, W, H)));
    r.apply(&mut frame, W as usize);
    let text_only = frame.clone();
    let photo = rect(26, 2, 56, 24);
    r.commit(frame_sweep(photo));
    r.apply(&mut frame, W as usize);

    // One stroke across both words; the second one is out of sight.
    r.tool.set_mode(BlurMode::Unblur);
    r.tool.start_brush(WM_LBUTTONUP);
    r.erase_at(POINT { x: 0, y: 11 }, 12);
    r.erase_at(POINT { x: W - 1, y: 11 }, 12);
    r.preview_erase(&mut frame, W as usize);
    let preview = frame.clone();
    assert!(r.finish_erase());
    r.apply(&mut frame, W as usize);
    assert!(frame == preview);
    assert_eq!(r.blurred(), (false, true), "no visible blurred text is left");

    // Clearing the image shows the word still blurred, and its button returns.
    let sweep = r.unblur_image(photo).unwrap();
    r.commit(sweep);
    r.apply(&mut frame, W as usize);
    assert!(part(&frame, below) == part(&text_only, below));
    assert_eq!(r.blurred(), (true, false));
}

#[test]
fn toolbars_never_leave_a_small_screen_or_overlap() {
    for (w, h, scale) in [(1366, 768, 1.5), (1920, 1080, 1.5), (1280, 720, 1.), (3840, 2160, 1.5)] {
        // A second screen left of the main one has negative coordinates.
        let mon = rect(-w, 0, 0, h);
        let area = rect(-w + 40, 40, -40, h - 40);
        let mut tool = eraser::Tool::default();
        tool.set_mode(BlurMode::Manual);
        tool.shown.text_blurred = true;
        tool.shown.image_blurred = true;
        tool.shown.finish = false;
        let s = tool.shown().fitted_scale(mon, scale);
        for anchor in [None, Some(POINT { x: -10, y: h - 5 }), Some(POINT { x: -w, y: 2 })] {
            tool.anchor = anchor;
            tool.arrange(mon, area, 500, s, true);
            let (nw, nh) = ((540. * scale).min(w as f32 - 16.) as i32, (44. * scale) as i32);
            let (x, y) = tool.dock(mon, nw, nh);
            let notes = rect(x, y, x + nw, y + nh);
            for r in [notes, tool.bar, tool.hint.unwrap()] {
                assert!(r.left >= mon.left && r.right <= mon.right, "{w} {anchor:?} {r:?}");
                assert!(r.top >= mon.top && r.bottom <= mon.bottom, "{w} {anchor:?} {r:?}");
            }
            let both = intersect_rect(&notes, &tool.bar);
            assert!(both.right <= both.left || both.bottom <= both.top, "{w} {anchor:?}");
        }
    }
}

#[test]
fn tooltip_follows_when_a_button_goes_away_under_the_pointer() {
    with_blur_step(|s| unsafe {
        click(s, Item::Mode(BlurMode::Image));
        drag_frame(s, rect(40, 40, 140, 120));
        let p = center(s, Item::Mode(BlurMode::ImageUnblur));
        send(s, WM_MOUSEMOVE, p);
        let anchor = |i| Some(TooltipAnchorId::BlurTray(Some(i)));
        assert_eq!(s.tooltip_current_anchor, anchor(Item::Mode(BlurMode::ImageUnblur)));
        let r = s.review.as_mut().unwrap();
        assert!(r.history(false));
        r.apply(s.full_dib.as_mut_slice(), s.vw as usize);
        // A memory DC, so painting never reaches the real screen.
        let dc = CreateCompatibleDC(HDC::default());
        s.paint_review(dc);
        let _ = DeleteDC(dc);
        let tool = &s.review.as_ref().unwrap().tool;
        let now = tool.pointer.filter(|&p| pt_in_rect(p, &tool.bar)).map(|p| tool.hit(p));
        assert_eq!(s.tooltip_current_anchor, now.map(TooltipAnchorId::BlurTray));
        s.tooltip_active_spec = None;
        s.tooltip_current_anchor = None;
    });
}

/// For a human look: set SS_TRAY_SHEET to a PNG path prefix outside the repo.
#[test]
#[ignore = "writes a preview image"]
fn blur_tray_sheet() {
    let Ok(path) = std::env::var("SS_TRAY_SHEET") else {
        return;
    };
    with_blur_step(|s| unsafe {
        let mut n = 0;
        for (lang, scale) in [(UiLang::Vi, 1.5), (UiLang::En, 1.5), (UiLang::Vi, 1.)] {
            for (mode, text, image) in [
                (BlurMode::ImageUnblur, true, true),
                (BlurMode::Unblur, true, true),
                (BlurMode::Image, false, true),
            ] {
                let (w, h) = ((1280. * scale) as i32, (110. * scale) as i32);
                let screen = windows::Win32::Graphics::Gdi::GetDC(HWND::default());
                let mut page = DibBuffer::new(screen, w, h).unwrap();
                page.as_mut_slice().fill(170);
                let page = std::mem::replace(&mut s.back_dib, page);
                let old = (s.vw, s.vh, s.active_mon_local, s.top_bar_scale);
                (s.vw, s.vh, s.active_mon_local, s.top_bar_scale) = (w, h, rect(0, 0, w, h), scale);
                s.lang = lang;
                s.guide_start = overlay_now_ms();
                let r = s.review.as_mut().unwrap();
                r.tool.shown.text_blurred = text;
                r.tool.shown.image_blurred = image;
                r.tool.image_brush = mode == BlurMode::ImageUnblur;
                r.tool.set_mode(mode);
                r.tool.anchor = Some(POINT { x: w / 2, y: (60. * scale) as i32 });
                let dc = CreateCompatibleDC(screen);
                let bitmap = SelectObject(dc, s.back_dib.hbitmap);
                s.draw_review_controls(dc);
                let r = s.review.as_mut().unwrap();
                r.tool.pointer = r.tool.item_rect(Item::Mode(mode)).map(|r| POINT {
                    x: (r.left + r.right) / 2,
                    y: (r.top + r.bottom) / 2,
                });
                s.tooltip_active_spec = s.blur_tray_tooltip().unwrap();
                s.tooltip_alpha = 1.;
                s.draw_active_tooltip_faded(dc);
                let _ = windows::Win32::Graphics::Gdi::GdiFlush();
                let file = format!("{path}-{n}.png");
                let pixels: Vec<u8> = s.back_dib.as_slice().chunks_exact(4)
                    .flat_map(|p| [p[0], p[1], p[2], 255]).collect();
                write_bgra_png_atomic(std::path::Path::new(&file), w as u32, h as u32, &pixels).unwrap();
                SelectObject(dc, bitmap);
                let _ = DeleteDC(dc);
                windows::Win32::Graphics::Gdi::ReleaseDC(HWND::default(), screen);
                s.back_dib = page;
                (s.vw, s.vh, s.active_mon_local, s.top_bar_scale) = old;
                s.review.as_mut().unwrap().tool.pointer = None;
                n += 1;
            }
        }
        s.tooltip_active_spec = None;
        s.tooltip_alpha = 0.;
    });
}

#[test]
#[ignore = "release benchmark using a synthetic 4K picture"]
fn image_blur_bench() {
    let (w, h) = (3840, 2160);
    let area = rect(0, 0, w, h);
    let mut frame: Vec<u8> = (0..w * h * 4).map(|i| (i % 251) as u8).collect();
    for (name, pixel, mask) in [
        ("smooth 400x300", 0, rect(100, 100, 500, 400)),
        ("smooth 1600x1000", 0, rect(100, 100, 1700, 1100)),
        ("tiles 1600x1000", 8, rect(100, 100, 1700, 1100)),
    ] {
        let mut r = review(&stripes(), vec![]);
        (r.area, r.source, r.pixel) = (area, frame.clone(), pixel);
        let mut sweep = Sweep::normal(mask);
        (sweep.manual, sweep.image) = (true, true);
        let mut base = Vec::new();
        let mut full = Vec::new();
        for step in 0..12 {
            let list = if step % 2 == 0 { &mut base } else { &mut full };
            r.sweeps.clear();
            if step % 2 == 1 {
                let mut copy = Sweep::normal(mask);
                (copy.manual, copy.image) = (true, true);
                r.sweeps.push(copy);
            }
            let t = std::time::Instant::now();
            r.apply(&mut frame, w as usize);
            list.push(t.elapsed().as_secs_f32() * 1000.);
        }
        base.sort_by(f32::total_cmp);
        full.sort_by(f32::total_cmp);
        eprintln!("IMAGE {name}: frame only {:.1} ms, with blur {:.1} ms", base[3], full[3]);
    }
    let mut r = review(&stripes(), vec![]);
    (r.area, r.source) = (area, frame.clone());
    let t = std::time::Instant::now();
    r.prepare_image_brush();
    eprintln!("IMAGE brush ready in {:.1} ms", t.elapsed().as_secs_f32() * 1000.);
    r.tool.image_brush = true;
    for mode in [BlurMode::Image, BlurMode::ImageUnblur] {
        r.tool.set_mode(mode);
        r.tool.start_brush(WM_LBUTTONUP);
        let mut worst = 0f32;
        for step in 0..60 {
            let t = std::time::Instant::now();
            r.erase_at(POINT { x: 200 + step * 55, y: 300 + step * 20 }, 48);
            r.preview_erase(&mut frame, w as usize);
            worst = worst.max(t.elapsed().as_secs_f32() * 1000.);
        }
        let t = std::time::Instant::now();
        assert!(r.finish_erase());
        r.apply(&mut frame, w as usize);
        let done = t.elapsed().as_secs_f32() * 1000.;
        eprintln!("IMAGE brush {mode:?}: slowest move {worst:.1} ms, release {done:.1} ms");
    }
}
