//! Contract tests shared by the old overlay and the extracted editor logic.
use super::*;
use std::{hint::black_box, time::Instant};

const HANDLES: [AnnotResizeHandle; 7] = {
    use AnnotResizeHandle::*;
    [TopLeft, BottomLeft, BottomRight, Left, Right, Top, Bottom]
};

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

#[test]
fn resize_contract() {
    let start = rect(20, 30, 120, 90);
    // Expected sides for dx=7, dy=-6; top-right is the delete badge.
    let expected = [
        rect(27, 24, 120, 90),
        rect(27, 30, 120, 84),
        rect(20, 30, 127, 84),
        rect(27, 30, 120, 90),
        rect(20, 30, 127, 90),
        rect(20, 24, 120, 90),
        rect(20, 30, 120, 84),
    ];
    for (handle, want) in HANDLES.into_iter().zip(expected) {
        assert_eq!(
            apply_annot_rect_resize(start, handle, 7, -6, 16, 12, 200, 150),
            want
        );
        for dx in [-500, 0, 500] {
            for dy in [-500, 0, 500] {
                let out = apply_annot_rect_resize(start, handle, dx, dy, 16, 12, 200, 150);
                assert!(out.left >= 4 && out.top >= 4 && out.right <= 196 && out.bottom <= 146);
                assert!(out.right - out.left >= 16 && out.bottom - out.top >= 12);
            }
        }
    }
    // Preserve the existing minimum even when it cannot fit inside the viewport.
    assert_eq!(
        apply_annot_rect_resize(
            rect(4, 4, 7, 7),
            AnnotResizeHandle::BottomRight,
            -9,
            -9,
            16,
            12,
            10,
            10
        ),
        rect(4, 4, 20, 16)
    );
}

fn item(i: i32) -> AnnotationItem {
    let x = 30 + i % 5 * 150;
    let y = 30 + i / 5 * 110;
    AnnotationItem::HighlightBox {
        rect_local: rect(x, y, x + 110, y + 64),
        shape: HighlightShape::RoundedRect,
        rgb: i as u32,
        thick: crate::annotations::DEFAULT_THICK,
    }
}

fn change(s: &mut OverlaySession, i: i32) {
    let before = std::mem::replace(&mut s.annotations, vec![item(i)]);
    s.push_undo_snapshot(before);
}

#[test]
fn annotation_actions_roundtrip() {
    exercise_overlay_with(1, |s| {
        use PostBarBtnId::{RedoAnnotation as Redo, UndoAnnotation as Undo};
        let pixels = |s: &OverlaySession| s.extract_final_selection_bgra().unwrap().2;
        let empty = pixels(s);
        change(s, 0);
        let marked = pixels(s);
        assert_ne!(empty, marked);
        s.selected_annot_idx = Some(0);
        s.execute_post_action(Undo);
        assert!(s.selected_annot_idx.is_none());
        assert_eq!(empty, pixels(s));
        s.push_undo_snapshot(s.annotations.clone());
        s.execute_post_action(Redo);
        assert_eq!(marked, pixels(s));
        s.execute_post_action(Undo);
        change(s, 1);
        s.execute_post_action(Redo);
        assert!(s.annotations == [item(1)]);
        s.clear_all_annotations();
        for i in 0..66 {
            change(s, i);
        }
        for _ in 0..65 {
            s.execute_post_action(Undo);
        }
        assert!(s.annotations == [item(1)]);
        s.clear_all_annotations();
        s.execute_post_action(Redo);
        assert!(s.annotations.is_empty());
    });
}

fn sample(name: &str, batch: usize, mut run: impl FnMut(usize)) {
    let mut ns = Vec::new();
    for i in 0..105 {
        let start = Instant::now();
        for j in 0..batch {
            run(i * batch + j);
        }
        if i >= 5 {
            ns.push(start.elapsed().as_nanos() / batch as u128);
        }
    }
    ns.sort_unstable();
    eprintln!("CORE {name} ns p50={} p95={}", ns[49], ns[94]);
}

