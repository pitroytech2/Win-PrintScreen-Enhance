#[path = "eraser.rs"]
mod eraser;
#[path = "smart_sweep.rs"]
mod smart_sweep;
use super::*;
use smart_sweep::{Drag, Sweep};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use windows::Win32::UI::WindowsAndMessaging::{WM_CANCELMODE, WM_CAPTURECHANGED, WM_RBUTTONDBLCLK};

const MAX_LEVEL: usize = 5;
const TIMER_OCR: usize = 806;
pub(super) const BLUE: Rgba = Rgba::rgb(0, 132, 235);
type Detection = (Vec<u8>, Vec<RECT>);

pub(super) struct Review {
    area: RECT,
    pending: Option<Receiver<Detection>>,
    source: Vec<u8>,
    words: Vec<RECT>,
    sweeps: Vec<Sweep>,
    redo: Vec<(Sweep, bool)>, // true if undone before detection finished
    masked: Vec<RECT>,
    drag: Option<Drag>,
    tool: eraser::Tool,
    count: usize,
    block: bool,
    pixel: u32,
}

// Sorted, disjoint source intervals per row. A later mask only removes
// the part it covers. Never store an extra screenshot for undo.
#[derive(Default, Clone)]
struct Restored(std::collections::BTreeMap<i32, Vec<(i32, i32)>>);
impl Restored {
    fn add(&mut self, y: i32, mut l: i32, mut r: i32) {
        if l >= r {
            return;
        }
        let row = self.0.entry(y).or_default();
        let i = row.partition_point(|&(_, b)| b < l);
        let j = row.partition_point(|&(a, _)| a <= r);
        if j > i {
            l = l.min(row[i].0);
            r = r.max(row[j - 1].1);
        }
        row.splice(i..j, [(l, r)]);
    }
    fn covers_any(&self, r: RECT) -> bool {
        r.top < r.bottom
            && self
                .0
                .range(r.top..r.bottom)
                .any(|(_, row)| row.iter().any(|&(a, b)| a < r.right && b > r.left))
    }
    fn cover(&mut self, r: RECT) {
        if self.0.is_empty() || r.top >= r.bottom {
            return;
        }
        for (_, row) in self.0.range_mut(r.top..r.bottom) {
            let i = row.partition_point(|&(_, b)| b <= r.left);
            let j = row.partition_point(|&(a, _)| a < r.right);
            if j <= i {
                continue;
            }
            let left = row[i].0;
            let right = row[j - 1].1;
            row.splice(
                i..j,
                [(left, r.left), (r.right, right)]
                    .into_iter()
                    .filter(|(l, r)| l < r),
            );
        }
    }
    fn paint(&self, src: &[u8], area: RECT, buf: &mut [u8], stride: usize) {
        for (&y, row) in &self.0 {
            for &(x, end) in row {
                let start =
                    (((y - area.top) * (area.right - area.left) + x - area.left) as usize) * 4;
                let dest = (y as usize * stride + x as usize) * 4;
                let n = (end - x) as usize * 4;
                buf[dest..dest + n].copy_from_slice(&src[start..start + n]);
            }
        }
    }
}

struct MaskLevels {
    restored: Restored,
    levels: Vec<(RECT, usize)>,
    patches: Vec<(RECT, usize)>,
    forced: Vec<RECT>,
    brush_level: usize,
}

fn apply_brush_levels(
    levels: &mut Vec<(RECT, usize)>,
    patches: &[(RECT, usize)],
    words: &[RECT],
    links: &[RECT],
    strength: usize,
) {
    // Compute strengths before applying this stroke. Grazing a neighbour
    // when filling a gap must not increase that neighbour's pass count.
    let adjacent = |r: RECT, gap: RECT| {
        let h = (gap.bottom - gap.top).max(r.bottom - r.top);
        (r.right == gap.left || r.left == gap.right)
            && (gap.bottom.min(r.bottom) - gap.top.max(r.top)) * 3 >= h * 2
    };
    let local: Vec<_> = links
        .iter()
        .map(|gap| {
            levels
                .iter()
                .chain(patches)
                .filter(|(r, level)| *level > 0 && adjacent(*r, *gap))
                .map(|(_, level)| *level)
                .max()
                .unwrap_or(strength)
        })
        .collect();
    for &word in words {
        if links.iter().any(|gap| adjacent(word, *gap))
            && levels.iter().any(|&(r, n)| r == word && n > 0)
        {
            continue;
        }
        bump_level(levels, word, strength);
    }
    // A bridge can extend into a word already painted by this same stroke.
    // Keep only the gap, so the overlap doesn't get a second dose.
    for (&link, strength) in links.iter().zip(local) {
        let mut gaps = vec![link];
        for word in words {
            if word.top > link.top || word.bottom < link.bottom {
                continue;
            }
            let mut rest = Vec::new();
            for r in gaps {
                if word.right <= r.left || word.left >= r.right {
                    rest.push(r);
                    continue;
                }
                if r.left < word.left {
                    rest.push(RECT {
                        right: word.left,
                        ..r
                    });
                }
                if word.right < r.right {
                    rest.push(RECT {
                        left: word.right,
                        ..r
                    });
                }
            }
            gaps = rest;
        }
        for gap in gaps {
            bump_level(levels, gap, strength);
        }
    }
}

fn bump_level(levels: &mut Vec<(RECT, usize)>, rect: RECT, strength: usize) {
    if let Some((_, level)) = levels.iter_mut().find(|(r, _)| *r == rect) {
        *level = (*level + 1).clamp(strength, MAX_LEVEL);
    } else {
        levels.push((rect, strength));
    }
}

fn hits(word: RECT, s: &Sweep) -> bool {
    let hit = intersect_rect(&word, &s.rect);
    // Exclude the OCR padding, while preserving a thin deliberate drag.
    let dx = ((word.right - word.left) / 5).min(2);
    let dy = ((word.bottom - word.top) / 5).min(2);
    hit.right.min(word.right - dx) > hit.left.max(word.left + dx)
        && hit.bottom.min(word.bottom - dy) > hit.top.max(word.top + dy)
}

// Unlike the PNG crop, keep the DIB alpha bytes intact for exact undo.
fn raw_crop(src: &[u8], stride: usize, area: RECT) -> Vec<u8> {
    let mut out = Vec::with_capacity(
        (area.right - area.left) as usize * (area.bottom - area.top) as usize * 4,
    );
    for y in area.top..area.bottom {
        let off = (y as usize * stride + area.left as usize) * 4;
        out.extend_from_slice(&src[off..off + (area.right - area.left) as usize * 4]);
    }
    out
}

unsafe fn crosshair() {
    if let Ok(c) = LoadCursorW(None, IDC_CROSS) {
        SetCursor(c);
    }
}

impl Review {
    pub(super) fn masked_regions(&self) -> &[RECT] {
        &self.masked
    }

    pub(super) fn controls_width(&self, mon: RECT, scale: f32) -> i32 {
        (eraser::bar_dip(self.tool.manual) as f32 * eraser::fitted_scale(mon, scale)).round() as i32
    }

    pub(super) fn move_editor(&mut self, x: i32, y: i32, height: i32) {
        self.tool.anchor = Some(POINT {
            x: x + (self.tool.bar.right - self.tool.bar.left) / 2,
            y: y + height / 2,
        });
    }
    pub(super) fn editor_origin(&self) -> POINT {
        let b = self.tool.bar;
        let center = self.tool.anchor.unwrap_or(POINT {
            x: (b.left + b.right) / 2,
            y: (b.top + b.bottom) / 2,
        });
        POINT {
            x: center.x - (b.right - b.left) / 2,
            y: center.y,
        }
    }
    pub(super) fn move_tray(&mut self, p: POINT) {
        self.tool.start_move(p);
    }

    pub(super) fn dock(&mut self, mon: RECT, scale: f32, w: i32, h: i32) -> (i32, i32) {
        let width = self.tool.hint.map(|r| r.right - r.left);
        self.tool.arrange(
            mon,
            self.area,
            width.unwrap_or(0),
            eraser::fitted_scale(mon, scale),
            width.is_some(),
        );
        self.tool.dock(mon, w, h)
    }

    fn erase_at(&mut self, p: POINT, radius: i32) {
        if self.tool.restoring() {
            self.tool.restore_at(p, radius, self.area, &self.masked);
            return;
        }
        self.tool
            .link(p, self.area, &self.source, &self.masked, radius);
        self.tool
            .stroke(p, self.area, &self.source, &self.words, radius);
    }
    fn preview_erase(&self, buf: &mut [u8], width: usize) {
        if self.tool.restoring() {
            self.tool.restore.paint(&self.source, self.area, buf, width);
            return;
        }
        if self.tool.pending.is_empty() && self.tool.links.is_empty() {
            return;
        }
        let mut state = self.mask_levels();
        let words = self.brush_words(&state);
        if !words.is_empty() || !self.tool.links.is_empty() {
            apply_brush_levels(
                &mut state.levels,
                &state.patches,
                &words,
                &self.tool.links,
                state.brush_level,
            );
            for &rect in words.iter().chain(&self.tool.links) {
                state.restored.cover(rect);
            }
            self.render_masks(buf, width, state);
        }
    }
    fn brush_words(&self, state: &MaskLevels) -> Vec<RECT> {
        let mut protected = self.masked.clone();
        protected.extend_from_slice(&self.tool.links);
        self.tool
            .pending
            .iter()
            .filter(|ink| {
                let level = state
                    .levels
                    .iter()
                    .find(|(r, _)| *r == ink.rect)
                    .map_or(0, |(_, level)| *level);
                (level < MAX_LEVEL || state.restored.covers_any(ink.rect))
                    && (level > 0 || ink.visible(&protected))
            })
            .map(|ink| ink.rect)
            .collect()
    }
    fn finish_erase(&mut self) -> bool {
        if self.tool.restoring() {
            let mut sweep = Sweep::normal(RECT::default());
            sweep.manual = true;
            sweep.restore = std::mem::take(&mut self.tool.restore);
            self.tool.cancel();
            if sweep.restore.0.is_empty() {
                return false;
            }
            self.commit(sweep);
            return true;
        }
        let words = self.brush_words(&self.mask_levels());
        let changed = !words.is_empty() || !self.tool.links.is_empty();
        if changed {
            let mut sweep = Sweep::normal(RECT::default());
            sweep.manual = true;
            sweep.extra = std::mem::take(&mut self.tool.links);
            sweep.brush_words = words;
            self.commit(sweep);
        }
        self.tool.cancel();
        changed
    }

