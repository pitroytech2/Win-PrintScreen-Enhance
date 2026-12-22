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
                assert_eq!(key.get(), id);
            }
            SelectionTarget::Region => assert!(!window),
        }
        assert_eq!(request.fixed_region(), rect(-1912, -192, -1592, -12));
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
    assert_eq!(request.fixed_region(), rect(-1911, -192, -1591, -12));
    let cancelled = exercise_overlay_with(1, |s| {
        s.video_mode = true;
        s.execute_post_action(PostBarBtnId::Cancel);
    });
    assert!(cancelled.is_none());
}