#[test]
#[ignore = "release benchmark using synthetic frames only"]
fn core_bench() {
    sample("resize", 20000, |i| {
        black_box(apply_annot_rect_resize(
            black_box(rect(20, 30, 120, 90)),
            HANDLES[i % 7],
            (i % 200) as i32 - 100,
            17,
            16,
            12,
            200,
            150,
        ));
    });
    exercise_overlay_with(1, |s| {
        sample("history", 100, |i| {
            change(s, i as i32);
            s.execute_post_action(PostBarBtnId::UndoAnnotation);
            s.execute_post_action(PostBarBtnId::RedoAnnotation);
            black_box(&s.annotations);
        });
        s.clear_all_annotations();
    });
    for (w, h) in [(1920, 1080), (3840, 2160)] {
        let mut pixels = vec![0u8; (w * h * 4) as usize];
        for scale in [1.0, 1.5] {
            for n in [1, 20] {
                let mut objects: Vec<_> = (0..n).map(item).collect();
                let mut cache = AnnotationRenderCache::new();
                sample(&format!("{h}p-{scale}x-{n}"), 1, |i| {
                    if let AnnotationItem::HighlightBox { rect_local, .. } = &mut objects[0] {
                        *rect_local = apply_annot_rect_resize(
                            rect(30, 30, 140, 94),
                            AnnotResizeHandle::BottomRight,
                            (i % 31) as i32,
                            4,
                            16,
                            12,
                            w,
                            h,
                        );
                    }
                    pixels.fill(255);
                    render_annotations_cached_onto_bgra(
                        &mut cache,
                        &mut pixels,
                        w,
                        h,
                        rect(0, 0, w, h),
                        &objects,
                        0,
                        0,
                        scale,
                        Some(0),
                        None,
                    );
                    black_box(&pixels);
                });
                let hash = pixels
                    .iter()
                    .fold(0u64, |acc, b| acc.wrapping_mul(31).wrapping_add(*b as u64));
                eprintln!("PIX {h} {scale} {n} {hash:x}");
            }
        }
    }
}

// C3: drive the real click/drag paths on the hidden overlay. Never start a recorder.
fn select_video(s: &mut OverlaySession, kind: Option<SnapLayerKind>, id: isize) {
    s.video_mode = true;
    s.vx = -1920;
    s.vy = -200;
    s.hover_hwnd = id;
    s.hover_rect_local = s.selection_local;
    s.hover_snap_meta = kind.map(|k| (k, 1.5, 0.));
    s.phase = if kind.is_some() {
        OverlayPhase::PendingPress
    } else {
        OverlayPhase::DraggingRect
    };
    s.on_lbutton_up(POINT { x: 100, y: 100 });
}

#[test]
fn video_handoff_distinguishes_identical_bounds() {
    use crate::capture_target::SelectionTarget;
    for (kind, id) in [
        (Some(SnapLayerKind::WindowFrame), 123),
        (Some(SnapLayerKind::WindowFrame), 0),
        (Some(SnapLayerKind::ClientArea), 123),
        (Some(SnapLayerKind::ChildRegion), 123),
        (Some(SnapLayerKind::MonitorFull), 0),
        (None, 123),
    ] {
        let request = exercise_overlay_with(1, |s| {
            select_video(s, kind, id);
            s.hover_hwnd = 456;
            if !s.closing {
                s.execute_default_confirm();
            }
        })
        .unwrap();
        let window = kind == Some(SnapLayerKind::WindowFrame) && id != 0;
        match request.target {
            SelectionTarget::Window(key) => {
                assert!(window);
                assert_eq!(key.hwnd().0 as isize, id);
            }
            SelectionTarget::Region => assert!(!window),
        }
        assert_eq!(request.bounds(), rect(-1912, -192, -1592, -12));
    }
}

#[test]
fn video_adjustment_drops_window_and_cancel_emits_no_request() {
    use crate::capture_target::SelectionTarget;
    let request = exercise_overlay_with(1, |s| {
        select_video(s, Some(SnapLayerKind::WindowFrame), 123);
        s.selection_local = Some(rect(9, 8, 329, 188));
        s.phase = OverlayPhase::MovingOrResizing(ResizeHandle::Right);
        s.on_lbutton_up(POINT { x: 329, y: 100 });
        assert!(s.selected_window_snap.is_none());
        s.execute_default_confirm();
    })
    .unwrap();
    assert_eq!(request.target, SelectionTarget::Region);
    assert_eq!(request.bounds(), rect(-1911, -192, -1591, -12));
    let cancelled = exercise_overlay_with(1, |s| {
        s.video_mode = true;
        s.execute_post_action(PostBarBtnId::Cancel);
    });
    assert!(cancelled.is_none());
}

// Marks: drive the same mouse, wheel and text paths as a real session.
fn pt(x: i32, y: i32) -> POINT {
    POINT { x, y }
}

fn hide_bars(s: &mut OverlaySession) {
    s.post_bar_rect = RECT::default();
    s.annot_subbar_rect = RECT::default();
}

fn with_editor(check: impl Fn(&mut OverlaySession)) {
    exercise_overlay_with(1, |s| {
        s.post_theme = PostCaptureTheme::Win11Fluent;
        // Keep the toolbar away from the points used below.
        hide_bars(s);
        check(s);
        s.clear_all_annotations();
    });
}

