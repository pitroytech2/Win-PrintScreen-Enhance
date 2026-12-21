use super::*;

pub(super) const BAR_DIP: i32 = 464;
const NOTES_DIP: i32 = 140;
const GAP_DIP: i32 = 12;
const SLIDER_DIP: i32 = 124;
pub(super) fn fitted_scale(mon: RECT, scale: f32) -> f32 {
    toolbar::bar_scale(mon, scale).min((mon.right - mon.left).max(1) as f32 / (BAR_DIP + 16) as f32)
}
pub(super) fn bar_dip(manual: bool) -> i32 {
    if manual {
        BAR_DIP
    } else {
        BAR_DIP - SLIDER_DIP
    }
}
fn units(bar: RECT, manual: bool, dip: i32) -> i32 {
    let width = bar_dip(manual);
    ((bar.right - bar.left) * dip + width / 2) / width
}

// Auto and Manual are mutually exclusive. The tray is drawn only in the
// overlay's back buffer, never in the capture. Tab moves a floating tray.
fn layout(
    mon: RECT,
    area: RECT,
    w: i32,
    s: f32,
    hint: bool,
    flip: bool,
    manual: bool,
) -> (Option<RECT>, RECT) {
    let px = |v: f32| (v * s).round() as i32;
    let gap = px(7.);
    let available = (mon.right - mon.left - 2 * gap).max(2);
    let bw = px(bar_dip(manual) as f32).min(available);
    let bh = px(toolbar::BAR_HEIGHT as f32);
    let hh = px(23.);
    let show = hint && w <= available && mon.bottom - mon.top >= hh + bh + 3 * gap;
    let width = if show { w.max(bw) } else { bw };
    let height = if show { hh + gap + bh } else { bh };
    let full = (area.right - area.left) * 10 >= (mon.right - mon.left) * 9
        && (area.bottom - area.top) * 10 >= (mon.bottom - mon.top) * 9;
    let outside = if full || flip {
        None
    } else {
        place_hint(mon, area, width, height, gap)
    };
    let group = outside.unwrap_or_else(|| {
        let left = (mon.left + mon.right - width) / 2;
        let top = if flip {
            mon.top + gap
        } else {
            mon.bottom - gap - height
        };
        RECT {
            left,
            top,
            right: left + width,
            bottom: top + height,
        }
    });
    let left = (group.left + group.right - bw) / 2;
    let bar = RECT {
        left,
        right: left + bw,
        top: group.top,
        bottom: group.top + bh,
    };
    (
        show.then_some(RECT {
            top: group.bottom - hh,
            ..group
        }),
        bar,
    )
}

pub(super) fn grip(bar: RECT) -> RECT {
    RECT {
        right: bar.left + (bar.bottom - bar.top) * 4 / 5,
        ..bar
    }
}

// Shared bounds for hit testing, track and both mode tabs.
pub(super) fn notes(bar: RECT, manual: bool) -> RECT {
    RECT {
        left: bar.right - units(bar, manual, NOTES_DIP),
        ..bar
    }
}
pub(super) fn slider(bar: RECT, manual: bool) -> RECT {
    let right = notes(bar, manual).left - units(bar, manual, GAP_DIP);
    RECT {
        left: right
            - if manual {
                units(bar, manual, SLIDER_DIP)
            } else {
                0
            },
        right,
        ..bar
    }
}
pub(super) fn mode_split(bar: RECT, manual: bool) -> i32 {
    let left = grip(bar).right;
    left + (slider(bar, manual).left - left) * 46 / 100
}
fn track(bar: RECT) -> (i32, i32) {
    let h = bar.bottom - bar.top;
    let start = slider(bar, true).left + h / 3;
    (start, (slider(bar, true).right - h * 4 / 3).max(start + 1))
}

pub(super) fn hit(bar: RECT, manual: bool, p: POINT) -> Option<bool> {
    (pt_in_rect(p, &bar) && !pt_in_rect(p, &grip(bar)) && p.x < slider(bar, manual).left)
        .then_some(p.x >= mode_split(bar, manual))
}

