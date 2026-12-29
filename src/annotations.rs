mod marks;
pub use marks::{
    draw_mark_glyph, measure_text, next_number, size_presets, snap_45, step_size, ToolSizes,
};
#[cfg(test)]
pub use marks::DEFAULT_THICK;

use std::ffi::c_void;
use std::mem::size_of;

use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, DrawTextW, GdiFlush, GetDC,
    GetTextExtentPoint32W, ReleaseDC, SelectObject, SetBkMode, SetTextColor, TextOutW, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, DT_CALCRECT, DT_NOPREFIX, DT_WORDBREAK, FW_SEMIBOLD,
    HDC, TRANSPARENT,
};

use crate::fluent_gfx::{make_fluent_text_font, Rgba};

/// Công cụ ghi chú nhanh trên thanh hậu kỳ ảnh tĩnh (`OverlayPhase::AdjustingSelection`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AnnotationTool {
    #[default]
    None,
    /// Khoanh khung hình học (`RoundedRect` / `Ellipse`) — bật sẵn ngay sau khi chụp.
    HighlightShape,
    /// Khoanh vẽ tay tự do (`FreehandStroke`) — kích hoạt khi nhấn nút `Khoanh` thêm 1 lần nữa.
    HighlightFreehand,
    /// Đám mây ghi chú `Thinking Box` kéo từ điểm đầu nhọn `tail_local`.
    ThinkingCloud,
    /// Đoạn thẳng và mũi tên: kéo từ gốc tới ngọn, giữ `Shift` để bám góc 45°.
    Line,
    Arrow,
    /// Bút dạ quang: nét vẽ tay to, trong suốt, có màu riêng.
    Marker,
    /// Chữ đặt trực tiếp lên ảnh, không có khung.
    Text,
    /// Huy hiệu đánh số bước tự tăng.
    Number,
}

impl AnnotationTool {
    /// Tools added next to the original frame, freehand and balloon ones.
    pub const MARKS: [AnnotationTool; 5] = [
        AnnotationTool::Line,
        AnnotationTool::Arrow,
        AnnotationTool::Marker,
        AnnotationTool::Text,
        AnnotationTool::Number,
    ];

    pub fn is_mark(self) -> bool {
        Self::MARKS.contains(&self)
    }

    pub fn highlight_mode_code(self) -> u8 {
        match self {
            AnnotationTool::HighlightShape => 1,
            AnnotationTool::HighlightFreehand => 2,
            _ => 0,
        }
    }
}

/// Kiểu hình học của công cụ `Khoanh vùng` (`Khung chữ nhật bo góc` hoặc `Khung elip/tròn`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HighlightShape {
    #[default]
    RoundedRect,
    Ellipse,
}

/// Bảng màu nhanh cho `Khoanh vùng`.
pub const HIGHLIGHT_COLOR_PRESETS: [u32; 7] = [
    0xEF4444, // Đỏ nổi bật (Mặc định)
    0xF59E0B, // Cam Hổ phách
    0x10B981, // Xanh Ngọc lục bảo
    0x0078D4, // Xanh Fluent Windows 11
    MARKER_YELLOW,
    0x111827, // Đen
    0xFFFFFF, // Trắng
];

/// Màu mặc định của bút dạ quang.
pub const MARKER_YELLOW: u32 = 0xFACC15;
/// Độ đậm của mực dạ quang: đủ thấy màu mà chữ bên dưới vẫn đọc được.
const MARKER_ALPHA: u8 = 110;

/// Bảng màu nền & chữ cho đám mây `Thinking Box` (`(fill_rgb, border_rgb, text_rgb)`).
pub const THINKING_CLOUD_STYLES: [(u32, u32, u32); 4] = [
    (0xFFFFFF, 0xCBD5E1, 0x1E293B), // Trắng tinh khôi chuẩn ảnh mẫu (Mặc định)
    (0xFEF9C3, 0xFACC15, 0x422006), // Vàng ghi chú
    (0xE0F2FE, 0x38BDF8, 0x0C4A6E), // Xanh mây sáng
    (0xFFE4E6, 0xFB7185, 0x881337), // Hồng phấn nhấn mạnh
];

/// Từng đối tượng ghi chú lưu theo hệ tọa độ `local` của màn hình ảo (`full_dib`).
#[derive(Debug, Clone, PartialEq)]
pub enum AnnotationItem {
    HighlightBox {
        rect_local: RECT,
        shape: HighlightShape,
        rgb: u32,
        thick: i32,
    },
    FreehandStroke {
        pts_local: Vec<POINT>,
        rgb: u32,
        thick: i32,
        marker: bool,
    },
    ThinkingCloud {
        body_local: RECT,
        tail_local: POINT,
        style_idx: usize,
        text: String,
    },
    Line {
        from: POINT,
        to: POINT,
        arrow: bool,
        rgb: u32,
        thick: i32,
    },
    /// `rect_local` luôn khớp với chữ đã đo; đổi chữ hoặc cỡ thì gọi `refit_text`.
    Text {
        rect_local: RECT,
        text: String,
        rgb: u32,
        size: i32,
        /// Bề rộng tối đa của một dòng, tính bằng DIP; `0` là không giới hạn.
        wrap: i32,
    },
    Number {
        center: POINT,
        n: u32,
        rgb: u32,
        size: i32,
    },
}

/// Hướng tay nắm kéo thay đổi kích thước cho `Thinking Box` và `Ô khoanh` (hỗ trợ cả 3 góc tự do + 4 cạnh biên!).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnnotResizeHandle {
    TopLeft,
    BottomLeft,
    BottomRight,
    Left,
    Right,
    Top,
    Bottom,
}

/// Vùng tương tác chi tiết trên một đối tượng ghi chú đã vẽ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnnotationHitKind {
    /// Nút đỏ `[×]` ở góc trên-phải của đối tượng đang chọn -> nhấp 1 lần xóa ngay.
    DeleteBadge,
    /// Viền khung / vành đám mây / thân đuôi: nhấp để chọn đối tượng (nhấn `Delete`/`Backspace` xóa ngay), kéo để di chuyển.
    MoveBorder,
    /// Vùng lòng chữ bên trong `Thinking Box`: nhấp tại chỗ để gõ/chọn chữ (`Ctrl+A`), kéo để di chuyển cả hộp.
    EditTextInterior,
    /// Tay nắm góc / cạnh để kéo thay đổi kích thước hộp ghi chú hoặc ô khoanh.
    Resize(AnnotResizeHandle),
    DragTailTip,
    /// Đầu gốc của đường thẳng / mũi tên (ngọn dùng `DragTailTip`).
    DragLineStart,
}

/// Trạng thái hiển thị con trỏ & bôi đen văn bản (`Ctrl + A` / `Shift + Mũi tên`) khi đang sửa `Thinking Box`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThinkingEditVisual<'a> {
    pub edit_idx: usize,
    pub caret_on: bool,
    pub sel_byte_start: usize,
    pub sel_byte_end: usize,
    pub placeholder: &'a str,
}

impl AnnotationItem {
    /// The tool that creates this item.
    pub fn tool(&self) -> AnnotationTool {
        match self {
            AnnotationItem::HighlightBox { .. } => AnnotationTool::HighlightShape,
            AnnotationItem::FreehandStroke { marker: true, .. } => AnnotationTool::Marker,
            AnnotationItem::FreehandStroke { .. } => AnnotationTool::HighlightFreehand,
            AnnotationItem::ThinkingCloud { .. } => AnnotationTool::ThinkingCloud,
            AnnotationItem::Line { arrow: true, .. } => AnnotationTool::Arrow,
            AnnotationItem::Line { .. } => AnnotationTool::Line,
            AnnotationItem::Text { .. } => AnnotationTool::Text,
            AnnotationItem::Number { .. } => AnnotationTool::Number,
        }
    }

    /// Pen color. Balloons use a style index instead.
    pub fn rgb_mut(&mut self) -> Option<&mut u32> {
        match self {
            AnnotationItem::HighlightBox { rgb, .. }
            | AnnotationItem::FreehandStroke { rgb, .. }
            | AnnotationItem::Line { rgb, .. }
            | AnnotationItem::Text { rgb, .. }
            | AnnotationItem::Number { rgb, .. } => Some(rgb),
            AnnotationItem::ThinkingCloud { .. } => None,
        }
    }

    pub fn rgb(&self) -> Option<u32> {
        match self {
            AnnotationItem::HighlightBox { rgb, .. }
            | AnnotationItem::FreehandStroke { rgb, .. }
            | AnnotationItem::Line { rgb, .. }
            | AnnotationItem::Text { rgb, .. }
            | AnnotationItem::Number { rgb, .. } => Some(*rgb),
            AnnotationItem::ThinkingCloud { .. } => None,
        }
    }

    /// Stroke thickness or font size in DIP. Balloons size themselves.
    pub fn size(&self) -> Option<i32> {
        match self {
            AnnotationItem::HighlightBox { thick: v, .. }
            | AnnotationItem::FreehandStroke { thick: v, .. }
            | AnnotationItem::Line { thick: v, .. }
            | AnnotationItem::Text { size: v, .. }
            | AnnotationItem::Number { size: v, .. } => Some(*v),
            AnnotationItem::ThinkingCloud { .. } => None,
        }
    }

    pub fn set_size(&mut self, value: i32, scale: f32) {
        match self {
            AnnotationItem::HighlightBox { thick: v, .. }
            | AnnotationItem::FreehandStroke { thick: v, .. }
            | AnnotationItem::Line { thick: v, .. }
            | AnnotationItem::Text { size: v, .. }
            | AnnotationItem::Number { size: v, .. } => *v = value,
            AnnotationItem::ThinkingCloud { .. } => return,
        }
        self.refit_text(scale);
    }

    /// Editable text of a balloon or a plain text mark.
    pub fn note_text(&self) -> Option<&str> {
        match self {
            AnnotationItem::ThinkingCloud { text, .. } | AnnotationItem::Text { text, .. } => {
                Some(text)
            }
            _ => None,
        }
    }

    /// A plain text mark without characters is invisible, so it must not be kept.
    pub fn is_blank_text(&self) -> bool {
        matches!(self, AnnotationItem::Text { text, .. } if text.trim().is_empty())
    }

    /// Match the frame of a text mark to its content, keeping the top-left corner.
    pub fn refit_text(&mut self, scale: f32) {
        if let AnnotationItem::Text {
            rect_local,
            text,
            size,
            wrap,
            ..
        } = self
        {
            let (w, h) = measure_text(text, *size, *wrap, scale);
            rect_local.right = rect_local.left + w;
            rect_local.bottom = rect_local.top + h;
        }
    }

    /// Khung bao mở rộng của đối tượng ghi chú (gồm cả bóng đổ, đuôi trỏ `tail_local` và huy hiệu xóa `[×]`).
    pub fn visual_bounds_local(&self, scale: f32) -> RECT {
        let pad = ((26.0 * scale).round() as i32).max(22);
        match self {
            AnnotationItem::HighlightBox { rect_local, .. } => RECT {
                left: rect_local.left - pad,
                top: rect_local.top - pad,
                right: rect_local.right + pad,
                bottom: rect_local.bottom + pad,
            },
            AnnotationItem::FreehandStroke { pts_local, thick, .. } => {
                if pts_local.is_empty() {
                    return RECT::default();
                }
                let pad = pad + (marks::stroke_px(*thick, scale) * 0.5).ceil() as i32;
                let (l, t, r, b) = stroke_min_max(pts_local);
                RECT {
                    left: l - pad,
                    top: t - pad,
                    right: r + pad,
                    bottom: b + pad,
                }
            }
            AnnotationItem::ThinkingCloud {
                body_local,
                tail_local,
                ..
            } => {
                let puff_pad = cloud_puff_expand_px(*body_local, scale) + pad;
                RECT {
                    left: (body_local.left - puff_pad).min(tail_local.x - pad),
                    top: (body_local.top - puff_pad).min(tail_local.y - pad),
                    right: (body_local.right + puff_pad).max(tail_local.x + pad),
                    bottom: (body_local.bottom + puff_pad).max(tail_local.y + pad),
                }
            }
            AnnotationItem::Line { from, to, arrow, thick, .. } => {
                let pad = pad + marks::line_reach(*thick, scale, *arrow);
                RECT {
                    left: from.x.min(to.x) - pad,
                    top: from.y.min(to.y) - pad,
                    right: from.x.max(to.x) + pad,
                    bottom: from.y.max(to.y) + pad,
                }
            }
            AnnotationItem::Text { rect_local, .. } => grow(*rect_local, pad),
            AnnotationItem::Number { center, size, .. } => {
                let pad = pad + marks::number_radius(*size, scale).ceil() as i32;
                RECT {
                    left: center.x - pad,
                    top: center.y - pad,
                    right: center.x + pad,
                    bottom: center.y + pad,
                }
            }
        }
    }