fn use_tool(s: &mut OverlaySession, tool: AnnotationTool) {
    s.execute_post_action(PostBarBtnId::Tool(tool));
    assert_eq!(s.annot_tool, tool);
    hide_bars(s);
}

fn drag(s: &mut OverlaySession, from: POINT, to: POINT) {
    s.on_lbutton_down(from);
    s.on_mouse_move(to);
    s.on_lbutton_up(to);
    hide_bars(s);
}

fn type_text(s: &mut OverlaySession, text: &str) {
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        SetWindowTextW(s.text_edit_hwnd, PCWSTR(wide.as_ptr())).unwrap();
    }
    s.pull_text_from_edit_hwnd();
}

#[test]
fn arrow_and_line_are_drawn_moved_and_undone() {
    with_editor(|s| {
        let clean = s.extract_final_selection_bgra().unwrap().2;
        for (tool, is_arrow) in [(AnnotationTool::Arrow, true), (AnnotationTool::Line, false)] {
            use_tool(s, tool);
            drag(s, pt(60, 60), pt(200, 120));
            let AnnotationItem::Line { from, to, arrow, .. } = s.annotations[0].clone() else {
                panic!("expected a line");
            };
            assert_eq!((from, to, arrow), (pt(60, 60), pt(200, 120), is_arrow));
            assert_ne!(clean, s.extract_final_selection_bgra().unwrap().2);
            // Drag the shaft, then only the tip.
            drag(s, pt(130, 90), pt(140, 100));
            assert!(matches!(s.annotations[0], AnnotationItem::Line { from, to, .. }
                if from == pt(70, 70) && to == pt(210, 130)));
            drag(s, pt(210, 130), pt(220, 90));
            assert!(matches!(s.annotations[0], AnnotationItem::Line { from, to, .. }
                if from == pt(70, 70) && to == pt(220, 90)));
            for _ in 0..3 {
                s.execute_post_action(PostBarBtnId::UndoAnnotation);
            }
            assert!(s.annotations.is_empty());
        }
        // A click without a drag leaves nothing behind.
        use_tool(s, AnnotationTool::Arrow);
        drag(s, pt(60, 60), pt(61, 61));
        assert!(s.annotations.is_empty());
        assert_eq!(s.phase, OverlayPhase::AdjustingSelection);
    });
}

#[test]
fn numbers_count_up_and_follow_undo() {
    with_editor(|s| {
        use_tool(s, AnnotationTool::Number);
        let numbers = |s: &OverlaySession| -> Vec<u32> {
            let n = s.annotations.iter();
            n.filter_map(|it| match it {
                AnnotationItem::Number { n, .. } => Some(*n),
                _ => None,
            })
            .collect()
        };
        for x in [60, 140, 220] {
            drag(s, pt(x, 90), pt(x, 90));
        }
        assert_eq!(numbers(s), [1, 2, 3]);
        s.execute_post_action(PostBarBtnId::UndoAnnotation);
        hide_bars(s);
        drag(s, pt(280, 90), pt(280, 90));
        assert_eq!(numbers(s), [1, 2, 3]);
        // Outside the captured area it would be cropped away, so nothing is placed.
        drag(s, pt(500, 300), pt(500, 300));
        assert_eq!(numbers(s).len(), 3);
        assert!(s.selection_local.is_some());
    });
}

#[test]
fn plain_text_is_typed_kept_and_dropped_when_blank() {
    with_editor(|s| {
        use_tool(s, AnnotationTool::Text);
        let clean = s.extract_final_selection_bgra().unwrap().2;
        s.on_lbutton_down(pt(40, 80));
        s.on_lbutton_up(pt(40, 80));
        assert_eq!(s.editing_annot_idx, Some(0));
        type_text(s, "Sửa địa chỉ này");
        // Color can change while typing, without closing the editor.
        s.handle_annot_sub_click(AnnotSubAction::SelectHighlightColor(0x10B981));
        assert_eq!(s.editing_annot_idx, Some(0));
        hide_bars(s);
        // The click outside only ends the typing.
        s.on_lbutton_down(pt(300, 160));
        s.on_lbutton_up(pt(300, 160));
        assert_eq!(s.annotations.len(), 1);
        assert!(s.editing_annot_idx.is_none());
        assert_eq!(s.annotations[0].note_text(), Some("Sửa địa chỉ này"));
        assert_eq!(s.annotations[0].rgb(), Some(0x10B981));
        assert_ne!(clean, s.extract_final_selection_bgra().unwrap().2);
        // An empty one disappears and leaves no undo step.
        let steps = s.history.undo_count();
        hide_bars(s);
        s.on_lbutton_down(pt(60, 150));
        s.on_lbutton_up(pt(60, 150));
        assert_eq!(s.annotations.len(), 2);
        s.commit_active_thinking_edit();
        assert_eq!(s.annotations.len(), 1);
        assert_eq!(s.history.undo_count(), steps);
        // Ctrl+Z on an empty one cancels it without touching earlier marks.
        hide_bars(s);
        s.on_lbutton_down(pt(60, 150));
        s.on_lbutton_up(pt(60, 150));
        s.execute_post_action(PostBarBtnId::UndoAnnotation);
        assert_eq!(s.annotations.len(), 1);
        s.execute_post_action(PostBarBtnId::UndoAnnotation);
        assert!(s.annotations.is_empty());
    });
}

