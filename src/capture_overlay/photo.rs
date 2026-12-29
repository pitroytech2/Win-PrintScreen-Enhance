//! Native window photos use desktop-relative geometry, never the clipped hover box.
use super::*;
use crate::capture_target::WindowKey;
use std::sync::Arc;

fn width(r: RECT) -> i32 {
    r.right - r.left
}
fn height(r: RECT) -> i32 {
    r.bottom - r.top
}
fn allowed(r: RECT) -> bool {
    let w = i64::from(r.right) - i64::from(r.left);
    let h = i64::from(r.bottom) - i64::from(r.top);
    (2..=16384).contains(&w) && (2..=16384).contains(&h) && w * h <= 40_000_000
}
fn shift(r: RECT, x: i32, y: i32) -> RECT {
    RECT {
        left: r.left + x,
        top: r.top + y,
        right: r.right + x,
        bottom: r.bottom + y,
    }
}
fn needs_frame(r: RECT, desktop: RECT, above: &[RECT]) -> bool {
    intersect_rect(&r, &desktop) != r
        || above.iter().any(|a| {
            let i = intersect_rect(&r, a);
            i.right > i.left && i.bottom > i.top
        })
}
fn blit(dst: &mut [u8], bounds: RECT, r: RECT, src: &[u8]) {
    debug_assert_eq!(intersect_rect(&bounds, &r), r);
    let pitch = width(bounds) as usize * 4;
    let start = (r.top - bounds.top) as usize * pitch + (r.left - bounds.left) as usize * 4;
    for (y, row) in src.chunks_exact(width(r) as usize * 4).enumerate() {
        let i = start + y * pitch;
        dst[i..i + row.len()].copy_from_slice(row);
    }
}

struct Layer {
    snap: WindowSnap,
    rect: RECT,
    z: usize,
    pixels: Arc<Vec<u8>>,
}
pub(super) struct Photo {
    bounds: RECT,
    layers: Vec<Layer>,
    pub(super) view: RECT,
    preview: Vec<u8>,
    // Only allocated during OCR. Never write preview pixels into the frozen desktop.
    pub(super) working: Option<Vec<u8>>,
}

