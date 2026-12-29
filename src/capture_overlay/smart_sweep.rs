use super::*;
use std::time::Instant;

pub(super) struct Sweep {
    pub rect: RECT,
    pub manual: bool,
    /// Belongs to the image layer; text tools never touch it.
    pub image: bool,
    /// Brushed part of the image layer; empty when `rect` is a whole frame.
    pub(super) shape: Restored,
    pub extra: Vec<RECT>,
    pub brush_words: Vec<RECT>,
    pub(super) restore: Restored,
}
impl Sweep {
    pub fn normal(rect: RECT) -> Self {
        Self {
            rect,
            manual: false,
            image: false,
            shape: Default::default(),
            extra: vec![],
            brush_words: vec![],
            restore: Default::default(),
        }
    }
}

pub(super) struct Drag {
    pub origin: POINT,
    pub current: POINT,
    pub force: bool,
    started: Instant,
    scale: f32,
    left: i32,
    right: i32,
    low: i32,
    high: i32,
    extreme: i32,
    direction: i32,
    legs: u8,
    locked: bool,
}

impl Drag {
    pub fn new(p: POINT, scale: f32, force: bool) -> Self {
        Self {
            origin: p,
            current: p,
            force,
            started: Instant::now(),
            scale: scale.max(0.75),
            left: p.x,
            right: p.x,
            low: p.y,
            high: p.y,
            extreme: p.x,
            direction: 0,
            legs: 0,
            locked: force,
        }
    }

    pub fn smart(&self) -> bool {
        self.legs == 4
    }

    pub fn update(&mut self, p: POINT, area: RECT, masked: &[RECT]) {
        // Once a stroke reaches an existing mask it is a correction.
        // Moving back and forth to adjust its bounds must not arm the brush.
        if !self.smart()
            && !self.locked
            && masked.iter().any(|r| {
                self.origin.x.min(p.x) <= r.right
                    && self.origin.x.max(p.x) >= r.left
                    && self.origin.y.min(p.y) < r.bottom
                    && self.origin.y.max(p.y) >= r.top
            })
        {
            self.locked = true;
        }
        if !pt_in_rect(p, &area) {
            // Do not paint to the crop edge if the user leaves the image.
            if self.smart() {
                self.current = p;
                return;
            }
            self.locked = true;
        }
        self.sample(p, self.started.elapsed().as_millis() as u64);
    }

    // A normal selection must never re-arm midway through a long drag.
    // Count excursions from actual turning points, not individual messages.
    fn sample(&mut self, p: POINT, ms: u64) {
        self.current = p;
        self.left = self.left.min(p.x);
        self.right = self.right.max(p.x);
        if self.smart() || self.locked {
            return;
        }
        self.low = self.low.min(p.y);
        self.high = self.high.max(p.y);
        let span = self.right - self.left;
        if ms > 850 || span > self.px(72) || self.high - self.low > self.px(10) {
            self.locked = true;
            return;
        }
        let delta = p.x - self.extreme;
        if self.direction != 0 && delta.signum() == self.direction {
            self.extreme = p.x;
            return;
        }
        if delta.abs() < self.px(14).max(span * 3 / 5) {
            return;
        }
        if self.legs == 3 && ms < 110 {
            self.locked = true;
            return;
        }
        self.direction = delta.signum();
        self.extreme = p.x;
        self.legs += 1;
    }
    fn px(&self, n: i32) -> i32 {
        (n as f32 * self.scale).round() as i32
    }

    pub fn preview(&self, area: RECT, words: &[RECT], source: &[u8]) -> Option<Sweep> {
        let rect = if self.smart() {
            self.brush(area, words, source)
        } else {
            let a = self.origin;
            let b = self.current;
            intersect_rect(
                &area,
                &normalize_rect(a.x, a.y, b.x, b.y, area.right, area.bottom),
            )
        };
        (rect.right > rect.left && rect.bottom > rect.top).then(|| {
            let mut sweep = Sweep::normal(rect);
            sweep.manual = self.force || self.smart();
            sweep.image = self.force;
            sweep
        })
    }