#[test]
fn long_text_stays_inside_the_capture() {
    with_editor(|s| {
        use_tool(s, AnnotationTool::Text);
        s.on_lbutton_down(pt(290, 80));
        s.on_lbutton_up(pt(290, 80));
        type_text(s, "Đoạn chữ dài");
        let AnnotationItem::Text { rect_local, .. } = s.annotations[0] else {
            panic!("expected text");
        };
        let sel = s.selection_local.unwrap();
        assert!(rect_local.left >= sel.left);
        assert!(rect_local.right <= sel.right || rect_local.left == sel.left);
    });
}

#[test]
fn wheel_resizes_the_mark_and_undoes_as_one_step() {
    with_editor(|s| {
        use_tool(s, AnnotationTool::Marker);
        assert_eq!(s.tool_rgb(AnnotationTool::Marker), MARKER_YELLOW);
        // No mark selected: the wheel sets the size of the next stroke.
        let base = s.tool_sizes.get(AnnotationTool::Marker);
        s.on_mouse_wheel(120);
        assert_eq!(s.tool_sizes.get(AnnotationTool::Marker), base + 2);
        drag(s, pt(60, 60), pt(200, 60));
        let steps = s.history.undo_count();
        for _ in 0..3 {
            s.on_mouse_wheel(120);
        }
        assert!(matches!(s.annotations[0], AnnotationItem::FreehandStroke { thick, marker: true, .. }
            if thick == base + 8));
        assert_eq!(s.history.undo_count(), steps + 1);
        s.execute_post_action(PostBarBtnId::UndoAnnotation);
        assert!(matches!(s.annotations[0], AnnotationItem::FreehandStroke { thick, .. }
            if thick == base + 2));
        // Pens keep their own size, and touchpad fractions add up to a notch.
        use_tool(s, AnnotationTool::Arrow);
        for _ in 0..4 {
            s.on_mouse_wheel(-30);
        }
        assert_eq!(s.tool_sizes.get(AnnotationTool::Arrow), 2);
        assert_eq!(s.tool_sizes.get(AnnotationTool::Marker), base + 8);
    });
}

#[test]
fn quick_second_click_places_a_mark_instead_of_finishing() {
    with_editor(|s| {
        use_tool(s, AnnotationTool::Number);
        drag(s, pt(60, 90), pt(60, 90));
        let at = |x: i32, y: i32| LPARAM(((y << 16) | x) as isize);
        unsafe {
            SendMessageW(s.hwnd, WM_LBUTTONDBLCLK, WPARAM(0), at(200, 90));
            SendMessageW(s.hwnd, WM_LBUTTONUP, WPARAM(0), at(200, 90));
        }
        assert!(!s.closing);
        assert_eq!(s.annotations.len(), 2);
    });
}

fn open_text(s: &mut OverlaySession, at: POINT) {
    use_tool(s, AnnotationTool::Text);
    s.on_lbutton_down(at);
    s.on_lbutton_up(at);
    hide_bars(s);
    assert!(s.editing_annot_idx.is_some());
}

#[test]
fn cancelling_a_drag_keeps_the_text_being_typed() {
    with_editor(|s| {
        open_text(s, pt(40, 80));
        type_text(s, "Giữ lại");
        let AnnotationItem::Text { rect_local: start, .. } = s.annotations[0] else {
            panic!("expected text");
        };
        s.on_lbutton_down(pt(start.left + 4, start.top + 8));
        s.on_mouse_move(pt(start.left + 60, start.top + 50));
        s.on_rbutton_up(pt(start.left + 60, start.top + 50));
        assert!(matches!(s.annotations[0], AnnotationItem::Text { rect_local, .. } if rect_local == start));
        s.on_lbutton_down(pt(300, 170));
        s.on_lbutton_up(pt(300, 170));
        assert_eq!(s.annotations[0].note_text(), Some("Giữ lại"));
    });
}