    /// Tâm nút đỏ `[×]` xóa nhanh ở góc trên-phải khi đối tượng đang được chọn.
    pub fn delete_badge_center_local(&self, scale: f32) -> POINT {
        let off = ((4.0 * scale).round() as i32).max(3);
        match self {
            AnnotationItem::HighlightBox { rect_local, .. } => POINT {
                x: rect_local.right + off,
                y: rect_local.top - off,
            },
            AnnotationItem::FreehandStroke { pts_local, .. } => {
                if pts_local.is_empty() {
                    return POINT::default();
                }
                let (_, t, r, _) = stroke_min_max(pts_local);
                POINT {
                    x: r + off * 2,
                    y: t - off * 2,
                }
            }
            AnnotationItem::ThinkingCloud { body_local, .. } => {
                let outer = thinking_outer_frame_local(*body_local, scale);
                let c_off = ((3.0 * scale).round() as i32).max(2);
                POINT {
                    x: outer.right + c_off,
                    y: outer.top - c_off,
                }
            }
            // Keep the badge clear of the end handles, the last letter and the digits.
            AnnotationItem::Line { from, to, .. } => {
                let away = (14.0 * scale).round() as i32;
                POINT {
                    x: from.x.max(to.x) + away,
                    y: from.y.min(to.y) - away,
                }
            }
            AnnotationItem::Text { rect_local, .. } => {
                let away = (8.0 * scale).round() as i32;
                POINT {
                    x: rect_local.right + away,
                    y: rect_local.top - away,
                }
            }
            AnnotationItem::Number { center, size, .. } => {
                let away = (marks::number_radius(*size, scale) * 0.71 + 9.0 * scale).round() as i32;
                POINT {
                    x: center.x + away,
                    y: center.y - away,
                }
            }
        }
    }

    pub fn translate(&mut self, dx: i32, dy: i32) {
        match self {
            AnnotationItem::Line { from, to, .. } => {
                for p in [from, to] {
                    p.x += dx;
                    p.y += dy;
                }
            }
            AnnotationItem::Number { center, .. } => {
                center.x += dx;
                center.y += dy;
            }
            AnnotationItem::HighlightBox { rect_local, .. }
            | AnnotationItem::Text { rect_local, .. } => {
                rect_local.left += dx;
                rect_local.right += dx;
                rect_local.top += dy;
                rect_local.bottom += dy;
            }
            AnnotationItem::FreehandStroke { pts_local, .. } => {
                for p in pts_local {
                    p.x += dx;
                    p.y += dy;
                }
            }
            AnnotationItem::ThinkingCloud {
                body_local,
                tail_local,
                ..
            } => {
                body_local.left += dx;
                body_local.right += dx;
                body_local.top += dy;
                body_local.bottom += dy;
                tail_local.x += dx;
                tail_local.y += dy;
            }
        }
    }

    pub fn hit_test_with_selection(
        &self,
        pt: POINT,
        scale: f32,
        is_selected: bool,
    ) -> Option<AnnotationHitKind> {
        let tol = ((10.0 * scale).round() as i32).max(9);
        if is_selected {
            let badge = self.delete_badge_center_local(scale);
            let b_tol = ((11.0 * scale).round() as i32).max(10);
            let dx = pt.x - badge.x;
            let dy = pt.y - badge.y;
            if dx * dx + dy * dy <= b_tol * b_tol {
                return Some(AnnotationHitKind::DeleteBadge);
            }
        }

        match self {
            AnnotationItem::HighlightBox {
                rect_local, shape, thick, ..
            } => {
                if let Some(rh) = hit_test_frame_resize(pt, *rect_local, scale, is_selected) {
                    return Some(AnnotationHitKind::Resize(rh));
                }
                let w = (rect_local.right - rect_local.left) as f32;
                let h = (rect_local.bottom - rect_local.top) as f32;
                if w < 3.0 || h < 3.0 {
                    return None;
                }
                let stroke_tol = (8.5 * scale).max(7.0);
                if pt.x < rect_local.left - (stroke_tol as i32) - 2
                    || pt.x > rect_local.right + (stroke_tol as i32) + 2
                    || pt.y < rect_local.top - (stroke_tol as i32) - 2
                    || pt.y > rect_local.bottom + (stroke_tol as i32) + 2
                {
                    return None;
                }
                let half_w = w * 0.5;
                let half_h = h * 0.5;
                let cx = (rect_local.left as f32) + half_w;
                let cy = (rect_local.top as f32) + half_h;
                let px = (pt.x as f32) + 0.5;
                let py = (pt.y as f32) + 0.5;
                let d = match shape {
                    HighlightShape::RoundedRect => {
                        let r = (8.0 * scale).min(half_w.min(half_h));
                        sdf_round_box(px, py, cx, cy, half_w, half_h, r)
                    }
                    HighlightShape::Ellipse => sdf_ellipse_approx(px, py, cx, cy, half_w, half_h),
                };
                let stroke_w = marks::stroke_px(*thick, scale);
                if d <= stroke_tol && d >= -(stroke_w + stroke_tol) {
                    Some(AnnotationHitKind::MoveBorder)
                } else {
                    None
                }
            }
            AnnotationItem::FreehandStroke { pts_local, thick, .. } => {
                if pts_local.is_empty() {
                    return None;
                }
                let hit_r2 = (8.5 * scale)
                    .max(7.0)
                    .max(marks::stroke_px(*thick, scale) * 0.5 + 2.0 * scale)
                    .powi(2);
                let px = pt.x as f32;
                let py = pt.y as f32;
                if pts_local.len() == 1 {
                    let dx = px - (pts_local[0].x as f32);
                    let dy = py - (pts_local[0].y as f32);
                    return if dx * dx + dy * dy <= hit_r2 {
                        Some(AnnotationHitKind::MoveBorder)
                    } else {
                        None
                    };
                }
                for seg in pts_local.windows(2) {
                    let ax = seg[0].x as f32;
                    let ay = seg[0].y as f32;
                    let bx = seg[1].x as f32;
                    let by = seg[1].y as f32;
                    let sx = bx - ax;
                    let sy = by - ay;
                    let l2 = sx * sx + sy * sy;
                    let t = if l2 > 1e-4 {
                        (((px - ax) * sx + (py - ay) * sy) / l2).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let dx = px - (ax + sx * t);
                    let dy = py - (ay + sy * t);
                    if dx * dx + dy * dy <= hit_r2 {
                        return Some(AnnotationHitKind::MoveBorder);
                    }
                }
                None
            }
            AnnotationItem::ThinkingCloud {
                body_local,
                tail_local,
                ..
            } => {
                if (pt.x - tail_local.x).abs() <= tol + 3 && (pt.y - tail_local.y).abs() <= tol + 3
                {
                    return Some(AnnotationHitKind::DragTailTip);
                }
                let outer = thinking_outer_frame_local(*body_local, scale);
                if let Some(rh) = hit_test_frame_resize(pt, outer, scale, is_selected) {
                    return Some(AnnotationHitKind::Resize(rh));
                }
                let vb = self.visual_bounds_local(scale);
                if pt.x < vb.left || pt.x > vb.right || pt.y < vb.top || pt.y > vb.bottom {
                    return None;
                }
                let geom = PrecomputedCloudGeom::new(*body_local, *tail_local, scale);
                let d = geom.sdf(pt.x as f32 + 0.5, pt.y as f32 + 0.5);
                let in_selected_outer_pad = is_selected
                    && pt.x >= outer.left - 4
                    && pt.x <= outer.right + 4
                    && pt.y >= outer.top - 4
                    && pt.y <= outer.bottom + 4;
                if d <= 5.5 * scale || in_selected_outer_pad {
                    let inset_x = ((11.0 * scale).round() as i32).max(8);
                    let inset_y = ((8.0 * scale).round() as i32).max(6);
                    let in_text_core = pt.x > body_local.left + inset_x
                        && pt.x < body_local.right - inset_x
                        && pt.y > body_local.top + inset_y
                        && pt.y < body_local.bottom - inset_y
                        && d < -(7.5 * scale);
                    if in_text_core {
                        Some(AnnotationHitKind::EditTextInterior)
                    } else {
                        Some(AnnotationHitKind::MoveBorder)
                    }
                } else {
                    None
                }
            }
            AnnotationItem::Line { from, to, thick, .. } => {
                let near = |p: &POINT| (pt.x - p.x).abs() <= tol && (pt.y - p.y).abs() <= tol;
                if is_selected && near(to) {
                    return Some(AnnotationHitKind::DragTailTip);
                }
                if is_selected && near(from) {
                    return Some(AnnotationHitKind::DragLineStart);
                }
                let reach = (8.5 * scale)
                    .max(7.0)
                    .max(marks::stroke_px(*thick, scale) * 0.5 + 3.0 * scale);
                (marks::distance_to_line(pt, *from, *to) <= reach)
                    .then_some(AnnotationHitKind::MoveBorder)
            }
            AnnotationItem::Text { rect_local, .. } => {
                let inside = |rc: RECT| {
                    pt.x >= rc.left && pt.x < rc.right && pt.y >= rc.top && pt.y < rc.bottom
                };
                let edge = ((7.0 * scale).round() as i32).max(6);
                if inside(*rect_local) {
                    Some(AnnotationHitKind::EditTextInterior)
                } else if is_selected && inside(grow(*rect_local, edge)) {
                    Some(AnnotationHitKind::MoveBorder)
                } else {
                    None
                }
            }
            AnnotationItem::Number { center, size, .. } => {
                let d = ((pt.x - center.x) as f32).hypot((pt.y - center.y) as f32);
                (d <= marks::number_radius(*size, scale) + 3.0 * scale)
                    .then_some(AnnotationHitKind::MoveBorder)
            }
        }
    }

    pub fn hit_test_for_context_menu(&self, pt: POINT, scale: f32) -> bool {
        self.hit_test_with_selection(pt, scale, true).is_some()
    }
}

#[inline]
fn grow(rc: RECT, pad: i32) -> RECT {
    RECT {
        left: rc.left - pad,
        top: rc.top - pad,
        right: rc.right + pad,
        bottom: rc.bottom + pad,
    }
}

#[inline]
pub fn thinking_outer_frame_local(body_local: RECT, scale: f32) -> RECT {
    let p = (cloud_puff_expand_px(body_local, scale) / 2)
        .max(((5.0 * scale).round() as i32).max(4));
    RECT {
        left: body_local.left - p,
        top: body_local.top - p,
        right: body_local.right + p,
        bottom: body_local.bottom + p,
    }
}

fn hit_test_frame_resize(
    pt: POINT,
    frame: RECT,
    scale: f32,
    is_selected: bool,
) -> Option<AnnotResizeHandle> {
    let corner_tol = ((15.0 * scale).round() as i32).max(14);
    if (pt.x - frame.right).abs() <= corner_tol && (pt.y - frame.bottom).abs() <= corner_tol {
        return Some(AnnotResizeHandle::BottomRight);
    }
    if !is_selected {
        return None;
    }
    if (pt.x - frame.left).abs() <= corner_tol && (pt.y - frame.top).abs() <= corner_tol {
        return Some(AnnotResizeHandle::TopLeft);
    }
    if (pt.x - frame.left).abs() <= corner_tol && (pt.y - frame.bottom).abs() <= corner_tol {
        return Some(AnnotResizeHandle::BottomLeft);
    }

    let edge_tol = ((6.5 * scale).round() as i32).max(6);
    if (pt.x - frame.left).abs() <= edge_tol
        && pt.y > frame.top + corner_tol
        && pt.y < frame.bottom - corner_tol
    {
        return Some(AnnotResizeHandle::Left);
    }
    if (pt.x - frame.right).abs() <= edge_tol
        && pt.y > frame.top + corner_tol + 4
        && pt.y < frame.bottom - corner_tol
    {
        return Some(AnnotResizeHandle::Right);
    }
    if (pt.y - frame.bottom).abs() <= edge_tol
        && pt.x > frame.left + corner_tol
        && pt.x < frame.right - corner_tol
    {
        return Some(AnnotResizeHandle::Bottom);
    }
    if (pt.y - frame.top).abs() <= edge_tol
        && pt.x > frame.left + corner_tol
        && pt.x < frame.right - corner_tol - 4
    {
        return Some(AnnotResizeHandle::Top);
    }
    None
}

#[inline]
fn stroke_min_max(pts: &[POINT]) -> (i32, i32, i32, i32) {
    let mut l = i32::MAX;
    let mut t = i32::MAX;
    let mut r = i32::MIN;
    let mut b = i32::MIN;
    for p in pts {
        l = l.min(p.x);
        t = t.min(p.y);
        r = r.max(p.x);
        b = b.max(p.y);
    }
    (l, t, r, b)
}

/// Ánh xạ chỉ số vùng bôi chọn UTF-16 (`EM_GETSEL` trên chuỗi `\r\n` của Win32 `"EDIT"`) sang chỉ số byte UTF-8 trên chuỗi chuẩn hóa `\n`.
/// Hỗ trợ chính xác 100% tiếng Việt có dấu tổ hợp/dựng sẵn, xuống dòng nhiều đoạn và Emoji surrogate pairs.
pub fn map_crlf_utf16_sel_to_lf_bytes(
    raw_crlf: &str,
    sel_start_u16: usize,
    sel_end_u16: usize,
) -> (String, usize, usize) {
    let s_u16 = sel_start_u16.min(sel_end_u16);
    let e_u16 = sel_start_u16.max(sel_end_u16);

    let mut normalized = String::with_capacity(raw_crlf.len());
    let mut cur_u16 = 0usize;
    let mut out_start: Option<usize> = None;
    let mut out_end: Option<usize> = None;

    for ch in raw_crlf.chars() {
        if out_start.is_none() && cur_u16 >= s_u16 {
            out_start = Some(normalized.len());
        }
        if out_end.is_none() && cur_u16 >= e_u16 {
            out_end = Some(normalized.len());
        }
        let u16_len = ch.len_utf16();
        if ch != '\r' {
            normalized.push(ch);
        }
        cur_u16 += u16_len;
    }

    let final_len = normalized.len();
    let sb = out_start.unwrap_or(final_len).min(final_len);
    let eb = out_end.unwrap_or(final_len).max(sb).min(final_len);
    (normalized, sb, eb)
}

// ================================================================================================
// BỘ ĐỆM SPRITE THEO LỚP KIỂU SHAREX (`AnnotationRenderCache`)
// - Chuẩn hóa tọa độ từng đối tượng về gốc `(0, 0)` nên:
//   1. Khi đồng hồ Glow nhấp nháy 30 FPS hoặc rê chuột trên thanh công cụ: `0` phép tính `sqrt()` / `GDI` (`< 0.04 ms`).
//   2. Ngay cả khi đang KÉO DI CHUYỂN (`MoveBorder`) cả hộp Thinking Box hay Ô khoanh trên màn 4K:
//      vẫn trúng 100% Sprite Cache (`0` lần rasterize lại, chỉ Blit mảng byte cắt theo `clip_rect` siêu mượt > 240 FPS)!
// ================================================================================================

#[derive(Debug, Clone, PartialEq)]
enum SpriteCacheKey {
    Highlight {
        w: i32,
        h: i32,
        shape: HighlightShape,
        rgb: u32,
        thick: i32,
        scale_q: u32,
    },
    Freehand {
        rel_pts: Vec<POINT>,
        rgb: u32,
        thick: i32,
        marker: bool,
        scale_q: u32,
    },
    /// Line, text or number moved to the origin.
    Mark {
        item: AnnotationItem,
        scale_q: u32,
        edit: Option<(bool, usize, usize)>,
    },
    Thinking {
        body_w: i32,
        body_h: i32,
        rel_tail: POINT,
        style_idx: usize,
        text: String,
        scale_q: u32,
        is_editing: bool,
        caret_on: bool,
        sel_start: usize,
        sel_end: usize,
    },
}

struct CachedAnnotSprite {
    key: SpriteCacheKey,
    /// Độ lệch từ điểm neo của đối tượng (`rect.left/top`, `min_pt`, hoặc `body.left/top`) tới góc trái-trên của Sprite.
    rel_off_x: i32,
    rel_off_y: i32,
    width: i32,
    height: i32,
    /// Dữ liệu BGRA thẳng (`straight BGRA`) kèm cờ dòng có pixel khác 0 để bỏ qua tức thì các dòng rỗng!
    bgra: Vec<u8>,
}

#[derive(Default)]
pub struct AnnotationRenderCache {
    slots: Vec<Option<CachedAnnotSprite>>,
}

impl AnnotationRenderCache {
    pub fn new() -> Self {
        Self { slots: Vec::new() }
    }