impl Photo {
    fn canvas(layers: &[Layer], bounds: RECT) -> Vec<u8> {
        let mut buf = vec![255; (width(bounds) * height(bounds) * 4) as usize];
        for l in layers {
            blit(&mut buf, bounds, l.rect, &l.pixels);
        }
        buf
    }
    fn new(selection: RECT, bounds: RECT, mut layers: Vec<Layer>) -> Option<Self> {
        layers.sort_by_key(|l| std::cmp::Reverse(l.z));
        let (w, h) = (width(bounds), height(bounds));
        let ratio = (width(selection) as f64 / w as f64)
            .min(height(selection) as f64 / h as f64)
            .min(1.);
        let (vw, vh) = (
            (ratio * w as f64).round() as i32,
            (ratio * h as f64).round() as i32,
        );
        if vw < 2 || vh < 2 {
            return None;
        }
        let left = selection.left + (width(selection) - vw) / 2;
        let top = selection.top + (height(selection) - vh) / 2;
        let view = RECT {
            left,
            top,
            right: left + vw,
            bottom: top + vh,
        };
        let mut preview = Self::canvas(&layers, bounds);
        // Compact in place: destination never overtakes source.
        if (vw, vh) != (w, h) {
            for y in 0..vh {
                for x in 0..vw {
                    let src = (((2 * y + 1) * h / (2 * vh)) * w + (2 * x + 1) * w / (2 * vw))
                        as usize
                        * 4;
                    preview.copy_within(src..src + 4, (y * vw + x) as usize * 4);
                }
            }
            preview.truncate((vw * vh * 4) as usize);
        }
        Some(Self {
            bounds,
            layers,
            view,
            preview,
            working: None,
        })
    }
    pub(super) fn begin_review(&mut self, w: i32, h: i32) {
        let mut buf = vec![255; (w as usize) * (h as usize) * 4];
        blit(
            &mut buf,
            RECT {
                right: w,
                bottom: h,
                ..Default::default()
            },
            self.view,
            &self.preview,
        );
        self.working = Some(buf);
    }
    pub(super) fn paint(&self, dst: &mut [u8], stride: i32) {
        let v = self.view;
        let pitch = width(v) as usize * 4;
        for y in v.top..v.bottom {
            let i = ((y * stride + v.left) * 4) as usize;
            let j = (y - v.top) as usize * pitch;
            let src = match &self.working {
                Some(buf) => &buf[i..i + pitch],
                None => &self.preview[j..j + pitch],
            };
            dst[i..i + pitch].copy_from_slice(src);
        }
    }
    pub(super) fn outline(&self, snap: WindowSnap) -> Option<RECT> {
        let r = self.layers.iter().find(|l| l.snap == snap)?.rect;
        let x = |x: i32| {
            self.view.left + (x - self.bounds.left) * width(self.view) / width(self.bounds)
        };
        let y = |y: i32| {
            self.view.top + (y - self.bounds.top) * height(self.view) / height(self.bounds)
        };
        Some(RECT {
            left: x(r.left),
            right: x(r.right),
            top: y(r.top),
            bottom: y(r.bottom),
        })
    }
    fn native(&self, mut pt: POINT) -> POINT {
        let v = self.view;
        pt.x =
            ((pt.x - v.left) as f64 * width(self.bounds) as f64 / width(v) as f64).round() as i32;
        pt.y =
            ((pt.y - v.top) as f64 * height(self.bounds) as f64 / height(v) as f64).round() as i32;
        pt
    }
    fn map_rect(&self, r: &mut RECT) {
        let a = self.native(POINT {
            x: r.left,
            y: r.top,
        });
        let b = self.native(POINT {
            x: r.right,
            y: r.bottom,
        });
        *r = RECT {
            left: a.x,
            top: a.y,
            right: b.x,
            bottom: b.y,
        };
    }
    pub(super) fn export(&self, s: &OverlaySession) -> (u32, u32, Vec<u8>) {
        let (w, h) = (width(self.bounds), height(self.bounds));
        let mut pixels = Self::canvas(&self.layers, self.bounds);
        if let (Some(buf), Some(review)) = (&self.working, &s.review) {
            // Replicate only reviewed rectangles, including restored portions, never
            // substitute unblurred high-resolution pixels under a mask.
            let v = self.view;
            for rect in review.masked_regions() {
                let mut r = intersect_rect(&v, &rect);
                if r.left >= r.right || r.top >= r.bottom {
                    continue;
                }
                let input = r;
                self.map_rect(&mut r);
                for y in r.top..r.bottom {
                    let sy = (v.top + y * height(v) / h).clamp(input.top, input.bottom - 1);
                    for x in r.left..r.right {
                        let sx = (v.left + x * width(v) / w).clamp(input.left, input.right - 1);
                        let i = ((sy * s.vw + sx) * 4) as usize;
                        let j = ((y * w + x) * 4) as usize;
                        pixels[j..j + 4].copy_from_slice(&buf[i..i + 4]);
                    }
                }
            }
        }
        let dpi = self
            .layers
            .iter()
            .map(|l| l.snap.dpi_scale)
            .fold(1., f32::max);
        let shadow = s.config.window_shadow;
        let bg = s.config.window_corner_bg;
        let (ow, oh, mut out) = if self.layers.len() == 1 {
            process_snapped_window_bgra(
                w as u32,
                h as u32,
                pixels,
                self.layers[0].snap.corner_radius_px,
                dpi,
                bg,
                shadow,
            )
        } else {
            let specs: Vec<_> = self
                .layers
                .iter()
                .map(|l| MultiWindowSliceSpec {
                    rel_rect: shift(l.rect, -self.bounds.left, -self.bounds.top),
                    corner_radius_px: l.snap.corner_radius_px,
                })
                .collect();
            process_multi_window_bgra(
                w as u32,
                h as u32,
                pixels,
                &specs,
                dpi,
                WindowCornerBg::Transparent,
                shadow,
            )
        };
        if !s.annotations.is_empty() {
            let mut items = s.annotations.clone();
            for item in &mut items {
                match item {
                    AnnotationItem::HighlightBox { rect_local, .. } => self.map_rect(rect_local),
                    AnnotationItem::FreehandStroke { pts_local, .. } => {
                        for pt in pts_local {
                            *pt = self.native(*pt);
                        }
                    }
                    AnnotationItem::ThinkingCloud {
                        body_local,
                        tail_local,
                        ..
                    } => {
                        self.map_rect(body_local);
                        *tail_local = self.native(*tail_local);
                    }
                    AnnotationItem::Line { from, to, .. } => {
                        *from = self.native(*from);
                        *to = self.native(*to);
                    }
                    AnnotationItem::Text { rect_local, .. } => self.map_rect(rect_local),
                    AnnotationItem::Number { center, .. } => *center = self.native(*center),
                }
            }
            let (dx, dy) = if ow > w as u32 && oh > h as u32 {
                let k = dpi.clamp(1., 3.);
                ((24. * k).round() as i32, (16. * k).round() as i32)
            } else {
                (0, 0)
            };
            render_annotations_onto_bgra(
                &mut out,
                ow as i32,
                oh as i32,
                &items,
                dx,
                dy,
                s.post_bar_scale * w as f32 / width(self.view) as f32,
                None,
                None,
            );
        }
        (ow, oh, out)
    }
}