#[test]
fn deleting_an_empty_text_leaves_no_undo_step() {
    with_editor(|s| {
        open_text(s, pt(40, 80));
        s.delete_annotation_at(0);
        assert!(s.annotations.is_empty() && s.editing_annot_idx.is_none());
        assert_eq!(s.history.undo_count(), 0);
    });
}

#[test]
fn toolbar_undo_with_an_empty_text_only_cancels_it() {
    with_editor(|s| {
        use_tool(s, AnnotationTool::Arrow);
        drag(s, pt(60, 60), pt(200, 120));
        open_text(s, pt(40, 150));
        s.rebuild_post_bar_layout();
        let undo = s.post_buttons.iter().find(|b| b.id == PostBarBtnId::UndoAnnotation).unwrap().rect;
        s.on_lbutton_down(pt((undo.left + undo.right) / 2, (undo.top + undo.bottom) / 2));
        assert_eq!(s.annotations.len(), 1);
        assert_eq!(s.annotations[0].tool(), AnnotationTool::Arrow);
    });
}

#[test]
fn undo_is_ignored_while_the_mouse_is_drawing() {
    with_editor(|s| {
        use_tool(s, AnnotationTool::Number);
        drag(s, pt(60, 90), pt(60, 90));
        drag(s, pt(120, 90), pt(120, 90));
        use_tool(s, AnnotationTool::Arrow);
        s.on_lbutton_down(pt(180, 60));
        s.on_mouse_move(pt(280, 120));
        s.execute_post_action(PostBarBtnId::UndoAnnotation);
        s.on_lbutton_up(pt(280, 120));
        assert_eq!(s.annotations.len(), 3);
        assert_eq!(s.history.undo_count(), 3);
    });
}

#[test]
fn a_pasted_paragraph_wraps_to_the_capture() {
    with_editor(|s| {
        open_text(s, pt(40, 40));
        let long = "Đoạn văn dài dán vào ảnh ".repeat(40);
        type_text(s, long.trim_end());
        let sel = s.selection_local.unwrap();
        let AnnotationItem::Text { rect_local, .. } = s.annotations[0] else {
            panic!("expected text");
        };
        assert!(rect_local.right - rect_local.left <= sel.right - sel.left);
        // The typing caret must treat it as one line, as the image does.
        unsafe {
            SendMessageW(s.text_edit_hwnd, EM_SETSEL_MSG, WPARAM(400), LPARAM(400));
            SendMessageW(s.text_edit_hwnd, WM_KEYDOWN, WPARAM(0x24), LPARAM(0));
        }
        assert_eq!(s.edit_sel_range.0, 0);
    });
}

#[test]
fn ok_button_replaces_copy_in_every_theme() {
    with_editor(|s| {
        for theme in [
            PostCaptureTheme::Win11Fluent,
            PostCaptureTheme::MacOs,
            PostCaptureTheme::LinuxGnome,
            PostCaptureTheme::HuaweiHarmony,
        ] {
            s.post_theme = theme;
            s.annot_tool = AnnotationTool::HighlightShape;
            s.rebuild_post_bar_layout();
            assert!(s.post_buttons.iter().all(|b| b.glyph != "\u{E8C8}"), "{theme:?}");
            let ok = s.post_buttons.iter().find(|b| b.id == PostBarBtnId::CopyOnly).unwrap();
            assert_eq!(ok.glyph, "\u{E73E}", "{theme:?}");
            // Round-icon themes have no room for a label.
            if matches!(theme, PostCaptureTheme::Win11Fluent | PostCaptureTheme::MacOs) {
                assert_eq!(ok.text, "OK", "{theme:?}");
            }
        }
    });
}

#[test]
fn ok_button_is_painted_green() {
    with_editor(|s| {
        for theme in [PostCaptureTheme::Win11Fluent, PostCaptureTheme::MacOs] {
            s.post_theme = theme;
            s.rebuild_post_bar_layout();
            // The bar is sized for the real monitor; slide it so OK is inside the test window.
            let is_ok = |b: &&PostBarBtnBox| b.id == PostBarBtnId::CopyOnly;
            let dx = s.post_buttons.iter().find(is_ok).unwrap().rect.left - 200;
            for b in &mut s.post_buttons {
                b.rect.left -= dx;
                b.rect.right -= dx;
            }
            s.post_bar_rect.left -= dx;
            s.post_bar_rect.right -= dx;
            let ok = s.post_buttons.iter().find(is_ok).unwrap().rect;
            let (w, h) = (s.vw, s.vh);
            assert!(ok.right < w, "{theme:?} {ok:?}");
            let at = ((ok.top + 3) * w + (ok.left + ok.right) / 2) as usize * 4;
            unsafe {
                let screen = GetDC(HWND::default());
                let dc = CreateCompatibleDC(screen);
                let out = DibBuffer::new(screen, w, h).unwrap();
                let old = SelectObject(dc, out.hbitmap);
                s.paint(dc, rect(0, 0, w, h));
                let _ = windows::Win32::Graphics::Gdi::GdiFlush();
                let px: Vec<i32> = out.as_slice()[at..at + 3].iter().map(|v| *v as i32).collect();
                assert!(px[1] > px[0] + 40 && px[1] > px[2] + 60, "{theme:?} {px:?}");
                SelectObject(dc, old);
                let _ = DeleteDC(dc);
                let _ = ReleaseDC(HWND::default(), screen);
            }
        }
    });
}