// Join across whitespace only on the row under the brush. Use the nearest
// edge on each side; never use the full drag rectangle as a reference.
fn bridge(p: POINT, radius: i32, masks: &[RECT]) -> Option<RECT> {
    let mut left: Option<RECT> = None;
    let mut right: Option<RECT> = None;
    for &r in masks {
        let h = r.bottom - r.top;
        if h < 6 || h > radius * 5 || p.y < r.top || p.y >= r.bottom {
            continue;
        }
        if r.right <= p.x {
            if left.is_none_or(|a| a.right < r.right) {
                left = Some(r);
            }
        } else if r.left > p.x {
            if right.is_none_or(|a| a.left > r.left) {
                right = Some(r);
            }
        } else {
            return None;
        }
    }
    let near = |r: &RECT| (r.left - p.x).max(p.x - r.right) <= 2 * (r.bottom - r.top);
    let l = left.filter(near);
    let r = right.filter(near);
    let a = l.or(r)?;
    let mut rect = RECT {
        left: l.map_or(p.x - radius, |b| b.right),
        right: r.map_or(p.x + radius + 1, |b| b.left),
        top: a.top,
        bottom: a.bottom,
    };
    if let (Some(l), Some(r)) = (l, r) {
        let overlap = l.bottom.min(r.bottom) - l.top.max(r.top);
        let height = (l.bottom - l.top).max(r.bottom - r.top);
        if overlap * 3 < 2 * height || r.left - l.right > 3 * height {
            return None;
        }
        rect.top = l.top.min(r.top);
        rect.bottom = l.bottom.max(r.bottom);
    }
    Some(rect)
}
pub(super) struct Ink {
    pub(super) rect: RECT,
    #[cfg(test)]
    background: [u8; 3],
    // Non-background pixel runs, in capture coordinates.
    runs: Vec<(i32, i32, i32)>,
}
impl Ink {
    // Never trace the original glyph over an existing blur. Also clip
    // partial overlaps, including when Auto is applied after Manual.
    fn overlaps(&self, masks: &[RECT]) -> Vec<RECT> {
        masks
            .iter()
            .copied()
            .filter(|r| {
                r.left < self.rect.right
                    && r.right > self.rect.left
                    && r.top < self.rect.bottom
                    && r.bottom > self.rect.top
            })
            .collect()
    }
    pub fn visible(&self, masks: &[RECT]) -> bool {
        let overlaps = self.overlaps(masks);
        self.runs.iter().any(|&(y, l, r)| {
            (l..r).any(|x| !overlaps.iter().any(|b| pt_in_rect(POINT { x, y }, b)))
        })
    }
    // Fixture diagnostic: measure detected foreground coverage independently of blur.
    #[cfg(test)]
    fn paint(&self, buf: &mut [u8], stride: usize, masks: &[RECT]) {
        let overlaps = self.overlaps(masks);
        for &(y, l, r) in &self.runs {
            for x in l..r {
                if overlaps.iter().any(|b| pt_in_rect(POINT { x, y }, b)) {
                    continue;
                }
                let i = (y as usize * stride + x as usize) * 4;
                buf[i..i + 3].copy_from_slice(&self.background);
            }
        }
    }
}

// Require a dominant, locally flat background even inside an OCR box.
// Reject photos, strong textures, or frames with no contrasting text.
// Include low-contrast anti-aliasing only next to a strong ink pixel.
fn extract(src: &[u8], area: RECT, rect: RECT) -> Option<Ink> {
    let rect = intersect_rect(&area, &rect);
    let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
    if !(2..=1024).contains(&w) || !(6..=96).contains(&h) || src.is_empty() {
        return None;
    }
    let stride = (area.right - area.left) as usize;
    let rgb = |x: i32, y: i32| {
        let i = 4 * ((y - area.top) as usize * stride + (x - area.left) as usize);
        [src[i], src[i + 1], src[i + 2]]
    };
    let mut border = Vec::new();
    for x in rect.left..rect.right {
        border.push(rgb(x, rect.top));
        border.push(rgb(x, rect.bottom - 1));
    }
    // The upper or lower border may already belong to another masked
    // line. Use the dominant tone of the whole candidate in that case.
    let mut bg = [0; 3];
    for c in 0..3 {
        border.sort_unstable_by_key(|p| p[c]);
        bg[c] = border[border.len() / 2][c];
    }
    let mut hist = [0usize; 64];
    for y in rect.top..rect.bottom {
        for x in rect.left..rect.right {
            hist[rgb(x, y)[1] as usize / 4] += 1;
        }
    }
    let (bin, &votes) = hist.iter().enumerate().max_by_key(|v| *v.1)?;
    if votes * 4 >= (w * h) as usize && bg[1].abs_diff((bin * 4 + 2) as u8) > 8 {
        let mut cluster = Vec::with_capacity(votes);
        for y in rect.top..rect.bottom {
            for x in rect.left..rect.right {
                let p = rgb(x, y);
                if p[1] as usize / 4 == bin {
                    cluster.push(p);
                }
            }
        }
        for c in 0..3 {
            cluster.sort_unstable_by_key(|p| p[c]);
            bg[c] = cluster[cluster.len() / 2][c];
        }
    }
    let diff = |p: [u8; 3]| (0..3).map(|c| p[c].abs_diff(bg[c])).max().unwrap();
    if votes * 3 < (w * h) as usize
        && border.iter().filter(|p| diff(**p) <= 14).count() * 5 < border.len() * 3
    {
        return None;
    }
    let mut runs = vec![];
    let mut strong = 0;
    let mut flat = 0;
    let mut saturated = 0;
    for y in rect.top..rect.bottom {
        let mut start = None;
        for x in rect.left..rect.right {
            let p = rgb(x, y);
            let d = diff(p);
            let core = d >= 38;
            if d <= 10 {
                flat += 1;
            }
            if core {
                strong += 1;
                if p.iter().max().unwrap() - p.iter().min().unwrap() > 140 {
                    saturated += 1;
                }
            }
            let ink = core
                || d >= 7
                    && ((x > rect.left && diff(rgb(x - 1, y)) >= 38)
                        || (x + 1 < rect.right && diff(rgb(x + 1, y)) >= 38)
                        || (y > rect.top && diff(rgb(x, y - 1)) >= 38)
                        || (y + 1 < rect.bottom && diff(rgb(x, y + 1)) >= 38));
            if ink {
                start.get_or_insert(x);
            } else if let Some(l) = start.take() {
                runs.push((y, l, x));
            }
        }
        if let Some(l) = start {
            runs.push((y, l, rect.right));
        }
    }
    if strong < 6 || flat * 5 < w * h * 2 || strong * 5 > w * h * 3 || saturated * 4 > strong * 3 {
        return None;
    }
    let left = runs.iter().map(|v| v.1).min()?;
    let right = runs.iter().map(|v| v.2).max()?;
    let top = runs.first()?.0;
    let bottom = runs.last()?.0 + 1;
    let (iw, ih) = (right - left, bottom - top);
    // Recheck compact detections: toolbar icons may be tagged as words.
    if iw * 4 <= ih * 5 && iw * 5 >= ih * 4 {
        let score = crate::text_blur::glyph::glyph_logit(iw as usize, ih as usize, |x, y| {
            diff(rgb(left + x as i32, top + y as i32)) >= 48
        });

        if score < 0.8 {
            let solo = crate::text_blur::solo::find(src, area, rect);

            if solo.is_empty() {
                // A compact word can be two glyphs with only an antialiased seam.
                let foreground = |x: i32, y: i32| rgb(x, y)[1].abs_diff(bg[1]) >= 105;
                let split = (left + iw / 3..right - iw / 3)
                    .find(|&x| (top..bottom).filter(|&y| foreground(x, y)).count() <= 1)?;
                for (start, end) in [(left, split), (split + 1, right)] {
                    let occupied = |&y: &i32| (start..end).any(|x| foreground(x, y));
                    let t = (top..bottom).find(occupied)?;
                    let b = (top..bottom).rfind(occupied)?;
                    if b - t < 5
                        || crate::text_blur::glyph::glyph_logit(
                            (end - start) as usize,
                            (b - t + 1) as usize,
                            |x, y| foreground(start + x as i32, t + y as i32),
                        ) < 0.8
                    {
                        return None;
                    }
                }
            }
        }
    }
    Some(Ink {
        rect,
        #[cfg(test)]
        background: bg,
        runs,
    })
}

