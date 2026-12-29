//! Arrow, line, plain text and step-number marks: geometry, sizes and drawing.
use super::*;
use crate::fluent_gfx::make_fluent_text_font;

/// Default pen thickness in DIP. Matches the original fixed stroke.
pub const DEFAULT_THICK: i32 = 3;

/// Thickness of each tool family, in DIP, changed with the mouse wheel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolSizes {
    stroke: i32,
    marker: i32,
    text: i32,
    number: i32,
}

impl Default for ToolSizes {
    fn default() -> Self {
        Self {
            stroke: DEFAULT_THICK,
            marker: 16,
            text: 20,
            number: 28,
        }
    }
}

impl ToolSizes {
    pub fn get(&self, tool: AnnotationTool) -> i32 {
        match tool {
            AnnotationTool::Marker => self.marker,
            AnnotationTool::Text => self.text,
            AnnotationTool::Number => self.number,
            _ => self.stroke,
        }
    }

    pub fn set(&mut self, tool: AnnotationTool, value: i32) {
        match tool {
            AnnotationTool::Marker => self.marker = value,
            AnnotationTool::Text => self.text = value,
            AnnotationTool::Number => self.number = value,
            _ => self.stroke = value,
        }
    }
}

/// One-click sizes offered under the toolbar. Each list includes the tool's default.
pub fn size_presets(tool: AnnotationTool) -> &'static [i32] {
    match tool {
        AnnotationTool::None | AnnotationTool::ThinkingCloud => &[],
        AnnotationTool::Marker => &[10, 16, 26, 40],
        AnnotationTool::Text => &[14, 20, 32, 48],
        AnnotationTool::Number => &[20, 28, 40, 56],
        _ => &[2, 3, 6, 10],
    }
}

/// One wheel notch. Speech balloons size themselves, so they have no step.
pub fn step_size(tool: AnnotationTool, value: i32, notches: i32) -> Option<i32> {
    let (step, low, high) = match tool {
        AnnotationTool::None | AnnotationTool::ThinkingCloud => return None,
        AnnotationTool::Marker => (2, 6, 60),
        AnnotationTool::Text => (2, 10, 120),
        AnnotationTool::Number => (2, 16, 80),
        _ => (1, 1, 20),
    };
    Some((value + notches * step).clamp(low, high))
}

#[inline]
pub(super) fn stroke_px(thick: i32, scale: f32) -> f32 {
    (thick as f32 * scale).max(thick as f32 * 0.8)
}