#[test]
fn color_and_size_row_sits_centered_under_the_note_tools() {
    with_editor(|s| {
        for tool in [AnnotationTool::HighlightShape, AnnotationTool::Marker, AnnotationTool::Text] {
            s.annot_tool = tool;
            s.rebuild_post_bar_layout();
            let find = |id| s.post_buttons.iter().find(|b| b.id == id).unwrap().rect;
            let (row, bar) = (s.annot_subbar_rect, s.post_bar_rect);
            assert!(row.top >= bar.bottom, "{tool:?} row {row:?} bar {bar:?}");
            let tools_mid = (find(PostBarBtnId::ToggleEditor).left + s.post_divider_x) / 2;
            assert!(((row.left + row.right) / 2 - tools_mid).abs() <= 1, "{tool:?}");
            assert!(s.post_divider_x < find(PostBarBtnId::UndoAnnotation).left);
            // The group line falls between the last stroke tool and the first text tool.
            let line = s.post_group_divider_x;
            assert!(line > find(PostBarBtnId::Tool(AnnotationTool::Marker)).right);
            assert!(line < find(PostBarBtnId::Tool(AnnotationTool::Text)).left);
            let actions: Vec<_> = s.annot_sub_buttons.iter().map(|b| b.action).collect();
            for rgb in HIGHLIGHT_COLOR_PRESETS {
                assert!(actions.contains(&AnnotSubAction::SelectHighlightColor(rgb)));
            }
            let sizes = actions.iter().filter(|a| matches!(a, AnnotSubAction::SelectSize(_)));
            assert_eq!(sizes.count(), 4, "{tool:?}");
            for b in &s.annot_sub_buttons {
                assert!(b.rect.left >= row.left && b.rect.right <= row.right, "{:?}", b.action);
            }
            let (label, value) = s.annot_size_label.unwrap();
            assert!(label.right <= row.right);
            assert_eq!(value, s.tool_sizes.get(tool));
        }
        // Speech balloons have their own styles and no size.
        s.annot_tool = AnnotationTool::ThinkingCloud;
        s.rebuild_post_bar_layout();
        assert_eq!(s.annot_sub_buttons.len(), THINKING_CLOUD_STYLES.len());
        assert!(s.annot_size_label.is_none());
    });
}

#[test]
fn bar_leaves_room_for_the_row_near_screen_edges() {
    with_editor(|s| {
        s.post_bar_scale = 1.0;
        s.config.post_bar_anchor = None;
        let mon = rect(0, 0, 1920, 1080);
        let (w, h, margin, row) = (1000, 34, 10, 38);
        let mut top = |sel: RECT| s.place_post_bar_near_selection(&sel, &mon, w, h, margin).1;
        // Room below: right under the selection.
        assert_eq!(top(rect(400, 200, 1500, 700)), 710);
        // Near the bottom edge: bar and row both fit above the selection.
        let above = top(rect(400, 300, 1500, 1040));
        assert!(above + h + row <= 300 && above >= margin, "{above}");
        // Whole screen selected: both stay on screen.
        let inside = top(rect(0, 0, 1920, 1080));
        assert!(inside + h + row <= 1080 && inside >= margin, "{inside}");
    });
}

#[test]
fn size_buttons_change_the_selected_mark_and_open_text() {
    with_editor(|s| {
        use_tool(s, AnnotationTool::Arrow);
        drag(s, pt(60, 60), pt(200, 120));
        s.rebuild_post_bar_layout();
        // Press the real button, not only its action.
        let b = s.annot_sub_buttons.iter().find(|b| b.action == AnnotSubAction::SelectSize(6));
        let rc = b.unwrap().rect;
        s.on_lbutton_down(pt((rc.left + rc.right) / 2, (rc.top + rc.bottom) / 2));
        assert_eq!(s.annotations[0].size(), Some(6));
        assert_eq!(s.tool_sizes.get(AnnotationTool::Arrow), 6);
        assert_eq!(s.annot_size_label.unwrap().1, 6);
        s.execute_post_action(PostBarBtnId::UndoAnnotation);
        assert_eq!(s.annotations[0].size(), Some(3));

        open_text(s, pt(40, 150));
        type_text(s, "Chữ to");
        let idx = s.editing_annot_idx.unwrap();
        s.handle_annot_sub_click(AnnotSubAction::SelectSize(32));
        assert_eq!(s.editing_annot_idx, Some(idx), "typing was interrupted");
        assert_eq!(s.annotations[idx].size(), Some(32));
        assert_eq!(s.annotations[idx].note_text(), Some("Chữ to"));
    });
}