    // Use the masks actually displayed, not earlier drag rectangles. A
    // second drag may be much taller than the missing text.
    fn repairs(&self, sweep: RECT) -> Vec<RECT> {
        let mut extra = Vec::new();
        if self.masked.is_empty() || self.source.is_empty() {
            return extra;
        }
        let stride = (self.area.right - self.area.left) as usize;
        for a in &self.masked {
            if a.right < sweep.left || a.left > sweep.right {
                continue;
            }
            let top = a.top.max(sweep.top);
            let bottom = a.bottom.min(sweep.bottom);
            let height = a.bottom - a.top;
            if bottom - top < 3 || bottom - top > 96 {
                continue;
            }
            let height = height.min(96);
            for direction in [-1, 1] {
                let edge = if direction == 1 { a.right } else { a.left };
                let available = if direction == 1 {
                    sweep.right - edge
                } else {
                    edge - sweep.left
                };
                if available <= 0 {
                    continue;
                }
                // Walk outwards until the next masked span or a real gap.
                let mut limit = available.min(4 * height);
                // Recognized neighbors are handled by the normal OCR sweep.
                for other in self.masked.iter().chain(&self.words) {
                    if other.bottom <= top || other.top >= bottom {
                        continue;
                    }
                    let (near, far) = if direction == 1 {
                        (other.left - edge, other.right - edge)
                    } else {
                        (edge - other.right, edge - other.left)
                    };
                    if far > 0 {
                        limit = limit.min(near.max(0));
                    }
                }
                if limit == 0 {
                    continue;
                }
                let mut first = None;
                let mut last = 0;
                let mut tint = [0i64; 3];
                let mut colorful = 0;
                let mut samples = 0;
                for offset in 0..limit {
                    let x = if direction == 1 {
                        edge + offset
                    } else {
                        edge - 1 - offset
                    };
                    let start = ((top - self.area.top) as usize * stride
                        + (x - self.area.left) as usize)
                        * 4;
                    let mut min = 255;
                    let mut max = 0;
                    let mut col = [0i64; 3];
                    let mut saturated = 0;
                    for i in 0..(bottom - top) as usize {
                        let p = start + i * stride * 4;
                        let px = &self.source[p..p + 3];
                        let gray = (px[0] as i32 + 2 * px[1] as i32 + px[2] as i32) / 4;
                        saturated += i32::from(
                            px[0].max(px[1]).max(px[2]) - px[0].min(px[1]).min(px[2]) > 95,
                        );
                        min = min.min(gray);
                        max = max.max(gray);
                        for c in 0..3 {
                            col[c] += px[c] as i64;
                        }
                    }
                    if max - min >= 24 {
                        first.get_or_insert(offset);
                        last = offset + 1;
                        for c in 0..3 {
                            tint[c] += col[c];
                        }
                        colorful += saturated;
                        samples += bottom - top;
                    } else {
                        let gap = if first.is_some() {
                            (height / 3).clamp(3, 10)
                        } else {
                            height
                        };
                        if offset + 1 - last >= gap {
                            break;
                        }
                    }
                }
                let Some(first) = first else { continue };
                // Count saturated pixels before averaging. Opposing colours
                // in striped icons can otherwise cancel to a neutral tint.
                if colorful * 4 > samples
                    || tint.iter().max().unwrap() - tint.iter().min().unwrap()
                        > i64::from(samples) * 45
                {
                    continue;
                }
                let from = (first - 2).max(0);
                let to = (last + 2).min(limit);
                let (left, right) = if direction == 1 {
                    (edge + from, edge + to)
                } else {
                    (edge - to, edge - from)
                };
                let patch = RECT {
                    left,
                    top,
                    right,
                    bottom,
                };
                if !extra.iter().any(|r: &RECT| {
                    r.left < right && r.right > left && r.top < bottom && r.bottom > top
                }) {
                    extra.push(patch);
                }
            }
        }
        extra
    }

    fn retry(&self, rect: RECT) -> Vec<RECT> {
        let patches = self.repairs(rect);
        if !patches.is_empty()
            || self.source.is_empty()
            || self.words.iter().chain(&self.masked).any(|r| {
                r.left < rect.right
                    && r.right > rect.left
                    && r.top < rect.bottom
                    && r.bottom > rect.top
            })
        {
            return patches;
        }
        crate::text_blur::solo::find(&self.source, self.area, rect)
    }

    fn detected(&mut self, pixels: Vec<u8>, words: Vec<RECT>) {
        self.source = pixels;
        self.words = words;
        // Before the worker returned there was no source for the local retry.
        for sweep in std::mem::take(&mut self.sweeps) {
            self.append_sweep(sweep);
        }
    }

    fn history(&mut self, redo: bool) -> bool {
        if redo {
            let Some((sweep, pending)) = self.redo.pop() else {
                return false;
            };
            if pending && !self.source.is_empty() {
                self.append_sweep(sweep);
            } else {
                self.sweeps.push(sweep);
            }
        } else {
            let Some(sweep) = self.sweeps.pop() else {
                return false;
            };
            self.redo.push((sweep, self.source.is_empty()));
        }
        true
    }

    fn commit(&mut self, sweep: Sweep) {
        let before = self.sweeps.len();
        self.append_sweep(sweep);
        if self.sweeps.len() > before {
            self.redo.clear();
        }
    }

    fn append_sweep(&mut self, mut sweep: Sweep) {
        if !sweep.manual {
            sweep.extra = self.retry(sweep.rect);
            // A sixth sweep over saturated text must not consume an Undo.
            if self.sweeps.len() >= MAX_LEVEL && sweep.extra.is_empty() && !self.source.is_empty() {
                let state = self.mask_levels();
                if !state.levels.iter().chain(&state.patches).any(|(r, level)| {
                    (*level < MAX_LEVEL || state.restored.covers_any(*r)) && hits(*r, &sweep)
                }) {
                    return;
                }
            }
        }
        self.sweeps.push(sweep);
    }

    fn mask_levels(&self) -> MaskLevels {
        // Count distinct strokes before joining lines. A second stroke over
        // one word must not strengthen its unselected neighbours.
        // Replay in stroke order so later Auto passes cannot change old brush strokes.
        // A missed word discovered by the brush did not receive earlier Auto passes.
        let mut levels: Vec<(RECT, usize)> = self.words.iter().map(|&r| (r, 0)).collect();
        levels.sort_by_key(|(r, _)| (r.left, r.top, r.right, r.bottom));
        levels.dedup();
        let mut brush_level = 1;
        let mut patches: Vec<(RECT, usize)> = Vec::new();
        let mut forced = Vec::new();
        let mut restored = Restored::default();
        for sweep in &self.sweeps {
            if !sweep.restore.0.is_empty() {
                for (&y, row) in &sweep.restore.0 {
                    for &(l, r) in row {
                        restored.add(y, l, r);
                    }
                }
                continue;
            }
            for &r in sweep.extra.iter().chain(&sweep.brush_words) {
                restored.cover(r);
            }
            if sweep.manual {
                if sweep.brush_words.is_empty() && sweep.extra.is_empty() {
                    // Shift / gesture masks are not text, and must never join text rows.
                    restored.cover(sweep.rect);
                    forced.push(sweep.rect);
                } else {
                    apply_brush_levels(
                        &mut levels,
                        &patches,
                        &sweep.brush_words,
                        &sweep.extra,
                        brush_level,
                    );
                }
            } else {
                for (rect, level) in levels.iter_mut().chain(&mut patches) {
                    if hits(*rect, sweep) {
                        restored.cover(*rect);
                        *level = (*level + 1).min(MAX_LEVEL);
                        brush_level = brush_level.max(*level);
                    }
                }
                for &rect in &sweep.extra {
                    if !patches.iter().any(|(r, _)| *r == rect) {
                        patches.push((rect, 1));
                    }
                }
            }
        }
        MaskLevels {
            restored,
            levels,
            patches,
            forced,
            brush_level,
        }
    }

    fn mask(&self, pixels: &mut [u8], stride: usize, rect: RECT) {
        if self.pixel == 0 {
            crate::text_blur::blur(pixels, stride, rect);
        } else {
            crate::text_blur::mosaic(pixels, stride, rect, self.pixel.clamp(4, 16) as usize);
        }
    }