#[derive(Default)]
pub(super) struct Tool {
    pub manual: bool,
    pub resizing: bool,
    pub pressing_notes: bool,
    radius_dip: Option<i32>,
    pub flip: bool,
    pub bar: RECT,
    pub hint: Option<RECT>,
    pub hint_hidden: bool,
    pub anchor: Option<POINT>,
    pub moving: Option<POINT>,
    pub pointer: Option<POINT>,
    release: Option<u32>,
    pub pending: Vec<Ink>,
    pub links: Vec<RECT>,
    last: Option<POINT>,
    checked: std::collections::HashSet<(i32, i32, i32, i32)>,
}

impl Tool {
    const MIN: i32 = 4;
    const MAX: i32 = 32;
    pub fn radius(&self, scale: f32) -> i32 {
        (self.radius_dip.unwrap_or(10) as f32 * scale)
            .round()
            .max(1.) as i32
    }
    pub fn begin_resize(&mut self, p: POINT) -> bool {
        if !self.manual || !pt_in_rect(p, &slider(self.bar, true)) {
            return false;
        }
        self.resizing = true;
        self.pointer = None;
        self.resize(p.x);
        true
    }
    pub fn resize(&mut self, x: i32) {
        let (lo, hi) = track(self.bar);
        self.radius_dip = Some(
            Self::MIN
                + ((x.clamp(lo, hi) - lo) * (Self::MAX - Self::MIN) + (hi - lo) / 2) / (hi - lo),
        );
    }
    pub fn slider_positions(&self) -> (i32, i32, i32) {
        let (lo, hi) = track(self.bar);
        let range = Self::MAX - Self::MIN;
        (
            lo,
            lo + ((hi - lo) * (self.radius(1.) - Self::MIN) + range / 2) / range,
            hi,
        )
    }

    pub fn arrange(&mut self, mon: RECT, area: RECT, w: i32, s: f32, show: bool) {
        let (mut hint, mut bar) = layout(mon, area, w, s, show, self.flip, self.manual);
        if let Some(anchor) = self.anchor {
            // Anchor by tray center so changes to the hint don't shift the buttons.
            let bounds = hint.unwrap_or(bar);
            let dx = (anchor.x - (bar.left + bar.right) / 2).clamp(
                mon.left - bounds.left,
                (mon.right - bounds.right).max(mon.left - bounds.left),
            );
            let dy = (anchor.y - (bar.top + bar.bottom) / 2).clamp(
                mon.top - bar.top,
                (mon.bottom - bounds.bottom).max(mon.top - bar.top),
            );
            for r in hint.iter_mut().chain([&mut bar]) {
                r.left += dx;
                r.right += dx;
                r.top += dy;
                r.bottom += dy;
            }
        }
        self.hint = hint;
        self.bar = bar;
    }
    // Dock against the toggle, shifting the entire group only if it would clip.
    pub fn dock(&mut self, mon: RECT, w: i32, h: i32) -> (i32, i32) {
        let b = self.bar;
        let top = (b.top + b.bottom - h) / 2;
        let dx = (mon.right - b.right - w - 4)
            .min(0)
            .max(mon.left + 4 - b.left);
        let lift = (b.top - top).max(0);
        let dy = (mon.bottom - 4 - self.hint.map_or(top + h, |r| r.bottom + lift))
            .min(0)
            .max(mon.top + 4 - top);
        self.bar = RECT {
            left: b.left + dx,
            right: b.right + dx,
            top: b.top + dy,
            bottom: b.bottom + dy,
        };
        if let Some(r) = &mut self.hint {
            let shift = dx.clamp(mon.left - r.left, mon.right - r.right);
            r.left += shift;
            r.right += shift;
            r.top += dy + lift;
            r.bottom += dy + lift;
        }
        (self.bar.right, top + dy)
    }
    pub fn handle(&self, p: POINT) -> bool {
        pt_in_rect(p, &grip(self.bar))
            || (!self.hint_hidden && self.hint.is_some_and(|h| pt_in_rect(p, &h)))
    }
    pub fn begin_move(&mut self, p: POINT) -> bool {
        if !self.handle(p) {
            return false;
        }
        self.start_move(p);
        true
    }
    pub fn start_move(&mut self, p: POINT) {
        self.moving = Some(POINT {
            x: p.x - (self.bar.left + self.bar.right) / 2,
            y: p.y - (self.bar.top + self.bar.bottom) / 2,
        });
        self.pointer = None;
    }
    pub fn move_to(&mut self, p: POINT) {
        if let Some(offset) = self.moving {
            self.anchor = Some(POINT {
                x: p.x - offset.x,
                y: p.y - offset.y,
            });
        }
    }