use windows::Win32::UI::WindowsAndMessaging::{GetParent, IsWindow, PostMessageW, WM_CLOSE};

/// Tick like the real timer until `done`, so the test does not depend on thread timing.
fn poll_until(s: &mut OverlaySession, what: &str, done: impl Fn(&OverlaySession) -> bool) {
    for _ in 0..400 {
        s.poll_note_input();
        if done(s) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("timed out: {what}");
}

fn post_keys(edit: HWND, keys: &str) {
    for unit in keys.encode_utf16() {
        unsafe { PostMessageW(edit, WM_CHAR, WPARAM(unit as usize), LPARAM(1)).unwrap() };
    }
}

fn press(edit: HWND, vk: u16) {
    unsafe { PostMessageW(edit, WM_KEYDOWN, WPARAM(vk as usize), LPARAM(1)).unwrap() };
}

#[test]
fn notes_can_be_typed_in_the_normal_rights_window() {
    with_editor(|s| {
        s.note_input = Some(crate::note_input::checks::in_thread(s.hwnd));
        let open = |s: &OverlaySession| s.note_input.as_ref().is_some_and(|l| l.is_open());
        open_text(s, pt(40, 80));
        poll_until(s, "window opens", open);
        let edit = s.editor();
        assert_ne!(edit, s.text_edit_hwnd);
        // The way UniKey types Telex "nois": letters, backspaces, then the accented tail.
        post_keys(edit, "noi\u{8}\u{8}ói chung là");
        poll_until(s, "text arrives", |s| s.annotations[0].note_text() == Some("nói chung là"));
        press(edit, VK_RETURN.0);
        // A key right after Enter must not reach the finished note.
        post_keys(edit, "x");
        poll_until(s, "Enter ends typing", |s| s.editing_annot_idx.is_none());
        assert_eq!(s.annotations[0].note_text(), Some("nói chung là"));
        assert!(!open(s));

        // A balloon reuses the same window and starts from its own text.
        hide_bars(s);
        s.annotations.push(AnnotationItem::ThinkingCloud {
            body_local: rect(60, 100, 240, 150), tail_local: pt(50, 170), style_idx: 0, text: "cũ".into(),
        });
        s.start_editing_thinking_cloud(1, false);
        poll_until(s, "window reopens", open);
        post_keys(s.editor(), " và mới");
        poll_until(s, "balloon text", |s| s.annotations[1].note_text() == Some("cũ và mới"));
        s.commit_active_thinking_edit();
        assert_eq!(s.annotations[0].note_text(), Some("nói chung là"));
    });
}

#[test]
fn typing_goes_on_when_the_normal_rights_window_dies() {
    with_editor(|s| {
        s.note_input = Some(crate::note_input::checks::in_thread(s.hwnd));
        open_text(s, pt(40, 80));
        poll_until(s, "window opens", |s| s.note_input.as_ref().is_some_and(|l| l.is_open()));
        post_keys(s.editor(), "giữ");
        poll_until(s, "text arrives", |s| s.annotations[0].note_text() == Some("giữ"));
        unsafe { PostMessageW(GetParent(s.editor()).unwrap(), WM_CLOSE, WPARAM(0), LPARAM(0)).unwrap() };
        poll_until(s, "fallback", |s| s.note_input.is_none());
        assert_eq!(s.editor(), s.text_edit_hwnd);
        assert!(s.editing_annot_idx.is_some());
        assert_eq!(s.edit_sel_range, ("giữ".len(), "giữ".len()), "caret jumped");
        unsafe { SendMessageW(s.text_edit_hwnd, WM_CHAR, WPARAM('!' as usize), LPARAM(1)) };
        assert_eq!(s.annotations[0].note_text(), Some("giữ!"));
    });
}

#[test]
fn a_typing_window_lost_between_notes_does_not_block_the_next_one() {
    with_editor(|s| {
        s.note_input = Some(crate::note_input::checks::in_thread(s.hwnd));
        open_text(s, pt(40, 60));
        poll_until(s, "window opens", |s| s.note_input.as_ref().is_some_and(|l| l.is_open()));
        let edit = s.editor();
        post_keys(edit, "một");
        poll_until(s, "text arrives", |s| s.annotations[0].note_text() == Some("một"));
        s.commit_active_thinking_edit();
        unsafe {
            PostMessageW(GetParent(edit).unwrap(), WM_CLOSE, WPARAM(0), LPARAM(0)).unwrap();
            while IsWindow(edit).as_bool() {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
        hide_bars(s);
        open_text(s, pt(40, 150));
        assert!(s.note_input.is_none() && s.note_input_failures == 1);
        type_text(s, "hai");
        assert_eq!(s.annotations[1].note_text(), Some("hai"));
    });
}

#[test]
fn every_theme_offers_the_new_tools() {
    with_editor(|s| {
        for theme in [
            PostCaptureTheme::Win11Fluent,
            PostCaptureTheme::MacOs,
            PostCaptureTheme::LinuxGnome,
            PostCaptureTheme::HuaweiHarmony,
        ] {
            s.post_theme = theme;
            s.annot_tool = AnnotationTool::HighlightShape;
            s.rebuild_post_bar_layout();
            for tool in AnnotationTool::MARKS {
                let on_bar = s.post_buttons.iter().any(|b| b.id == PostBarBtnId::Tool(tool));
                let on_sub = s
                    .annot_sub_buttons
                    .iter()
                    .any(|b| b.action == AnnotSubAction::SelectTool(tool));
                assert!(on_bar || on_sub, "{theme:?} lacks {tool:?}");
            }
        }
    });
}

/// Contact sheet for a human look: set SS_SHEET to a PNG path outside the repo.
#[test]
#[ignore = "writes a preview image"]
fn marks_contact_sheet() {
    let Ok(path) = std::env::var("SS_SHEET") else {
        return;
    };
    with_editor(|s| {
        let (w, h) = (s.vw, s.vh);
        s.selection_local = Some(rect(8, 8, w - 8, h - 70));
        for (i, px) in s.full_dib.as_mut_slice().chunks_exact_mut(4).enumerate() {
            let x = i as i32 % w;
            let v = if x < w / 2 { 250 } else { 32 };
            px.copy_from_slice(&[v, v, v, 255]);
        }
        let (full, dim) = (s.full_dib.as_slice().to_vec(), s.dim_dib.as_mut_slice());
        dim.copy_from_slice(&full);
        s.post_bar_scale = 1.0;
        for ox in [0, w / 2] {
            let line = |a: POINT, b: POINT, arrow, rgb, thick| AnnotationItem::Line {
                from: pt(a.x + ox, a.y), to: pt(b.x + ox, b.y), arrow, rgb, thick,
            };
            let mut text = AnnotationItem::Text {
                rect_local: rect(24 + ox, 150, 0, 0), text: "Sai địa chỉ".into(), rgb: 0xEF4444, size: 26, wrap: 0,
            };
            text.refit_text(1.0);
            s.annotations.extend([
                line(pt(24, 40), pt(120, 24), true, 0xEF4444, 3),
                line(pt(24, 80), pt(130, 60), true, 0x0078D4, 7),
                line(pt(150, 30), pt(290, 60), false, 0x10B981, 3),
                AnnotationItem::FreehandStroke {
                    pts_local: vec![pt(24 + ox, 130), pt(200 + ox, 130)],
                    rgb: MARKER_YELLOW, thick: 16, marker: true,
                },
                text,
            ]);
            for (k, n) in [1, 2, 12].into_iter().enumerate() {
                s.annotations.push(AnnotationItem::Number {
                    center: pt(180 + ox + k as i32 * 40, 90), n,
                    rgb: HIGHLIGHT_COLOR_PRESETS[k * 2], size: 28,
                });
            }
        }
        s.annot_tool = AnnotationTool::Arrow;
        s.selected_annot_idx = Some(1);
        s.phase = OverlayPhase::AdjustingSelection;
        s.restart_guide();
        s.rebuild_post_bar_layout();
        unsafe {
            let screen = GetDC(HWND::default());
            let dc = CreateCompatibleDC(screen);
            let out = DibBuffer::new(screen, w, h).unwrap();
            let old = SelectObject(dc, out.hbitmap);
            s.paint(dc, rect(0, 0, w, h));
            let _ = windows::Win32::Graphics::Gdi::GdiFlush();
            write_bgra_png_atomic(std::path::Path::new(&path), w as u32, h as u32, out.as_slice()).unwrap();
            SelectObject(dc, old);
            let _ = DeleteDC(dc);
            let _ = ReleaseDC(HWND::default(), screen);
        }
        s.selection_local = Some(rect(8, 8, 328, 188));
    });
}