    fn apply(&mut self, pixels: &mut [u8], stride: usize) {
        if self.source.is_empty() {
            return;
        }
        self.masked = self.render_masks(pixels, stride, self.mask_levels());
        self.count = self.masked.len();
    }
    // Rebuild from the frozen crop so joining a stroke to Auto never blurs
    // the old side twice. Preview and commit use the same mask ordering.
    fn render_masks(&self, pixels: &mut [u8], stride: usize, state: MaskLevels) -> Vec<RECT> {
        let w = (self.area.right - self.area.left) as usize;
        for (y, row) in self.source.chunks_exact(w * 4).enumerate() {
            let off = ((self.area.top as usize + y) * stride + self.area.left as usize) * 4;
            pixels[off..off + w * 4].copy_from_slice(row);
        }
        let MaskLevels {
            levels,
            patches,
            forced,
            ..
        } = state;
        let mut masked = Vec::new();
        for pass in 1..=MAX_LEVEL {
            let mut regions: Vec<RECT> = levels
                .iter()
                .filter_map(|&(r, level)| (level >= pass).then_some(r))
                .collect();
            if self.block {
                crate::text_blur::merge_lines(&mut regions);
            }
            regions.extend(
                patches
                    .iter()
                    .filter_map(|&(r, level)| (level >= pass).then_some(r)),
            );
            if pass == 1 {
                regions.extend_from_slice(&forced);
            }
            if regions.is_empty() {
                break;
            }
            for &rect in &regions {
                if pass == 1 || self.pixel == 0 {
                    self.mask(pixels, stride, rect);
                } else {
                    crate::text_blur::mosaic(
                        pixels,
                        stride,
                        rect,
                        pass * self.pixel.clamp(4, 16) as usize,
                    );
                }
            }
            if pass == 1 {
                masked = regions;
            }
        }
        state
            .restored
            .paint(&self.source, self.area, pixels, stride);
        masked
    }
    fn label(&self, lang: UiLang) -> String {
        let vi = lang == UiLang::Vi;
        if let Some(d) = &self.drag {
            if d.smart() {
                return if vi {
                    "Smart Sweep  ·  Rê ngang rồi thả để che vùng xanh"
                } else {
                    "Smart Sweep  ·  Move along the line and release to mask the blue area"
                }
                .into();
            }
            if d.force {
                return if vi {
                    "Shift  ·  Thả để che cả vùng màu cam, kể cả ảnh"
                } else {
                    "Shift  ·  Release to mask the orange area, including images"
                }
                .into();
            }
        }
        if self.pending.is_some() {
            return if vi {
                "OCR · Đang nhận diện…  Kéo để chọn chữ  ·  Esc hủy"
            } else {
                "OCR · Scanning…  Drag to select text  ·  Esc cancel"
            }
            .into();
        }
        if self.source.is_empty() {
            return if vi {
                "Lỗi OCR  ·  Esc để hủy"
            } else {
                "OCR failed  ·  Esc to cancel"
            }
            .into();
        }
        if self.tool.restoring() {
            return if vi {
                "Bỏ mờ · Rê cọ để khôi phục ảnh gốc"
            } else {
                "Unblur · Brush to restore the original image"
            }
            .into();
        }
        if self.tool.brushing() {
            return if vi {
                "Tự xóa · Rê cọ qua chữ còn sót"
            } else {
                "Manual · Brush over missed text"
            }
            .into();
        }
        if self.words.is_empty() && self.count == 0 {
            return if vi {
                "Không thấy chữ · Shift + kéo để che vùng"
            } else {
                "No text detected · Shift + drag to mask"
            }
            .into();
        }
        if vi {
            "Auto · Kéo qua chữ cần làm mờ"
        } else {
            "Auto · Drag over text to blur"
        }
        .into()
    }
}

impl OverlaySession {
    pub(super) fn switch_to_blur(&mut self, id: PostBarBtnId) {
        self.commit_active_thinking_edit();
        self.stop_glow_timer();
        self.notes_from_ocr = false;
        self.instant_ocr_mode = true;
        if self.review.is_none() {
            self.start_review();
        }
        if let Some(r) = &mut self.review {
            if id != PostBarBtnId::ToggleEditor {
                r.tool.manual = id != PostBarBtnId::BlurAuto;
                r.tool.unblur = id == PostBarBtnId::Unblur;
            }
            r.tool.pointer = None;
            if self.post_bar_rect.right > self.post_bar_rect.left {
                r.tool.anchor = Some(POINT {
                    x: self.post_bar_rect.left
                        + r.controls_width(self.active_mon_local, self.top_bar_scale) / 2,
                    y: (self.post_bar_rect.top + self.post_bar_rect.bottom) / 2,
                });
            }
        }
        self.invalidate_full();
    }
    pub(super) fn start_review(&mut self) {
        self.restart_guide();
        let Some(sel) = self.selection_local else {
            return;
        };
        let use_photo = self.current_photo().is_some();
        let area = intersect_rect(
            &sel,
            &RECT {
                left: 0,
                top: 0,
                right: self.vw,
                bottom: self.vh,
            },
        );
        if area.right <= area.left || area.bottom <= area.top {
            return;
        }
        let (w, h) = (
            (area.right - area.left) as u32,
            (area.bottom - area.top) as u32,
        );
        let pixels = if let Some(photo) = self.photo.as_mut().filter(|_| use_photo) {
            photo.begin_review(self.vw, self.vh);
            raw_crop(photo.working.as_deref().unwrap(), self.vw as usize, area)
        } else {
            raw_crop(self.full_dib.as_slice(), self.vw as usize, area)
        };
        let (tx, rx) = mpsc::channel();
        self.phase = OverlayPhase::AdjustingSelection;
        self.clipboard_sync_pending = false;
        self.review = Some(Review {
            area,
            pending: Some(rx),
            source: vec![],
            words: vec![],
            masked: vec![],
            redo: vec![],
            sweeps: vec![],
            drag: None,
            tool: Default::default(),
            count: 0,
            block: self.config.ocr_block,
            pixel: self.config.ocr_pixel,
        });
        unsafe {
            if SetTimer(self.hwnd, TIMER_OCR, 40, None) == 0 {
                self.close_overlay();
                return;
            }
        }
        let engine = self.config.ocr_engine;
        let _ = std::thread::Builder::new()
            .name("SmartSnip OCR".into())
            .spawn(move || {
                // Retain the original crop for manual strokes even on OCR error.
                let words = crate::text_blur::recognize(engine, &pixels, w, h).unwrap_or_default();
                let _ = tx.send((pixels, words));
            });
        self.invalidate_full();
    }