impl OverlaySession {
    fn collect_photo(&self) -> Result<Option<Photo>, ()> {
        let Some(sel) = self.selection_local else {
            return Ok(None);
        };
        let snaps = if self.multi_window_snaps.is_empty() {
            self.selected_window_snap.as_slice()
        } else {
            &self.multi_window_snaps
        };
        if snaps.is_empty() || self.video_mode {
            return Ok(None);
        }
        let desktop = RECT {
            left: self.vx,
            top: self.vy,
            right: self.vx + self.vw,
            bottom: self.vy + self.vh,
        };
        if !allowed(sel) {
            return Err(());
        }
        let mut plans = Vec::new();
        let mut bounds = sel;
        let mut total = 0i64;
        for &snap in snaps {
            let c = self.candidates.iter().find(|c| {
                snap.hwnd != 0 && c.hwnd == snap.hwnd && c.kind == SnapLayerKind::WindowFrame
            });
            let mut native = None;
            let mut z = 0;
            let mut rect = snap.rect_local;
            if let Some(c) = c {
                z = c.top_window_z;
                let above: Vec<_> = self
                    .candidates
                    .iter()
                    .filter(|a| a.kind == SnapLayerKind::WindowFrame && a.top_window_z < z)
                    .map(|a| a.rect)
                    .collect();
                // Virtual desktop bounds include gaps between monitors. Only trust
                // a screen crop when one physical monitor contains the entire frame.
                let mut monitors = self
                    .candidates
                    .iter()
                    .filter(|a| a.kind == SnapLayerKind::MonitorFull)
                    .peekable();
                let spans = monitors.peek().is_some()
                    && !monitors.any(|m| intersect_rect(&m.rect, &c.rect) == c.rect);
                if spans || needs_frame(c.rect, desktop, &above) {
                    native = Some(WindowKey::from_snapshot(c.hwnd, c.owner).ok_or(())?);
                    rect = shift(c.rect, -self.vx, -self.vy);
                }
            }
            if !allowed(rect) {
                return Err(());
            }
            total += i64::from(width(rect)) * i64::from(height(rect));
            bounds = union_rect(bounds, rect);
            plans.push((snap, rect, z, native));
        }
        if !plans.iter().any(|p| p.3.is_some()) {
            return Ok(None);
        }
        if !allowed(bounds) || total > 64_000_000 {
            return Err(());
        }
        let mut layers = Vec::new();
        for (snap, rect, z, native) in plans {
            let pixels = if let Some(old) = self
                .photo
                .as_ref()
                .and_then(|p| p.layers.iter().find(|l| l.snap == snap && l.rect == rect))
            {
                old.pixels.clone()
            } else if let Some(key) = native {
                let mut bytes = crate::window_capture::snapshot(
                    key,
                    self.config.capture_show_cursor,
                    width(rect),
                    height(rect),
                )
                .ok_or(())?;
                for px in bytes.chunks_exact_mut(4) {
                    px[3] = 255;
                }
                Arc::new(bytes)
            } else {
                Arc::new(
                    crop_bgra_region(
                        self.full_dib.as_slice(),
                        self.vw,
                        self.vh,
                        rect.left,
                        rect.top,
                        width(rect),
                        height(rect),
                    )
                    .ok_or(())?
                    .2,
                )
            };
            layers.push(Layer {
                snap,
                rect,
                z,
                pixels,
            });
        }
        // Offscreen geometry can leave only a sliver to click. Fit the complete
        // result on the active monitor, but never resize the exported bitmap.
        let viewport = if bounds != sel
            && allowed(self.active_mon_local)
            && self.active_mon_local.left >= 0
            && self.active_mon_local.top >= 0
            && self.active_mon_local.right <= self.vw
            && self.active_mon_local.bottom <= self.vh
        {
            self.active_mon_local
        } else {
            sel
        };
        Photo::new(viewport, bounds, layers).map(Some).ok_or(())
    }
    pub(super) fn prepare_photo(&mut self) -> bool {
        match self.collect_photo() {
            Ok(photo) => {
                if let Some(p) = &photo {
                    self.selection_local = Some(p.view);
                }
                self.photo = photo;
                true
            }
            Err(()) => {
                let msg = if self.lang == UiLang::Vi {
                    "Không lấy được toàn bộ cửa sổ. Hãy đưa cửa sổ vào màn hình hoặc kéo chọn vùng."
                } else {
                    "Cannot capture the entire window. Move it on screen or drag a region."
                };
                spawn_background_text_toast("Win PrintScreen Enhance".into(), msg.into());
                self.last_outcome = Some(CaptureOutcome {
                    status_line: msg.into(),
                });
                self.close_overlay();
                false
            }
        }
    }
    pub(super) fn current_photo(&self) -> Option<&Photo> {
        self.photo.as_ref().filter(|p| {
            !self.video_mode
                && Some(p.view) == self.selection_local
                && (self.selected_window_snap.is_some() || !self.multi_window_snaps.is_empty())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }
    #[test]
    fn negative_origin_overlap_and_gap() {
        let mut buf = vec![255; 8 * 4 * 4];
        let bounds = rect(-3, -1, 5, 3);
        blit(&mut buf, bounds, rect(-3, -1, 1, 2), &[7; 48]);
        blit(&mut buf, bounds, rect(0, 0, 5, 3), &[9; 60]);
        assert_eq!(buf[0], 7);
        assert_eq!(buf[7 * 4], 255);
        assert_eq!(buf[11 * 4], 9);
        assert_eq!(buf[31 * 4], 9);
        assert!(!allowed(rect(-10000, 0, 12000, 4000)));
    }
    #[test]
    fn visible_fast_path_and_occlusion() {
        let desktop = rect(0, 0, 800, 600);
        let a = rect(50, 0, 700, 400);
        assert!(!needs_frame(a, desktop, &[]));
        assert!(needs_frame(rect(-20, 10, 100, 200), desktop, &[]));
        assert!(needs_frame(a, desktop, &[rect(500, 50, 710, 500)]));
        assert!(!needs_frame(a, desktop, &[rect(700, 50, 710, 500)]));
    }
}

#[cfg(test)]
pub(crate) fn check_native_photo(hwnd: HWND, owner: (u32, u32)) {
    exercise_overlay_with(1, |s| {
        let original = s.selection_local;
        s.config.window_shadow = false;
        s.config.capture_show_cursor = false;
        s.active_mon_local = RECT {
            left: 0,
            top: 0,
            right: 640,
            bottom: 360,
        };
        s.full_dib.as_mut_slice().fill(0);
        let rect = unsafe { crate::window_snap::get_accurate_window_rect(hwnd) };
        s.vx = rect.left + 160;
        s.vy = rect.top;
        let snap = WindowSnap {
            hwnd: hwnd.0 as isize,
            rect_local: RECT {
                left: 0,
                top: 0,
                right: 160,
                bottom: 180,
            },
            dpi_scale: 1.,
            corner_radius_px: 0.,
        };
        s.candidates.push(SnapCandidate {
            hwnd: snap.hwnd,
            rect,
            title: String::new(),
            kind: SnapLayerKind::WindowFrame,
            owner,
            top_window_z: 0,
            dpi_scale: 1.,
            corner_radius_px: 0.,
        });
        s.selected_window_snap = Some(snap);
        s.selection_local = Some(snap.rect_local);
        assert!(s.prepare_photo());
        let (w, h, buf) = s.extract_final_selection_bgra().unwrap();
        assert_eq!((w, h), (320, 180));
        assert_eq!(&buf[320 * 90 * 4..][40..43], &[255; 3]);
        let other = WindowSnap {
            hwnd: 0,
            rect_local: RECT {
                left: 400,
                top: 0,
                right: 640,
                bottom: 180,
            },
            ..snap
        };
        s.multi_window_snaps = vec![snap, other];
        s.selected_window_snap = None;
        s.selection_local = Some(union_rect(snap.rect_local, other.rect_local));
        assert!(s.prepare_photo());
        let (w, h, buf) = s.extract_final_selection_bgra().unwrap();
        assert_eq!((w, h), (800, 180));
        let row = &buf[800 * 90 * 4..];
        assert_eq!(&row[40..43], &[255; 3]);
        assert_eq!(row[440 * 4 + 3], 0);
        assert_eq!(&row[700 * 4..][..4], &[0, 0, 0, 255]);
        s.start_review();
        s.verify_photo_review();
        s.review = None;
        s.photo = None;
        s.multi_window_snaps.clear();
        s.selection_local = original;
    });
}