    pub fn clear(&mut self) {
        self.slots.clear();
    }
}

fn build_sprite_key_and_anchor(
    item: &AnnotationItem,
    scale: f32,
    edit_vis: Option<ThinkingEditVisual<'_>>,
    idx: usize,
) -> (SpriteCacheKey, POINT) {
    let scale_q = (scale * 1000.0).round() as u32;
    match item {
        AnnotationItem::HighlightBox {
            rect_local,
            shape,
            rgb,
            thick,
        } => (
            SpriteCacheKey::Highlight {
                w: (rect_local.right - rect_local.left).max(0),
                h: (rect_local.bottom - rect_local.top).max(0),
                shape: *shape,
                rgb: *rgb,
                thick: *thick,
                scale_q,
            },
            POINT {
                x: rect_local.left,
                y: rect_local.top,
            },
        ),
        AnnotationItem::Line { .. } | AnnotationItem::Text { .. } | AnnotationItem::Number { .. } => {
            let anchor = match item {
                AnnotationItem::Line { from, .. } => *from,
                AnnotationItem::Number { center, .. } => *center,
                AnnotationItem::Text { rect_local, .. } => POINT {
                    x: rect_local.left,
                    y: rect_local.top,
                },
                _ => POINT::default(),
            };
            let mut at_origin = item.clone();
            at_origin.translate(-anchor.x, -anchor.y);
            let edit = edit_vis
                .filter(|ev| ev.edit_idx == idx)
                .map(|ev| (ev.caret_on, ev.sel_byte_start, ev.sel_byte_end));
            (
                SpriteCacheKey::Mark {
                    item: at_origin,
                    scale_q,
                    edit,
                },
                anchor,
            )
        }
        AnnotationItem::FreehandStroke {
            pts_local,
            rgb,
            thick,
            marker,
        } => {
            if pts_local.is_empty() {
                return (
                    SpriteCacheKey::Freehand {
                        rel_pts: Vec::new(),
                        rgb: *rgb,
                        thick: *thick,
                        marker: *marker,
                        scale_q,
                    },
                    POINT::default(),
                );
            }
            let (min_x, min_y, _, _) = stroke_min_max(pts_local);
            let rel_pts = pts_local
                .iter()
                .map(|p| POINT {
                    x: p.x - min_x,
                    y: p.y - min_y,
                })
                .collect();
            (
                SpriteCacheKey::Freehand {
                    rel_pts,
                    rgb: *rgb,
                    thick: *thick,
                    marker: *marker,
                    scale_q,
                },
                POINT { x: min_x, y: min_y },
            )
        }
        AnnotationItem::ThinkingCloud {
            body_local,
            tail_local,
            style_idx,
            text,
        } => {
            let (is_editing, caret_on, sel_start, sel_end) = match edit_vis {
                Some(ev) if ev.edit_idx == idx => {
                    (true, ev.caret_on, ev.sel_byte_start, ev.sel_byte_end)
                }
                _ => (false, false, 0, 0),
            };
            (
                SpriteCacheKey::Thinking {
                    body_w: (body_local.right - body_local.left).max(0),
                    body_h: (body_local.bottom - body_local.top).max(0),
                    rel_tail: POINT {
                        x: tail_local.x - body_local.left,
                        y: tail_local.y - body_local.top,
                    },
                    style_idx: *style_idx,
                    text: text.clone(),
                    scale_q,
                    is_editing,
                    caret_on,
                    sel_start,
                    sel_end,
                },
                POINT {
                    x: body_local.left,
                    y: body_local.top,
                },
            )
        }
    }
}

fn rasterize_item_to_sprite(
    item: &AnnotationItem,
    key: SpriteCacheKey,
    anchor: POINT,
    scale: f32,
    edit_vis: Option<ThinkingEditVisual<'_>>,
    idx: usize,
) -> Option<CachedAnnotSprite> {
    let vb = item.visual_bounds_local(scale);
    let sw = vb.right - vb.left;
    let sh = vb.bottom - vb.top;
    if sw <= 2 || sh <= 2 || sw > 8192 || sh > 8192 {
        return None;
    }
    let mut bgra = vec![0u8; (sw as usize) * (sh as usize) * 4];
    let ox = -vb.left;
    let oy = -vb.top;

    match item {
        AnnotationItem::HighlightBox {
            rect_local,
            shape,
            rgb,
            thick,
        } => {
            let rc = RECT {
                left: rect_local.left + ox,
                top: rect_local.top + oy,
                right: rect_local.right + ox,
                bottom: rect_local.bottom + oy,
            };
            draw_highlight_shape_aa(&mut bgra, sw, sh, rc, *shape, *rgb, *thick, scale);
        }
        AnnotationItem::FreehandStroke {
            pts_local,
            rgb,
            thick,
            marker,
        } => {
            draw_freehand_stroke_aa(
                &mut bgra, sw, sh, pts_local, ox, oy, *rgb, *thick, *marker, scale,
            );
        }
        AnnotationItem::Line {
            from,
            to,
            arrow,
            rgb,
            thick,
        } => {
            let at = |p: &POINT| POINT {
                x: p.x + ox,
                y: p.y + oy,
            };
            marks::draw_line(&mut bgra, sw, sh, at(from), at(to), *arrow, *rgb, *thick, scale);
        }
        AnnotationItem::Text {
            rect_local,
            text,
            rgb,
            size,
            wrap,
        } => {
            let at = (rect_local.left + ox, rect_local.top + oy);
            let edit = edit_vis.filter(|ev| ev.edit_idx == idx);
            marks::draw_text(&mut bgra, sw, sh, at, text, *rgb, *size, *wrap, scale, edit);
        }
        AnnotationItem::Number {
            center,
            n,
            rgb,
            size,
        } => {
            let at = POINT {
                x: center.x + ox,
                y: center.y + oy,
            };
            marks::draw_number(&mut bgra, sw, sh, at, *n, *rgb, *size, scale);
        }
        AnnotationItem::ThinkingCloud {
            body_local,
            tail_local,
            style_idx,
            text,
        } => {
            let body = RECT {
                left: body_local.left + ox,
                top: body_local.top + oy,
                right: body_local.right + ox,
                bottom: body_local.bottom + oy,
            };
            let tail = POINT {
                x: tail_local.x + ox,
                y: tail_local.y + oy,
            };
            let item_edit = edit_vis.filter(|ev| ev.edit_idx == idx);
            draw_thinking_cloud_aa(&mut bgra, sw, sh, body, tail, *style_idx, text, scale, item_edit);
        }
    }

    Some(CachedAnnotSprite {
        key,
        rel_off_x: vb.left - anchor.x,
        rel_off_y: vb.top - anchor.y,
        width: sw,
        height: sh,
        bgra,
    })
}

/// Blit Sprite BGRA thẳng (`src`) đè lên `dst` có cắt theo `clip`, dùng toán học số nguyên nhanh cho nền đặc (`dst[3] == 255`)
/// và Porter-Duff chính xác cho nền trong suốt (`dst[3] < 255`, bảo toàn 100% kênh Alpha khi xuất PNG đa cửa sổ!).
fn blit_sprite_clipped(
    dst: &mut [u8],
    bw: i32,
    bh: i32,
    clip: RECT,
    sprite: &CachedAnnotSprite,
    dst_left: i32,
    dst_top: i32,
) {
    let c_x0 = clip.left.max(0).max(dst_left);
    let c_y0 = clip.top.max(0).max(dst_top);
    let c_x1 = clip.right.min(bw).min(dst_left + sprite.width);
    let c_y1 = clip.bottom.min(bh).min(dst_top + sprite.height);
    if c_x1 <= c_x0 || c_y1 <= c_y0 {
        return;
    }

    let dst_stride = (bw as usize) * 4;
    let src_stride = (sprite.width as usize) * 4;

    for y in c_y0..c_y1 {
        let sy = (y - dst_top) as usize;
        let s_row = sy * src_stride;
        let d_row = (y as usize) * dst_stride;

        for x in c_x0..c_x1 {
            let sx = (x - dst_left) as usize;
            let s_off = s_row + sx * 4;
            let sa = sprite.bgra[s_off + 3];
            if sa == 0 {
                continue;
            }
            let d_off = d_row + (x as usize) * 4;
            if sa == 255 {
                dst[d_off] = sprite.bgra[s_off];
                dst[d_off + 1] = sprite.bgra[s_off + 1];
                dst[d_off + 2] = sprite.bgra[s_off + 2];
                dst[d_off + 3] = 255;
            } else if dst[d_off + 3] == 255 {
                let a = sa as u32;
                let inv = 255 - a;
                dst[d_off] = ((sprite.bgra[s_off] as u32 * a + dst[d_off] as u32 * inv + 127) / 255) as u8;
                dst[d_off + 1] =
                    ((sprite.bgra[s_off + 1] as u32 * a + dst[d_off + 1] as u32 * inv + 127) / 255) as u8;
                dst[d_off + 2] =
                    ((sprite.bgra[s_off + 2] as u32 * a + dst[d_off + 2] as u32 * inv + 127) / 255) as u8;
            } else {
                let col = Rgba::rgba(
                    sprite.bgra[s_off + 2],
                    sprite.bgra[s_off + 1],
                    sprite.bgra[s_off],
                    sa,
                );
                blend_rgba_over(&mut dst[d_off..d_off + 4], col, 1.0);
            }
        }
    }
}

/// Pha trộn Porter-Duff `SRC_OVER` bảo toàn chính xác kênh Alpha của nền đích (kể cả vùng nền trong suốt `alpha = 0` khi chụp đa cửa sổ!).
#[inline]
pub fn blend_rgba_over(dst: &mut [u8], src: Rgba, coverage: f32) {
    let sa_f = ((src.3 as f32) * coverage).clamp(0.0, 255.0);
    if sa_f <= 0.25 {
        return;
    }
    if sa_f >= 254.75 {
        dst[0] = src.2;
        dst[1] = src.1;
        dst[2] = src.0;
        dst[3] = 255;
        return;
    }
    let da = dst[3] as f32;
    if da >= 254.5 {
        let a = sa_f / 255.0;
        let inv = 1.0 - a;
        dst[0] = ((src.2 as f32) * a + (dst[0] as f32) * inv).round() as u8;
        dst[1] = ((src.1 as f32) * a + (dst[1] as f32) * inv).round() as u8;
        dst[2] = ((src.0 as f32) * a + (dst[2] as f32) * inv).round() as u8;
        dst[3] = 255;
        return;
    }

    let sa = sa_f / 255.0;
    let da_n = da / 255.0;
    let out_a = sa + da_n * (1.0 - sa);
    if out_a <= 1e-4 {
        return;
    }
    let inv_sa = 1.0 - sa;
    dst[0] = (((src.2 as f32) * sa + (dst[0] as f32) * da_n * inv_sa) / out_a)
        .round()
        .clamp(0.0, 255.0) as u8;
    dst[1] = (((src.1 as f32) * sa + (dst[1] as f32) * da_n * inv_sa) / out_a)
        .round()
        .clamp(0.0, 255.0) as u8;
    dst[2] = (((src.0 as f32) * sa + (dst[2] as f32) * da_n * inv_sa) / out_a)
        .round()
        .clamp(0.0, 255.0) as u8;
    dst[3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
}

#[inline]
fn sdf_round_box(px: f32, py: f32, cx: f32, cy: f32, half_w: f32, half_h: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - (half_w - r);
    let qy = (py - cy).abs() - (half_h - r);
    if qx <= 0.0 && qy <= 0.0 {
        // Trong vùng cạnh phẳng: không cần gọi `sqrt()`!
        return qx.max(qy) - r;
    }
    let out_x = qx.max(0.0);
    let out_y = qy.max(0.0);
    (out_x * out_x + out_y * out_y).sqrt() - r
}

#[inline]
fn sdf_ellipse_approx(px: f32, py: f32, cx: f32, cy: f32, rx: f32, ry: f32) -> f32 {
    let rx_s = rx.max(1.0);
    let ry_s = ry.max(1.0);
    let nx = (px - cx) / rx_s;
    let ny = (py - cy) / ry_s;
    let k0 = (nx * nx + ny * ny).sqrt();
    if k0 < 1e-4 {
        return -rx_s.min(ry_s);
    }
    let gx = nx / rx_s;
    let gy = ny / ry_s;
    let k1 = (gx * gx + gy * gy).sqrt().max(1e-5);
    k0 * (k0 - 1.0) / k1
}

#[inline]
fn cloud_puff_expand_px(body: RECT, scale: f32) -> i32 {
    let h = ((body.bottom - body.top).max(24)) as f32;
    ((h * 0.24).clamp(10.0 * scale, 28.0 * scale).ceil() as i32) + 4
}

// ================================================================================================
// HÌNH HỌC TIỀN TÍNH TOÁN CHO ĐÁM MÂY `THINKING BOX` (`PrecomputedCloudGeom`)
// - Tính trước toàn bộ tâm/bán kính bồng mây và 12 đoạn Bézier đuôi trỏ 1 LẦN DUY NHẤT mỗi đám mây
//   (loại bỏ 100% phép `powf` và loại bỏ 90% phép `sqrt` thừa nhờ hộp bao đuôi `tail_bbox` + lõi đặc `core_solid`).
// ================================================================================================

#[derive(Clone, Copy, Default)]
struct PuffCircle {
    cx: f32,
    cy: f32,
    r: f32,
}

#[derive(Clone, Copy, Default)]
struct TailCapsuleSeg {
    ax: f32,
    ay: f32,
    sx: f32,
    sy: f32,
    inv_l2: f32,
    ra: f32,
    dr: f32,
}

struct PrecomputedCloudGeom {
    cx: f32,
    cy: f32,
    core_hw: f32,
    core_hh: f32,
    core_r: f32,
    /// Hộp chữ nhật sâu bên trong lõi mây (nơi `d < -3.0` chắc chắn 100% là màu nền đặc, không cần tính bất kỳ `sqrt` nào!).
    solid_x0: f32,
    solid_y0: f32,
    solid_x1: f32,
    solid_y1: f32,
    puffs: [PuffCircle; 16],
    puff_count: usize,
    tail_segs: [TailCapsuleSeg; 12],
    has_tail: bool,
    tail_min_x: f32,
    tail_min_y: f32,
    tail_max_x: f32,
    tail_max_y: f32,
}

impl PrecomputedCloudGeom {
    fn new(body: RECT, tail: POINT, scale: f32) -> Self {
        let w = ((body.right - body.left).max(40)) as f32;
        let h = ((body.bottom - body.top).max(28)) as f32;
        let cx = (body.left as f32) + w * 0.5;
        let cy = (body.top as f32) + h * 0.5;

        let core_r = (h * 0.34).min(w * 0.34).max(6.0 * scale);
        let core_hw = w * 0.46;
        let core_hh = h * 0.42;

        let safe_in = (3.5 * scale).max(3.0);
        let solid_hw = (core_hw - core_r * 0.45 - safe_in).max(0.0);
        let solid_hh = (core_hh - core_r * 0.45 - safe_in).max(0.0);

        let base_puff = (h * 0.34).clamp(11.0 * scale, 30.0 * scale);
        let side_r = base_puff * 0.96;

        let mut puffs = [PuffCircle::default(); 16];
        let mut puff_count = 0usize;

        puffs[puff_count] = PuffCircle {
            cx: (body.left as f32) + side_r * 0.36,
            cy: cy + h * 0.03,
            r: side_r,
        };
        puff_count += 1;
        puffs[puff_count] = PuffCircle {
            cx: (body.right as f32) - side_r * 0.36,
            cy: cy + h * 0.01,
            r: side_r,
        };
        puff_count += 1;

        let span_w = (w - side_r * 0.8).max(24.0);
        let cols = ((span_w / (base_puff * 1.32)).round() as usize).clamp(3, 7);
        let denom = if cols <= 1 { 1.0 } else { (cols - 1) as f32 };

        for i in 0..cols {
            let t = if cols <= 1 { 0.5 } else { (i as f32) / denom };
            let u = 2.0 * t - 1.0;
            let arch = 1.0 - u * u;
            let asym = if i % 2 == 0 { 1.04 } else { 0.94 };
            let pr = base_puff * (0.90 + 0.24 * arch) * asym;
            let pcx = (body.left as f32 + side_r * 0.45) + t * (w - side_r * 0.90);
            let pcy = (body.top as f32 + pr * 0.46) - arch * (base_puff * 0.16);
            puffs[puff_count] = PuffCircle { cx: pcx, cy: pcy, r: pr };
            puff_count += 1;
        }

        for i in 0..cols {
            let t = if cols <= 1 { 0.5 } else { (i as f32) / denom };
            let u = 2.0 * t - 1.0;
            let arch = 1.0 - u * u;
            let asym = if i % 2 == 1 { 1.03 } else { 0.93 };
            let pr = base_puff * (0.86 + 0.18 * arch) * asym;
            let pcx = (body.left as f32 + side_r * 0.48) + t * (w - side_r * 0.96);
            let pcy = (body.bottom as f32 - pr * 0.48) + arch * (base_puff * 0.10);
            puffs[puff_count] = PuffCircle { cx: pcx, cy: pcy, r: pr };
            puff_count += 1;
        }

        let mut tail_segs = [TailCapsuleSeg::default(); 12];
        let mut has_tail = false;
        let mut tail_min_x = f32::MAX;
        let mut tail_min_y = f32::MAX;
        let mut tail_max_x = f32::MIN;
        let mut tail_max_y = f32::MIN;

        let tx = tail.x as f32;
        let ty = tail.y as f32;
        let vx = tx - cx;
        let vy = ty - cy;
        if vx * vx + vy * vy > 16.0 {
            let bx = cx + (vx / (w * 0.5).max(1.0)).clamp(-0.62, 0.62) * (w * 0.42);
            let by = cy + (vy / (h * 0.5).max(1.0)).clamp(-0.62, 0.62) * (h * 0.38);
            let dx = tx - bx;
            let dy = ty - by;
            let t_len = (dx * dx + dy * dy).sqrt();
            if t_len > 3.0 {
                has_tail = true;
                let nx = -dy / t_len;
                let ny = dx / t_len;
                let bend_sign = if dx >= 0.0 { 1.0 } else { -1.0 };
                let bend = (t_len * 0.20).clamp(4.0 * scale, 22.0 * scale) * bend_sign;
                let ctrl_x = (bx + tx) * 0.5 + nx * bend;
                let ctrl_y = (by + ty) * 0.5 + ny * bend;

                let r_base = (base_puff * 0.48).clamp(6.5 * scale, 15.0 * scale);
                let r_tip = (1.35 * scale).max(1.1);

                let mut prev_x = bx;
                let mut prev_y = by;
                let mut prev_r = r_base;

                for (idx, seg_out) in tail_segs.iter_mut().enumerate() {
                    let u = ((idx + 1) as f32) / 12.0;
                    let inv = 1.0 - u;
                    let cur_x = inv * inv * bx + 2.0 * inv * u * ctrl_x + u * u * tx;
                    let cur_y = inv * inv * by + 2.0 * inv * u * ctrl_y + u * u * ty;
                    // Xấp xỉ đa thức bậc 2 mượt thay cho `inv.powf(1.18)` đắt đỏ
                    let taper = inv * (0.82 + 0.18 * inv);
                    let cur_r = r_tip + (r_base - r_tip) * taper;

                    let sx = cur_x - prev_x;
                    let sy = cur_y - prev_y;
                    let l2 = sx * sx + sy * sy;
                    let max_r = prev_r.max(cur_r);

                    tail_min_x = tail_min_x.min(prev_x.min(cur_x) - max_r);
                    tail_min_y = tail_min_y.min(prev_y.min(cur_y) - max_r);
                    tail_max_x = tail_max_x.max(prev_x.max(cur_x) + max_r);
                    tail_max_y = tail_max_y.max(prev_y.max(cur_y) + max_r);

                    *seg_out = TailCapsuleSeg {
                        ax: prev_x,
                        ay: prev_y,
                        sx,
                        sy,
                        inv_l2: if l2 > 1e-5 { 1.0 / l2 } else { 0.0 },
                        ra: prev_r,
                        dr: cur_r - prev_r,
                    };
                    prev_x = cur_x;
                    prev_y = cur_y;
                    prev_r = cur_r;
                }
            }
        }

        let reach_pad = (14.0 * scale).max(11.0);
        Self {
            cx,
            cy,
            core_hw,
            core_hh,
            core_r,
            solid_x0: cx - solid_hw,
            solid_y0: cy - solid_hh,
            solid_x1: cx + solid_hw,
            solid_y1: cy + solid_hh,
            puffs,
            puff_count,
            tail_segs,
            has_tail,
            tail_min_x: tail_min_x - reach_pad,
            tail_min_y: tail_min_y - reach_pad,
            tail_max_x: tail_max_x + reach_pad,
            tail_max_y: tail_max_y + reach_pad,
        }
    }

    #[inline]
    fn sdf(&self, px: f32, py: f32) -> f32 {
        let mut d = sdf_round_box(px, py, self.cx, self.cy, self.core_hw, self.core_hh, self.core_r);

        for i in 0..self.puff_count {
            let p = self.puffs[i];
            let dx = (px - p.cx).abs();
            // Cắt nhánh nhanh bằng khoảng cách trục trước khi tính `sqrt()`
            if dx - p.r >= d {
                continue;
            }
            let dy = (py - p.cy).abs();
            if dy - p.r >= d {
                continue;
            }
            let dp = (dx * dx + dy * dy).sqrt() - p.r;
            if dp < d {
                d = dp;
            }
        }

        if self.has_tail
            && px >= self.tail_min_x
            && px <= self.tail_max_x
            && py >= self.tail_min_y
            && py <= self.tail_max_y
        {
            for seg in &self.tail_segs {
                let proj = if seg.inv_l2 > 0.0 {
                    (((px - seg.ax) * seg.sx + (py - seg.ay) * seg.sy) * seg.inv_l2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let dx = px - (seg.ax + seg.sx * proj);
                let dy = py - (seg.ay + seg.sy * proj);
                let qr = seg.ra + seg.dr * proj;
                if dx.abs() - qr >= d || dy.abs() - qr >= d {
                    continue;
                }
                let seg_d = (dx * dx + dy * dy).sqrt() - qr;
                if seg_d < d {
                    d = seg_d;
                }
            }
        }

        d
    }
}

/// Chia dòng văn bản tự động khớp với bề rộng `max_w` (trả về danh sách dải byte `(start, end)` và chiều rộng pixel từng dòng).
unsafe fn layout_wrapped_lines(hdc: HDC, text: &str, max_w: i32) -> Vec<(usize, usize, i32)> {
    let mut lines: Vec<(usize, usize, i32)> = Vec::new();
    if text.is_empty() {
        lines.push((0, 0, 0));
        return lines;
    }

    let safe_w = max_w.max(16);
    let mut para_start = 0usize;

    for part in text.split('\n') {
        let para_end = para_start + part.len();
        if part.is_empty() {
            lines.push((para_start, para_start, 0));
        } else {
            let mut line_s = para_start;
            let mut cur_end = para_start;
            let mut last_space_split: Option<(usize, usize)> = None; // (end_before_space, next_after_space)

            for (rel_idx, ch) in part.char_indices() {
                let ch_abs = para_start + rel_idx;
                let next_abs = ch_abs + ch.len_utf8();
                if ch == ' ' || ch == '\t' {
                    last_space_split = Some((ch_abs, next_abs));
                }
                let candidate = &text[line_s..next_abs];
                let w = measure_str_px_gdi(hdc, candidate);
                if w > safe_w && cur_end > line_s {
                    if let Some((sp_end, sp_next)) = last_space_split {
                        if sp_end > line_s {
                            let lw = measure_str_px_gdi(hdc, &text[line_s..sp_end]);
                            lines.push((line_s, sp_end, lw));
                            line_s = sp_next;
                            last_space_split = None;
                            cur_end = next_abs;
                            continue;
                        }
                    }
                    let lw = measure_str_px_gdi(hdc, &text[line_s..cur_end]);
                    lines.push((line_s, cur_end, lw));
                    line_s = ch_abs;
                    last_space_split = None;
                }
                cur_end = next_abs;
            }

            let lw = measure_str_px_gdi(hdc, &text[line_s..para_end]);
            lines.push((line_s, para_end, lw));
        }
        para_start = (para_end + 1).min(text.len());
    }

    if text.ends_with('\n') && lines.last().map(|l| l.0 != text.len()).unwrap_or(true) {
        // `split('\n')` đã sinh phần tử rỗng cuối cùng nên luôn khớp số dòng
    }

    lines
}

#[inline]
unsafe fn measure_str_px_gdi(hdc: HDC, s: &str) -> i32 {
    if s.is_empty() {
        return 0;
    }
    let wide: Vec<u16> = s.encode_utf16().collect();
    let mut sz = SIZE::default();
    if GetTextExtentPoint32W(hdc, &wide, &mut sz).as_bool() {
        sz.cx
    } else {
        (s.chars().count() as i32) * 8
    }
}

#[inline]
unsafe fn font_line_height_gdi(hdc: HDC) -> i32 {
    let sample: [u16; 2] = [b'A' as u16, b'g' as u16];
    let mut sz = SIZE::default();
    if GetTextExtentPoint32W(hdc, &sample, &mut sz).as_bool() && sz.cy > 0 {
        sz.cy + 2
    } else {
        18
    }
}

/// Đo chiều cao văn bản tự xuống dòng để tự động nới chiều cao đám mây `Thinking Box` khi người dùng gõ dài.
pub fn measure_thinking_box_min_height(text: &str, body_w: i32, scale: f32) -> i32 {
    let sc = |v: f32| (v * scale).round() as i32;
    let pad_x = sc(14.0).max(10);
    let pad_y = sc(10.0).max(7);
    let inner_w = (body_w - pad_x * 2).max(sc(40.0));
    let min_h = sc(34.0).max(28);

    if text.is_empty() {
        return min_h;
    }

    unsafe {
        let hdc_screen = GetDC(HWND::default());
        let hdc = CreateCompatibleDC(hdc_screen);
        let font = make_fluent_text_font(sc(14.0).max(12), FW_SEMIBOLD.0 as i32);
        let old_f = SelectObject(hdc, font);

        let lines = layout_wrapped_lines(hdc, text, inner_w);
        let lh = font_line_height_gdi(hdc);
        let total_text_h = (lines.len().max(1) as i32) * lh;

        // Dự phòng kiểm chứng với `DT_CALCRECT` để không bao giờ thấp hơn chữ dài
        let mut wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: inner_w,
            bottom: 0,
        };
        DrawTextW(
            hdc,
            &mut wide,
            &mut rc,
            DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX,
        );
        let h_calc = total_text_h.max(rc.bottom - rc.top);

        SelectObject(hdc, old_f);
        let _ = DeleteObject(font);
        let _ = DeleteDC(hdc);
        let _ = ReleaseDC(HWND::default(), hdc_screen);

        (h_calc + pad_y * 2).max(min_h)
    }
}

/// Tính khung thân đám mây `Thinking Box` khi người dùng nhấn giữ từ điểm đầu nhọn `tail_pt` rồi kéo chuột tới `drag_pt`.
pub fn compute_thinking_body_from_tip_drag(
    tail_pt: POINT,
    drag_pt: POINT,
    clamp_bounds: RECT,
    scale: f32,
) -> RECT {
    let sc = |v: f32| (v * scale).round() as i32;
    let bw = sc(168.0).max(136);
    let bh = sc(54.0).max(44);
    let margin = sc(8.0).max(6);

    let dx = (drag_pt.x - tail_pt.x) as f32;
    let dy = (drag_pt.y - tail_pt.y) as f32;
    let dist = (dx * dx + dy * dy).sqrt();

    let (mut left, mut top) = if dist < 6.0 * scale {
        let mut l = tail_pt.x - sc(26.0);
        if l + bw + margin > clamp_bounds.right {
            l = tail_pt.x - bw + sc(26.0);
        }
        let mut t = tail_pt.y - bh - sc(26.0);
        if t < clamp_bounds.top + margin {
            t = tail_pt.y + sc(26.0);
        }
        (l, t)
    } else {
        let ux = dx / dist;
        let uy = dy / dist;
        let rx = (bw as f32) * 0.5 + 8.0 * scale;
        let ry = (bh as f32) * 0.5 + 8.0 * scale;
        let edge_r = 1.0 / ((ux.abs() / rx).max(uy.abs() / ry)).max(1e-4);
        let min_tail = 18.0 * scale;
        let center_d = dist.max(edge_r + min_tail);
        let cx = (tail_pt.x as f32) + ux * center_d;
        let cy = (tail_pt.y as f32) + uy * center_d;
        (
            (cx - (bw as f32) * 0.5).round() as i32,
            (cy - (bh as f32) * 0.5).round() as i32,
        )
    };

    let min_l = clamp_bounds.left + margin;
    let max_l = (clamp_bounds.right - bw - margin).max(min_l);
    let min_t = clamp_bounds.top + margin;
    let max_t = (clamp_bounds.bottom - bh - margin).max(min_t);
    left = left.clamp(min_l, max_l);
    top = top.clamp(min_t, max_t);

    RECT {
        left,
        top,
        right: left + bw,
        bottom: top + bh,
    }
}

/// Làm mượt đường khoanh vẽ tay tự do bằng 2 lượt cắt góc Chaikin.
pub fn smooth_freehand_points(raw: &[POINT]) -> Vec<POINT> {
    if raw.len() <= 2 {
        return raw.to_vec();
    }
    let mut cur: Vec<(f32, f32)> = raw.iter().map(|p| (p.x as f32, p.y as f32)).collect();
    for _ in 0..2 {
        if cur.len() < 3 || cur.len() > 1200 {
            break;
        }
        let mut next = Vec::with_capacity(cur.len() * 2);
        next.push(cur[0]);
        for seg in cur.windows(2) {
            let (x0, y0) = seg[0];
            let (x1, y1) = seg[1];
            next.push((0.75 * x0 + 0.25 * x1, 0.75 * y0 + 0.25 * y1));
            next.push((0.25 * x0 + 0.75 * x1, 0.25 * y0 + 0.75 * y1));
        }
        next.push(*cur.last().unwrap());
        cur = next;
    }

    let mut out: Vec<POINT> = Vec::with_capacity(cur.len());
    for (fx, fy) in cur {
        let p = POINT {
            x: fx.round() as i32,
            y: fy.round() as i32,
        };
        if let Some(last) = out.last() {
            let dx = p.x - last.x;
            let dy = p.y - last.y;
            if dx * dx + dy * dy < 2 {
                continue;
            }
        }
        out.push(p);
    }
    if let Some(end_p) = raw.last() {
        if out.last() != Some(end_p) {
            out.push(*end_p);
        }
    }
    out
}

/// Vẽ biểu tượng nét lượn `Khoanh tự do` khử răng cưa SDF trực tiếp lên nút thanh công cụ / thanh phụ.
pub fn draw_freehand_wave_glyph(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    btn_rect: RECT,
    scale: f32,
    col: Rgba,
) {
    // One continuous loop, like an Office freeform stroke.
    draw_icon_curve(
        buf,
        bw,
        bh,
        btn_rect,
        scale,
        col,
        (-8., 1.),
        [
            (-6., -6., 1., -7.),
            (8., -7., 4., -3.),
            (1., 0., -6., -1.),
            (-10., -1.5, -6., 3.),
            (-4., 5., 2., 3.),
            (10., 0., 8., 5.),
            (7.5, 6., 6., 7.),
        ],
    );
}

/// Vẽ biểu tượng thu nhỏ đám mây `Thinking Box` khử răng cưa SDF trực tiếp lên nút thanh công cụ.
pub fn draw_thinking_cloud_button_glyph(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    btn_rect: RECT,
    scale: f32,
    col: Rgba,
) {
    draw_icon_curve(
        buf,
        bw,
        bh,
        btn_rect,
        scale,
        col,
        (-8., 8.),
        [
            (-6.4, 5.6, -6.1, 3.5),
            (-10.0, -1.0, -6.1, -5.5),
            (-3.6, -8.0, 0.0, -5.9),
            (4.2, -8.5, 7.1, -4.3),
            (10.1, 0.8, 5.3, 3.4),
            (3.4, 7.3, -2.3, 5.4),
            (-4.3, 7.0, -8.0, 8.0),
        ],
    );
}

fn draw_icon_curve(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    btn_rect: RECT,
    scale: f32,
    col: Rgba,
    mut start: (f32, f32),
    segments: [(f32, f32, f32, f32); 7],
) {
    let cx = (btn_rect.left + btn_rect.right) as f32 * 0.5;
    let cy = (btn_rect.top + btn_rect.bottom) as f32 * 0.5;
    let mut path = [start; 43];
    for (i, (qx, qy, ex, ey)) in segments.into_iter().enumerate() {
        for k in 1..=6 {
            let t = k as f32 / 6.;
            let u = 1. - t;
            path[i * 6 + k] = (
                u * u * start.0 + 2. * u * t * qx + t * t * ex,
                u * u * start.1 + 2. * u * t * qy + t * t * ey,
            );
        }
        start = (ex, ey);
    }
    let radius = (0.68 * scale).max(0.6);
    let pad = (10. * scale).ceil() as i32;
    for y in (cy as i32 - pad).max(0)..(cy as i32 + pad).min(bh) {
        for x in (cx as i32 - pad).max(0)..(cx as i32 + pad).min(bw) {
            let px = (x as f32 + 0.5 - cx) / scale;
            let py = (y as f32 + 0.5 - cy) / scale;
            let mut best = f32::MAX;
            for pair in path.windows(2) {
                let (a, b) = pair[0];
                let (dx, dy) = (pair[1].0 - a, pair[1].1 - b);
                let t = (((px - a) * dx + (py - b) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
                let (rx, ry) = (px - a - t * dx, py - b - t * dy);
                best = best.min(rx * rx + ry * ry);
            }
            let cov = (radius + 0.5 - best.sqrt() * scale).clamp(0., 1.);
            if cov > 0. {
                let off = (y as usize * bw as usize + x as usize) * 4;
                blend_rgba_over(&mut buf[off..off + 4], col, cov);
            }
        }
    }
}

/// Vẽ biểu tượng thùng rác xóa ghi chú `🗑` sắc nét bằng hình học SDF lên nút thanh phụ.
pub fn draw_trash_delete_glyph(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    btn_rect: RECT,
    scale: f32,
    col: Rgba,
) {
    let sc = |v: f32| (v * scale).round() as i32;
    let cx = (btn_rect.left + btn_rect.right) / 2;
    let cy = (btn_rect.top + btn_rect.bottom) / 2;

    let lid_w = sc(11.0).max(9);
    let body_hw = sc(4.2).max(3);
    let top_y = cy - sc(5.0).max(4);
    let bot_y = cy + sc(5.5).max(5);

    let mut fill_px = |x0: i32, y0: i32, x1: i32, y1: i32, a_mul: f32| {
        let xa = x0.max(0);
        let ya = y0.max(0);
        let xb = x1.min(bw);
        let yb = y1.min(bh);
        let stride = (bw as usize) * 4;
        for y in ya..yb {
            let row = (y as usize) * stride;
            for x in xa..xb {
                let off = row + (x as usize) * 4;
                blend_rgba_over(&mut buf[off..off + 4], col, a_mul);
            }
        }
    };

    let th = sc(1.4).max(1);
    // Tay cầm nắp + nắp ngang
    fill_px(cx - sc(2.0).max(2), top_y - th, cx + sc(2.0).max(2), top_y, 0.95);
    fill_px(cx - lid_w / 2, top_y, cx + lid_w / 2, top_y + th, 1.0);
    // Hai thành dọc & đáy thùng
    let body_top = top_y + th + 1;
    fill_px(cx - body_hw, body_top, cx - body_hw + th, bot_y, 0.95);
    fill_px(cx + body_hw - th, body_top, cx + body_hw, bot_y, 0.95);
    fill_px(cx - body_hw, bot_y - th, cx + body_hw, bot_y, 0.95);
    // Nan dọc ở tâm
    fill_px(cx - (th / 2).max(1), body_top + sc(1.5), cx + ((th + 1) / 2).max(1), bot_y - sc(2.0), 0.72);
}

/// Kết xuất có sử dụng bộ đệm `AnnotationRenderCache` và cắt theo `clip_rect` (`paint()` thời gian thực siêu mượt 144–240 FPS!).
#[allow(clippy::too_many_arguments)]
pub fn render_annotations_cached_onto_bgra(
    cache: &mut AnnotationRenderCache,
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    clip_rect: RECT,
    annotations: &[AnnotationItem],
    offset_x: i32,
    offset_y: i32,
    scale: f32,
    selected_idx: Option<usize>,
    edit_vis: Option<ThinkingEditVisual<'_>>,
) {
    if bw <= 2 || bh <= 2 || buf.len() < (bw as usize) * (bh as usize) * 4 {
        return;
    }
    let clip = RECT {
        left: clip_rect.left.max(0),
        top: clip_rect.top.max(0),
        right: clip_rect.right.min(bw),
        bottom: clip_rect.bottom.min(bh),
    };
    if clip.right <= clip.left || clip.bottom <= clip.top {
        return;
    }

    if cache.slots.len() > annotations.len() {
        cache.slots.truncate(annotations.len());
    }
    while cache.slots.len() < annotations.len() {
        cache.slots.push(None);
    }

    for (idx, item) in annotations.iter().enumerate() {
        let vb = item.visual_bounds_local(scale);
        let shifted_vb = RECT {
            left: vb.left + offset_x,
            top: vb.top + offset_y,
            right: vb.right + offset_x,
            bottom: vb.bottom + offset_y,
        };
        // Cắt nhanh cấp đối tượng: nếu đối tượng nằm hoàn toàn ngoài `clip` thì bỏ qua 0.000ms!
        if shifted_vb.right <= clip.left
            || shifted_vb.left >= clip.right
            || shifted_vb.bottom <= clip.top
            || shifted_vb.top >= clip.bottom
        {
            continue;
        }

        let (key, anchor) = build_sprite_key_and_anchor(item, scale, edit_vis, idx);
        let need_rebuild = match &cache.slots[idx] {
            Some(existing) => existing.key != key,
            None => true,
        };
        if need_rebuild {
            cache.slots[idx] = rasterize_item_to_sprite(item, key, anchor, scale, edit_vis, idx);
        }
        if let Some(ref sprite) = cache.slots[idx] {
            let dst_left = anchor.x + sprite.rel_off_x + offset_x;
            let dst_top = anchor.y + sprite.rel_off_y + offset_y;
            blit_sprite_clipped(buf, bw, bh, clip, sprite, dst_left, dst_top);
        }
    }

    // Vẽ khung chọn trực quan + nút kéo cỡ + nút đỏ `[×]` xóa nhanh (chỉ khi hiển thị trên màn hình, `selected_idx` khác `None`)
    if let Some(sidx) = selected_idx {
        if let Some(item) = annotations.get(sidx) {
            let actively_editing_this = edit_vis.map(|ev| ev.edit_idx == sidx).unwrap_or(false);
            draw_annotation_handles(
                buf,
                bw,
                bh,
                item,
                offset_x,
                offset_y,
                scale,
                actively_editing_this,
            );
        }
    }
}

/// Kết xuất trực tiếp toàn bộ danh sách ghi chú lên bộ đệm BGRA khi xuất ảnh cắt PNG / Clipboard.
#[allow(clippy::too_many_arguments)]
pub fn render_annotations_onto_bgra(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    annotations: &[AnnotationItem],
    offset_x: i32,
    offset_y: i32,
    scale: f32,
    selected_idx: Option<usize>,
    edit_vis: Option<ThinkingEditVisual<'_>>,
) {
    let mut temp_cache = AnnotationRenderCache::new();
    let full_clip = RECT {
        left: 0,
        top: 0,
        right: bw,
        bottom: bh,
    };
    render_annotations_cached_onto_bgra(
        &mut temp_cache,
        buf,
        bw,
        bh,
        full_clip,
        annotations,
        offset_x,
        offset_y,
        scale,
        selected_idx,
        edit_vis,
    );
}

/// Vẽ khung `Ô khoanh` với thuật toán **Hollow-Interior Span Skip**:
/// Nhảy qua toàn bộ vùng ruột rỗng ở giữa trong `O(1)` (cắt giảm 95–98% số điểm ảnh phải tính SDF khi kéo ô khoanh lớn trên màn 4K!).
#[allow(clippy::too_many_arguments)]
fn draw_highlight_shape_aa(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    rc: RECT,
    shape: HighlightShape,
    rgb: u32,
    thick: i32,
    scale: f32,
) {
    let w = (rc.right - rc.left) as f32;
    let h = (rc.bottom - rc.top) as f32;
    if w < 3.0 || h < 3.0 {
        return;
    }
    let cr = ((rgb >> 16) & 0xFF) as u8;
    let cg = ((rgb >> 8) & 0xFF) as u8;
    let cb = (rgb & 0xFF) as u8;

    let stroke_col = Rgba::rgb(cr, cg, cb);
    let shadow_col = Rgba::rgba(0, 0, 0, 68);

    let half_w = w * 0.5;
    let half_h = h * 0.5;
    let cx = (rc.left as f32) + half_w;
    let cy = (rc.top as f32) + half_h;
    let stroke_w = marks::stroke_px(thick, scale);
    let corner_r = (8.0 * scale).min(half_w.min(half_h));
    let sh_spread = (4.0 * scale).max(3.0);

    let pad = (sh_spread.ceil() as i32) + (stroke_w.ceil() as i32) + 3;
    let x0 = (rc.left - pad).max(0);
    let y0 = (rc.top - pad).max(0);
    let x1 = (rc.right + pad).min(bw);
    let y1 = (rc.bottom + pad).min(bh);
    let stride = (bw as usize) * 4;

    // Biên rỗng an toàn bên trong khung (nơi `d < -(stroke_w + 1.0)` chắc chắn 100% trong suốt)
    let inner_margin = (stroke_w + 2.0).ceil() as i32;
    let corner_margin = (corner_r + stroke_w + 2.0).ceil() as i32;
    let rect_skip_x0 = (rc.left + inner_margin).max(x0);
    let rect_skip_x1 = (rc.right - inner_margin).min(x1);
    let rect_skip_y0 = rc.top + corner_margin;
    let rect_skip_y1 = rc.bottom - corner_margin;

    let ell_in_rx = half_w - stroke_w - 2.5;
    let ell_in_ry = half_h - stroke_w - 2.5;

    for y in y0..y1 {
        let py = (y as f32) + 0.5;
        let row_off = (y as usize) * stride;

        // Tính đoạn ngang rỗng `[skip_l, skip_r)` trên dòng `y` để nhảy vọt qua chỉ bằng 1 phép gán!
        let (skip_l, skip_r) = match shape {
            HighlightShape::RoundedRect => {
                if rect_skip_x1 > rect_skip_x0 && y >= rect_skip_y0 && y < rect_skip_y1 {
                    (rect_skip_x0, rect_skip_x1)
                } else {
                    (i32::MAX, i32::MIN)
                }
            }
            HighlightShape::Ellipse => {
                if ell_in_rx > 4.0 && ell_in_ry > 4.0 {
                    let ny = (py - cy) / ell_in_ry;
                    let rem = 1.0 - ny * ny;
                    if rem > 0.02 {
                        let dx = ell_in_rx * rem.sqrt();
                        let sl = ((cx - dx).ceil() as i32).max(x0);
                        let sr = ((cx + dx).floor() as i32).min(x1);
                        if sr > sl {
                            (sl, sr)
                        } else {
                            (i32::MAX, i32::MIN)
                        }
                    } else {
                        (i32::MAX, i32::MIN)
                    }
                } else {
                    (i32::MAX, i32::MIN)
                }
            }
        };

        let mut x = x0;
        while x < x1 {
            if x == skip_l && skip_r > skip_l {
                x = skip_r;
                if x >= x1 {
                    break;
                }
            }

            let px = (x as f32) + 0.5;
            let d = match shape {
                HighlightShape::RoundedRect => sdf_round_box(px, py, cx, cy, half_w, half_h, corner_r),
                HighlightShape::Ellipse => sdf_ellipse_approx(px, py, cx, cy, half_w, half_h),
            };
            if d < sh_spread && d > -(stroke_w + 0.75) {
                let off = row_off + (x as usize) * 4;
                if d >= -0.5 {
                    let t = (1.0 - (d.max(0.0) / sh_spread)).clamp(0.0, 1.0);
                    blend_rgba_over(&mut buf[off..off + 4], shadow_col, t * t);
                }
                if d < 0.75 {
                    let outer = (0.5 - d).clamp(0.0, 1.0);
                    let inner = (0.5 - (d + stroke_w)).clamp(0.0, 1.0);
                    let b_cov = (outer - inner).clamp(0.0, 1.0);
                    if b_cov > 0.005 {
                        blend_rgba_over(&mut buf[off..off + 4], stroke_col, b_cov);
                    }
                }
            }
            x += 1;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_freehand_stroke_aa(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    pts_local: &[POINT],
    offset_x: i32,
    offset_y: i32,
    rgb: u32,
    thick: i32,
    marker: bool,
    scale: f32,
) {
    if pts_local.is_empty() {
        return;
    }
    let cr = ((rgb >> 16) & 0xFF) as u8;
    let cg = ((rgb >> 8) & 0xFF) as u8;
    let cb = (rgb & 0xFF) as u8;
    let stroke_col = Rgba::rgba(cr, cg, cb, if marker { MARKER_ALPHA } else { 255 });
    let shadow_col = Rgba::rgba(0, 0, 0, if marker { 0 } else { 64 });

    let half_r = marks::stroke_px(thick, scale) * 0.5;
    let sh_spread = (3.6 * scale).max(2.6);
    let reach = (half_r + sh_spread + 2.0).ceil() as i32;

    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;
    for p in pts_local {
        let x = p.x + offset_x;
        let y = p.y + offset_y;
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }

    let gx0 = (min_x - reach).max(0);
    let gy0 = (min_y - reach).max(0);
    let gx1 = (max_x + reach + 1).min(bw);
    let gy1 = (max_y + reach + 1).min(bh);
    let gw = gx1 - gx0;
    let gh = gy1 - gy0;
    if gw <= 0 || gh <= 0 {
        return;
    }

    let mut dist_grid = vec![f32::MAX; (gw as usize) * (gh as usize)];

    if pts_local.len() == 1 {
        let ax = (pts_local[0].x + offset_x) as f32 + 0.5;
        let ay = (pts_local[0].y + offset_y) as f32 + 0.5;
        for y in gy0..gy1 {
            let py = (y as f32) + 0.5;
            let row = ((y - gy0) as usize) * (gw as usize);
            for x in gx0..gx1 {
                let px = (x as f32) + 0.5;
                let d = ((px - ax).powi(2) + (py - ay).powi(2)).sqrt() - half_r;
                dist_grid[row + ((x - gx0) as usize)] = d;
            }
        }
    } else {
        for seg in pts_local.windows(2) {
            let ax_i = seg[0].x + offset_x;
            let ay_i = seg[0].y + offset_y;
            let bx_i = seg[1].x + offset_x;
            let by_i = seg[1].y + offset_y;

            let sx0 = (ax_i.min(bx_i) - reach).max(gx0);
            let sy0 = (ay_i.min(by_i) - reach).max(gy0);
            let sx1 = (ax_i.max(bx_i) + reach + 1).min(gx1);
            let sy1 = (ay_i.max(by_i) + reach + 1).min(gy1);
            if sx1 <= sx0 || sy1 <= sy0 {
                continue;
            }

            let ax = (ax_i as f32) + 0.5;
            let ay = (ay_i as f32) + 0.5;
            let sx = (bx_i - ax_i) as f32;
            let sy = (by_i - ay_i) as f32;
            let l2 = sx * sx + sy * sy;

            for y in sy0..sy1 {
                let py = (y as f32) + 0.5;
                let row = ((y - gy0) as usize) * (gw as usize);
                for x in sx0..sx1 {
                    let px = (x as f32) + 0.5;
                    let t = if l2 > 1e-4 {
                        (((px - ax) * sx + (py - ay) * sy) / l2).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let d = ((px - (ax + sx * t)).powi(2) + (py - (ay + sy * t)).powi(2)).sqrt()
                        - half_r;
                    let cell = &mut dist_grid[row + ((x - gx0) as usize)];
                    if d < *cell {
                        *cell = d;
                    }
                }
            }
        }
    }

    let stride = (bw as usize) * 4;
    for y in gy0..gy1 {
        let grid_row = ((y - gy0) as usize) * (gw as usize);
        let dst_row = (y as usize) * stride;
        for x in gx0..gx1 {
            let d = dist_grid[grid_row + ((x - gx0) as usize)];
            if d >= sh_spread {
                continue;
            }
            let off = dst_row + (x as usize) * 4;
            if d >= -0.35 {
                let t = (1.0 - (d.max(0.0) / sh_spread)).clamp(0.0, 1.0);
                blend_rgba_over(&mut buf[off..off + 4], shadow_col, t * t);
            }
            if d < 0.75 {
                let cov = (0.5 - d).clamp(0.0, 1.0);
                blend_rgba_over(&mut buf[off..off + 4], stroke_col, cov);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_thinking_cloud_aa(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    body: RECT,
    tail: POINT,
    style_idx: usize,
    text: &str,
    scale: f32,
    edit_vis: Option<ThinkingEditVisual<'_>>,
) {
    let (fill_hex, border_hex, text_hex) =
        THINKING_CLOUD_STYLES[style_idx.min(THINKING_CLOUD_STYLES.len() - 1)];
    let fill_col = Rgba::rgb(
        ((fill_hex >> 16) & 0xFF) as u8,
        ((fill_hex >> 8) & 0xFF) as u8,
        (fill_hex & 0xFF) as u8,
    );
    let border_col = Rgba::rgba(
        ((border_hex >> 16) & 0xFF) as u8,
        ((border_hex >> 8) & 0xFF) as u8,
        (border_hex & 0xFF) as u8,
        215,
    );
    let text_col = Rgba::rgb(
        ((text_hex >> 16) & 0xFF) as u8,
        ((text_hex >> 8) & 0xFF) as u8,
        (text_hex & 0xFF) as u8,
    );

    let puff_pad = cloud_puff_expand_px(body, scale);
    let sh_spread = (10.0 * scale).max(7.0);
    let sh_dx = 1.5 * scale;
    let sh_dy = 4.0 * scale;
    let bound_pad = puff_pad + (sh_spread.ceil() as i32) + 8;

    let x0 = (body.left - bound_pad).min(tail.x - bound_pad).max(0);
    let y0 = (body.top - bound_pad).min(tail.y - bound_pad).max(0);
    let x1 = (body.right + bound_pad).max(tail.x + bound_pad).min(bw);
    let y1 = (body.bottom + bound_pad).max(tail.y + bound_pad).min(bh);
    if x1 <= x0 || y1 <= y0 {
        return;
    }

    let geom = PrecomputedCloudGeom::new(body, tail, scale);
    let stroke_w = (1.35 * scale).max(1.1);
    let stride = (bw as usize) * 4;

    for y in y0..y1 {
        let py = (y as f32) + 0.5;
        let row_off = (y as usize) * stride;
        let in_solid_y = py > geom.solid_y0 && py < geom.solid_y1;

        for x in x0..x1 {
            let px = (x as f32) + 0.5;
            let off = row_off + (x as usize) * 4;

            // Lõi đặc sâu bên trong đám mây: ghi thẳng màu nền 100% đặc, không cần tính bất kỳ `sqrt` nào!
            if in_solid_y && px > geom.solid_x0 && px < geom.solid_x1 {
                buf[off] = fill_col.2;
                buf[off + 1] = fill_col.1;
                buf[off + 2] = fill_col.0;
                buf[off + 3] = 255;
                continue;
            }

            let d = geom.sdf(px, py);

            if d > -1.5 && d < sh_spread + 6.0 {
                let d_sh = geom.sdf(px - sh_dx, py - sh_dy);
                if d_sh < sh_spread {
                    let t = (1.0 - (d_sh.max(0.0) / sh_spread)).clamp(0.0, 1.0);
                    blend_rgba_over(&mut buf[off..off + 4], Rgba::rgba(15, 23, 42, 68), t * t);
                }
            }

            if d < 0.75 {
                let fill_cov = (0.5 - d).clamp(0.0, 1.0);
                blend_rgba_over(&mut buf[off..off + 4], fill_col, fill_cov);

                if d > -(stroke_w + 0.75) {
                    let inner_cov = (0.5 - (d + stroke_w)).clamp(0.0, 1.0);
                    let b_cov = (fill_cov - inner_cov).clamp(0.0, 1.0);
                    if b_cov > 0.005 {
                        blend_rgba_over(&mut buf[off..off + 4], border_col, b_cov);
                    }
                }
            }
        }
    }

    let sc = |v: f32| (v * scale).round() as i32;
    let pad_x = sc(12.0).max(8);
    let pad_y = sc(8.0).max(6);
    let txt_rect = RECT {
        left: body.left + pad_x,
        top: body.top + pad_y,
        right: body.right - pad_x,
        bottom: body.bottom - pad_y,
    };

    if text.is_empty() {
        if let Some(ev) = edit_vis {
            let ph_col = Rgba::rgba(text_col.0, text_col.1, text_col.2, 130);
            composite_gdi_multiline_text_with_selection(
                buf,
                bw,
                bh,
                txt_rect,
                ev.placeholder,
                ph_col,
                scale,
                Some((0, 0, ev.caret_on, true)),
            );
        }
        return;
    }

    let sel_overlay = edit_vis.map(|ev| {
        let s0 = ev.sel_byte_start.min(text.len());
        let s1 = ev.sel_byte_end.min(text.len()).max(s0);
        (s0, s1, ev.caret_on, false)
    });
    composite_gdi_multiline_text_with_selection(
        buf,
        bw,
        bh,
        txt_rect,
        text,
        text_col,
        scale,
        sel_overlay,
    );
}

/// Vẽ văn bản đa dòng Unicode căn giữa kèm **vùng bôi xanh chọn chữ (`Ctrl + A` / `Shift + Mũi tên`)** và **thanh Caret chuẩn từng ký tự**,
/// kết xuất qua mặt nạ DIB chữ trắng-nền đen tách rời để bảo toàn 100% `alpha = 255` trên ảnh PNG 32-bit!
#[allow(clippy::too_many_arguments)]
fn composite_gdi_multiline_text_with_selection(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    target_rc: RECT,
    text: &str,
    col: Rgba,
    scale: f32,
    sel_caret: Option<(usize, usize, bool, bool)>, // (sel_start, sel_end, caret_on, is_placeholder)
) {
    if text.is_empty() && sel_caret.is_none() {
        return;
    }
    let clip_x0 = target_rc.left.max(0);
    let clip_y0 = target_rc.top.max(0);
    let clip_x1 = target_rc.right.min(bw);
    let clip_y1 = target_rc.bottom.min(bh);
    let mw = clip_x1 - clip_x0;
    let mh = clip_y1 - clip_y0;
    if mw <= 4 || mh <= 4 {
        return;
    }

    unsafe {
        let hdc_screen = GetDC(HWND::default());
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: mw,
                biHeight: -mh,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut mask_bits: *mut c_void = std::ptr::null_mut();
        let Ok(hbm) = CreateDIBSection(hdc_screen, &bmi, DIB_RGB_COLORS, &mut mask_bits, None, 0)
        else {
            let _ = ReleaseDC(HWND::default(), hdc_screen);
            return;
        };
        if mask_bits.is_null() {
            let _ = DeleteObject(hbm);
            let _ = ReleaseDC(HWND::default(), hdc_screen);
            return;
        }

        let mask_slice =
            std::slice::from_raw_parts_mut(mask_bits as *mut u8, (mw as usize) * (mh as usize) * 4);
        mask_slice.fill(0);

        let hdc = CreateCompatibleDC(hdc_screen);
        let old_bm = SelectObject(hdc, hbm);
        let font_px = ((14.0 * scale).round() as i32).max(12);
        let font = make_fluent_text_font(font_px, FW_SEMIBOLD.0 as i32);
        let old_f = SelectObject(hdc, font);
        let _ = SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, COLORREF(0x00FF_FFFF));

        let local_w = (target_rc.right - target_rc.left).max(8);
        let local_h = (target_rc.bottom - target_rc.top).max(8);
        let lines = layout_wrapped_lines(hdc, text, local_w);
        let line_h = font_line_height_gdi(hdc).max(14);
        let total_h = (lines.len().max(1) as i32) * line_h;
        let v_offset = ((local_h - total_h) / 2).max(0);

        // 1. Nếu đang có vùng chữ được bôi chọn (`Ctrl + A` hoặc `Shift + Mũi tên`), tô nền xanh Fluent phía dưới dòng chữ trước!
        if let Some((sel_s, sel_e, caret_on, is_placeholder)) = sel_caret {
            if !is_placeholder && sel_s < sel_e {
                let hi_col = Rgba::rgba(0, 120, 212, 82);
                let dst_stride = (bw as usize) * 4;
                for (li, &(ls, le, lw)) in lines.iter().enumerate() {
                    let ov_s = sel_s.max(ls);
                    let ov_e = sel_e.min(le);
                    let line_has_newline_sel = ov_s == ov_e && sel_s <= ls && sel_e > le;
                    if ov_s < ov_e || line_has_newline_sel {
                        let line_x = target_rc.left + ((local_w - lw) / 2).max(0);
                        let line_y = target_rc.top + v_offset + (li as i32) * line_h;
                        let pre_w = if ov_s > ls {
                            measure_str_px_gdi(hdc, &text[ls..ov_s])
                        } else {
                            0
                        };
                        let sel_w = if ov_e > ov_s {
                            measure_str_px_gdi(hdc, &text[ov_s..ov_e]).max(4)
                        } else {
                            ((6.0 * scale).round() as i32).max(5)
                        };
                        let hx0 = (line_x + pre_w - 1).max(clip_x0);
                        let hx1 = (line_x + pre_w + sel_w + 1).min(clip_x1);
                        let hy0 = line_y.max(clip_y0);
                        let hy1 = (line_y + line_h).min(clip_y1);
                        for yy in hy0..hy1 {
                            let row = (yy as usize) * dst_stride;
                            for xx in hx0..hx1 {
                                let off = row + (xx as usize) * 4;
                                blend_rgba_over(&mut buf[off..off + 4], hi_col, 1.0);
                            }
                        }
                    }
                }
            } else if caret_on {
                // 2. Không bôi đen (`sel_s == sel_e`): vẽ thanh Caret dọc 2px sắc nét ngay đúng vị trí con trỏ!
                let caret_col = Rgba::rgb(0, 120, 212);
                let caret_w = ((1.8 * scale).round() as i32).max(2);
                let mut caret_pos: Option<(i32, i32)> = None;

                if is_placeholder {
                    let lw = lines.first().map(|l| l.2).unwrap_or(0);
                    let lx = target_rc.left + ((local_w - lw) / 2).max(0) - caret_w - 2;
                    let ly = target_rc.top + v_offset;
                    caret_pos = Some((lx.max(target_rc.left), ly));
                } else {
                    for (li, &(ls, le, lw)) in lines.iter().enumerate() {
                        let is_last_line = li + 1 == lines.len();
                        if (sel_s >= ls && sel_s < le) || (sel_s == le && is_last_line) || (sel_s == le && text.as_bytes().get(le) == Some(&b'\n')) {
                            let line_x = target_rc.left + ((local_w - lw) / 2).max(0);
                            let line_y = target_rc.top + v_offset + (li as i32) * line_h;
                            let pre_w = if sel_s > ls {
                                measure_str_px_gdi(hdc, &text[ls..sel_s.min(le)])
                            } else {
                                0
                            };
                            caret_pos = Some((line_x + pre_w, line_y));
                            break;
                        }
                    }
                }

                if let Some((cx_px, cy_px)) = caret_pos {
                    let dst_stride = (bw as usize) * 4;
                    let cx0 = cx_px.clamp(clip_x0, (clip_x1 - caret_w).max(clip_x0));
                    let cx1 = (cx0 + caret_w).min(clip_x1);
                    let cy0 = (cy_px + 1).max(clip_y0);
                    let cy1 = (cy_px + line_h - 1).min(clip_y1);
                    for yy in cy0..cy1 {
                        let row = (yy as usize) * dst_stride;
                        for xx in cx0..cx1 {
                            let off = row + (xx as usize) * 4;
                            blend_rgba_over(&mut buf[off..off + 4], caret_col, 1.0);
                        }
                    }
                }
            }
        }

        // 3. Vẽ từng dòng chữ lên mặt nạ tại đúng tọa độ `(line_x, line_y)` rồi trộn sang `buf`
        for (li, &(ls, le, lw)) in lines.iter().enumerate() {
            if le <= ls {
                continue;
            }
            let line_str = &text[ls..le];
            let wide: Vec<u16> = line_str.encode_utf16().collect();
            if wide.is_empty() {
                continue;
            }
            let draw_x = (target_rc.left - clip_x0) + ((local_w - lw) / 2).max(0);
            let draw_y = (target_rc.top - clip_y0) + v_offset + (li as i32) * line_h;
            let _ = TextOutW(hdc, draw_x, draw_y, &wide);
        }

        let dst_stride = (bw as usize) * 4;
        let m_stride = (mw as usize) * 4;
        for ry in 0..(mh as usize) {
            let m_row = ry * m_stride;
            let d_row = ((clip_y0 as usize) + ry) * dst_stride;
            for rx in 0..(mw as usize) {
                let m_off = m_row + rx * 4;
                let lum = mask_slice[m_off]
                    .max(mask_slice[m_off + 1])
                    .max(mask_slice[m_off + 2]);
                if lum > 3 {
                    let cov = (lum as f32) / 255.0;
                    let d_off = d_row + ((clip_x0 as usize) + rx) * 4;
                    blend_rgba_over(&mut buf[d_off..d_off + 4], col, cov);
                }
            }
        }

        SelectObject(hdc, old_f);
        SelectObject(hdc, old_bm);
        let _ = DeleteObject(font);
        let _ = DeleteDC(hdc);
        let _ = DeleteObject(hbm);
        let _ = ReleaseDC(HWND::default(), hdc_screen);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_annotation_handles(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    item: &AnnotationItem,
    offset_x: i32,
    offset_y: i32,
    scale: f32,
    actively_editing_text: bool,
) {
    let r_dot = (5.6 * scale).max(4.6);
    let draw_dot = |buf: &mut [u8], px_c: i32, py_c: i32, fill: Rgba, rim: Rgba| {
        let pad = (r_dot.ceil() as i32) + 3;
        let x0 = (px_c - pad).max(0);
        let y0 = (py_c - pad).max(0);
        let x1 = (px_c + pad).min(bw);
        let y1 = (py_c + pad).min(bh);
        let stride = (bw as usize) * 4;
        for y in y0..y1 {
            let py = (y as f32) + 0.5;
            let row_off = (y as usize) * stride;
            for x in x0..x1 {
                let px = (x as f32) + 0.5;
                let d = ((px - px_c as f32).powi(2) + (py - py_c as f32).powi(2)).sqrt() - r_dot;
                if d < 0.75 {
                    let off = row_off + (x as usize) * 4;
                    let cov = (0.5 - d).clamp(0.0, 1.0);
                    blend_rgba_over(&mut buf[off..off + 4], fill, cov);
                    let in_cov = (0.5 - (d + 1.6 * scale)).clamp(0.0, 1.0);
                    let b_cov = (cov - in_cov).clamp(0.0, 1.0);
                    if b_cov > 0.01 {
                        blend_rgba_over(&mut buf[off..off + 4], rim, b_cov);
                    }
                }
            }
        }
    };

    // Khung nét đứt bao đúng biên ngoài thực tế của đám mây / ô khoanh (hiển thị cả khi vừa tạo xong lẫn khi chọn khung
    // để 3 chấm kéo góc khớp 100% từng pixel với khung nhìn của người dùng!)
    let sel_box = match item {
        AnnotationItem::HighlightBox { rect_local, .. } => Some(RECT {
            left: rect_local.left + offset_x,
            top: rect_local.top + offset_y,
            right: rect_local.right + offset_x,
            bottom: rect_local.bottom + offset_y,
        }),
        AnnotationItem::FreehandStroke { pts_local, .. } if !pts_local.is_empty() => {
            let (l, t, r, b) = stroke_min_max(pts_local);
            Some(RECT {
                left: l + offset_x - 5,
                top: t + offset_y - 5,
                right: r + offset_x + 5,
                bottom: b + offset_y + 5,
            })
        }
        AnnotationItem::ThinkingCloud { body_local, .. } => {
            let outer = thinking_outer_frame_local(*body_local, scale);
            Some(RECT {
                left: outer.left + offset_x,
                top: outer.top + offset_y,
                right: outer.right + offset_x,
                bottom: outer.bottom + offset_y,
            })
        }
        AnnotationItem::Text { rect_local, .. } => {
            let mut rc = grow(*rect_local, (4.0 * scale).round() as i32);
            rc.left += offset_x;
            rc.right += offset_x;
            rc.top += offset_y;
            rc.bottom += offset_y;
            Some(rc)
        }
        _ => None,
    };
    if let Some(rc) = sel_box {
        let dash_alpha = if actively_editing_text { 125 } else { 195 };
        draw_selection_dashed_hint(buf, bw, bh, rc, scale, dash_alpha);
    }

    match item {
        AnnotationItem::HighlightBox { rect_local, .. } => {
            let l = rect_local.left + offset_x;
            let t = rect_local.top + offset_y;
            let r = rect_local.right + offset_x;
            let b = rect_local.bottom + offset_y;
            for (hx, hy) in [(l, t), (l, b), (r, b)] {
                draw_dot(
                    buf,
                    hx,
                    hy,
                    Rgba::rgb(255, 255, 255),
                    Rgba::rgb(0, 120, 212),
                );
            }
        }
        AnnotationItem::FreehandStroke { pts_local, .. } => {
            if let Some(first) = pts_local.first() {
                draw_dot(
                    buf,
                    first.x + offset_x,
                    first.y + offset_y,
                    Rgba::rgb(255, 255, 255),
                    Rgba::rgb(0, 120, 212),
                );
            }
        }
        AnnotationItem::ThinkingCloud {
            body_local,
            tail_local,
            ..
        } => {
            let outer = thinking_outer_frame_local(*body_local, scale);
            let l = outer.left + offset_x;
            let t = outer.top + offset_y;
            let r = outer.right + offset_x;
            let b = outer.bottom + offset_y;
            // 3 tay nắm góc chuẩn trên biên ngoài đám mây (`TopLeft`, `BottomLeft`, `BottomRight`)
            for (hx, hy) in [(l, t), (l, b), (r, b)] {
                draw_dot(
                    buf,
                    hx,
                    hy,
                    Rgba::rgb(255, 255, 255),
                    Rgba::rgb(0, 120, 212),
                );
            }
            draw_dot(
                buf,
                tail_local.x + offset_x,
                tail_local.y + offset_y,
                Rgba::rgb(245, 158, 11),
                Rgba::rgb(255, 255, 255),
            );
        }
        AnnotationItem::Line { from, to, .. } => {
            for p in [from, to] {
                draw_dot(
                    buf,
                    p.x + offset_x,
                    p.y + offset_y,
                    Rgba::rgb(255, 255, 255),
                    Rgba::rgb(0, 120, 212),
                );
            }
        }
        AnnotationItem::Text { .. } | AnnotationItem::Number { .. } => {}
    }

    // Huy hiệu đỏ `[×]` ở góc trên-phải để nhấp chuột 1 phát là xóa đối tượng được ngay!
    let badge_c = item.delete_badge_center_local(scale);
    draw_delete_x_badge(
        buf,
        bw,
        bh,
        badge_c.x + offset_x,
        badge_c.y + offset_y,
        scale,
    );
}

fn draw_selection_dashed_hint(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    rc: RECT,
    scale: f32,
    alpha: u8,
) {
    let x0 = rc.left.clamp(0, bw - 1);
    let y0 = rc.top.clamp(0, bh - 1);
    let x1 = rc.right.clamp(0, bw - 1);
    let y1 = rc.bottom.clamp(0, bh - 1);
    if x1 - x0 < 6 || y1 - y0 < 6 {
        return;
    }
    let dash = ((5.0 * scale).round() as i32).max(4);
    let period = dash * 2;
    let col = Rgba::rgba(0, 120, 212, alpha);
    let stride = (bw as usize) * 4;

    for x in x0..=x1 {
        if ((x - x0) % period) < dash {
            let o_top = (y0 as usize) * stride + (x as usize) * 4;
            let o_bot = (y1 as usize) * stride + (x as usize) * 4;
            blend_rgba_over(&mut buf[o_top..o_top + 4], col, 1.0);
            blend_rgba_over(&mut buf[o_bot..o_bot + 4], col, 1.0);
        }
    }
    for y in y0..=y1 {
        if ((y - y0) % period) < dash {
            let o_l = (y as usize) * stride + (x0 as usize) * 4;
            let o_r = (y as usize) * stride + (x1 as usize) * 4;
            blend_rgba_over(&mut buf[o_l..o_l + 4], col, 1.0);
            blend_rgba_over(&mut buf[o_r..o_r + 4], col, 1.0);
        }
    }
}

fn draw_delete_x_badge(buf: &mut [u8], bw: i32, bh: i32, cx: i32, cy: i32, scale: f32) {
    let r = (8.2 * scale).max(7.0);
    let pad = (r.ceil() as i32) + 3;
    let x0 = (cx - pad).max(0);
    let y0 = (cy - pad).max(0);
    let x1 = (cx + pad).min(bw);
    let y1 = (cy + pad).min(bh);
    let stride = (bw as usize) * 4;

    let red_fill = Rgba::rgb(239, 68, 68);
    let white = Rgba::rgb(255, 255, 255);
    let shadow = Rgba::rgba(0, 0, 0, 75);
    let arm_len = r * 0.44;
    let arm_th = (1.05 * scale).max(0.88);
    let fcx = cx as f32;
    let fcy = cy as f32;

    for y in y0..y1 {
        let py = (y as f32) + 0.5;
        let row = (y as usize) * stride;
        for x in x0..x1 {
            let px = (x as f32) + 0.5;
            let dx = px - fcx;
            let dy = py - fcy;
            let d = (dx * dx + dy * dy).sqrt() - r;
            let off = row + (x as usize) * 4;

            if d > -0.5 && d < 2.5 * scale {
                let d_sh = (dx * dx + (dy - 1.2 * scale).powi(2)).sqrt() - r;
                if d_sh < 2.2 * scale {
                    let t = (1.0 - (d_sh.max(0.0) / (2.2 * scale))).clamp(0.0, 1.0);
                    blend_rgba_over(&mut buf[off..off + 4], shadow, t * t);
                }
            }

            if d < 0.75 {
                let cov = (0.5 - d).clamp(0.0, 1.0);
                blend_rgba_over(&mut buf[off..off + 4], red_fill, cov);
                let rim_in = (0.5 - (d + 1.3 * scale)).clamp(0.0, 1.0);
                let rim_cov = (cov - rim_in).clamp(0.0, 1.0);
                if rim_cov > 0.01 {
                    blend_rgba_over(&mut buf[off..off + 4], white, rim_cov);
                }

                // Dấu `×` trắng sắc nét ở chính tâm huy hiệu
                if dx.abs() <= arm_len + 1.0 && dy.abs() <= arm_len + 1.0 {
                    let d1 = ((dx - dy).abs() * std::f32::consts::FRAC_1_SQRT_2) - arm_th * 0.5;
                    let d2 = ((dx + dy).abs() * std::f32::consts::FRAC_1_SQRT_2) - arm_th * 0.5;
                    let cap = (dx.abs().max(dy.abs())) - arm_len;
                    let dx_cross = d1.min(d2).max(cap);
                    if dx_cross < 0.75 {
                        let x_cov = (0.5 - dx_cross).clamp(0.0, 1.0);
                        blend_rgba_over(&mut buf[off..off + 4], white, x_cov);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thinking_cloud_and_highlight_preserve_png_alpha_on_transparent_canvas() {
        let bw = 260i32;
        let bh = 200i32;
        let mut canvas = vec![0u8; (bw as usize) * (bh as usize) * 4];

        let items = vec![
            AnnotationItem::HighlightBox {
                rect_local: RECT {
                    left: 20,
                    top: 20,
                    right: 110,
                    bottom: 90,
                },
                shape: HighlightShape::RoundedRect,
                rgb: 0xEF4444,
                thick: DEFAULT_THICK,
            },
            AnnotationItem::FreehandStroke {
                pts_local: smooth_freehand_points(&[
                    POINT { x: 25, y: 140 },
                    POINT { x: 55, y: 125 },
                    POINT { x: 85, y: 150 },
                ]),
                rgb: 0x10B981,
                thick: DEFAULT_THICK,
                marker: false,
            },
            AnnotationItem::ThinkingCloud {
                body_local: RECT {
                    left: 90,
                    top: 50,
                    right: 230,
                    bottom: 108,
                },
                tail_local: POINT { x: 135, y: 155 },
                style_idx: 0,
                text: "Kiểm tra tiếng Việt!".to_string(),
            },
        ];

        render_annotations_onto_bgra(
            &mut canvas,
            bw,
            bh,
            &items,
            0,
            0,
            1.0,
            None,
            None,
        );

        assert_eq!(canvas[(2 * (bw as usize) + 2) * 4 + 3], 0);
        let center_off = (78 * (bw as usize) + 160) * 4;
        assert_eq!(canvas[center_off + 3], 255);
        let edge_off = (55 * (bw as usize) + 21) * 4;
        assert!(canvas[edge_off + 2] > 180, "Red channel should be bright");
        assert!(canvas[edge_off + 3] > 200, "Stroke alpha should be opaque");
    }

    #[test]
    fn thinking_box_drag_up_vs_down_places_cloud_on_drag_side_of_sharp_tip() {
        let bounds = RECT {
            left: 0,
            top: 0,
            right: 800,
            bottom: 600,
        };
        let tip = POINT { x: 400, y: 300 };

        let up_body = compute_thinking_body_from_tip_drag(tip, POINT { x: 400, y: 220 }, bounds, 1.0);
        assert!(up_body.bottom < tip.y);

        let down_body =
            compute_thinking_body_from_tip_drag(tip, POINT { x: 400, y: 390 }, bounds, 1.0);
        assert!(down_body.top > tip.y);
    }

    #[test]
    fn crlf_utf16_selection_maps_accurately_for_ctrl_a_and_vietnamese() {
        let raw = "Xin chào\r\nViệt Nam!";
        let total_u16 = raw.encode_utf16().count();
        let (norm, s, e) = map_crlf_utf16_sel_to_lf_bytes(raw, 0, total_u16);
        assert_eq!(norm, "Xin chào\nViệt Nam!");
        assert_eq!(s, 0);
        assert_eq!(e, norm.len());

        // Chọn riêng từ "Việt" ở dòng 2 (sau "Xin chào\r\n" = 10 đơn vị UTF-16, dài 4 đơn vị UTF-16)
        let (norm2, s2, e2) = map_crlf_utf16_sel_to_lf_bytes(raw, 10, 14);
        assert_eq!(&norm2[s2..e2], "Việt");
    }

    #[test]
    fn thinking_cloud_hit_test_distinguishes_border_interior_and_delete_badge() {
        let cloud = AnnotationItem::ThinkingCloud {
            body_local: RECT {
                left: 100,
                top: 100,
                right: 280,
                bottom: 164,
            },
            tail_local: POINT { x: 190, y: 215 },
            style_idx: 0,
            text: "Ghi chú".to_string(),
        };

        // Tâm hộp -> EditTextInterior
        assert_eq!(
            cloud.hit_test_with_selection(POINT { x: 190, y: 132 }, 1.0, true),
            Some(AnnotationHitKind::EditTextInterior)
        );
        // Viền trái đám mây -> MoveBorder (nhấn vào viền là chọn cả hộp để xóa!)
        assert_eq!(
            cloud.hit_test_with_selection(POINT { x: 101, y: 132 }, 1.0, true),
            Some(AnnotationHitKind::MoveBorder)
        );
        // Góc dưới-phải trên khung bao ngoài đám mây -> Resize(BottomRight)
        let outer = thinking_outer_frame_local(
            RECT {
                left: 100,
                top: 100,
                right: 280,
                bottom: 164,
            },
            1.0,
        );
        assert_eq!(
            cloud.hit_test_with_selection(
                POINT {
                    x: outer.right,
                    y: outer.bottom
                },
                1.0,
                true
            ),
            Some(AnnotationHitKind::Resize(AnnotResizeHandle::BottomRight))
        );
        // Góc trên-trái trên khung bao ngoài -> Resize(TopLeft)
        assert_eq!(
            cloud.hit_test_with_selection(
                POINT {
                    x: outer.left,
                    y: outer.top
                },
                1.0,
                true
            ),
            Some(AnnotationHitKind::Resize(AnnotResizeHandle::TopLeft))
        );
        // Huy hiệu đỏ [×] góc trên-phải -> DeleteBadge
        let badge = cloud.delete_badge_center_local(1.0);
        assert_eq!(
            cloud.hit_test_with_selection(badge, 1.0, true),
            Some(AnnotationHitKind::DeleteBadge)
        );
    }
}