    pub(super) unsafe fn review_input(
        &mut self,
        msg: u32,
        wp: WPARAM,
        lp: LPARAM,
    ) -> Option<LRESULT> {
        if self.notes_from_ocr && self.unified() {
            return None;
        }
        if self.review.is_some()
            && (matches!(
                msg,
                WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_LBUTTONDBLCLK | WM_RBUTTONDBLCLK | WM_KEYDOWN
            ) || msg == WM_TIMER && wp.0 == TIMER_OCR)
        {
            self.restart_guide();
        }
        let r = self.review.as_mut()?;
        // While expanded, only the OCR tray owns its pointer gestures.
        // The native annotation editor still owns typing, drawing and undo.
        if self.notes_from_ocr
            && !r.tool.pressing_notes
            && !r.tool.resizing
            && r.tool.moving.is_none()
        {
            let p = unpack_point(lp);
            let tray = r.tool.handle(p) || pt_in_rect(p, &r.tool.bar);
            match msg {
                WM_LBUTTONDOWN | WM_LBUTTONDBLCLK
                    if self.phase == OverlayPhase::AdjustingSelection =>
                {
                    if pt_in_rect(p, &self.post_grip_rect) {
                        r.tool.start_move(p);
                        SetCapture(self.hwnd);
                        return Some(LRESULT(0));
                    }
                    if !tray {
                        return None;
                    }
                }
                WM_MOUSEMOVE if tray && self.phase == OverlayPhase::AdjustingSelection => {
                    r.tool.pointer = Some(p);
                    if let Ok(c) = LoadCursorW(None, IDC_HAND) {
                        SetCursor(c);
                    }
                    self.invalidate_full();
                    return Some(LRESULT(0));
                }
                WM_KEYDOWN if wp.0 == 0x09 && self.phase == OverlayPhase::AdjustingSelection => {
                    r.tool.flip = !r.tool.flip;
                    r.tool.anchor = None;
                    self.rebuild_post_bar_layout();
                    self.invalidate_full();
                    return Some(LRESULT(0));
                }
                WM_MOUSEMOVE => {
                    if r.tool.pointer.take().is_some() {
                        self.invalidate_full();
                    }
                    return None;
                }
                _ => return None,
            }
        }
        let mut apply = false;
        match msg {
            WM_TIMER if wp.0 == TIMER_OCR => {
                let result = r.pending.as_ref()?.try_recv();
                if matches!(result, Err(TryRecvError::Empty)) {
                    return Some(LRESULT(0));
                }
                let _ = KillTimer(self.hwnd, TIMER_OCR);
                r.pending = None;
                if let Ok((pixels, mut words)) = result {
                    for w in &mut words {
                        w.left += r.area.left;
                        w.right += r.area.left;
                        w.top += r.area.top;
                        w.bottom += r.area.top;
                    }
                    r.detected(pixels, words);
                    apply = true;
                }
            }
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_RBUTTONDOWN | WM_RBUTTONDBLCLK => {
                let right = matches!(msg, WM_RBUTTONDOWN | WM_RBUTTONDBLCLK);
                let p = unpack_point(lp);
                if r.tool.pressing_notes
                    || r.tool.resizing
                    || r.tool.drawing()
                    || r.tool.moving.is_some()
                    || r.drag.is_some()
                {
                    return Some(LRESULT(0));
                }
                if right
                    && (!pt_in_rect(p, &r.area) || r.tool.handle(p) || pt_in_rect(p, &r.tool.bar))
                {
                    return Some(LRESULT(0));
                }
                if pt_in_rect(p, &eraser::notes(r.tool.bar, r.tool.manual)) {
                    if r.pending.is_none() && !r.source.is_empty() {
                        r.tool.pressing_notes = true;
                        r.tool.pointer = Some(p);
                        SetCapture(self.hwnd);
                    }
                } else if r.tool.begin_resize(p) {
                    SetCapture(self.hwnd);
                    if let Ok(c) = LoadCursorW(None, IDC_HAND) {
                        SetCursor(c);
                    }
                } else if r.tool.begin_move(p) {
                    SetCapture(self.hwnd);
                    if let Ok(c) = LoadCursorW(None, IDC_HAND) {
                        SetCursor(c);
                    }
                } else if let Some(mode) = eraser::hit(r.tool.bar, r.tool.manual, p) {
                    r.tool.manual = mode != eraser::Mode::Auto;
                    r.tool.unblur = mode == eraser::Mode::Unblur;
                    r.tool.pointer = Some(p);
                    if self.notes_from_ocr {
                        self.commit_active_thinking_edit();
                        self.notes_from_ocr = false;
                        self.instant_ocr_mode = true;
                        self.stop_glow_timer();
                        self.invalidate_full();
                        return Some(LRESULT(0));
                    }
                } else if pt_in_rect(p, &r.area) && (right || r.tool.manual) {
                    if !r.source.is_empty() {
                        r.tool
                            .start_brush(if right { WM_RBUTTONUP } else { WM_LBUTTONUP });
                        r.erase_at(p, r.tool.radius(self.top_bar_scale));
                        SetCapture(self.hwnd);
                        SetCursor(None);
                    }
                } else if pt_in_rect(p, &r.area) {
                    r.drag = Some(Drag::new(
                        p,
                        self.top_bar_scale,
                        is_vk_down(VK_SHIFT.0 as i32),
                    ));
                    SetCapture(self.hwnd);
                }
            }
            WM_LBUTTONUP if r.tool.pressing_notes => {
                r.tool.pressing_notes = false;
                if pt_in_rect(unpack_point(lp), &eraser::notes(r.tool.bar, r.tool.manual)) {
                    let opening = !self.notes_from_ocr;
                    if !opening {
                        self.commit_active_thinking_edit();
                    }
                    self.notes_from_ocr = opening;
                    self.instant_ocr_mode = !opening;
                    let _ = ReleaseCapture();
                    crosshair();
                    if opening {
                        self.enter_frozen_adjust_phase();
                    } else {
                        self.stop_glow_timer();
                    }
                    self.invalidate_full();
                    return Some(LRESULT(0));
                }
            }
            WM_MOUSEMOVE if r.tool.pressing_notes => {
                r.tool.pointer = Some(unpack_point(lp));
            }
            WM_MOUSEMOVE if r.tool.resizing => r.tool.resize(unpack_point(lp).x),
            WM_LBUTTONUP if r.tool.resizing => {
                r.tool.resize(unpack_point(lp).x);
                r.tool.resizing = false;
                if r.tool.manual {
                    r.tool.pointer = Some(unpack_point(lp));
                }
            }
            WM_MOUSEMOVE if r.tool.moving.is_some() => r.tool.move_to(unpack_point(lp)),
            WM_LBUTTONUP if r.tool.moving.is_some() => {
                r.tool.move_to(unpack_point(lp));
                r.tool.moving = None;
                crosshair();
            }
            WM_MOUSEMOVE if r.tool.brushing() => {
                let p = unpack_point(lp);
                r.tool.pointer = Some(p);
                if r.tool.drawing() {
                    r.erase_at(p, r.tool.radius(self.top_bar_scale));
                }
                if r.tool.active(r.area) {
                    SetCursor(None);
                } else if r.tool.handle(p) || pt_in_rect(p, &r.tool.bar) {
                    if let Ok(c) = LoadCursorW(None, IDC_HAND) {
                        SetCursor(c);
                    }
                } else {
                    crosshair();
                }
            }
            WM_MOUSEMOVE => {
                let Some(d) = &mut r.drag else {
                    let p = unpack_point(lp);
                    let notes = eraser::notes(r.tool.bar, r.tool.manual);
                    let changed = r.tool.pointer.is_some_and(|q| pt_in_rect(q, &notes))
                        != pt_in_rect(p, &notes);
                    r.tool.pointer = Some(p);
                    if r.tool.handle(p) || pt_in_rect(p, &r.tool.bar) {
                        if let Ok(c) = LoadCursorW(None, IDC_HAND) {
                            SetCursor(c);
                        }
                    }
                    if changed {
                        self.invalidate_full();
                    }
                    return Some(LRESULT(0));
                };
                d.update(unpack_point(lp), r.area, &r.masked);
                if d.smart() {
                    SetCursor(None);
                }
            }
            WM_LBUTTONUP | WM_RBUTTONUP if r.tool.drawing() => {
                if !r.tool.ends_brush(msg) {
                    return Some(LRESULT(0));
                }
                r.erase_at(unpack_point(lp), r.tool.radius(self.top_bar_scale));
                apply = r.finish_erase();
                if !r.tool.active(r.area) {
                    crosshair();
                }
            }
            WM_LBUTTONUP => {
                if let Some(mut d) = r.drag.take() {
                    // Do not arm a brush on release without showing its preview.
                    if !d.smart() {
                        d.current = unpack_point(lp);
                    }
                    if let Some(sweep) = d.preview(r.area, &r.words, &r.source) {
                        r.commit(sweep);
                        apply = true;
                    }
                    crosshair();
                }
            }
            WM_CANCELMODE | WM_CAPTURECHANGED => {
                if r.tool.moving.take().is_some() {
                    crosshair();
                }
                if r.tool.pressing_notes || r.tool.resizing || r.tool.drawing() {
                    r.tool.cancel();
                    crosshair();
                }
                if r.drag.take().is_some() {
                    crosshair();
                }
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                if wp.0 == VK_ESCAPE.0 as usize {
                    crosshair();
                    self.close_overlay();
                    return Some(LRESULT(0));
                }
                if r.tool.pressing_notes
                    || r.tool.resizing
                    || r.tool.drawing()
                    || r.tool.moving.is_some()
                {
                    return Some(LRESULT(0));
                }
                if r.drag.is_none() && lp.0 & (1 << 30) == 0 && !is_vk_down(VK_CONTROL.0 as i32) {
                    match wp.0 {
                        0x4D => {
                            r.tool.manual = !r.tool.manual;
                            r.tool.unblur = false;
                            crosshair();
                        }
                        0x09 => {
                            r.tool.anchor = None;
                            r.tool.flip = !r.tool.flip;
                        }
                        _ => {}
                    }
                }
                if wp.0 == VK_RETURN.0 as usize
                    && (r.count > 0 || !self.annotations.is_empty())
                    && r.drag.is_none()
                {
                    crosshair();
                    if self.photo.is_none() { self.review = None; }
                    self.instant_ocr_mode = false;
                    self.execute_default_confirm();
                    return Some(LRESULT(0));
                }
                if wp.0 == 0x5A && is_vk_down(VK_CONTROL.0 as i32) {
                    if r.drag.is_some() {
                        return Some(LRESULT(0));
                    }
                    apply = r.history(is_vk_down(VK_SHIFT.0 as i32));
                }
            }
            WM_SETCURSOR => {
                if r.tool.resizing || r.tool.moving.is_some() {
                    if let Ok(c) = LoadCursorW(None, IDC_HAND) {
                        SetCursor(c);
                    }
                } else if r.tool.active(r.area) || r.drag.as_ref().is_some_and(Drag::smart) {
                    SetCursor(None);
                } else {
                    crosshair();
                }
                return Some(LRESULT(1));
            }
            WM_TIMER | WM_RBUTTONUP | WM_MOUSEWHEEL | WM_CHAR | WM_KEYUP | WM_SYSKEYUP
            | WM_PASTE | WM_CUT | WM_CLEAR => return Some(LRESULT(0)),
            _ => return None,
        }
        let redock = self.notes_from_ocr && (r.tool.moving.is_some() || msg == WM_LBUTTONUP);
        if apply {
            let target = self.photo.as_mut().and_then(|p| p.working.as_deref_mut())
                .unwrap_or_else(|| self.full_dib.as_mut_slice());
            r.apply(target, self.vw as usize);
        }
        if redock {
            self.rebuild_post_bar_layout();
        }
        if matches!(msg, WM_LBUTTONUP | WM_RBUTTONUP | WM_CANCELMODE) {
            let _ = ReleaseCapture();
        }
        self.invalidate_full();
        Some(LRESULT(0))
    }

