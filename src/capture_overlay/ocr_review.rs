#[path = "eraser.rs"]
mod eraser;
#[path = "smart_sweep.rs"]
mod smart_sweep;
use super::*;
use smart_sweep::{Drag, Sweep};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use windows::Win32::UI::WindowsAndMessaging::{WM_CANCELMODE, WM_CAPTURECHANGED, WM_RBUTTONDBLCLK};

const TIMER_OCR: usize = 806;
pub(super) const BLUE: Rgba = Rgba::rgb(0, 132, 235);
type Detection = (Vec<u8>, Vec<RECT>);

pub(super) struct Review {
    area: RECT,
    pending: Option<Receiver<Detection>>,
    source: Vec<u8>,
    words: Vec<RECT>,
    sweeps: Vec<Sweep>,
    masked: Vec<RECT>,
    drag: Option<Drag>,
    tool: eraser::Tool,
    count: usize,
    block: bool,
    pixel: u32,
}

fn hits(word: RECT, s: &Sweep) -> bool {
    if s.manual {
        return s.brush_words.contains(&word);
    }
    let hit = intersect_rect(&word, &s.rect);
    hit.right > hit.left && hit.bottom > hit.top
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
    fn erase_at(&mut self, p: POINT, radius: i32) {
        self.tool
            .link(p, self.area, &self.source, &self.masked, radius);
        self.tool
            .stroke(p, self.area, &self.source, &self.words, radius);
    }
    fn preview_erase(&self, buf: &mut [u8], width: usize) {
        if self.tool.pending.is_empty() && self.tool.links.is_empty() {
            return;
        }
        let words = self.brush_words();
        if !words.is_empty() || !self.tool.links.is_empty() {
            self.render_masks(buf, width, &words, &self.tool.links);
        }
    }
    fn brush_words(&self) -> Vec<RECT> {
        let mut protected = self.masked.clone();
        protected.extend_from_slice(&self.tool.links);
        self.tool
            .pending
            .iter()
            .filter(|ink| {
                ink.visible(&protected)
                    || self
                        .sweeps
                        .iter()
                        .filter(|s| hits(ink.rect, s))
                        .take(2)
                        .count()
                        == 1
            })
            .map(|ink| ink.rect)
            .collect()
    }
    fn finish_erase(&mut self) -> bool {
        let words = self.brush_words();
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
                    for i in 0..(bottom - top) as usize {
                        let p = start + i * stride * 4;
                        let px = &self.source[p..p + 3];
                        let gray = (px[0] as i32 + 2 * px[1] as i32 + px[2] as i32) / 4;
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
                if tint.iter().max().unwrap() - tint.iter().min().unwrap() > i64::from(samples) * 45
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
            self.commit(sweep);
        }
    }

    fn commit(&mut self, mut sweep: Sweep) {
        if !sweep.manual {
            sweep.extra = self.retry(sweep.rect);
        }
        self.sweeps.push(sweep);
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
        self.masked = self.render_masks(pixels, stride, &[], &[]);
        self.count = self.masked.len();
    }
    // Rebuild from the frozen crop so joining a stroke to Auto never blurs
    // the old side twice. Preview and commit use the same mask ordering.
    fn render_masks(
        &self,
        pixels: &mut [u8],
        stride: usize,
        words: &[RECT],
        links: &[RECT],
    ) -> Vec<RECT> {
        let w = (self.area.right - self.area.left) as usize;
        for (y, row) in self.source.chunks_exact(w * 4).enumerate() {
            let off = ((self.area.top as usize + y) * stride + self.area.left as usize) * 4;
            pixels[off..off + w * 4].copy_from_slice(row);
        }
        // Count distinct strokes before joining lines. A second stroke over
        // one word must not strengthen its unselected neighbours.
        let mut regions = self.words.clone();
        for sweep in &self.sweeps {
            regions.extend_from_slice(&sweep.brush_words);
        }
        regions.extend_from_slice(words);
        regions.sort_by_key(|r| (r.left, r.top, r.right, r.bottom));
        regions.dedup();
        let mut twice = Vec::new();
        regions.retain(|word| {
            let passes = self
                .sweeps
                .iter()
                .filter(|s| hits(*word, s))
                .take(2)
                .count()
                + usize::from(words.contains(word));
            if passes >= 2 {
                twice.push(*word);
            }
            passes > 0
        });
        for sweep in &self.sweeps {
            if sweep.manual {
                regions.extend_from_slice(&sweep.extra);
            }
        }
        regions.extend_from_slice(links);
        if self.block {
            crate::text_blur::merge_lines(&mut regions);
        }
        // Keep forced Shift/shake rectangles and Auto retries exact.
        for sweep in &self.sweeps {
            if !sweep.manual {
                regions.extend_from_slice(&sweep.extra);
            } else if sweep.brush_words.is_empty() && sweep.extra.is_empty() {
                regions.push(sweep.rect);
            }
        }
        for &rect in &regions {
            self.mask(pixels, stride, rect);
        }
        if self.block {
            crate::text_blur::merge_lines(&mut twice);
        }
        for rect in twice {
            if self.pixel == 0 {
                crate::text_blur::blur(pixels, stride, rect);
            } else {
                // Repeating an identical mosaic is a no-op.
                crate::text_blur::mosaic(
                    pixels,
                    stride,
                    rect,
                    2 * self.pixel.clamp(4, 16) as usize,
                );
            }
        }
        regions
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
        if self.tool.brushing() {
            return if vi {
                "Rê tẩy qua chữ  ·  Ctrl+Z hoàn tác  ·  Enter xong  ·  M đổi chế độ"
            } else {
                "Brush over text  ·  Ctrl+Z undo  ·  Enter done  ·  M switch mode"
            }
            .into();
        }
        if self.words.is_empty() && self.count == 0 {
            return if vi {
                "Không thấy chữ  ·  Rê chuột phải để tẩy  ·  Shift + kéo để che vùng  ·  Esc hủy"
            } else {
                "No text detected  ·  Right-drag to brush  ·  Shift + drag to mask  ·  Esc cancel"
            }
            .into();
        }
        if vi {
            format!(
                "{} vùng  ·  Giữ chuột phải và rê để tẩy  ·  Ctrl+Z hoàn tác  ·  Enter xong  ·  Esc hủy",
                self.count
            )
        } else {
            format!(
                "{} regions  ·  Right-drag to brush  ·  Ctrl+Z undo  ·  Enter done  ·  Esc cancel",
                self.count
            )
        }
    }
}