    pub fn start_brush(&mut self, release: u32) {
        self.release = Some(release);
    }
    pub fn drawing(&self) -> bool {
        self.release.is_some()
    }
    pub fn brushing(&self) -> bool {
        self.manual || self.drawing()
    }
    pub fn ends_brush(&self, msg: u32) -> bool {
        self.release == Some(msg)
    }
    pub fn active(&self, area: RECT) -> bool {
        self.brushing()
            && self.pointer.is_some_and(|p| {
                pt_in_rect(p, &area)
                    && (self.drawing() || !self.handle(p) && !pt_in_rect(p, &self.bar))
            })
    }
    pub fn cancel(&mut self) {
        self.pressing_notes = false;
        self.resizing = false;
        self.release = None;
        self.last = None;
        self.pending.clear();
        self.links.clear();
        self.checked.clear();
    }

    // Interpolate samples so a quick pass across a gap behaves like a slow one.
    pub fn link(&mut self, p: POINT, area: RECT, source: &[u8], masks: &[RECT], radius: i32) {
        if masks.is_empty() || !pt_in_rect(p, &area) {
            return;
        }
        let from = self.last.unwrap_or(p);
        let n = ((from.x - p.x).abs().max((from.y - p.y).abs()) / radius.max(1) + 1).min(128);
        for i in 1..=n {
            let pos = POINT {
                x: from.x + (p.x - from.x) * i / n,
                y: from.y + (p.y - from.y) * i / n,
            };
            let Some(candidate) = bridge(pos, radius, masks) else {
                continue;
            };
            let rect = intersect_rect(&area, &candidate);
            if rect.right <= rect.left || rect.bottom <= rect.top {
                continue;
            }
            if self.links.iter().any(|r| {
                r.left <= rect.left
                    && r.right >= rect.right
                    && r.top <= rect.top
                    && r.bottom >= rect.bottom
            }) {
                continue;
            }
            // Avoid crossing a photograph or a large saturated graphic.
            let stride = (area.right - area.left) as usize;
            let mut hist = [0; 32];
            let mut color = 0;
            let mut count = 0;
            for y in rect.top..rect.bottom {
                for x in rect.left..rect.right {
                    let j = ((y - area.top) as usize * stride + (x - area.left) as usize) * 4;
                    let px = &source[j..j + 3];
                    hist[(px[1] / 8) as usize] += 1;
                    color += i32::from(px.iter().max().unwrap() - px.iter().min().unwrap() > 105);
                    count += 1;
                }
            }
            let peak = *hist.iter().max().unwrap();
            if peak * 3 < count || peak == count || color * 3 > count {
                continue;
            }
            self.links.retain(|r| {
                !(rect.left <= r.left
                    && rect.right >= r.right
                    && rect.top <= r.top
                    && rect.bottom >= r.bottom)
            });
            self.links.push(rect);
        }
    }
    pub fn stroke(&mut self, p: POINT, area: RECT, src: &[u8], words: &[RECT], radius: i32) {
        self.pointer = Some(p);
        if !pt_in_rect(p, &area) {
            self.last = None;
            return;
        }
        let from = self.last.replace(p).unwrap_or(p);
        let steps = ((p.x - from.x).abs().max((p.y - from.y).abs()) / radius.max(1) + 1).min(128);
        for i in 1..=steps {
            let x = from.x + (p.x - from.x) * i / steps;
            let y = from.y + (p.y - from.y) * i / steps;
            let touches = |r: &RECT| {
                let dx = (r.left - x).max(x - r.right + 1).max(0);
                let dy = (r.top - y).max(y - r.bottom + 1).max(0);
                dx * dx + dy * dy <= radius * radius
            };
            let mut known = false;
            for &word in words.iter().filter(|r| touches(r)) {
                known = true;
                self.add(src, area, word);
            }
            if !known && !self.pending.iter().any(|ink| touches(&ink.rect)) {
                let d = radius * 2;
                let crop = intersect_rect(
                    &area,
                    &RECT {
                        left: x - d,
                        right: x + d + 1,
                        top: y - d,
                        bottom: y + d + 1,
                    },
                );
                for word in crate::text_blur::solo::find(src, area, crop)
                    .into_iter()
                    .filter(touches)
                {
                    self.add(src, area, word);
                }
            }
        }
    }
    fn add(&mut self, src: &[u8], area: RECT, rect: RECT) {
        if !self
            .checked
            .insert((rect.left, rect.top, rect.right, rect.bottom))
        {
            return;
        }
        let center = POINT {
            x: (rect.left + rect.right) / 2,
            y: (rect.top + rect.bottom) / 2,
        };
        if self.pending.iter().any(|i| pt_in_rect(center, &i.rect)) {
            return;
        }
        if let Some(ink) = extract(src, area, rect) {
            self.pending.push(ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rect(l: i32, t: i32, r: i32, b: i32) -> RECT {
        RECT {
            left: l,
            top: t,
            right: r,
            bottom: b,
        }
    }
    #[test]
    fn two_modes_fit_below_hint_or_move_out_of_the_way() {
        let mon = rect(0, 0, 1483, 945);
        let area = rect(67, 58, 1301, 802);
        let (hint, bar) = layout(mon, area, 785, 1.5, true, false, true);
        assert!(hint.unwrap().top >= bar.bottom && hint.unwrap().bottom < 945);
        assert_eq!(
            hit(
                bar,
                true,
                POINT {
                    x: bar.left + 60,
                    y: bar.top + 5
                }
            ),
            Some(false)
        );
        assert_eq!(
            hit(
                bar,
                true,
                POINT {
                    x: slider(bar, true).left - 15,
                    y: bar.top + 5
                }
            ),
            Some(true)
        );
        let (_, a) = layout(mon, mon, 785, 1.5, true, false, true);
        let (_, b) = layout(mon, mon, 785, 1.5, true, true, true);
        assert!(a.top > b.bottom);
        assert!(a.bottom > mon.bottom - 90);
        let mut tool = Tool::default();
        tool.arrange(mon, mon, 760, 1.5, true);
        let h = tool.hint.unwrap();
        assert!(tool.begin_move(POINT {
            x: h.left + 10,
            y: h.top + 10
        }));
        tool.move_to(POINT { x: -200, y: -500 });
        tool.arrange(mon, mon, 760, 1.5, true);
        assert!(tool.hint.unwrap().left >= 0 && tool.hint.unwrap().top >= 0);
        assert!(tool.hint.unwrap().top >= tool.bar.bottom);
        tool.move_to(POINT { x: 2500, y: 2200 });
        tool.arrange(mon, mon, 760, 1.5, true);
        assert!(tool.hint.unwrap().right <= mon.right && tool.bar.bottom <= mon.bottom);
        assert!(tool.pending.is_empty() && !tool.drawing());
        tool.moving = None;
        assert!(tool.begin_move(POINT {
            x: tool.bar.left + 5,
            y: tool.bar.top + 12
        }));
        assert!(!tool.manual);
    }

    #[test]
    fn eraser_changes_ink_only_and_skips_busy_background() {
        let area = rect(8, 4, 88, 44);
        let glyph = rect(17, 10, 37, 32);
        let mut src = vec![28; 80 * 40 * 4];
        for y in 12..30 {
            for x in 20..33 {
                if x < 23 || x >= 30 || y < 15 || y >= 27 {
                    let p = ((y - 4) * 80 + x - 8) * 4;
                    src[p..p + 3].fill(235);
                }
            }
        }
        let mask = extract(&src, area, glyph).unwrap();
        let mut screen = vec![28; 100 * 48 * 4];
        for y in 0..40 {
            screen[((y + 4) * 100 + 8) * 4..((y + 4) * 100 + 88) * 4]
                .copy_from_slice(&src[y * 320..y * 320 + 320]);
        }
        for pixel in [0, 4, 8, 12, 16] {
            for block in [false, true] {
                let mut r = Review {
                    area,
                    pending: None,
                    source: src.clone(),
                    words: vec![glyph],
                    masked: vec![],
                    redo: vec![],
                    sweeps: vec![],
                    tool: Tool::default(),
                    drag: None,
                    count: 0,
                    block,
                    pixel,
                };
                let mut auto = screen.clone();
                r.commit(Sweep::normal(area));
                r.apply(&mut auto, 100);
                r.sweeps.clear();
                let mut manual = screen.clone();
                r.apply(&mut manual, 100);
                r.erase_at(POINT { x: 25, y: 20 }, 10);
                r.preview_erase(&mut manual, 100);
                assert!(manual == auto, "preview differs: {pixel}, {block}");
                assert!(r.finish_erase());
                r.apply(&mut manual, 100);
                assert!(manual == auto);
                r.sweeps.pop();
                r.apply(&mut manual, 100);
                assert!(manual == screen);
            }
        }
        mask.paint(&mut screen, 100, &[]);
        assert!(screen.iter().all(|v| *v == 28));
        assert!(extract(&src, area, rect(40, 10, 68, 30)).is_none());
        for (i, p) in src.chunks_exact_mut(4).enumerate() {
            p[0] = (i * 43) as u8;
            p[1] = (i * 89) as u8;
            p[2] = (i * 19) as u8;
        }
        assert!(extract(&src, area, glyph).is_none());
    }
}

#[test]
#[ignore = "SS_MANUAL_FIXTURE: local frozen screenshot with dark background"]
fn manual_review_fixture() {
    let path = std::env::var_os("SS_MANUAL_FIXTURE").unwrap();
    let mut decoder = png::Decoder::new(std::fs::File::open(path).unwrap());
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut bytes = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut bytes).unwrap();
    assert_eq!((info.width, info.height), (1483, 945));
    let src: Vec<u8> = bytes[..info.buffer_size()]
        .chunks_exact(info.color_type.samples())
        .flat_map(|p| [p[2], p[1], p[0], 255])
        .collect();
    let area = RECT {
        left: 71,
        top: 62,
        right: 1297,
        bottom: 798,
    };
    let crop = raw_crop(&src, 1483, area);
    let mut words =
        crate::text_blur::recognize(crate::config::OcrEngine::Auto, &crop, 1226, 736).unwrap();
    for r in &mut words {
        r.left += 71;
        r.right += 71;
        r.top += 62;
        r.bottom += 62;
    }
    for (x0, x1, y) in [
        (114, 212, 110),
        (164, 246, 157),
        (164, 325, 377),
        (170, 298, 591),
        (113, 277, 733),
        (670, 880, 300),
    ] {
        let mut tool = Tool::default();
        for x in (x0..=x1).step_by(5) {
            tool.stroke(POINT { x, y }, area, &crop, &words, 10);
        }
        let mut dst = src.clone();
        for ink in &tool.pending {
            ink.paint(&mut dst, 1483, &[]);
        }
        let mut text = 0;
        let mut removed = 0;
        let mut background = 0;
        for j in y - 14..=y + 14 {
            for i in x0..=x1 {
                let p = ((j * 1483 + i) * 4) as usize;
                if src[p + 1] > 100 {
                    text += 1;
                    if dst[p + 1] < 90 {
                        removed += 1;
                    }
                }
                if src[p..p + 3].iter().all(|v| *v <= 30) && src[p..p + 3] != dst[p..p + 3] {
                    background += 1;
                }
            }
        }
        println!(
            "manual row {y}: {removed}/{text}, flat changed {background}, patches {}",
            tool.pending.len()
        );
        if y == 110 {
            // One continuous manual pass, one undo; do not reapply it as
            // a rectangular sweep or include the controls in the output.
            let mut review = Review {
                area,
                pending: None,
                source: crop.clone(),
                words: words.clone(),
                masked: vec![],
                redo: vec![],
                sweeps: vec![],
                tool,
                drag: None,
                count: 0,
                block: true,
                pixel: 8,
            };
            let mut preview = src.clone();
            review.preview_erase(&mut preview, 1483);
            assert!(preview != src && preview != dst);
            review.finish_erase();
            let mut frame = src.clone();
            review.apply(&mut frame, 1483);
            assert!(frame == preview);
            assert_eq!(review.sweeps.len(), 1);
            review.sweeps.pop();
            review.apply(&mut frame, 1483);
            assert!(frame == src);
            for pixel in [0, 8] {
                review.pixel = pixel;
                review.sweeps.clear();
                review.masked.clear();
                review.commit(Sweep::normal(area));
                review.apply(&mut frame, 1483);
                let blurred = frame.clone();
                for x in (x0..=x1).step_by(5) {
                    review.tool.stroke(POINT { x, y }, area, &crop, &words, 10);
                }
                assert!(!review.tool.pending.is_empty());
                review.preview_erase(&mut frame, 1483);
                assert!(frame != blurred);
                let twice = frame.clone();
                assert!(review.finish_erase());
                review.apply(&mut frame, 1483);
                assert!(frame == twice);
                review.sweeps.pop();
                review.apply(&mut frame, 1483);
                assert!(frame == blurred);
                assert_eq!(review.sweeps.len(), 1);
            }
        }
        if y == 300 || y == 733 {
            assert!(dst == src, "icon/background changed on {y}");
        } else {
            assert!(text > 0);
            assert_eq!(removed, text, "ink left on {y}");
            assert_eq!(background, 0);
        }
    }
}

#[test]
fn manual_cannot_reveal_a_silhouette_on_a_previous_blur() {
    let ink = Ink {
        rect: RECT {
            left: 2,
            top: 1,
            right: 18,
            bottom: 7,
        },
        background: [25; 3],
        runs: vec![(2, 3, 17), (3, 4, 7), (4, 8, 15)],
    };
    let before: Vec<u8> = (0..20 * 8 * 4).map(|i| 80 + (i % 17) as u8).collect();
    let mut pixels = before.clone();
    let protected = RECT {
        left: 5,
        top: 1,
        right: 13,
        bottom: 6,
    };
    ink.paint(&mut pixels, 20, &[protected]);
    for y in 0..8 {
        for x in 0..20 {
            let i = (y * 20 + x) * 4;
            if (5..13).contains(&x) {
                assert_eq!(&pixels[i..i + 4], &before[i..i + 4]);
            }
            assert_eq!(pixels[i + 3], before[i + 3]);
        }
    }
    assert_eq!(pixels[(2 * 20 + 3) * 4], 25);
    assert_eq!(pixels[(2 * 20 + 16) * 4], 25);
    let mut covered = before.clone();
    ink.paint(&mut covered, 20, &[ink.rect]);
    assert_eq!(covered, before);
}

#[test]
#[ignore = "SS_BRIDGE_FIXTURE: missed words on dark background"]
fn manual_gap_fixture() {
    let path = std::env::var_os("SS_BRIDGE_FIXTURE").unwrap();
    let mut decoder = png::Decoder::new(std::fs::File::open(path).unwrap());
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut bytes = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut bytes).unwrap();
    assert_eq!((info.width, info.height), (1222, 1017));
    let src: Vec<u8> = bytes[..info.buffer_size()]
        .chunks_exact(info.color_type.samples())
        .flat_map(|p| [p[2], p[1], p[0], 255])
        .collect();
    let area = RECT {
        left: 0,
        top: 0,
        right: 1222,
        bottom: 1017,
    };
    let words =
        crate::text_blur::recognize(crate::config::OcrEngine::Auto, &src, 1222, 1017).unwrap();
    let mut missed = 0;
    for (x0, x1, y) in [
        (447, 473, 200),
        (656, 679, 230),
        (174, 188, 383),
        (492, 550, 383),
        (334, 346, 421),
    ] {
        let mut tool = Tool::default();
        let mut dst = src.clone();
        for x in (x0..=x1).step_by(5) {
            tool.stroke(POINT { x, y }, area, &src, &words, 10);
        }
        for ink in &tool.pending {
            ink.paint(&mut dst, 1222, &[]);
        }
        let mut n = 0;
        for j in y - 14..=y + 14 {
            for i in x0..x1 {
                let p = ((j * 1222 + i) * 4) as usize;
                if dst[p + 1] > 100 && src[p + 1] > 100 {
                    n += 1;
                }
            }
        }
        println!("row {x0} {y}: {n} missed pixels");
        missed += n;
        for j in 0..1017i32 {
            if (j - y).abs() > 17 {
                assert!(
                    src[j as usize * 4888..(j + 1) as usize * 4888]
                        == dst[j as usize * 4888..(j + 1) as usize * 4888]
                );
            }
        }
    }
    assert_eq!(missed, 0);
}

#[test]
fn bridge_needs_a_nearby_mask_on_the_same_line() {
    let r = |left, top, right, bottom| RECT {
        left,
        top,
        right,
        bottom,
    };
    let a = r(10, 10, 40, 34);
    let b = r(88, 12, 142, 36);
    let next = r(42, 37, 78, 59);
    let point = POINT { x: 63, y: 22 };
    let joined = bridge(point, 10, &[a, b, next]).unwrap();
    assert_eq!((joined.left, joined.right), (40, 88));
    assert!(joined.top >= 10 && joined.bottom <= 36);
    assert!(bridge(point, 10, &[next]).is_none());
    assert!(bridge(point, 10, &[r(180, 10, 210, 34)]).is_none());
    let end = bridge(point, 10, &[a]).unwrap();
    assert_eq!((end.left, end.right), (40, 74));
    assert!(bridge(POINT { x: 30, y: 22 }, 10, &[a, b]).is_none());
}

#[test]
fn manual_bridge_without_ocr_previews_and_undoes_as_one_stroke() {
    let area = RECT {
        left: 0,
        top: 0,
        right: 160,
        bottom: 80,
    };
    let mut source = vec![24; 160 * 80 * 4];
    for y in [16, 48] {
        for j in y..y + 12 {
            for x in 59..62 {
                source[(j * 160 + x) * 4..(j * 160 + x) * 4 + 3].fill(240);
            }
        }
    }
    for pixel in [0, 8] {
        let mut r = Review {
            area,
            pending: None,
            source: source.clone(),
            words: vec![],
            masked: vec![],
            redo: vec![],
            sweeps: vec![],
            tool: Tool::default(),
            drag: None,
            count: 0,
            block: true,
            pixel,
        };
        for (left, right) in [(10, 40), (85, 140)] {
            let mut anchor = Sweep::normal(RECT {
                left,
                right,
                top: 10,
                bottom: 34,
            });
            anchor.manual = true;
            r.commit(anchor);
        }
        let mut frame = source.clone();
        r.apply(&mut frame, 160);
        let before = frame.clone();
        r.erase_at(POINT { x: 49, y: 22 }, 10);
        r.preview_erase(&mut frame, 160);
        assert_ne!(frame[(20 * 160 + 60) * 4], 240);
        assert!(frame[34 * 640..] == before[34 * 640..]);
        let preview = frame.clone();
        assert!(r.finish_erase());
        r.apply(&mut frame, 160);
        assert!(preview == frame);
        assert_eq!(r.masked.len(), 3);
        r.sweeps.pop();
        r.apply(&mut frame, 160);
        assert!(before == frame);
    }
}

#[test]
#[ignore = "SS_PARITY_FIXTURE: dark UI and button text"]
fn manual_matches_auto_on_button_text() {
    let path = std::env::var_os("SS_PARITY_FIXTURE").unwrap();
    let mut decoder = png::Decoder::new(std::fs::File::open(path).unwrap());
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut bytes = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut bytes).unwrap();
    assert_eq!((info.width, info.height), (1243, 1418));
    let src: Vec<u8> = bytes[..info.buffer_size()]
        .chunks_exact(info.color_type.samples())
        .flat_map(|p| [p[2], p[1], p[0], 255])
        .collect();
    let area = RECT {
        left: 0,
        top: 0,
        right: 1243,
        bottom: 1418,
    };
    let words =
        crate::text_blur::recognize(crate::config::OcrEngine::Auto, &src, 1243, 1418).unwrap();