    pub(super) unsafe fn paint_review(&mut self, hdc: HDC) {
        let Some(r) = &mut self.review else { return };
        let area = r.area;
        let dc = CreateCompatibleDC(hdc);
        let old = SelectObject(dc, self.back_dib.hbitmap);
        let buf = self.back_dib.as_mut_slice();
        buf.copy_from_slice(self.dim_dib.as_slice());
        let width = self.vw as usize;
        let src = self.photo.as_ref().and_then(|p| p.working.as_deref())
            .unwrap_or_else(|| self.full_dib.as_slice());
        for y in area.top..area.bottom {
            let i = (y as usize * width + area.left as usize) * 4;
            let j = i + (area.right - area.left) as usize * 4;
            buf[i..j].copy_from_slice(&src[i..j]);
        }
        r.preview_erase(buf, width);
        let s = self.top_bar_scale;
        fill_round_rect_aa(
            buf,
            self.vw,
            self.vh,
            area,
            2.,
            Rgba::rgba(0, 0, 0, 0),
            Some((2. * s, BLUE)),
        );
        if let Some(d) = &r.drag {
            if let Some(sweep) = d.preview(area, &r.words, &r.source) {
                // Paint provisional repairs into the back buffer only.
                // The frozen image and undo history change on release.
                let repairs = if sweep.manual {
                    vec![]
                } else {
                    r.retry(sweep.rect)
                };
                for &rect in &repairs {
                    r.mask(buf, width, rect);
                }
                let color = if d.force {
                    Rgba::rgb(218, 108, 0)
                } else {
                    BLUE
                };
                fill_round_rect_aa(
                    buf,
                    self.vw,
                    self.vh,
                    sweep.rect,
                    1.,
                    if d.force {
                        Rgba::rgba(255, 145, 0, 55)
                    } else {
                        Rgba::rgba(0, 123, 255, 50)
                    },
                    Some((s, color)),
                );
                for rect in repairs {
                    fill_round_rect_aa(
                        buf,
                        self.vw,
                        self.vh,
                        rect,
                        1.,
                        Rgba::rgba(0, 0, 0, 0),
                        Some((s, BLUE)),
                    );
                }
                if d.smart() {
                    let p = d.current;
                    let rad = ((sweep.rect.bottom - sweep.rect.top) / 2).max(4);
                    let ring = RECT {
                        left: p.x - rad,
                        top: p.y - rad,
                        right: p.x + rad,
                        bottom: p.y + rad,
                    };
                    fill_round_rect_aa(
                        buf,
                        self.vw,
                        self.vh,
                        ring,
                        rad as f32,
                        Rgba::rgba(255, 255, 255, 45),
                        Some((2. * s, BLUE)),
                    );
                }
            }
        }
        if !self.annotations.is_empty() {
            render_annotations_cached_onto_bgra(
                &mut self.annot_cache,
                buf,
                self.vw,
                self.vh,
                area,
                &self.annotations,
                0,
                0,
                self.post_bar_scale,
                None,
                None,
            );
        }
        self.draw_review_controls(dc);
        let _ = BitBlt(hdc, 0, 0, self.vw, self.vh, dc, 0, 0, SRCCOPY);
        SelectObject(dc, old);
        let _ = DeleteDC(dc);
    }
    pub(super) unsafe fn draw_review_controls(&mut self, dc: HDC) {
        let Some(r) = &mut self.review else { return };
        let area = r.area;
        let buf = self.back_dib.as_mut_slice();
        let s = eraser::fitted_scale(self.active_mon_local, self.top_bar_scale);
        let label = if self.notes_from_ocr {
            if self.lang == UiLang::Vi {
                "Ghi chú nhanh  ·  Ctrl+Z hoàn tác  ·  Enter xong".to_string()
            } else {
                "Quick notes  ·  Ctrl+Z undo  ·  Enter done".to_string()
            }
        } else {
            r.label(self.lang)
        };

        let font = make_fluent_text_font((13. * s) as i32, FW_NORMAL.0 as i32);
        let prev = SelectObject(dc, font);
        let mon = self.active_mon_local;
        let w = measure_text_px(dc, &label) + (32. * s) as i32;
        let show = self.config.ocr_hint || r.pending.is_some() || r.words.is_empty();
        if !self.notes_from_ocr {
            r.tool.arrange(mon, area, w, s, show);
        }
        let (panel, bar) = (r.tool.hint, r.tool.bar);
        let bg = self.theme.flyout_bg;
        let fg = self.theme.text_primary;
        SetBkMode(dc, TRANSPARENT);
        let edit = eraser::notes(bar, r.tool.manual);
        let size_control = eraser::slider(bar, r.tool.manual);
        let body = RECT {
            right: size_control.right,
            ..bar
        };
        for rect in [body, edit] {
            toolbar::panel(buf, self.vw, self.vh, rect, s, bg, self.theme.flyout_stroke);
        }
        let hover = r.tool.pointer.is_some_and(|p| pt_in_rect(p, &edit));
        let ready = !r.source.is_empty() && r.pending.is_none();
        if let Some(panel) = panel {
            let alpha = if r.pending.is_some() || r.source.is_empty() {
                1.
            } else {
                toolbar::opacity(overlay_now_ms().saturating_sub(self.guide_start))
            };
            r.tool.hint_hidden = alpha <= 0.;
            toolbar::guide(dc, buf, self.vw, self.vh, panel, s, &label, alpha);
        }

        let handle = eraser::grip(bar);
        let mid = eraser::mode_split(bar, r.tool.manual);
        let restore = eraser::unblur_tab(bar, r.tool.manual);
        let cx = (handle.left + handle.right) / 2;
        let cy = (bar.top + bar.bottom) / 2;
        draw_drag_grip_dots(
            buf,
            self.vw,
            self.vh,
            cx,
            cy,
            s,
            toolbar::grip_color(self.theme.is_light, r.tool.moving.is_some()),
        );
        let pad = (3. * s) as i32;
        for manual in [false, true] {
            let tab = RECT {
                left: if manual { mid } else { handle.right },
                right: if manual { restore.left - pad } else { mid },
                top: bar.top + pad,
                bottom: bar.bottom - pad,
            };
            let active = !self.notes_from_ocr && !r.tool.restoring() && r.tool.brushing() == manual;
            SetTextColor(dc, fg.to_colorref());
            let name = Tr(self.lang).blur_mode(manual);
            let size = ((if manual { 16. } else { 26. }) * s).round() as i32;
            let gap = (5. * s).round() as i32;
            let tw = measure_text_px(dc, name);
            let left = (tab.left + tab.right - size - gap - tw) / 2;
            let glyph = RECT {
                left,
                right: left + size,
                ..tab
            };
            toolbar::blur_icon(dc, buf, self.vw, self.vh, glyph, s, &self.theme, manual);
            let label_rect = RECT {
                left: left + size + gap,
                right: left + size + gap + tw,
                ..tab
            };
            if active {
                toolbar::underline(
                    buf,
                    self.vw,
                    self.vh,
                    label_rect,
                    s,
                    self.theme.accent_indicator,
                );
            }
            draw_centered_glyph(dc, name, label_rect);
        }
        let restore_label = toolbar::unblur_button(
            dc,
            buf,
            self.vw,
            self.vh,
            restore,
            s,
            &self.theme,
            self.lang,
        );
        if !self.notes_from_ocr && r.tool.restoring() {
            toolbar::underline(
                buf,
                self.vw,
                self.vh,
                RECT {
                    bottom: restore.bottom - pad,
                    ..restore_label
                },
                s,
                self.theme.accent_indicator,
            );
        }
        if (hover || self.notes_from_ocr) && ready {
            let tile = RECT {
                left: edit.left + pad,
                top: edit.top + pad,
                right: edit.right - pad,
                bottom: edit.bottom - pad,
            };
            fill_round_rect_aa(
                buf,
                self.vw,
                self.vh,
                tile,
                5. * s,
                Rgba::rgba(0, 120, 212, if r.tool.pressing_notes { 65 } else { 32 }),
                None,
            );
        }
        let text = Tr(self.lang).seg_flow_quick_notes();
        let tw = measure_text_px(dc, text);
        let icon_w = (26. * s).round() as i32;
        let gap = (6. * s).round() as i32;
        let left = (edit.left + edit.right - icon_w - gap - tw) / 2;
        let ink = if ready { fg } else { self.theme.text_disabled };
        toolbar::edit_icon(
            buf,
            self.vw,
            self.vh,
            RECT {
                left,
                right: left + icon_w,
                ..edit
            },
            s,
            ink,
            bg,
        );
        SetTextColor(dc, ink.to_colorref());
        draw_centered_glyph(
            dc,
            text,
            RECT {
                left: left + icon_w + gap,
                right: left + icon_w + gap + tw,
                ..edit
            },
        );
        SetTextColor(dc, fg.to_colorref());
        if r.tool.manual {
            let (start, thumb, end) = r.tool.slider_positions();
            let accent = Rgba::rgb(0, 120, 212);
            let line = (1.5 * s).round().max(1.) as i32;
            for (left, right, tint) in [
                (start, end, Rgba::rgba(fg.0, fg.1, fg.2, 86)),
                (start, thumb, accent),
            ] {
                if right > left {
                    fill_round_rect_aa(
                        buf,
                        self.vw,
                        self.vh,
                        RECT {
                            left,
                            right,
                            top: cy - line,
                            bottom: cy + line,
                        },
                        line as f32,
                        tint,
                        None,
                    );
                }
            }
            let knob = (8. * s).round() as i32;
            let knob_rect = RECT {
                left: thumb - knob,
                right: thumb + knob,
                top: cy - knob,
                bottom: cy + knob,
            };
            draw_soft_shadow(buf, self.vw, self.vh, knob_rect, knob as f32, 3. * s, s, 65);
            fill_round_rect_aa(
                buf,
                self.vw,
                self.vh,
                knob_rect,
                knob as f32,
                accent,
                Some((2. * s, Rgba::rgb(255, 255, 255))),
            );
            SetTextColor(dc, fg.to_colorref());
            draw_centered_glyph(
                dc,
                &format!("Ø{}", 2 * r.tool.radius(1.)),
                RECT {
                    left: end + knob,
                    right: size_control.right - pad,
                    ..bar
                },
            );
        }
        if let Some(p) = r
            .tool
            .pointer
            .filter(|_| !self.notes_from_ocr && r.tool.active(area))
        {
            let rad = r.tool.radius(s);
            let ring = RECT {
                left: p.x - rad,
                top: p.y - rad,
                right: p.x + rad,
                bottom: p.y + rad,
            };
            fill_round_rect_aa(
                buf,
                self.vw,
                self.vh,
                ring,
                rad as f32,
                Rgba::rgba(0, 0, 0, 0),
                Some((
                    1.5 * s,
                    if r.tool.restoring() {
                        Rgba::rgb(0, 175, 118)
                    } else {
                        BLUE
                    },
                )),
            );
        }
        SelectObject(dc, prev);

        let _ = DeleteObject(font);
    }
}

#[test]
fn sweep_only_masks_intersecting_words_and_undo_restores_pixels() {
    let area = RECT {
        left: 1,
        top: 1,
        right: 10,
        bottom: 9,
    };
    let a = RECT {
        left: 2,
        top: 2,
        right: 5,
        bottom: 5,
    };
    let b = RECT {
        left: 6,
        top: 2,
        right: 9,
        bottom: 5,
    };
    let mut pixels: Vec<u8> = (0..400).map(|i| i as u8).collect();
    let before = pixels.clone();
    let mut r = Review {
        area,
        pending: None,
        source: raw_crop(&pixels, 10, area),
        words: vec![a, b],
        masked: vec![],
        redo: vec![],
        sweeps: vec![Sweep {
            manual: false,
            extra: vec![],
            brush_words: vec![],
            restore: Default::default(),
            rect: RECT {
                left: 1,
                top: 1,
                right: 6,
                bottom: 8,
            },
        }],
        drag: None,
        tool: Default::default(),
        count: 0,
        block: false,
        pixel: 0,
    };
    r.apply(&mut pixels, 10);
    assert_eq!(r.count, 1);
    assert_ne!(pixels, before);
    for i in 0..100 {
        if !(2..5).contains(&(i % 10)) || !(2..5).contains(&(i / 10)) {
            assert_eq!(pixels[i * 4..i * 4 + 4], before[i * 4..i * 4 + 4]);
        }
    }
    // Forced masking is exact, even when there are no recognized words.
    let normal = pixels.clone();
    r.sweeps.push(Sweep {
        rect: b,
        manual: true,
        extra: vec![],
        brush_words: vec![],
        restore: Default::default(),
    });
    r.apply(&mut pixels, 10);
    assert_eq!(r.count, 2);
    assert_ne!(pixels, normal);
    r.sweeps.pop();
    r.apply(&mut pixels, 10);
    assert_eq!(pixels, normal);
    r.words.clear();
    r.sweeps = vec![Sweep {
        rect: b,
        manual: true,
        extra: vec![],
        brush_words: vec![],
        restore: Default::default(),
    }];
    r.apply(&mut pixels, 10);
    assert_eq!(r.count, 1);
    assert_ne!(pixels, before);
    r.sweeps.clear();
    r.apply(&mut pixels, 10);
    assert_eq!(pixels, before);
}