pub(super) fn color(rgb: u32) -> Rgba {
    Rgba::rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

fn is_pale(c: Rgba) -> bool {
    c.0 as u32 * 299 + c.1 as u32 * 587 + c.2 as u32 * 114 > 170_000
}

/// Snap to the nearest 45 degrees while Shift is held.
pub fn snap_45(from: POINT, to: POINT) -> POINT {
    let (dx, dy) = ((to.x - from.x) as f32, (to.y - from.y) as f32);
    let len = dx.hypot(dy);
    let step = std::f32::consts::FRAC_PI_4;
    let angle = (dy.atan2(dx) / step).round() * step;
    POINT {
        x: from.x + (len * angle.cos()).round() as i32,
        y: from.y + (len * angle.sin()).round() as i32,
    }
}

/// Number for the next step badge. Derived from the marks so undo needs no counter.
pub fn next_number(items: &[AnnotationItem]) -> u32 {
    let highest = items.iter().filter_map(|it| match it {
        AnnotationItem::Number { n, .. } => Some(*n),
        _ => None,
    });
    highest.max().unwrap_or(0) + 1
}

// ---- Arrow and line ----

fn arrow_head(thick: i32, scale: f32, len: f32) -> (f32, f32) {
    let w = stroke_px(thick, scale);
    let head = (w * 5.0 + 6.0 * scale).min(len * 0.7);
    (head, head * 0.42)
}

/// Farthest distance the drawing reaches from its axis.
pub(super) fn line_reach(thick: i32, scale: f32, arrow: bool) -> i32 {
    let half = stroke_px(thick, scale) * 0.5;
    let head = if arrow { arrow_head(thick, scale, f32::MAX).1 } else { 0.0 };
    half.max(head).ceil() as i32
}

/// Signed distance to a tapered arrow lying on the +x axis, `q.1 >= 0`.
fn arrow_sdf(q: (f32, f32), len: f32, w: f32, head: (f32, f32)) -> f32 {
    let neck = len - head.0 * 0.8;
    let outline = [
        (0.0, 0.0),
        (0.0, w * 0.22),
        (neck, w * 0.55),
        (len - head.0, head.1),
        (len, 0.0),
    ];
    let mut best = f32::MAX;
    let mut inside = false;
    for i in 0..outline.len() {
        let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
        if (a.1 > q.1) != (b.1 > q.1) && q.0 < (b.0 - a.0) * (q.1 - a.1) / (b.1 - a.1) + a.0 {
            inside = !inside;
        }
        // The last edge is the symmetry axis, not part of the outline.
        if i + 1 < outline.len() {
            best = best.min(segment_distance(q, a, b));
        }
    }
    if inside {
        -best
    } else {
        best
    }
}

fn segment_distance(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (sx, sy) = (b.0 - a.0, b.1 - a.1);
    let l2 = sx * sx + sy * sy;
    let t = if l2 > 1e-4 {
        (((p.0 - a.0) * sx + (p.1 - a.1) * sy) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.0 - a.0 - sx * t).hypot(p.1 - a.1 - sy * t)
}

/// Visit only the pixels in the slanted band around a segment, so a long
/// diagonal does not cost its whole bounding box.
fn for_band(
    size: (i32, i32),
    a: (f32, f32),
    b: (f32, f32),
    reach: f32,
    mut visit: impl FnMut(usize, f32, f32, f32),
) {
    let len = (b.0 - a.0).hypot(b.1 - a.1);
    let (ux, uy) = if len > 1e-3 {
        ((b.0 - a.0) / len, (b.1 - a.1) / len)
    } else {
        (1.0, 0.0)
    };
    let y0 = ((a.1.min(b.1) - reach).floor() as i32).max(0);
    let y1 = ((a.1.max(b.1) + reach).ceil() as i32).min(size.1);
    for y in y0..y1 {
        let ry = y as f32 + 0.5 - a.1;
        let (mut lo, mut hi) = (a.0.min(b.0) - reach, a.0.max(b.0) + reach);
        // along = rx*ux + ry*uy must stay in [-reach, len+reach];
        // across = rx*uy - ry*ux must stay in [-reach, reach].
        for (k, c, min, max) in [
            (ux, ry * uy, -reach, len + reach),
            (uy, -ry * ux, -reach, reach),
        ] {
            if k.abs() > 1e-4 {
                let (p, q) = (a.0 + (min - c) / k, a.0 + (max - c) / k);
                lo = lo.max(p.min(q));
                hi = hi.min(p.max(q));
            } else if c < min || c > max {
                hi = f32::MIN;
            }
        }
        if hi < lo {
            continue;
        }
        let x0 = (lo.floor() as i32).max(0);
        let x1 = (hi.ceil() as i32 + 1).min(size.0);
        for x in x0..x1 {
            let rx = x as f32 + 0.5 - a.0;
            let off = (y as usize * size.0 as usize + x as usize) * 4;
            visit(off, rx * ux + ry * uy, (rx * uy - ry * ux).abs(), len);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_line(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    from: POINT,
    to: POINT,
    arrow: bool,
    rgb: u32,
    thick: i32,
    scale: f32,
) {
    let w = stroke_px(thick, scale);
    let col = color(rgb);
    let shadow = Rgba::rgba(0, 0, 0, 68);
    let spread = (4.0 * scale).max(3.0);
    let reach = line_reach(thick, scale, arrow) as f32 + spread + 1.0;
    let center = |p: POINT| (p.x as f32 + 0.5, p.y as f32 + 0.5);
    for_band((bw, bh), center(from), center(to), reach, |off, along, across, len| {
        let d = if arrow {
            // Round the corners slightly so the tip stays crisp but not jagged.
            arrow_sdf((along, across), len, w, arrow_head(thick, scale, len)) - 0.6 * scale
        } else {
            (along - along.clamp(0.0, len)).hypot(across) - w * 0.5
        };
        if d >= spread {
            return;
        }
        let px = &mut buf[off..off + 4];
        if d >= -0.5 {
            let t = 1.0 - d.max(0.0) / spread;
            blend_rgba_over(px, shadow, t * t);
        }
        if d < 0.5 {
            blend_rgba_over(px, col, (0.5 - d).clamp(0.0, 1.0));
        }
    });
}

pub(super) fn distance_to_line(pt: POINT, from: POINT, to: POINT) -> f32 {
    let f = |p: POINT| (p.x as f32, p.y as f32);
    segment_distance(f(pt), f(from), f(to))
}

// ---- Text ----

fn font_px(size: i32, scale: f32) -> i32 {
    ((size as f32 * scale).round() as i32).max(8)
}

/// Run `f` with the note font selected in a memory DC.
fn with_font<R>(px: i32, f: impl FnOnce(HDC) -> R) -> R {
    unsafe {
        let screen = GetDC(HWND::default());
        let dc = CreateCompatibleDC(screen);
        let font = make_fluent_text_font(px, FW_SEMIBOLD.0 as i32);
        let old = SelectObject(dc, font);
        let out = f(dc);
        SelectObject(dc, old);
        let _ = DeleteObject(font);
        let _ = DeleteDC(dc);
        let _ = ReleaseDC(HWND::default(), screen);
        out
    }
}

const NO_WRAP: i32 = i32::MAX / 4;

fn wrap_px(wrap: i32, scale: f32) -> i32 {
    if wrap > 0 {
        (wrap as f32 * scale) as i32
    } else {
        NO_WRAP
    }
}

/// Pixel size of a text mark. Lines break at Shift+Enter or when wider than `wrap` DIP.
pub fn measure_text(text: &str, size: i32, wrap: i32, scale: f32) -> (i32, i32) {
    let px = font_px(size, scale);
    with_font(px, |dc| unsafe {
        let lines = layout_wrapped_lines(dc, text, wrap_px(wrap, scale));
        let widest = lines.iter().map(|l| l.2).max().unwrap_or(0);
        (
            widest.max(px / 2),
            lines.len().max(1) as i32 * font_line_height_gdi(dc),
        )
    })
}

/// Grayscale coverage of `text`, padded on every side for overhanging glyphs.
struct Mask {
    pad: i32,
    w: i32,
    h: i32,
    cov: Vec<u8>,
}

impl Mask {
    fn at(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            0
        } else {
            self.cov[(y * self.w + x) as usize]
        }
    }
}

unsafe fn rasterize_text(
    dc: HDC,
    text: &str,
    lines: &[(usize, usize, i32)],
    line_h: i32,
    pad: i32,
) -> Option<Mask> {
    let w = lines.iter().map(|l| l.2).max().unwrap_or(0) + pad * 2;
    let h = lines.len() as i32 * line_h + pad * 2;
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
    let mut bits: *mut c_void = std::ptr::null_mut();
    let bitmap = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
    if bits.is_null() {
        let _ = DeleteObject(bitmap);
        return None;
    }
    let old = SelectObject(dc, bitmap);
    let _ = SetBkMode(dc, TRANSPARENT);
    SetTextColor(dc, COLORREF(0x00FF_FFFF));
    for (i, &(start, end, _)) in lines.iter().enumerate() {
        let wide: Vec<u16> = text[start..end].encode_utf16().collect();
        if !wide.is_empty() {
            let _ = TextOutW(dc, pad, pad + i as i32 * line_h, &wide);
        }
    }
    let _ = GdiFlush();
    let raw = std::slice::from_raw_parts(bits as *const u8, w as usize * h as usize * 4);
    let cov = raw
        .chunks_exact(4)
        .map(|p| ((p[0] as u32 + p[1] as u32 + p[2] as u32) / 3) as u8)
        .collect();
    SelectObject(dc, old);
    let _ = DeleteObject(bitmap);
    Some(Mask { pad, w, h, cov })
}

/// Blend the mask at `left, top`, optionally over a thin contrasting edge.
fn blend_mask(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    mask: &Mask,
    (left, top): (i32, i32),
    ink: Rgba,
    edge: Option<(Rgba, i32)>,
) {
    for y in 0..mask.h {
        let dy = top - mask.pad + y;
        if dy < 0 || dy >= bh {
            continue;
        }
        for x in 0..mask.w {
            let dx = left - mask.pad + x;
            if dx < 0 || dx >= bw {
                continue;
            }
            let off = (dy as usize * bw as usize + dx as usize) * 4;
            let cov = mask.at(x, y);
            if let Some((rim, r)) = edge.filter(|_| cov < 255) {
                let mut near = 0;
                for ky in -r..=r {
                    for kx in -r..=r {
                        if kx * kx + ky * ky <= r * r + 1 {
                            near = near.max(mask.at(x + kx, y + ky));
                        }
                    }
                }
                if near > 3 {
                    blend_rgba_over(&mut buf[off..off + 4], rim, near as f32 / 255.0);
                }
            }
            if cov > 3 {
                blend_rgba_over(&mut buf[off..off + 4], ink, cov as f32 / 255.0);
            }
        }
    }
}

fn fill_rect(buf: &mut [u8], bw: i32, bh: i32, rc: RECT, col: Rgba) {
    for y in rc.top.max(0)..rc.bottom.min(bh) {
        for x in rc.left.max(0)..rc.right.min(bw) {
            let off = (y as usize * bw as usize + x as usize) * 4;
            blend_rgba_over(&mut buf[off..off + 4], col, 1.0);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_text(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    (left, top): (i32, i32),
    text: &str,
    rgb: u32,
    size: i32,
    wrap: i32,
    scale: f32,
    edit: Option<ThinkingEditVisual<'_>>,
) {
    with_font(font_px(size, scale), |dc| unsafe {
        let lines = layout_wrapped_lines(dc, text, wrap_px(wrap, scale));
        let line_h = font_line_height_gdi(dc);
        let accent = Rgba::rgb(0, 120, 212);
        let mut caret = None;
        if let Some(ev) = edit {
            let s0 = ev.sel_byte_start.min(text.len());
            let s1 = ev.sel_byte_end.min(text.len()).max(s0);
            for (i, &(start, end, _)) in lines.iter().enumerate() {
                let y = top + i as i32 * line_h;
                let x_at = |byte: usize| left + measure_str_px_gdi(dc, &text[start..byte]);
                if s0 < s1 && s0 < end && s1 > start {
                    let rc = RECT {
                        left: x_at(s0.max(start)),
                        top: y,
                        right: x_at(s1.min(end)),
                        bottom: y + line_h,
                    };
                    fill_rect(buf, bw, bh, rc, Rgba::rgba(0, 120, 212, 82));
                }
                if s0 == s1 && ev.caret_on && (start..=end).contains(&s0) {
                    let x = x_at(s0);
                    caret = Some(RECT {
                        left: x,
                        top: y + 1,
                        right: x + ((1.8 * scale).round() as i32).max(2),
                        bottom: y + line_h - 1,
                    });
                }
            }
        }
        if !text.is_empty() {
            let ink = color(rgb);
            let rim = if is_pale(ink) {
                Rgba::rgba(15, 23, 42, 215)
            } else {
                Rgba::rgba(255, 255, 255, 225)
            };
            let r = ((1.2 * scale).round() as i32).max(1);
            if let Some(mask) = rasterize_text(dc, text, &lines, line_h, r + 4) {
                blend_mask(buf, bw, bh, &mask, (left, top), ink, Some((rim, r)));
            }
        }
        if let Some(rc) = caret {
            fill_rect(buf, bw, bh, rc, accent);
        }
    });
}

// ---- Step number ----

pub(super) fn number_radius(size: i32, scale: f32) -> f32 {
    size as f32 * scale * 0.5
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_number(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    center: POINT,
    n: u32,
    rgb: u32,
    size: i32,
    scale: f32,
) {
    let r = number_radius(size, scale);
    let fill = color(rgb);
    let rim_w = (1.6 * scale).max(1.2);
    let spread = 4.0 * scale;
    let ink = if is_pale(fill) {
        Rgba::rgb(15, 23, 42)
    } else {
        Rgba::rgb(255, 255, 255)
    };
    let reach = (r + spread).ceil() as i32 + 1;
    for y in (center.y - reach).max(0)..(center.y + reach + 1).min(bh) {
        for x in (center.x - reach).max(0)..(center.x + reach + 1).min(bw) {
            let d = ((x - center.x) as f32).hypot((y - center.y) as f32) - r;
            if d >= spread {
                continue;
            }
            let off = (y as usize * bw as usize + x as usize) * 4;
            let px = &mut buf[off..off + 4];
            if d >= -0.5 {
                let t = 1.0 - d.max(0.0) / spread;
                blend_rgba_over(px, Rgba::rgba(0, 0, 0, 68), t * t);
            }
            blend_rgba_over(px, ink, (0.5 - d).clamp(0.0, 1.0));
            blend_rgba_over(px, fill, (0.5 - (d + rim_w)).clamp(0.0, 1.0));
        }
    }
    let label = n.to_string();
    let ratio = [0.58, 0.48, 0.36][label.len().clamp(1, 3) - 1];
    let digits = ((size as f32 * scale * ratio).round() as i32).max(7);
    with_font(digits, |dc| unsafe {
        let lines = layout_wrapped_lines(dc, &label, NO_WRAP);
        let line_h = font_line_height_gdi(dc);
        if let Some(mask) = rasterize_text(dc, &label, &lines, line_h, 3) {
            // Center the ink itself: font line boxes sit slightly low.
            let rows: Vec<i32> = (0..mask.h)
                .filter(|&y| (0..mask.w).any(|x| mask.at(x, y) > 60))
                .collect();
            let cols: Vec<i32> = (0..mask.w)
                .filter(|&x| (0..mask.h).any(|y| mask.at(x, y) > 60))
                .collect();
            if let (Some(t), Some(b), Some(l), Some(rr)) =
                (rows.first(), rows.last(), cols.first(), cols.last())
            {
                let at = (
                    center.x - (l + rr) / 2 + mask.pad,
                    center.y - (t + b) / 2 + mask.pad,
                );
                blend_mask(buf, bw, bh, &mask, at, ink, None);
            }
        }
    });
}

// ---- Toolbar icons ----

/// Icon for the five mark tools, centered in `rect`.
#[allow(clippy::too_many_arguments)]
pub fn draw_mark_glyph(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    rect: RECT,
    scale: f32,
    fg: Rgba,
    marker: u32,
    tool: AnnotationTool,
) {
    let cx = (rect.left + rect.right) as f32 * 0.5;
    let cy = (rect.top + rect.bottom) as f32 * 0.5;
    let mut stroke = |a: (f32, f32), b: (f32, f32), width: f32, col: Rgba| {
        let half = (width * scale * 0.5).max(0.6);
        let at = |p: (f32, f32)| (cx + p.0 * scale, cy + p.1 * scale);
        for_band((bw, bh), at(a), at(b), half + 1.0, |off, along, across, len| {
            let d = (along - along.clamp(0.0, len)).hypot(across) - half;
            blend_rgba_over(&mut buf[off..off + 4], col, (0.5 - d).clamp(0.0, 1.0));
        });
    };
    match tool {
        AnnotationTool::Line => stroke((-7.0, 7.0), (7.0, -7.0), 1.6, fg),
        AnnotationTool::Arrow => {
            stroke((-7.0, 7.0), (6.6, -6.6), 1.6, fg);
            stroke((-0.5, -7.0), (7.0, -7.0), 1.6, fg);
            stroke((7.0, -7.0), (7.0, 0.5), 1.6, fg);
        }
        AnnotationTool::Marker => {
            // Pen body, cut nib and the ink it leaves behind.
            for (a, b) in [
                ((-3.0, -1.0), (3.0, -7.5)),
                ((3.0, -7.5), (6.8, -3.8)),
                ((6.8, -3.8), (0.8, 2.6)),
                ((0.8, 2.6), (-3.0, -1.0)),
                ((-3.0, -1.0), (-4.6, 3.6)),
                ((-4.6, 3.6), (0.8, 2.6)),
            ] {
                stroke(a, b, 1.35, fg);
            }
            stroke((-6.5, 7.6), (6.5, 7.6), 2.8, color(marker));
        }
        AnnotationTool::Text => {
            stroke((-6.0, -6.5), (6.0, -6.5), 1.7, fg);
            stroke((0.0, -6.5), (0.0, 7.0), 1.7, fg);
            stroke((-6.0, -6.5), (-6.0, -4.0), 1.7, fg);
            stroke((6.0, -6.5), (6.0, -4.0), 1.7, fg);
            stroke((-2.2, 7.0), (2.2, 7.0), 1.7, fg);
        }
        AnnotationTool::Number => {
            let ring = |i: i32| {
                let a = i as f32 * std::f32::consts::TAU / 32.0;
                (8.0 * a.cos(), 8.0 * a.sin())
            };
            for i in 0..32 {
                stroke(ring(i), ring(i + 1), 1.4, fg);
            }
            stroke((-1.8, -2.2), (0.4, -3.8), 1.5, fg);
            stroke((0.4, -3.8), (0.4, 3.8), 1.5, fg);
        }
        _ => {}
    }
}

#[cfg(test)]
#[path = "marks_checks.rs"]
mod checks;