    let mut r = Review {
        area,
        pending: None,
        source: src.clone(),
        words,
        masked: vec![],
        redo: vec![],
        sweeps: vec![],
        tool: Tool::default(),
        drag: None,
        count: 0,
        block: true,
        pixel: 0,
    };
    for pixel in [0, 8] {
        r.pixel = pixel;
        let mut frame = src.clone();
        r.tool.start_brush(WM_RBUTTONUP);
        for x in (75..288).step_by(6) {
            r.erase_at(POINT { x, y: 1283 }, 10);
        }
        let picked = r.brush_words(&r.mask_levels());
        assert!(!picked.is_empty());
        assert!(picked.iter().all(|w| r.words.contains(w)));
        let mut expected = src.clone();
        r.commit(Sweep::normal(RECT {
            left: 75,
            right: 288,
            top: 1280,
            bottom: 1286,
        }));
        r.apply(&mut expected, 1243);
        r.sweeps.pop();
        r.apply(&mut frame, 1243);
        assert!(expected != src);
        r.preview_erase(&mut frame, 1243);
        assert!(frame == expected);
        assert!(r.finish_erase());
        r.apply(&mut frame, 1243);
        assert!(frame == expected);
        assert!(frame[..1243 * 1200 * 4] == src[..1243 * 1200 * 4]);
        r.sweeps.pop();
        r.apply(&mut frame, 1243);
        assert!(frame == src);
        println!("parity {pixel}: {picked:?}");
    }
}