#[test]
fn hint_never_covers_selection() {
    let mon = RECT {
        left: 100,
        top: 0,
        right: 1200,
        bottom: 800,
    };
    let top = RECT { bottom: 270, ..mon };
    let hint = place_hint(mon, top, 480, 40, 10).unwrap();
    assert!(hint.top >= 280 && hint.bottom <= 800);
    assert!(place_hint(mon, mon, 480, 40, 10).is_none());
    let side = RECT { right: 540, ..mon };
    assert!(place_hint(mon, side, 480, 40, 10).unwrap().left >= 550);
}

// A full-screen selection has no safe margin: omit the hint rather than
// obscuring the pixels the user is reviewing.
fn place_hint(mon: RECT, area: RECT, w: i32, h: i32, gap: i32) -> Option<RECT> {
    if w + 2 * gap > mon.right - mon.left || h + 2 * gap > mon.bottom - mon.top {
        return None;
    }
    let cx = ((area.left + area.right - w) / 2).clamp(mon.left + gap, mon.right - w - gap);
    let cy = ((area.top + area.bottom - h) / 2).clamp(mon.top + gap, mon.bottom - h - gap);
    [
        (cx, area.bottom + gap),
        (cx, area.top - gap - h),
        (area.right + gap, cy),
        (area.left - gap - w, cy),
    ]
    .into_iter()
    .find(|&(x, y)| {
        x >= mon.left + gap
            && x + w <= mon.right - gap
            && y >= mon.top + gap
            && y + h <= mon.bottom - gap
    })
    .map(|(x, y)| RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    })
}

#[test]
fn resweep_repairs_only_the_touched_line_live_and_undo_restores_it() {
    let area = RECT {
        left: 8,
        top: 4,
        right: 108,
        bottom: 74,
    };
    let anchor = RECT {
        left: 18,
        top: 18,
        right: 42,
        bottom: 38,
    };
    let mut pixels = vec![25u8; 120 * 80 * 4];
    // Missed word on the right, identical unrelated word on the next row.
    for y in (21..35).chain(43..57) {
        for x in (47..51).chain(55..60) {
            let p = (y * 120 + x) * 4;
            pixels[p..p + 3].fill(236);
        }
    }
    let mut r = Review {
        area,
        pending: None,
        source: raw_crop(&pixels, 120, area),
        words: vec![anchor],
        redo: vec![],
        sweeps: vec![],
        masked: vec![],
        drag: None,
        tool: Default::default(),
        count: 0,
        block: true,
        pixel: 0,
    };
    let large = RECT {
        left: 41,
        top: 9,
        right: 74,
        bottom: 64,
    };
    assert!(r.repairs(large).is_empty());
    r.commit(Sweep::normal(anchor));
    r.apply(&mut pixels, 120);
    let before = pixels.clone();
    assert!(r.repairs(RECT { left: 43, ..large }).is_empty());
    assert!(r.repairs(RECT { top: 39, ..large }).is_empty());
    let mut preview = before.clone();
    let extra = r.repairs(large);
    assert_eq!(extra.len(), 1);
    for rect in extra {
        r.mask(&mut preview, 120, rect);
    }
    assert_ne!(preview, before);
    assert_eq!(&preview[40 * 120 * 4..], &before[40 * 120 * 4..]);
    r.commit(Sweep::normal(large));
    r.apply(&mut pixels, 120);
    assert_eq!(preview, pixels);
    r.sweeps.pop();
    r.apply(&mut pixels, 120);
    assert_eq!(pixels, before);
    assert_eq!(r.masked.len(), 1);
}

#[test]
#[ignore = "Original Vietnamese screenshot, item 11 in SS_OCR_SAMPLES"]
fn resweep_recovers_a_missing_vietnamese_word_from_either_side() {
    let samples = std::env::var_os("SS_OCR_SAMPLES").unwrap();
    let Some(path) = std::env::split_paths(&samples).nth(10) else {
        return;
    };
    let mut decoder = png::Decoder::new(std::fs::File::open(path).unwrap());
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut bytes = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut bytes).unwrap();
    assert_eq!((info.width, info.height), (1347, 1933));
    let source: Vec<u8> = bytes[..info.buffer_size()]
        .chunks_exact(info.color_type.samples())
        .flat_map(|p| [p[2], p[1], p[0], 255])
        .collect();
    // Simulate OCR missing the entire word "về" between two real masks.
    let area = RECT {
        left: 0,
        top: 0,
        right: 1347,
        bottom: 1933,
    };
    let left = RECT {
        left: 123,
        top: 969,
        right: 183,
        bottom: 995,
    };
    let right = RECT {
        left: 217,
        top: 969,
        right: 293,
        bottom: 995,
    };
    let mut r = Review {
        area,
        pending: None,
        source,
        words: vec![left, right],
        redo: vec![],
        sweeps: vec![],
        masked: vec![],
        drag: None,
        tool: Default::default(),
        count: 0,
        block: false,
        pixel: 8,
    };
    for (anchor, x0, x1) in [(left, 178, 215), (right, 184, 222)] {
        r.masked = vec![anchor];
        let patches = r.repairs(RECT {
            left: x0,
            top: 948,
            right: x1,
            bottom: 1015,
        });
        assert_eq!(patches.len(), 1);
        let patch = patches[0];
        assert!(patch.left >= 183 && patch.right <= 217);
        assert_eq!((patch.top, patch.bottom), (969, 995));
        for y in 972..1000 {
            for x in 188..211 {
                if r.source[((y * 1347 + x) * 4 + 1) as usize] > 100 {
                    assert!(pt_in_rect(POINT { x, y }, &patch), "uncovered ({x},{y})");
                }
            }
        }
    }
}

#[test]
fn isolated_digit_retry_works_before_and_after_detection_and_undo() {
    let area = RECT {
        left: 10,
        top: 5,
        right: 58,
        bottom: 53,
    };
    let mut source = vec![25; 48 * 48 * 4];
    for y in 0..16 {
        let left = if y < 2 { 0 } else { 8 - (y - 2) / 2 };
        for x in left..if y < 2 { 10 } else { left + 2 } {
            let p = ((16 + y) * 48 + 19 + x) * 4;
            source[p..p + 3].fill(240);
        }
    }
    let mut r = Review {
        area,
        pending: None,
        source: vec![],
        words: vec![],
        masked: vec![],
        redo: vec![],
        sweeps: vec![],
        drag: None,
        tool: Default::default(),
        count: 0,
        block: false,
        pixel: 0,
    };
    r.commit(Sweep::normal(area));
    assert!(r.history(false));
    r.detected(source, vec![]);
    assert!(r.history(true));
    assert_eq!(r.sweeps[0].extra.len(), 1);
    assert_eq!(r.retry(area).len(), 1);
    let mut dib = vec![0; 64 * 64 * 4];
    r.apply(&mut dib, 64);
    assert_ne!(raw_crop(&dib, 64, area), r.source);
    r.sweeps.pop();
    r.apply(&mut dib, 64);
    assert_eq!(raw_crop(&dib, 64, area), r.source);
}

#[test]
fn right_drag_is_temporary_and_only_its_own_release_ends_it() {
    let mut t = eraser::Tool::default();
    for manual in [false, true] {
        t.manual = manual;
        t.start_brush(WM_RBUTTONUP);
        assert!(t.brushing());
        assert!(!t.ends_brush(WM_LBUTTONUP));
        assert!(t.ends_brush(WM_RBUTTONUP));
        t.cancel();
        assert_eq!(t.brushing(), manual);
        assert_eq!(t.manual, manual);
        assert!(!t.ends_brush(WM_RBUTTONUP));
    }
}

#[test]
fn second_pass_only_strengthens_the_repeated_word_and_undo_restores_it() {
    let area = RECT {
        left: 0,
        top: 0,
        right: 100,
        bottom: 32,
    };
    let a = RECT {
        left: 2,
        top: 4,
        right: 42,
        bottom: 28,
    };
    let b = RECT {
        left: 48,
        top: 4,
        right: 88,
        bottom: 28,
    };
    let source: Vec<u8> = (0..3200)
        .flat_map(|i| {
            let v = if (i % 100) % 19 < 5 { 230 } else { 25 };
            [v, v, v, 255]
        })
        .collect();
    for pixel in [0, 4, 8, 12, 16] {
        let mut r = Review {
            area,
            pending: None,
            source: source.clone(),
            words: vec![a, b],
            masked: vec![],
            redo: vec![],
            sweeps: vec![],
            tool: eraser::Tool::default(),
            drag: None,
            count: 0,
            block: true,
            pixel,
        };
        let mut frame = source.clone();
        r.commit(Sweep::normal(area));
        r.apply(&mut frame, 100);
        let once = frame.clone();
        r.commit(Sweep::normal(a));
        r.apply(&mut frame, 100);
        assert!(once != frame, "unchanged at {pixel}");
        for y in 0..32 {
            assert!(frame[y * 400 + 168..(y + 1) * 400] == once[y * 400 + 168..(y + 1) * 400]);
        }
        let twice = frame.clone();
        assert!(r.history(false));
        r.apply(&mut frame, 100);
        assert!(once == frame);
        assert!(r.history(true));
        r.apply(&mut frame, 100);
        assert!(twice == frame);
        assert!(!r.history(true));
        assert!(r.history(false));
        r.commit(Sweep::normal(area));
        assert!(!r.history(true));
    }
}