impl OverlaySession {
    pub(super) fn start_review(&mut self) {
        let Some(sel) = self.selection_local else {
            return;
        };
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
        let pixels = raw_crop(self.full_dib.as_slice(), self.vw as usize, area);
        let (tx, rx) = mpsc::channel();
        self.phase = OverlayPhase::AdjustingSelection;
        self.clipboard_sync_pending = false;
        self.review = Some(Review {
            area,
            pending: Some(rx),
            source: vec![],
            words: vec![],
            masked: vec![],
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
        let r = self.review.as_mut()?;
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
                if r.tool.resizing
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
                if r.tool.begin_resize(p) {
                    SetCapture(self.hwnd);
                    if let Ok(c) = LoadCursorW(None, IDC_HAND) {
                        SetCursor(c);
                    }
                } else if r.tool.begin_move(p) {
                    SetCapture(self.hwnd);
                    if let Ok(c) = LoadCursorW(None, IDC_HAND) {
                        SetCursor(c);
                    }
                } else if let Some(mode) = eraser::hit(r.tool.bar, p) {
                    r.tool.manual = mode;
                    r.tool.pointer = Some(p);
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
                    if r.tool.handle(p) || pt_in_rect(p, &r.tool.bar) {
                        if let Ok(c) = LoadCursorW(None, IDC_HAND) {
                            SetCursor(c);
                        }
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
                if r.tool.resizing || r.tool.drawing() {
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
                if r.tool.resizing || r.tool.drawing() || r.tool.moving.is_some() {
                    return Some(LRESULT(0));
                }
                if r.drag.is_none() && lp.0 & (1 << 30) == 0 && !is_vk_down(VK_CONTROL.0 as i32) {
                    match wp.0 {
                        0x4D => {
                            r.tool.manual = !r.tool.manual;
                            crosshair();
                        }
                        0x09 => {
                            r.tool.anchor = None;
                            r.tool.flip = !r.tool.flip;
                        }
                        _ => {}
                    }
                }
                if wp.0 == VK_RETURN.0 as usize && r.count > 0 && r.drag.is_none() {
                    crosshair();
                    self.review = None;
                    self.instant_ocr_mode = false;
                    self.execute_default_confirm();
                    return Some(LRESULT(0));
                }
                if wp.0 == 0x5A && is_vk_down(VK_CONTROL.0 as i32) {
                    if r.drag.is_some() {
                        return Some(LRESULT(0));
                    }
                    r.sweeps.pop();
                    apply = true;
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
        if apply {
            r.apply(self.full_dib.as_mut_slice(), self.vw as usize);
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
        let src = self.full_dib.as_slice();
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
        let label = r.label(self.lang);
        let font = make_fluent_text_font((13. * s) as i32, FW_NORMAL.0 as i32);
        let prev = SelectObject(dc, font);
        let mon = self.active_mon_local;
        let w = measure_text_px(dc, &label) + (32. * s) as i32;
        let show = self.config.ocr_hint || r.pending.is_some() || r.words.is_empty();
        r.tool.arrange(mon, area, w, s, show);
        let (panel, bar) = (r.tool.hint, r.tool.bar);
        let bg = self.theme.flyout_bg;
        let stroke = self.theme.flyout_stroke;
        let fg = self.theme.text_primary;
        SetBkMode(dc, TRANSPARENT);
        for rect in panel.into_iter().chain([bar]) {
            draw_soft_shadow(buf, self.vw, self.vh, rect, 8. * s, 7. * s, 2. * s, 36);
            fill_round_rect_aa(buf, self.vw, self.vh, rect, 8. * s, bg, Some((s, stroke)));
        }
        if let Some(panel) = panel {
            SetTextColor(dc, fg.to_colorref());
            draw_centered_glyph(dc, &label, panel);
        }
        let icon = make_fluent_icon_font((16. * s) as i32);
        let handle = eraser::grip(bar);
        let slider = eraser::slider(bar);
        let mid = (handle.right + slider.left) / 2;
        let cx = (handle.left + handle.right) / 2;
        let cy = (bar.top + bar.bottom) / 2;
        let dot = (s * 1.3).round().max(1.) as i32;
        for col in [-1, 1] {
            for row in [-1, 0, 1] {
                let x = cx + col * (s * 2.3) as i32;
                let y = cy + row * (s * 5.) as i32;
                fill_round_rect_aa(
                    buf,
                    self.vw,
                    self.vh,
                    RECT {
                        left: x - dot,
                        top: y - dot,
                        right: x + dot,
                        bottom: y + dot,
                    },
                    dot as f32,
                    fg,
                    None,
                );
            }
        }
        let pad = (3. * s) as i32;
        for manual in [false, true] {
            let tab = RECT {
                left: if manual { mid } else { handle.right },
                right: if manual { slider.left - pad } else { mid },
                top: bar.top + pad,
                bottom: bar.bottom - pad,
            };
            let active = r.tool.brushing() == manual;
            if active {
                fill_round_rect_aa(
                    buf,
                    self.vw,
                    self.vh,
                    tab,
                    6. * s,
                    Rgba::rgb(0, 103, 192),
                    None,
                );
            }
            SetTextColor(
                dc,
                if active { Rgba::rgb(255, 255, 255) } else { fg }.to_colorref(),
            );
            let split = tab.left + (34. * s) as i32;
            SelectObject(dc, icon);
            draw_centered_glyph(
                dc,
                if manual { "\u{E70F}" } else { "\u{EE6F}" },
                RECT {
                    right: split,
                    ..tab
                },
            );
            SelectObject(dc, font);
            let name = if !manual {
                "Auto"
            } else if self.lang == UiLang::Vi {
                "Tự xóa"
            } else {
                "Manual"
            };
            draw_centered_glyph(
                dc,
                name,
                RECT {
                    left: split - (8. * s) as i32,
                    right: tab.right - (8. * s) as i32,
                    ..tab
                },
            );
        }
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
                right: bar.right - pad,
                ..bar
            },
        );
        if let Some(p) = r.tool.pointer.filter(|_| r.tool.active(area)) {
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
                Some((1.5 * s, BLUE)),
            );
        }
        let _ = DeleteObject(icon);
        let _ = BitBlt(hdc, 0, 0, self.vw, self.vh, dc, 0, 0, SRCCOPY);
        SelectObject(dc, prev);
        SelectObject(dc, old);
        let _ = DeleteObject(font);
        let _ = DeleteDC(dc);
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
        sweeps: vec![Sweep {
            manual: false,
            extra: vec![],
            brush_words: vec![],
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
        sweeps: vec![],
        drag: None,
        tool: Default::default(),
        count: 0,
        block: false,
        pixel: 0,
    };
    r.commit(Sweep::normal(area));
    r.detected(source, vec![]);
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
        r.sweeps.pop();
        r.apply(&mut frame, 100);
        assert!(once == frame);
    }
}