#[test]
fn brush_slider_scales_clamps_and_never_selects_a_mode() {
    let mon = RECT {
        left: 0,
        top: 0,
        right: 1440,
        bottom: 900,
    };
    for scale in [1., 1.5, 2.] {
        let mut tool = Tool::default();
        tool.arrange(mon, mon, 600, scale, true);
        let auto = tool.bar;
        let hidden = slider(auto, false);
        assert_eq!(hidden.left, hidden.right);
        assert_eq!(
            hit(
                auto,
                false,
                POINT {
                    x: hidden.left - 10,
                    y: auto.top + 5
                }
            ),
            Some(true)
        );
        assert_eq!(
            hit(
                auto,
                false,
                POINT {
                    x: notes(auto, false).left + 5,
                    y: auto.top + 5
                }
            ),
            None
        );
        tool.manual = true;
        tool.arrange(mon, mon, 600, scale, true);
        assert_eq!(
            tool.bar.right - tool.bar.left - (auto.right - auto.left),
            (SLIDER_DIP as f32 * scale).round() as i32
        );
        let track = slider(tool.bar, true);
        let y = track.top + 10;
        assert_eq!(tool.radius(scale), (10. * scale).round() as i32);
        assert!(!tool.begin_resize(POINT {
            x: track.left - 10,
            y
        }));
        assert!(tool.begin_resize(POINT {
            x: track.left + 1,
            y
        }));
        assert_eq!(
            hit(
                tool.bar,
                true,
                POINT {
                    x: track.left + 1,
                    y
                }
            ),
            None
        );
        assert_eq!(tool.radius(scale), (4. * scale).round() as i32);
        tool.resize(track.right + 500);
        assert_eq!(tool.radius(scale), (32. * scale).round() as i32);
        tool.cancel();
        tool.manual = false;
        tool.arrange(mon, mon, 600, scale, true);
        assert!(!tool.begin_resize(POINT {
            x: track.left + 1,
            y
        }));
        assert_eq!(tool.radius(scale), (32. * scale).round() as i32);
        assert!(!tool.resizing && !tool.drawing() && !tool.manual && tool.pending.is_empty());
    }
}