#[test]
fn dock_extends_right_and_moves_with_the_grip() {
    let mon = RECT {
        left: 120,
        top: 0,
        right: 1720,
        bottom: 1000,
    };
    let mut t = eraser::Tool::default();
    t.arrange(mon, mon, 560, 1., true);
    let toggle = eraser::notes(t.bar, t.manual);
    assert!(toggle.left > eraser::slider(t.bar, t.manual).right);
    let (x, y) = t.dock(mon, 640, 48);
    assert_eq!(x, t.bar.right);
    assert!(x + 640 <= mon.right);
    assert_eq!(y + 24, (t.bar.top + t.bar.bottom) / 2);
    let h = t.hint.unwrap();
    assert!(h.top >= y + 48);
    assert!(t.begin_move(POINT {
        x: h.left + 8,
        y: h.top + 8
    }));
    t.move_to(POINT {
        x: h.left - 30,
        y: h.top - 100,
    });
    t.arrange(mon, mon, 560, 1., true);
    let (nx, ny) = t.dock(mon, 640, 48);
    assert!(nx < x && ny < y);
    assert_eq!(nx, t.bar.right);
}

#[test]
fn five_levels_are_local_and_brush_inherits_auto_with_undo() {
    let area = RECT {
        left: 0,
        top: 0,
        right: 240,
        bottom: 32,
    };
    let a = RECT {
        left: 4,
        top: 4,
        right: 104,
        bottom: 28,
    };
    let b = RECT {
        left: 124,
        top: 4,
        right: 224,
        bottom: 28,
    };
    let source: Vec<u8> = (0..240 * 32)
        .flat_map(|i| {
            let x = i % 120;
            let v = if (8..24).contains(&(i / 240)) && x % 13 < 4 && x < 80 {
                230
            } else {
                25
            };
            [v, v, v, 255]
        })
        .collect();
    for pixel in [0, 4, 8, 12, 16] {
        for block in [false, true] {
            let mut r = Review {
                area,
                pending: None,
                source: source.clone(),
                words: vec![a, b],
                masked: vec![],
                redo: vec![],
                sweeps: vec![],
                tool: Default::default(),
                drag: None,
                count: 0,
                block,
                pixel,
            };
            let mut frame = source.clone();
            let mut expected = source.clone();
            for level in 1..=5 {
                r.commit(Sweep::normal(a));
                r.apply(&mut frame, 240);
                if pixel == 0 {
                    crate::text_blur::blur(&mut expected, 240, a);
                } else {
                    crate::text_blur::mosaic(&mut expected, 240, a, pixel as usize * level);
                }
                assert!(frame == expected, "auto pixel={pixel} level={level}");
            }
            r.commit(Sweep::normal(a));
            r.apply(&mut frame, 240);
            assert!(frame == expected);
            assert_eq!(r.sweeps.len(), 5);
            r.sweeps.truncate(3);
            r.apply(&mut frame, 240);
            let three = frame.clone();
            for release in [WM_LBUTTONUP, WM_RBUTTONUP] {
                r.tool.manual = release == WM_LBUTTONUP;
                r.tool.start_brush(release);
                r.erase_at(POINT { x: 190, y: 16 }, 6);
                let mut preview = frame.clone();
                r.preview_erase(&mut preview, 240);
                assert!(r.finish_erase());
                r.apply(&mut frame, 240);
                assert!(frame == preview);
                assert!(r.history(false));
                r.apply(&mut frame, 240);
                assert!(frame == three);
                assert!(r.history(true));
                r.apply(&mut frame, 240);
                assert!(frame == preview);
                assert!(
                    raw_crop(&frame, 240, a) == raw_crop(&frame, 240, b),
                    "brush must start at 3 pixel {pixel} block {block}"
                );
                for level in 4..=5 {
                    r.tool.start_brush(release);
                    r.erase_at(POINT { x: 190, y: 16 }, 6);
                    assert!(r.finish_erase(), "manual level {level}");
                    r.apply(&mut frame, 240);
                }
                assert!(raw_crop(&expected, 240, a) == raw_crop(&frame, 240, b));
                r.sweeps.truncate(3);
                r.apply(&mut frame, 240);
                assert!(frame == three);
            }
            r.sweeps.pop();
            r.apply(&mut frame, 240);
            r.tool.start_brush(WM_RBUTTONUP);
            r.erase_at(POINT { x: 190, y: 16 }, 6);
            assert!(r.finish_erase());
            r.apply(&mut frame, 240);
            assert!(
                raw_crop(&frame, 240, a) == raw_crop(&frame, 240, b),
                "undo lowers inherited level to 2"
            );
        }
    }
}

#[test]
fn bridge_does_not_double_apply_the_same_word() {
    let word = RECT {
        left: 30,
        top: 0,
        right: 70,
        bottom: 20,
    };
    let link = RECT {
        left: 10,
        right: 46,
        ..word
    };
    let mut levels = vec![(word, 0)];
    apply_brush_levels(&mut levels, &[], &[word], &[link], 3);
    assert_eq!(levels, vec![(word, 3), (RECT { right: 30, ..link }, 3)]);
}

#[test]
fn unblur_is_local_and_reversible() {
    let area = RECT {
        left: 4,
        top: 4,
        right: 52,
        bottom: 36,
    };
    let mut frame: Vec<_> = (0..60 * 40)
        .flat_map(|i| {
            let c = ((i % 60) % 5 * 50) as u8;
            [c, c, c, 255]
        })
        .collect();
    let original = frame.clone();
    let mut r = Review {
        area,
        source: raw_crop(&frame, 60, area),
        pending: None,
        words: vec![area],
        sweeps: vec![],
        redo: vec![],
        masked: vec![],
        drag: None,
        tool: Default::default(),
        count: 0,
        block: true,
        pixel: 8,
    };
    for _ in 0..5 {
        r.commit(Sweep::normal(area));
    }
    r.apply(&mut frame, 60);
    let blurred = frame.clone();
    r.tool.manual = true;
    r.tool.unblur = true;
    r.tool.start_brush(WM_LBUTTONUP);
    r.erase_at(POINT { x: 12, y: 18 }, 4);
    r.erase_at(POINT { x: 34, y: 18 }, 4);
    r.preview_erase(&mut frame, 60);
    let preview = frame.clone();
    assert!(r.finish_erase());
    r.apply(&mut frame, 60);
    assert!(frame == preview);
    for y in 0..40 {
        for x in 0..60 {
            let i = (60 * y + x) * 4;
            if (12..=34).contains(&x) && y == 18 {
                assert_eq!(frame[i], original[i]);
            }
            if y < 14 || y > 22 || x > 38 || x < 8 {
                assert_eq!(frame[i], blurred[i]);
            }
        }
    }
    assert!(r.history(false));
    r.apply(&mut frame, 60);
    assert!(frame == blurred);
    assert!(r.history(true));
    r.apply(&mut frame, 60);
    assert!(frame == preview);
    r.commit(Sweep::normal(area));
    r.apply(&mut frame, 60);
    assert!(frame == blurred);
}

#[test]
fn unblur_clip_cancel_and_right_override() {
    let mut tool = eraser::Tool::default();
    tool.manual = true;
    tool.unblur = true;
    let area = RECT {
        left: 7,
        top: 6,
        right: 60,
        bottom: 30,
    };
    let p = POINT { x: 7, y: 6 };
    tool.start_brush(WM_LBUTTONUP);
    tool.restore_at(p, 12, area, &[]);
    assert!(tool.restore.0.is_empty());
    tool.restore_at(p, 12, area, &[area]);
    assert_eq!(tool.restore.0[&6], [(7, 20)]);
    tool.restore.cover(RECT {
        left: 10,
        right: 16,
        ..area
    });
    assert_eq!(tool.restore.0[&6], [(7, 10), (16, 20)]);
    tool.cancel();
    assert!(tool.restore.0.is_empty());
    tool.start_brush(WM_RBUTTONUP);
    assert!(!tool.restoring());
    tool.cancel();
    assert!(tool.restoring());
}

#[test]
#[ignore = "Local annotated SS_OCR_SAMPLES"]
fn v4_word_sweeps_do_not_hit_neighbour_centres() {
    check_word_sweeps(crate::config::OcrEngine::Auto);
}

#[test]
#[ignore = "SS_OCR_SAMPLES with annotated Vietnamese screenshots"]
fn vi_word_sweeps() {
    check_word_sweeps(crate::config::OcrEngine::ViSynth);
}

#[cfg(test)]
fn check_word_sweeps(engine: crate::config::OcrEngine) {
    let paths = std::env::var_os("SS_OCR_SAMPLES").unwrap();
    let mut total = 0;
    for (i, path) in std::env::split_paths(&paths).enumerate().skip(9).take(2) {
        let mut dec = png::Decoder::new(std::fs::File::open(path).unwrap());
        dec.set_transformations(png::Transformations::EXPAND);
        let mut reader = dec.read_info().unwrap();
        let mut buf = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).unwrap();
        let pixels: Vec<_> = buf[..info.buffer_size()]
            .chunks_exact(info.color_type.samples())
            .flat_map(|p| [p[2], p[1], p[0], 255])
            .collect();
        let boxes = crate::text_blur::recognize(engine, &pixels, info.width, info.height).unwrap();
        let labels: Vec<_> = include_str!("../text_blur/coverage.csv")
            .lines()
            .skip(1)
            .filter_map(|line| {
                let mut c = line.split(',');
                if c.next()?.parse::<usize>().ok()? != i + 1 {
                    return None;
                }
                c.next()?;
                let mut num = || c.next()?.parse::<i32>().ok();
                let (left, right, top) = (num()?, num()?, num()?);
                Some(RECT {
                    left,
                    right,
                    top,
                    bottom: top + 1,
                })
            })
            .collect();
        for &target in &labels {
            total += 1;
            let sweep = Sweep::normal(target);
            let selected: Vec<_> = boxes.iter().filter(|&&b| hits(b, &sweep)).collect();
            assert!(!selected.is_empty(), "miss {target:?}");
            for &other in &labels {
                if target == other {
                    continue;
                }
                let p = POINT {
                    x: (other.left + other.right) / 2,
                    y: other.top,
                };
                assert!(
                    !selected.iter().any(|b| pt_in_rect(p, b)),
                    "{target:?} also selected {other:?}"
                );
            }
        }
    }
    assert_eq!(total, 293);
}

