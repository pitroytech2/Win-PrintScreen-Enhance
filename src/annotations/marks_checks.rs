use super::*;

fn pt(x: i32, y: i32) -> POINT {
    POINT { x, y }
}

fn arrow(from: POINT, to: POINT, thick: i32) -> AnnotationItem {
    AnnotationItem::Line {
        from,
        to,
        arrow: true,
        rgb: 0xEF4444,
        thick,
    }
}

fn render(item: &AnnotationItem, w: i32, h: i32, scale: f32) -> Vec<u8> {
    let mut buf = vec![0u8; (w * h * 4) as usize];
    let items = [item.clone()];
    render_annotations_onto_bgra(&mut buf, w, h, &items, 0, 0, scale, None, None);
    buf
}

#[test]
fn shift_snaps_to_45_degrees() {
    let o = pt(100, 100);
    assert_eq!(snap_45(o, pt(200, 108)), pt(200, 100));
    assert_eq!(snap_45(o, pt(95, 20)), pt(100, 20));
    let diagonal = snap_45(o, pt(160, 150));
    assert_eq!(diagonal.x - o.x, diagonal.y - o.y);
    assert_eq!(snap_45(o, o), o);
}

#[test]
fn wheel_steps_stay_in_range() {
    use AnnotationTool::{Arrow, Marker, Text, ThinkingCloud};
    assert_eq!(step_size(Arrow, 3, 1), Some(4));
    assert_eq!(step_size(Arrow, 1, -5), Some(1));
    assert_eq!(step_size(Text, 119, 3), Some(120));
    assert_eq!(step_size(Marker, 16, -1), Some(14));
    assert_eq!(step_size(ThinkingCloud, 3, 1), None);
    assert_eq!(step_size(AnnotationTool::None, 3, 1), None);
}

#[test]
fn arrow_is_wide_at_the_head_and_thin_at_the_tail() {
    let (w, h) = (240, 80);
    let buf = render(&arrow(pt(20, 40), pt(220, 40), 4), w, h, 1.0);
    // Count opaque pixels only: the soft shadow is translucent.
    let height = |x: i32| (0..h).filter(|y| buf[((y * w + x) * 4 + 3) as usize] > 230).count();
    let head = (190..218).map(height).max().unwrap();
    assert!(height(30) >= 1, "tail is missing");
    assert!(head >= height(30) * 4, "head {head}, tail {}", height(30));
    assert!(height(230) == 0, "ink past the tip");
}

// Everything drawn must fit the bounds used for the sprite and for repainting.
#[test]
fn bounds_contain_all_ink() {
    let (w, h) = (400, 400);
    let mut text = AnnotationItem::Text {
        rect_local: RECT { left: 120, top: 150, right: 0, bottom: 0 },
        text: "gỹ ẤỘ\nfjQ".into(),
        rgb: 0x111827,
        size: 40,
        wrap: 0,
    };
    let number = |n, size| AnnotationItem::Number { center: pt(200, 200), n, rgb: 0xFACC15, size };
    for scale in [1.0, 1.5, 2.0] {
        text.refit_text(scale);
        for item in [
            arrow(pt(120, 260), pt(260, 130), 1),
            arrow(pt(260, 130), pt(120, 260), 12),
            arrow(pt(200, 200), pt(200, 200), 3),
            number(7, 16),
            number(128, 60),
            text.clone(),
        ] {
            let vb = item.visual_bounds_local(scale);
            let buf = render(&item, w, h, scale);
            let mut ink = 0;
            for y in 0..h {
                for x in 0..w {
                    if buf[((y * w + x) * 4 + 3) as usize] > 0 {
                        ink += 1;
                        // One pixel of slack: ink on the border may have been cut off.
                        assert!(
                            x > vb.left && x < vb.right - 1 && y > vb.top && y < vb.bottom - 1,
                            "{item:?} at {scale} touches its bounds at {x},{y}"
                        );
                    }
                }
            }
            assert!(ink > 0, "{item:?} drew nothing");
        }
    }
}

#[test]
fn text_frame_matches_content() {
    let (one, line) = measure_text("Xin chào", 20, 0, 1.0);
    let (two, both) = measure_text("Xin chào\nViệt Nam rất đẹp", 20, 0, 1.0);
    assert!(two > one);
    assert_eq!(both, line * 2);
    let (empty, tall) = measure_text("", 20, 0, 1.0);
    assert!(empty > 0 && tall == line);
}

#[test]
fn highlighter_keeps_the_text_below_readable() {
    let (w, h) = (120, 60);
    let mut buf = vec![255u8; (w * h * 4) as usize];
    let ink = ((30 * w + 60) * 4) as usize;
    buf[ink..ink + 3].fill(0);
    let stroke = AnnotationItem::FreehandStroke {
        pts_local: vec![pt(20, 30), pt(100, 30)],
        rgb: MARKER_YELLOW,
        thick: 16,
        marker: true,
    };
    render_annotations_onto_bgra(&mut buf, w, h, &[stroke], 0, 0, 1.0, None, None);
    let green = |o: usize| buf[o + 1] as i32;
    assert!(buf[ink + 4] < 200, "paper is not tinted");
    assert!(green(ink + 4) - green(ink) > 110, "text lost its contrast");
}

#[test]
fn line_ends_are_handles_only_when_selected() {
    let line = arrow(pt(50, 50), pt(200, 50), 3);
    let hit = |p, selected| line.hit_test_with_selection(p, 1.0, selected);
    assert_eq!(hit(pt(200, 50), true), Some(AnnotationHitKind::DragTailTip));
    assert_eq!(hit(pt(50, 50), true), Some(AnnotationHitKind::DragLineStart));
    assert_eq!(hit(pt(200, 50), false), Some(AnnotationHitKind::MoveBorder));
    assert_eq!(hit(pt(120, 52), true), Some(AnnotationHitKind::MoveBorder));
    assert_eq!(hit(pt(120, 90), true), None);
}