#[test]
fn compact_modes_and_notes_have_separate_targets() {
    let mon = RECT {
        left: 0,
        top: 0,
        right: 1440,
        bottom: 900,
    };
    for scale in [1., 1.5, 2.] {
        let (_, bar) = layout(mon, mon, 700, scale, true, false, true);
        let edit = notes(bar, true);
        let p = POINT {
            x: (edit.left + edit.right) / 2,
            y: (bar.top + bar.bottom) / 2,
        };
        assert_eq!(hit(bar, true, p), None);
        assert!(edit.left - slider(bar, true).right >= (11. * scale) as i32);
        assert!(edit.right - edit.left >= (128. * scale) as i32);
        assert!(slider(bar, true).right - slider(bar, true).left >= (115. * scale) as i32);
        assert!(!pt_in_rect(p, &grip(bar)));
        assert!(slider(bar, true).left - grip(bar).right < (190. * scale) as i32);
        assert_eq!(
            hit(
                bar,
                true,
                POINT {
                    x: slider(bar, true).left - 4,
                    ..p
                }
            ),
            Some(true)
        );
        assert_eq!(
            hit(
                bar,
                true,
                POINT {
                    x: grip(bar).right + 4,
                    ..p
                }
            ),
            Some(false)
        );
    }
}

#[test]
fn hidden_hint_releases_its_hit_box_without_moving_the_bar() {
    let mon = RECT {
        left: 0,
        top: 0,
        right: 1200,
        bottom: 800,
    };
    let mut t = Tool::default();
    t.arrange(mon, mon, 500, 1., true);
    let bar = t.bar;
    let r = t.hint.unwrap();
    let p = POINT {
        x: r.left + 8,
        y: r.top + 3,
    };
    assert!(t.handle(p));
    t.hint_hidden = true;
    assert!(!t.begin_move(p));
    assert_eq!(t.bar, bar);
}