    // Anchor one stroke to one row. Only use a nearby OCR box for height;
    // the horizontal footprint still follows the user's own stroke.
    fn brush(&self, area: RECT, words: &[RECT], source: &[u8]) -> RECT {
        let p = self.origin;
        let near = words
            .iter()
            .filter(|w| {
                let h = w.bottom - w.top;
                h >= self.px(6)
                    && h <= self.px(48)
                    && p.y >= w.top
                    && p.y < w.bottom
                    && (w.left - p.x).max(p.x - w.right) <= self.px(96)
            })
            .min_by_key(|w| {
                (w.left - p.x).max(p.x - w.right).max(0) + (w.top + w.bottom - 2 * p.y).abs()
            });
        let (top, bottom) = near
            .map(|w| (w.top, w.bottom))
            .unwrap_or((p.y - self.px(10), p.y + self.px(10)));
        let pad = ((bottom - top) / 5).max(2);
        let mut r = intersect_rect(
            &area,
            &RECT {
                left: self.left - pad,
                right: self.right + pad + 1,
                top,
                bottom,
            },
        );
        if source.is_empty() {
            return r;
        }
        let stride = (area.right - area.left) as usize;
        let gray = |x: i32, y: i32| {
            let offset = ((y - area.top) as usize * stride + (x - area.left) as usize) * 4;
            source[offset + 1]
        };
        // Follow a cut glyph to the first empty column. Limit expansion to
        // half a line height on either side, including on textured images.
        let ink = |x| {
            let mut min = 255u8;
            let mut max = 0u8;
            for y in top..bottom {
                if y < area.top || y >= area.bottom {
                    continue;
                }
                let value = gray(x, y);
                min = min.min(value);
                max = max.max(value);
            }
            max - min > 50
        };
        for _ in 0..(bottom - top) / 2 {
            if r.left <= area.left || !ink(r.left) || !ink(r.left - 1) {
                break;
            }
            r.left -= 1;
        }
        for _ in 0..(bottom - top) / 2 {
            if r.right >= area.right || !ink(r.right - 1) || !ink(r.right) {
                break;
            }
            r.right += 1;
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(points: &[(i32, i32, u64)], scale: f32, force: bool) -> Drag {
        let mut d = Drag::new(POINT { x: 100, y: 100 }, scale, force);
        for &(x, y, ms) in points {
            d.sample(POINT { x, y }, ms);
        }
        d
    }

    #[test]
    fn ordinary_drag_corrections_noise_and_late_shaking_never_switch() {
        for points in [
            [
                (130, 100, 60),
                (114, 100, 120),
                (190, 100, 180),
                (155, 100, 240),
            ],
            [
                (107, 100, 50),
                (97, 99, 110),
                (109, 101, 160),
                (99, 100, 220),
            ],
            [
                (121, 100, 40),
                (100, 118, 130),
                (121, 117, 210),
                (100, 111, 300),
            ],
            [
                (120, 100, 400),
                (100, 100, 600),
                (120, 100, 800),
                (100, 100, 1000),
            ],
            [
                (140, 100, 50),
                (100, 100, 100),
                (140, 100, 150),
                (137, 100, 200),
            ],
            [
                (120, 100, 10),
                (100, 100, 20),
                (120, 100, 30),
                (100, 100, 40),
            ],
        ] {
            assert!(!track(&points, 1., false).smart());
        }
    }

    #[test]
    fn deliberate_two_cycles_respect_dpi_and_shift() {
        let path = [
            (123, 101, 65),
            (99, 102, 140),
            (124, 99, 210),
            (101, 100, 290),
        ];
        assert!(track(&path, 1., false).smart());
        assert!(!track(&path, 2., false).smart());
        assert!(track(&path, 1., true).force);
        assert!(!track(&path, 1., true).smart());
        assert!(!track(&path[..3], 1., false).smart());
    }

    #[test]
    fn brush_follows_nearest_line_and_stays_inside_crop() {
        let area = RECT {
            left: 80,
            top: 50,
            right: 180,
            bottom: 170,
        };
        let words = [
            RECT {
                left: 130,
                top: 90,
                right: 160,
                bottom: 110,
            },
            RECT {
                left: 120,
                top: 115,
                right: 150,
                bottom: 140,
            },
        ];
        let mut d = track(
            &[
                (120, 100, 60),
                (100, 99, 120),
                (120, 99, 180),
                (100, 100, 250),
            ],
            1.,
            false,
        );
        d.sample(POINT { x: 20, y: 135 }, 500);
        let r = d.preview(area, &words, &[]).unwrap().rect;
        assert_eq!(r.left, 80);
        assert!(r.top <= 90 && r.bottom >= 110 && r.bottom < 115 && r.right < 160);
    }

    #[test]
    fn ordinary_mouse_paths_stay_ocr_only_across_dpi() {
        for scale in [1., 1.25, 1.5, 2.] {
            for direction in [-1, 1] {
                for distance in 1..=160 {
                    let mut d = Drag::new(POINT { x: 500, y: 100 }, scale, false);
                    // Small jitter, back up once, then extend the rectangle.
                    for i in 0..60 {
                        let step = match i {
                            0..=29 => i,
                            30..=39 => 60 - i,
                            _ => i - 20,
                        };
                        let x = 500 + direction * (distance * step / 30 + (i * 7) % 9 - 4);
                        d.sample(
                            POINT {
                                x,
                                y: 100 + (i * 3) % 7,
                            },
                            i as u64 * 10,
                        );
                        assert!(!d.smart());
                    }
                }
            }
        }
    }

    #[test]
    fn preview_snaps_to_cut_glyph_not_next_word_and_force_clips() {
        let area = RECT {
            left: 80,
            top: 50,
            right: 180,
            bottom: 170,
        };
        let mut data = vec![0; 100 * 120 * 4];
        for y in 93..106 {
            for x in (122..130).chain(132..142) {
                let offset = ((y - 50) * 100 + x - 80) * 4;
                data[offset..offset + 3].fill(255);
            }
        }
        let d = track(
            &[
                (120, 100, 60),
                (100, 99, 120),
                (120, 99, 180),
                (100, 100, 250),
            ],
            1.,
            false,
        );
        let brush = d.preview(area, &[], &data).unwrap();
        assert!(brush.manual);
        assert_eq!(brush.rect.right, 130);
        let shift = track(&[(200, 200, 300)], 1., true)
            .preview(area, &[], &data)
            .unwrap();
        assert!(shift.manual);
        assert_eq!((shift.rect.right, shift.rect.bottom), (180, 170));
        let regular = track(&[(130, 115, 200)], 1., false)
            .preview(area, &[], &data)
            .unwrap();
        assert!(!regular.manual);
    }

    #[test]
    fn touching_mask_locks_resweep_even_if_user_reverses_repeatedly() {
        let area = RECT {
            left: 0,
            top: 0,
            right: 300,
            bottom: 180,
        };
        let mask = RECT {
            left: 120,
            top: 90,
            right: 155,
            bottom: 110,
        };
        let mut d = Drag::new(POINT { x: 100, y: 100 }, 1., false);
        d.update(POINT { x: 123, y: 101 }, area, &[mask]);
        for (x, ms) in [(99, 140), (124, 210), (101, 290), (124, 350), (99, 420)] {
            d.sample(POINT { x, y: 102 }, ms);
        }
        assert!(!d.smart());
        assert!(!d.preview(area, &[], &[]).unwrap().manual);
    }
}
