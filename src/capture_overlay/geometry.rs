//! Annotation resize in overlay-local physical pixels. RECT is data only;
//! no HWND, cursor, DPI query or window procedure is needed here.
use crate::annotations::AnnotResizeHandle;
use windows::Win32::Foundation::RECT;

#[allow(clippy::too_many_arguments)]
pub(super) fn apply_annot_rect_resize(
    orig: RECT,
    rh: AnnotResizeHandle,
    dx: i32,
    dy: i32,
    min_w: i32,
    min_h: i32,
    max_vw: i32,
    max_vh: i32,
) -> RECT {
    let mut l = orig.left;
    let mut t = orig.top;
    let mut r = orig.right;
    let mut b = orig.bottom;

    match rh {
        AnnotResizeHandle::TopLeft => {
            l = (orig.left + dx).clamp(4, (r - min_w).max(4));
            t = (orig.top + dy).clamp(4, (b - min_h).max(4));
        }
        AnnotResizeHandle::BottomLeft => {
            l = (orig.left + dx).clamp(4, (r - min_w).max(4));
            b = (orig.bottom + dy).clamp(t + min_h, (max_vh - 4).max(t + min_h));
        }
        AnnotResizeHandle::BottomRight => {
            r = (orig.right + dx).clamp(l + min_w, (max_vw - 4).max(l + min_w));
            b = (orig.bottom + dy).clamp(t + min_h, (max_vh - 4).max(t + min_h));
        }
        AnnotResizeHandle::Left => {
            l = (orig.left + dx).clamp(4, (r - min_w).max(4));
        }
        AnnotResizeHandle::Right => {
            r = (orig.right + dx).clamp(l + min_w, (max_vw - 4).max(l + min_w));
        }
        AnnotResizeHandle::Top => {
            t = (orig.top + dy).clamp(4, (b - min_h).max(4));
        }
        AnnotResizeHandle::Bottom => {
            b = (orig.bottom + dy).clamp(t + min_h, (max_vh - 4).max(t + min_h));
        }
    }

    RECT {
        left: l,
        top: t,
        right: r,
        bottom: b,
    }
}