#[test]
#[ignore = "SS_BUTTON_DIR/button1.png original, including all five flags"]
fn vi_repeat_sweep_preserves_flag_pixels() {
    let root = std::path::PathBuf::from(std::env::var_os("SS_BUTTON_DIR").unwrap());
    let mut decoder = png::Decoder::new(std::fs::File::open(root.join("button1.png")).unwrap());
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut rd = decoder.read_info().unwrap();
    let mut buf = vec![0; rd.output_buffer_size()];
    let info = rd.next_frame(&mut buf).unwrap();
    let src: Vec<_> = buf[..info.buffer_size()]
        .chunks_exact(info.color_type.samples())
        .flat_map(|p| [p[2], p[1], p[0], 255])
        .collect();
    let area = RECT {
        left: 0,
        top: 0,
        right: info.width as i32,
        bottom: info.height as i32,
    };
    let words = crate::text_blur::recognize(
        crate::config::OcrEngine::ViSynth,
        &src,
        info.width,
        info.height,
    )
    .unwrap();
    let mut problems = Vec::new();
    for block in [false, true] {
        let mut pixels = src.clone();
        let mut review = Review {
            area,
            pending: None,
            source: src.clone(),
            words: words.clone(),
            redo: vec![],
            sweeps: vec![],
            masked: vec![],
            drag: None,
            tool: Default::default(),
            count: 0,
            block,
            pixel: 4,
        };
        for pass in 1..=3 {
            review.commit(Sweep::normal(area));
            review.apply(&mut pixels, info.width as usize);
            let mut changes = [0; 5];
            for (k, y) in [348, 457, 565, 674, 783].into_iter().enumerate() {
                for v in y - 30..y + 30 {
                    for u in 172..232 {
                        let i = (v * info.width as usize + u) * 4;
                        changes[k] += usize::from(pixels[i..i + 4] != src[i..i + 4]);
                    }
                }
            }
            if changes != [0; 5] {
                problems.push((block, pass, changes));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
#[ignore = "Vision Lab: SS_VISION_DIR with truth.json and SS_RENDER_BOXES export"]
fn brush_render_guard() {
    let root = std::path::PathBuf::from(std::env::var_os("SS_VISION_DIR").unwrap());
    let read = |path: std::path::PathBuf| {
        serde_json::from_slice::<serde_json::Value>(&std::fs::read(path).unwrap()).unwrap()
    };
    let truth = read(root.join("truth.json"));
    let export = read(std::env::var_os("SS_RENDER_BOXES").unwrap().into());
    let rows = export.as_array().unwrap();
    let samples = truth["samples"].as_array().unwrap();
    assert_eq!(rows.len(), samples.len());
    let mut bad = vec![];
    let mut checked = 0;
    let mut changed = 0;
    for (item, row) in samples.iter().zip(rows) {
        assert_eq!(item["sha256"], row["sha256"]);
        let file = item["file"].as_str().unwrap();
        assert!(
            file.ends_with(".png")
                && file
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
        );
        let mut decoder = png::Decoder::new(std::fs::File::open(root.join(file)).unwrap());
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut rd = decoder.read_info().unwrap();
        let mut buf = vec![0; rd.output_buffer_size()];
        let info = rd.next_frame(&mut buf).unwrap();
        let src: Vec<_> = buf[..info.buffer_size()]
            .chunks_exact(info.color_type.samples())
            .flat_map(|p| [p[2], p[1], p[0], 255])
            .collect();
        let area = RECT {
            left: 0,
            top: 0,
            right: info.width as i32,
            bottom: info.height as i32,
        };

        let words: Vec<RECT> = serde_json::from_value::<Vec<[i32; 4]>>(row["boxes"].clone())
            .unwrap()
            .into_iter()
            .map(|[left, top, right, bottom]| RECT {
                left,
                top,
                right,
                bottom,
            })
            .collect();
        let mut points = vec![];
        let mut guards = vec![];
        for target in item["targets"].as_array().unwrap() {
            let runs: Vec<[i32; 3]> = serde_json::from_value(target["runs"].clone()).unwrap();
            match target["kind"].as_str().unwrap() {
                "icon" | "border" => guards.push((&target["label"], runs)),
                "word" | "digit" => {
                    let [y, l, r] = runs[runs.len() / 2];
                    points.push(POINT { x: (l + r) / 2, y });
                }
                _ => {}
            }
        }
        if file == "latest.png" {
            for y in [765, 1013, 1328, 1576] {
                points.push(POINT { x: 701, y });
            }
        }
        if file == "dots-light.png" {
            points.push(POINT { x: 776, y: 249 });
        }
        if points.is_empty() {
            points.extend(words.iter().map(|r| POINT {
                x: (r.left + r.right) / 2,
                y: (r.top + r.bottom) / 2,
            }));
        }
        if points.is_empty() {
            points.push(POINT {
                x: area.right / 2,
                y: area.bottom / 2,
            });
        }
        // Also probe the middle of controls even when no OCR box remains.
        match file {
            "user-user-40.png" | "user-user-37.png" | "user-user-02.png" => points.push(POINT {
                x: area.right / 2,
                y: area.bottom / 2,
            }),
            _ => {}
        }
        let mut first = None;
        for right in [false, true] {
            let mut pixels = src.clone();
            let mut review = Review {
                area,
                pending: None,
                source: src.clone(),
                words: words.clone(),
                redo: vec![],
                sweeps: vec![],
                masked: vec![],
                drag: None,
                tool: Default::default(),
                count: 0,
                block: true,
                pixel: 4,
            };

            review.tool.manual = !right;
            let end = if right { WM_RBUTTONUP } else { WM_LBUTTONUP };
            for &p in &points {
                review.tool.start_brush(end);
                for dx in [-3, 0, 3] {
                    review.erase_at(
                        POINT {
                            x: p.x + dx,
                            y: p.y,
                        },
                        10,
                    );
                }
                assert!(review.tool.ends_brush(end));
                review.finish_erase();
            }
            review.apply(&mut pixels, info.width as usize);
            if let Some(prev) = &first {
                assert!(prev == &pixels, "brush mismatch {file}");
            }
            for (label, runs) in &guards {
                checked += 1;
                if runs.iter().any(|&[y, l, r]| {
                    let off = |x: i32| 4 * (y as usize * info.width as usize + x as usize);
                    pixels[off(l)..off(r)] != src[off(l)..off(r)]
                }) {
                    bad.push((file, right, *label));
                }
            }
            if pixels != src {
                changed += 1;
            }
            first = Some(pixels);
        }
    }
    println!(
        "render {} changed {changed} guards {checked} bad {bad:?}",
        rows.len()
    );
    assert!(changed > 0 && checked > 0 && bad.is_empty());
}

#[test]
#[ignore = "SS_VISION_DIR/eight.png: white 8 beside a dropdown"]
fn eight_on_button() {
    let root = std::path::PathBuf::from(std::env::var_os("SS_VISION_DIR").unwrap());
    let mut decoder = png::Decoder::new(std::fs::File::open(root.join("eight.png")).unwrap());
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut rd = decoder.read_info().unwrap();
    let mut buf = vec![0; rd.output_buffer_size()];
    let info = rd.next_frame(&mut buf).unwrap();
    let src: Vec<_> = buf[..info.buffer_size()]
        .chunks_exact(info.color_type.samples())
        .flat_map(|p| [p[2], p[1], p[0], 255])
        .collect();
    let area = RECT {
        left: 0,
        top: 0,
        right: info.width as i32,
        bottom: info.height as i32,
    };

    let mut failed = Vec::new();
    for mode in 0..5 {
        let words = if mode < 3 {
            use crate::config::OcrEngine::*;
            crate::text_blur::recognize([Auto, Tiny, ViSynth][mode], &src, info.width, info.height)
                .unwrap()
        } else {
            vec![]
        };
        let mut pixels = src.clone();
        let mut review = Review {
            area,
            pending: None,
            source: src.clone(),
            words: words.clone(),
            redo: vec![],
            sweeps: vec![],
            masked: vec![],
            drag: None,
            tool: Default::default(),
            count: 0,
            block: true,
            pixel: 0,
        };

        if mode < 3 {
            review.commit(Sweep::normal(area));
        } else {
            review.tool.manual = mode == 3;
            review.tool.start_brush(if mode == 3 {
                WM_LBUTTONUP
            } else {
                WM_RBUTTONUP
            });
            for x in 1134..1143 {
                review.erase_at(POINT { x, y: 155 }, 10);
            }
            review.finish_erase();
        }
        review.apply(&mut pixels, info.width as usize);
        let i = |x: usize, y: usize| 4 * (info.width as usize * y + x);
        let visible = (147..164).any(|y| (1132..1144).any(|x| pixels[i(x, y) + 2] > 205));
        if visible {
            failed.push(mode);
        }
        for y in 114..198 {
            for x in 1080..1230 {
                if x < 1100 || x >= 1160 || y < 136 || y >= 177 {
                    let p = i(x, y);
                    assert_eq!(&src[p..p + 4], &pixels[p..p + 4], "mode {mode} at {x},{y}");
                }
            }
        }
    }
    assert!(failed.is_empty(), "visible: {failed:?}");
}

#[cfg(test)]
impl OverlaySession {
    pub(super) fn verify_photo_review(&mut self) {
        let r = self.review.as_mut().unwrap();
        let v = r.area;
        assert_eq!(v.right - v.left, 640);
        let region = RECT { left: v.left+16, top: v.top+16, right: v.left+80, bottom: v.top+80 };
        r.masked.push(region);
        let buf = self.photo.as_mut().unwrap().working.as_mut().unwrap();
        for y in region.top..region.bottom {
            let i = ((y*self.vw + region.left)*4) as usize;
            buf[i..i+64*4].fill(55);
        }
        let (_, _, out) = self.extract_final_selection_bgra().unwrap();
        assert_eq!(out[(50*800+50)*4], 55);
        assert_eq!(out[(50*800+110)*4], 255);
        self.annotations.push(AnnotationItem::HighlightBox {
            rect_local: region, shape: HighlightShape::RoundedRect, rgb: 0xff0000,
            thick: crate::annotations::DEFAULT_THICK,
        });
        let (_, _, marked) = self.extract_final_selection_bgra().unwrap();
        assert_ne!(out, marked);
        self.annotations.clear();
    }
}
