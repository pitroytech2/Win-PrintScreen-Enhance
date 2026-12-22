pub(crate) mod glyph;
mod hybrid;
pub(crate) mod solo;
pub(crate) mod surface;
use crate::config::OcrEngine;
use glyph::{glyph_logit, isolated_glyphs};
use rusto_core::{engine::TextDetector, InitializeConfig, Mat};
use windows::Win32::Foundation::RECT;

type ResultBoxes = Result<Vec<RECT>, Box<dyn std::error::Error>>;

pub fn recognize(engine: OcrEngine, pixels: &[u8], w: u32, h: u32) -> ResultBoxes {
    let mut boxes = match engine {
        OcrEngine::Auto => {
            match locate(pixels, w, h) {
                Ok(regions) if !regions.is_empty() => Ok(regions),
                // No usable glyphs: let a recognizer judge the original boxes.
                // If the first pass failed entirely, retry with a new Tiny session.
                Ok(_) => {
                    let mut backup = read_words(pixels, w, h, true)
                        .or_else(|_| read_words(pixels, w, h, false))?;
                    hybrid::validate(pixels, w as usize, &mut backup);
                    Ok(backup)
                }
                Err(_) => read_words(pixels, w, h, false),
            }?
        }
        OcrEngine::Tiny | OcrEngine::ViSynth => {
            if engine == OcrEngine::ViSynth {
                read_words(pixels, w, h, true).or_else(|_| read_words(pixels, w, h, false))?
            } else {
                read_words(pixels, w, h, false)?
            }
        }
    };
    surface::recover_buttons(pixels, w, h, &mut boxes);
    hybrid::filter_controls(pixels, w as usize, &mut boxes, engine != OcrEngine::Auto);
    hybrid::recover_row_labels(pixels, w as usize, &mut boxes);
    if engine == OcrEngine::ViSynth {
        // Keep recognized words intact before probing unclaimed glyphs.
        let trusted = boxes.len();
        recover_stems(pixels, w as usize, &mut boxes);
        isolated_glyphs(pixels, w as usize, &mut boxes);
        hybrid::filter_extra(pixels, w as usize, &mut boxes, trusted);
        hybrid::recover_row_labels(pixels, w as usize, &mut boxes);
    }
    if engine != OcrEngine::Tiny {
        hybrid::split_words(pixels, w as usize, &mut boxes);
    }
    hybrid::recover_neighbours(pixels, w as usize, &mut boxes);
    Ok(boxes)
}

fn detector_config(dir: &std::path::Path) -> Result<InitializeConfig, std::io::Error> {
    let mut cfg = InitializeConfig::default();
    cfg.det.limit_type = "max".into();
    cfg.det.limit_side_len = 1536;
    cfg.det.model_path = dir.join("det.rten");
    std::fs::write(
        &cfg.det.model_path,
        include_bytes!("../assets/ppocrv6-tiny/det.rten"),
    )?;
    Ok(cfg)
}

fn locate(pixels: &[u8], w: u32, h: u32) -> ResultBoxes {
    let dir = tempfile::tempdir()?;
    let mut detector = TextDetector::new(detector_config(dir.path())?.det)?;
    let mut boxes = tiled(pixels, w, h, |pixels, w, h| {
        let rgb: Vec<_> = pixels
            .chunks_exact(4)
            .flat_map(|p| [p[2], p[1], p[0]])
            .collect();
        let mat = Mat::from_rgb_stride(w, h, w as usize * 3, &rgb)?;
        let mut out = vec![];
        let mut rejected = vec![];
        for quad in detector.run(&mat)?.boxes.unwrap_or_default() {
            let x = quad.map(|p| p.x);
            let y = quad.map(|p| p.y);
            let min = |v: [f32; 4]| {
                (v.into_iter().fold(f32::INFINITY, f32::min).floor() as i32 - 1).max(0)
            };
            let max =
                |v: [f32; 4]| v.into_iter().fold(f32::NEG_INFINITY, f32::max).ceil() as i32 + 1;
            let r = RECT {
                left: min(x),
                right: max(x).min(w as i32),
                top: min(y),
                bottom: max(y).min(h as i32),
            };
            if r.right > r.left && r.bottom > r.top {
                let before = out.len();
                refine(pixels, w as usize, r, None, &mut out);
                if out.len() == before {
                    let area = RECT {
                        left: 0,
                        top: 0,
                        right: w as i32,
                        bottom: h as i32,
                    };
                    let y = (r.top + r.bottom) / 2;
                    for x in (r.left..r.right).step_by(12) {
                        if let surface::Surface::Label(label) =
                            surface::surface(pixels, area, x, y, 10)
                        {
                            if !out.contains(&label) {
                                out.push(label);
                            }
                        }
                    }
                    if out.len() == before {
                        rejected.push(r);
                    }
                }
            }
        }
        hybrid::validate(pixels, w as usize, &mut out);
        hybrid::refine_boxes(pixels, w as usize, &mut out, rejected);
        Ok(out)
    })?;
    recover_edges(pixels, w as usize, &mut boxes);
    recover_stems(pixels, w as usize, &mut boxes);
    isolated_glyphs(pixels, w as usize, &mut boxes);
    Ok(boxes)
}

// Stream: unmodified ONNX prefix, then 64 signed weights per f32 scale.
fn unpack_vi(mut bytes: &[u8]) -> std::io::Result<Vec<u8>> {
    use std::io::{ErrorKind, Read};
    const SIZE: usize = 8_068_048;
    let mut out = Vec::with_capacity(SIZE);
    while !bytes.is_empty() {
        let mut header = [0; 8];
        bytes.read_exact(&mut header)?;
        let prefix = u32::from_le_bytes(header[..4].try_into().unwrap()) as usize;
        let groups = u32::from_le_bytes(header[4..].try_into().unwrap()) as usize;
        if prefix > bytes.len()
            || prefix > SIZE - out.len()
            || groups > (SIZE - out.len() - prefix) / 256
            || groups > (bytes.len() - prefix) / 68
        {
            return Err(ErrorKind::InvalidData.into());
        }
        out.extend_from_slice(&bytes[..prefix]);
        let (scales, rest) = bytes[prefix..].split_at(groups * 4);
        bytes = rest;
        for b in scales.chunks_exact(4) {
            let scale = f32::from_le_bytes(b.try_into().unwrap());
            for &q in &bytes[..64] {
                out.extend_from_slice(&((q as i8 as f32) * scale).to_le_bytes());
            }
            bytes = &bytes[64..];
        }
    }
    if out.len() != SIZE {
        return Err(ErrorKind::InvalidData.into());
    }
    Ok(out)
}

fn vi_config(cfg: &mut InitializeConfig, dir: &std::path::Path) -> std::io::Result<()> {
    let keys = dir.join("vi_dict.txt");
    cfg.rec.model_path = dir.join("vi.onnx");
    std::fs::write(
        &cfg.rec.model_path,
        unpack_vi(include_bytes!("../assets/vi-synth/vi.pack"))?,
    )?;
    std::fs::write(&keys, include_bytes!("../assets/vi-synth/vi_dict.txt"))?;
    cfg.rec.rec_keys_path = Some(keys);
    Ok(())
}
fn read_words(pixels: &[u8], w: u32, h: u32, vi: bool) -> ResultBoxes {
    use rusto_core::{engine::RustO, DetectTextResult, OcrRunOptions, OutputGranularity};
    let dir = tempfile::tempdir()?;
    let mut cfg = detector_config(dir.path())?;
    if vi {
        vi_config(&mut cfg, dir.path())?;
    } else {
        let keys = dir.path().join("dict.txt");

        cfg.rec.model_path = dir.path().join("rec.rten");
        std::fs::write(
            &cfg.rec.model_path,
            include_bytes!("../assets/ppocrv6-tiny/rec.rten"),
        )?;
        std::fs::write(&keys, include_bytes!("../assets/ppocrv6-tiny/dict.txt"))?;
        cfg.rec.rec_keys_path = Some(keys);
    }
    let mut ocr = RustO::initialize(cfg)?;
    let opts = OcrRunOptions {
        output: OutputGranularity::Lines,
        ..Default::default()
    };
    tiled(pixels, w, h, |pixels, w, h| {
        let rgb: Vec<_> = pixels
            .chunks_exact(4)
            .flat_map(|p| [p[2], p[1], p[0]])
            .collect();
        let mut boxes = vec![];
        if let DetectTextResult::Structured(items) =
            ocr.detect_text_rgb(&rgb, w, h, w as usize * 3, &opts)?
        {
            for item in items {
                let f = item.frame;
                let r = RECT {
                    left: (f.left.floor() as i32 - 1).max(0),
                    top: (f.top.floor() as i32 - 1).max(0),
                    right: ((f.left + f.width).ceil() as i32 + 1).min(w as i32),
                    bottom: ((f.top + f.height).ceil() as i32 + 1).min(h as i32),
                };
                if r.left < r.right && r.top < r.bottom {
                    refine(
                        pixels,
                        w as usize,
                        r,
                        if vi
                            && item.text.chars().count() == 1
                            && item.text.chars().any(|c| {
                                c.is_ascii_digit()
                                    || matches!(c, 'À'..='ỹ')
                                        && c.is_alphabetic()
                                        && (c <= 'ư' || c >= 'Ạ')
                            })
                        {
                            None
                        } else {
                            Some(item.text.chars().count())
                        },
                        &mut boxes,
                    );
                }
            }
        }
        Ok(boxes)
    })
}
fn tiled(
    pixels: &[u8],
    w: u32,
    h: u32,
    mut process: impl FnMut(&[u8], u32, u32) -> ResultBoxes,
) -> ResultBoxes {
    if w <= 1536 && h <= 1152 {
        return process(pixels, w, h);
    }
    let mut result = Vec::new();
    for (y0, y1, top, bottom) in tiles(h, 1152) {
        for (x0, x1, left, right) in tiles(w, 1536) {
            let mut crop = Vec::with_capacity(((x1 - x0) * (y1 - y0) * 4) as usize);
            for y in y0..y1 {
                let off = y as usize * w as usize * 4;
                crop.extend_from_slice(&pixels[off + x0 as usize * 4..off + x1 as usize * 4]);
            }
            for r in process(&crop, x1 - x0, y1 - y0)? {
                let word = RECT {
                    left: (r.left + x0 as i32).max(left as i32),
                    right: (r.right + x0 as i32).min(right as i32),
                    top: (r.top + y0 as i32).max(top as i32),
                    bottom: (r.bottom + y0 as i32).min(bottom as i32),
                };
                if word.right > word.left && word.bottom > word.top {
                    result.push(word);
                }
            }
        }
    }
    Ok(result)
}

// Detector resizes each input. Give it overlapping native-resolution crops,
// retaining only the disjoint inner regions for preview and export.
fn tiles(length: u32, limit: u32) -> Vec<(u32, u32, u32, u32)> {
    if length <= limit {
        return vec![(0, length, 0, length)];
    }
    const PAD: u32 = 48;
    let count = length.div_ceil(limit - 2 * PAD);
    (0..count)
        .map(|i| {
            let left = i * length / count;
            let right = (i + 1) * length / count;
            (
                left.saturating_sub(PAD),
                (right + PAD).min(length),
                left,
                right,
            )
        })
        .collect()
}

// A recognizer may join several labels and toolbar icons into one word.
// Re-segment on the original image, not the detector's reduced input.
fn refine(pixels: &[u8], stride: usize, r: RECT, n: Option<usize>, out: &mut Vec<RECT>) {
    let h = r.bottom - r.top;
    let width = r.right - r.left;
    if h < 4 || n.is_some_and(|n| n < 2 || width > h * (n as i32 * 2 + 1)) {
        return;
    }
    let gap = (h / 5).clamp(4, 7);
    let mut start = None;
    let mut end = 0;
    let mut runs = 0;
    let mut prev = false;
    for x in r.left..r.right + gap {
        let ink = x < r.right && {
            let mut lo = 255;
            let mut hi = 0;
            for y in r.top..r.bottom {
                let i = (y as usize * stride + x as usize) * 4;
                let l = (pixels[i] as i32 + 2 * pixels[i + 1] as i32 + pixels[i + 2] as i32) / 4;
                lo = lo.min(l);
                hi = hi.max(l);
            }
            hi - lo > 35
        };
        if ink {
            if !prev {
                runs += 1;
            }
            start.get_or_insert(x);
            end = x + 1;
        } else if x - end + 1 >= gap {
            if let Some(left) = start.take() {
                let w = end - left;
                let mut top = r.bottom;
                let mut bottom = r.top;
                let mut saturated = 0;
                for y in r.top..r.bottom {
                    let mut lo = 255;
                    let mut hi = 0;
                    for px in pixels[(y as usize * stride + left as usize) * 4
                        ..(y as usize * stride + end as usize) * 4]
                        .chunks_exact(4)
                    {
                        let lum = (px[0] as i32 + 2 * px[1] as i32 + px[2] as i32) / 4;
                        hi = hi.max(lum);
                        lo = lo.min(lum);
                        if px[0].abs_diff(px[2]) > 96 {
                            saturated += 1;
                        }
                    }
                    if hi - lo > 30 {
                        top = top.min(y);
                        bottom = bottom.max(y + 1);
                    }
                }
                let ink_h = bottom - top;
                // Horizontal and vertical ink extents are more reliable than
                // the padded box height for short Vietnamese words.
                let square_button =
                    runs <= 2 && (0..=1).contains(&(w - ink_h)) && ink_h >= 12 && width > 2 * w;
                // A letter followed by a low comma can have a square combined box.
                let punctuation = n.is_none() && square_button && runs == 2 && {
                    let offset = (end - 1) as usize;
                    let col = |y: i32| pixels[(y as usize * stride + offset) * 4 + 1];
                    let bg = col(top);
                    (top..top + ink_h / 2).all(|y| col(y).abs_diff(bg) < 24)
                        && (top + ink_h / 2..bottom).any(|y| col(y).abs_diff(bg) > 65)
                        && (top + ink_h * 3 / 4..bottom).all(|y| {
                            (left..left + w / 2).all(|x| {
                                pixels[(y as usize * stride + x as usize) * 4 + 1].abs_diff(bg) < 50
                            })
                        })
                };
                let small_icon =
                    (square_button && !punctuation) || (w <= h * 2 && saturated * 3 > w * h);
                let compact_pair = ink_h * 4 <= h * 3
                    && match n {
                        Some(2) => w >= ink_h,
                        None => {
                            width <= w * 5 / 2
                                && w * 10 >= ink_h * 11
                                && w * 5 <= ink_h * 6
                                && w * 2 >= h
                        }
                        _ => false,
                    };
                let narrow = n.is_none()
                    && runs == 1
                    && short_text(
                        pixels,
                        stride,
                        RECT {
                            left,
                            right: end,
                            top,
                            bottom,
                        },
                        width,
                    );
                let suspect = n.is_none()
                    && width > 2 * w
                    && runs >= 3
                    && ink_h >= 8
                    && ink_h * 5 >= h * 2
                    && w * 4 <= ink_h * 5
                    && {
                        let bg = pixels[(top as usize * stride + left as usize) * 4 + 1];
                        let score = glyph_logit(w as usize, ink_h as usize, |u, v| {
                            pixels[((top as usize + v) * stride + left as usize + u) * 4 + 1]
                                .abs_diff(bg)
                                > 55
                        });
                        score < -20.0
                    };
                let symbol =
                    suspect || n.is_none() && (ink_h * 4 <= h + 2 || (runs >= 4 && w <= ink_h + 2));
                if !small_icon
                    && !symbol
                    && ink_h > 2
                    && ((runs >= 2 && w * 2 >= ink_h)
                        || w * 10 >= ink_h * 15
                        || compact_pair
                        || narrow)
                {
                    out.push(RECT {
                        left: (left - 2).max(0),
                        right: (end + 2).min(stride as i32),
                        top: (top - 2).max(0),
                        bottom: (bottom + 2).min((pixels.len() / stride / 4) as i32),
                    });
                }
                runs = 0;
            }
        }
        prev = ink;
    }
}

// Check a narrow detector candidate on the original pixels. Image polarity
// varies across the same desktop (dark web page, light address bar).
fn short_text(pixels: &[u8], stride: usize, r: RECT, box_width: i32) -> bool {
    let w = r.right - r.left;
    let h = r.bottom - r.top;
    if h < 7 || w < 3 || w * 2 > h * 3 || w * 3 < h || box_width > w * 3 {
        return false;
    }
    if w * 10 >= h * 9 && w * 20 <= h * 23 {
        return false;
    }
    let luma = |x: i32, y: i32| {
        let p = (y as usize * stride + x as usize) * 4;
        (pixels[p] as i32 + 2 * pixels[p + 1] as i32 + pixels[p + 2] as i32) / 4
    };
    if r.left < 2 || r.right + 1 >= stride as i32 {
        return false;
    }
    let mut split = 0;
    let mut dense = 0;
    let mut mirrored = 0;
    let mut ink = 0;
    for y in r.top..r.bottom {
        let bg = (luma(r.left - 2, y) + luma(r.right + 1, y)) / 2;
        let other = r.top + r.bottom - 1 - y;
        let bg_other = (luma(r.left - 2, other) + luma(r.right + 1, other)) / 2;
        let mut row = 0;
        let mut last = false;
        let mut strokes = 0;
        for x in r.left..r.right {
            let on = (luma(x, y) - bg).abs() >= 50;
            if on {
                row += 1;
                if !last {
                    strokes += 1;
                }
                if (luma(x, other) - bg_other).abs() >= 50 {
                    mirrored += 1;
                }
            }
            last = on;
        }
        ink += row;
        if strokes >= 2 {
            split += 1;
        }
        if row * 5 >= w * 3 {
            dense += 1;
        }
    }
    // Chevrons and plus signs have one stroke per scanline. The first
    // branch includes counters and detached accents; the second accepts
    // asymmetric open digits (2, 3) with a wide cap or base.
    // Reject sparse outlines (pointer, ring) and dense pictograms.
    ink * 4 >= w * h
        && (if w < h {
            ink * 3 <= 2 * w * h
        } else {
            ink * 2 <= w * h
        })
        && (dense * 4 <= h
            || (split * 3 >= h * 2)
            || (w < h && split * 4 >= h && dense * 3 <= h * 2))
        && (w < h || (mirrored * 4 < ink * 3 && split * 3 >= h * 2))
        && (split >= 2 || (dense >= 1 && mirrored * 10 < ink * 8 && w < h))
}

// Inspect only physical capture edges, not the seams of overlapping tiles.
// A clipped line leaves several contrasting runs against a quiet strip.
fn recover_edges(data: &[u8], stride: usize, out: &mut Vec<RECT>) {
    if stride < 16 {
        return;
    }
    let height = data.len() / 4 / stride;
    if height < 24 {
        return;
    }
    for bottom in [false, true] {
        let y = |j: usize| if bottom { height - 1 - j } else { j };
        let mut covered = vec![false; stride];
        for r in out.iter().filter(|r| {
            if bottom {
                r.bottom == height as i32
            } else {
                r.top == 0
            }
        }) {
            covered[r.left as usize..r.right as usize].fill(true);
        }
        let mut start = 0;
        let mut end = 0;
        let mut depth = 0;
        let mut runs = 0;
        let mut count = 0;
        let mut touching = 0;
        let mut colored = 0;
        for x in 0..=stride {
            if runs > 0 && (x - end > 15 || x == stride) {
                let span = end - start;
                if touching >= 3
                    && colored * 2 < count
                    && runs >= 3
                    && span >= 18
                    && count * 10 <= span * 9
                    && depth >= 2
                {
                    let top = if bottom { height - depth - 1 } else { 0 };
                    let r = RECT {
                        left: start.saturating_sub(2) as i32,
                        right: (end + 2).min(stride) as i32,
                        top: top as i32,
                        bottom: (top + depth + 1) as i32,
                    };
                    out.push(r);
                }
                runs = 0;
                count = 0;
                depth = 0;
                touching = 0;
                colored = 0;
            }
            if x == stride {
                break;
            }
            if covered[x] {
                continue;
            }
            let gray = |j| data[(y(j) * stride + x) * 4 + 1];
            let bg = gray(10);
            if gray(8).abs_diff(bg) > 20 || gray(11).abs_diff(bg) > 20 {
                continue;
            }
            let Some(last) = (0..8).rev().find(|&j| gray(j).abs_diff(bg) > 55) else {
                continue;
            };
            if runs == 0 {
                start = x;
            }
            if runs == 0 || x > end {
                runs += 1;
            }
            if gray(0).abs_diff(bg) > 55 {
                touching += 1;
            }
            if (0..=last).any(|j| {
                let p = (y(j) * stride + x) * 4;
                data[p].abs_diff(data[p + 2]) > 110 || data[p].abs_diff(data[p + 1]) > 110
            }) {
                colored += 1;
            }
            count += 1;
            depth = depth.max(last + 1);
            end = x + 1;
        }
    }
}

// Trace a thin rising diagonal. A slash has a single stroke in every
// row, near-linear drift and clear margins (unlike a cross or arrow).
fn slash(data: &[u8], stride: usize, x: usize, y: usize, bg: u8, d: u8) -> Option<RECT> {
    let height = data.len() / 4 / stride;
    let on = |i: usize, j: usize| data[(j * stride + i) * 4 + 1].abs_diff(bg) > d / 3;
    let mut top = y;
    let mut right = x;
    while top > 0 && y - top < 36 && right + 4 < stride {
        if on(right + 1, top - 1) {
            right += 1;
        } else if !on(right, top - 1) {
            break;
        }
        top -= 1;
    }
    if top == 0 || y - top >= 36 || right + 4 >= stride || on(right + 1, top - 1) {
        return None;
    }
    let mut left = right;
    let mut bottom = top;
    let mut centers = [0i32; 36];
    while bottom < height && bottom - top < 36 && left >= 4 {
        if on(left - 1, bottom) {
            left -= 1;
        } else if !on(left, bottom) {
            break;
        }
        if on(left - 1, bottom)
            || on(left - 2, bottom)
            || on(left + 3, bottom)
            || on(left + 4, bottom)
        {
            return None;
        }
        let width = 1 + usize::from(on(left + 1, bottom)) + usize::from(on(left + 2, bottom));
        centers[bottom - top] = (2 * left + width) as i32;
        bottom += 1;
    }
    let h = bottom - top;
    if !(11..36).contains(&h) || bottom == height || left < 4 {
        return None;
    }
    let drift = centers[0] - centers[h - 1];
    let n = (h - 1) as i32;
    if drift * 2 < n
        || drift > n
        || centers[..h]
            .iter()
            .enumerate()
            .any(|(i, c)| ((centers[0] - c) * n - drift * i as i32).abs() > 2 * n)
    {
        return None;
    }
    Some(RECT {
        left: left as i32 - 1,
        right: right as i32 + 3,
        top: top as i32 - 1,
        bottom: bottom as i32 + 1,
    })
}

// A single 1 sometimes has no detector box. Sample sparse rows for a
// straight stem, then require a left flag and either a clean silhouette
// or a nearby detected text line. Check thin diagonal candidates here too.
fn recover_stems(data: &[u8], stride: usize, out: &mut Vec<RECT>) {
    if stride < 14 {
        return;
    }
    let height = data.len() / 4 / stride;
    let gray = |x: usize, y: usize| data[(y * stride + x) * 4 + 1];
    let original = out.len();
    for y in (4..height.saturating_sub(4)).step_by(5) {
        for x in 6..stride - 6 {
            let fg = gray(x, y);
            let bg = gray(x - 4, y);
            let d = fg.abs_diff(bg);
            if d < 68 || gray(x + 4, y).abs_diff(bg) > 14 || gray(x - 1, y).abs_diff(bg) > d / 2 {
                continue;
            }
            let on = |i, j| gray(i, j).abs_diff(bg) > d / 2;
            if !on(x, y - 2) || !on(x, y + 2) {
                if (on(x + 1, y - 2) || on(x, y - 2)) && (on(x - 1, y + 2) || on(x, y + 2)) {
                    if let Some(r) = slash(data, stride, x, y, bg, d) {
                        if !out.iter().any(|b| {
                            b.left <= x as i32
                                && b.right > x as i32
                                && b.top <= y as i32
                                && b.bottom > y as i32
                        }) {
                            out.push(r);
                        }
                    }
                }
                continue;
            }
            let mut top = y;
            let mut bottom = y + 1;
            while top > 0 && y - top < 40 && on(x, top - 1) {
                top -= 1;
            }
            while bottom < height && bottom - top < 40 && on(x, bottom) {
                bottom += 1;
            }
            let h = bottom - top;
            if !(10..40).contains(&h) || top == 0 || bottom == height {
                continue;
            }
            let mut flag = 0;
            let mut stem = 1;
            while stem <= 4 && on(x + stem, y) {
                stem += 1;
            }
            if stem > 4 || stem * 4 > h {
                continue;
            }
            let valid = (top..bottom).all(|j| {
                if on(x - 6, j) || on(x + stem + 1, j) || !on(x + stem - 1, j) {
                    return false;
                }
                let mut left = 0;
                while left < 5 && on(x - left - 1, j) {
                    left += 1;
                }
                if j >= top + h * 2 / 5 && left != 0 {
                    return false;
                }
                if j > top {
                    flag = flag.max(left);
                }
                left < 5 && (j < top + h * 2 / 5 || !on(x - left - 2, j))
            });
            if !valid || flag < 2 || flag * 10 < h || (flag + stem) * 2 > h {
                continue;
            }
            let (cx, cy, h) = (x as i32, ((top + bottom) / 2) as i32, h as i32);
            if out
                .iter()
                .any(|r| cx >= r.left && cx < r.right && cy >= r.top && cy < r.bottom)
            {
                continue;
            }
            // With no line left after redaction, require a clean straight
            // stem and a short flag that widens below the top row.
            let standalone = stem >= 2
                && flag >= stem
                && !on(x - 2, top)
                && (top + h as usize * 2 / 5..bottom).all(|j| !on(x + stem, j) && !on(x - 3, j))
                && (top + 1..top + h as usize * 2 / 5)
                    .filter(|&j| on(x - 2, j))
                    .count()
                    >= 2;
            if standalone
                || out[..original].iter().any(|r| {
                    cy >= r.top
                        && cy < r.bottom
                        && (r.left - cx).max(cx - r.right) <= 6 * h
                        && (r.bottom - r.top - h).abs() <= h
                })
            {
                out.push(RECT {
                    left: (x - flag - 2) as i32,
                    right: (x + stem + 2) as i32,
                    top: top as i32 - 1,
                    bottom: bottom as i32 + 1,
                });
            }
        }
    }
}

// Two separable box passes. Do not sample or modify pixels outside a word.
pub fn blur(image: &mut [u8], stride: usize, r: RECT) {
    let w = (r.right - r.left) as usize;
    let h = (r.bottom - r.top) as usize;
    let radius = (h / 2).clamp(4, 64);
    let base = (r.top as usize * stride + r.left as usize) * 4;
    let mut prefix = vec![0u32; w.max(h) + 1];
    for _ in 0..2 {
        for (count, len, step, advance) in [(h, w, 4, stride * 4), (w, h, stride * 4, 4)] {
            for row in 0..count {
                for channel in 0..3 {
                    let start = base + row * advance + channel;
                    for i in 0..len {
                        prefix[i + 1] = prefix[i] + image[start + i * step] as u32;
                    }
                    for i in 0..len {
                        let a = i.saturating_sub(radius);
                        let b = (i + radius + 1).min(len);
                        image[start + i * step] = ((prefix[b] - prefix[a]) / (b - a) as u32) as u8;
                    }
                }
            }
        }
    }
}

#[test]
fn blur_is_local_and_preserves_alpha() {
    let mut image: Vec<u8> = (0..100).flat_map(|i| [i * 2, 0, 0, 123]).collect();
    let before = image.clone();
    let word = RECT {
        left: 2,
        top: 2,
        right: 7,
        bottom: 7,
    };
    blur(&mut image, 10, word);
    assert_ne!(image, before);
    for i in 0..100 {
        if !(2..7).contains(&(i % 10)) || !(2..7).contains(&(i / 10)) {
            assert_eq!(image[i * 4], before[i * 4]);
        }
        assert_eq!(image[i * 4 + 3], 123);
    }
}

#[test]
#[ignore = "Local reference screenshot, supplied via SS_BROWSER_FIXTURE"]
fn browser_icons() {
    let path = std::env::var_os("SS_BROWSER_FIXTURE").unwrap();
    let mut decoder = png::Decoder::new(std::fs::File::open(path).unwrap());
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).unwrap();
    let bgra: Vec<_> = buf[..info.buffer_size()]
        .chunks_exact(info.color_type.samples())
        .flat_map(|p| [p[2], p[1], p[0], 255])
        .collect();
    let boxes = recognize(OcrEngine::Auto, &bgra, info.width, info.height).unwrap();
    let tiny = read_words(&bgra, info.width, info.height, false).unwrap();
    let vi = read_words(&bgra, info.width, info.height, true).unwrap();
    let icons = [
        (34, 30),
        (103, 33),
        (390, 33),
        (441, 34),
        (728, 34),
        (780, 34),
        (1065, 34),
        (1115, 34),
        (1403, 34),
        (1453, 33),
        (37, 98),
        (100, 98),
        (168, 98),
        (234, 98),
        (297, 98),
        (370, 98),
        (439, 98),
        (491, 98),
        (28, 152),
        (157, 152),
        (265, 152),
        (386, 152),
        (567, 152),
        (680, 152),
        (815, 152),
        (934, 152),
        (1042, 152),
        (1137, 152),
        (1237, 152),
        (1322, 152),
        (1439, 152),
    ];
    let labels = [
        (153, 33),
        (275, 34),
        (486, 34),
        (876, 34),
        (1170, 34),
        (560, 100),
        (755, 100),
        (1030, 100),
        (66, 152),
        (199, 152),
        (314, 152),
        (424, 152),
        (613, 152),
        (719, 152),
        (887, 152),
        (973, 152),
        (1088, 152),
        (1180, 152),
        (1275, 152),
        (1376, 152),
    ];
    for boxes in [boxes, tiny, vi] {
        let hit = |&&(x, y): &&(i32, i32)| {
            boxes
                .iter()
                .any(|b| x >= b.left && x < b.right && y >= b.top && y < b.bottom)
        };

        let bad: Vec<_> = icons.iter().filter(hit).collect();
        let missed: Vec<_> = labels.iter().filter(|p| !hit(p)).collect();
        eprintln!("icons {:?} missed {:?} boxes {}", bad, missed, boxes.len());
        assert!(bad.is_empty() && missed.is_empty());
    }
}

#[test]
fn mixed_word_box_skips_a_square_and_keeps_the_label() {
    let mut pixels = vec![255; 80 * 20 * 4];
    for x in (2..20).chain(32..36).chain(39..43).chain(46..50) {
        for y in 3..17 {
            pixels[(y * 80 + x) * 4..(y * 80 + x) * 4 + 3].fill(0);
        }
    }
    let mut result = vec![];
    refine(
        &pixels,
        80,
        RECT {
            left: 0,
            right: 60,
            top: 0,
            bottom: 20,
        },
        Some(6),
        &mut result,
    );
    assert_eq!(result.len(), 1);
    assert!(result[0].left > 20 && result[0].left <= 32 && result[0].right >= 50);
}

#[test]
fn tile_cores_partition_4k_with_context_at_seams() {
    for (length, limit) in [(3840, 1536), (2160, 1152), (1495, 1536), (190, 1152)] {
        let mut next = 0;
        for (a, b, left, right) in tiles(length, limit) {
            assert_eq!(left, next);
            assert!(b - a <= limit && a <= left && right <= b && b <= length);
            if left > 0 {
                assert!(left - a >= 48);
            }
            if right < length {
                assert!(b - right >= 48);
            }
            next = right;
        }
        assert_eq!(next, length);
    }
}

#[test]
fn joins_only_nearby_words_on_same_line() {
    let r = |x, y| RECT {
        left: x,
        top: y,
        right: x + 20,
        bottom: y + 16,
    };
    let mut words = vec![r(25, 1), r(0, 0), r(75, 0), r(0, 20)];
    merge_lines(&mut words);
    assert_eq!(words.len(), 3);
    assert!(words.iter().any(|r| r.left == 0 && r.right == 45));
}
#[test]
fn mosaic_cells_obey_size_and_bounds() {
    let mut data: Vec<u8> = (0..100).flat_map(|i| [i, 0, 0, 123]).collect();
    mosaic(
        &mut data,
        10,
        RECT {
            left: 1,
            right: 9,
            top: 1,
            bottom: 9,
        },
        4,
    );
    assert_eq!(data[44], data[176]);
    assert_ne!(data[44], data[60]);
    assert_eq!(data[40], 10);
    assert_eq!(data[47], 123);
}

// Only merge already selected words. Never span separate rows or large gaps.
pub fn merge_lines(words: &mut Vec<RECT>) {
    words.sort_by_key(|r| r.left);
    let mut lines: Vec<RECT> = vec![];
    for word in words.drain(..) {
        let height = word.bottom - word.top;
        if let Some(line) = lines.iter_mut().rev().find(|line| {
            let other = line.bottom - line.top;
            let overlap = line.bottom.min(word.bottom) - line.top.max(word.top);
            overlap * 3 >= height.max(other) * 2
                && word.left - line.right <= height.min(other) * 2 / 3
        }) {
            line.right = line.right.max(word.right);
            line.top = line.top.min(word.top);
            line.bottom = line.bottom.max(word.bottom);
        } else {
            lines.push(word);
        }
    }
    *words = lines;
}

pub fn mosaic(data: &mut [u8], stride: usize, r: RECT, size: usize) {
    for y in (r.top as usize..r.bottom as usize).step_by(size) {
        for x in (r.left as usize..r.right as usize).step_by(size) {
            let end_x = (x + size).min(r.right as usize);
            let end_y = (y + size).min(r.bottom as usize);
            let mut sum = [0usize; 3];
            for j in y..end_y {
                for px in data[(j * stride + x) * 4..(j * stride + end_x) * 4].chunks_exact(4) {
                    for c in 0..3 {
                        sum[c] += px[c] as usize;
                    }
                }
            }
            let color = sum.map(|v| (v / ((end_x - x) * (end_y - y))) as u8);
            for j in y..end_y {
                for px in data[(j * stride + x) * 4..(j * stride + end_x) * 4].chunks_exact_mut(4) {
                    px[..3].copy_from_slice(&color);
                }
            }
        }
    }
}

#[test]
fn detached_vietnamese_marks_survive_word_refinement() {
    let mut px = vec![255; 48 * 40 * 4];
    for x in (6..9).chain(12..15).chain(19..22) {
        for y in 14..25 {
            px[(y * 48 + x) * 4..(y * 48 + x) * 4 + 3].fill(0);
        }
    }
    for y in [8, 9, 28] {
        px[(y * 48 + 13) * 4..(y * 48 + 13) * 4 + 3].fill(0);
    }
    let mut words = vec![];
    refine(
        &px,
        48,
        RECT {
            left: 2,
            top: 3,
            right: 28,
            bottom: 36,
        },
        Some(3),
        &mut words,
    );
    assert!(words.iter().any(|r| r.top <= 8 && r.bottom > 28));
}

#[test]
fn vi_weight_unpack_validates_lengths() {
    let data = include_bytes!("../assets/vi-synth/vi.pack");
    assert_eq!(unpack_vi(data).unwrap().len(), 8_068_048);
    assert!(unpack_vi(&data[..64]).is_err());
    assert!(unpack_vi(&[255; 8]).is_err());
}

#[cfg(test)]
mod benchmark;
#[test]
fn location_filter_separates_square_buttons_from_short_words() {
    let mut data = vec![255; 90 * 34 * 4];
    for (a, b, h) in [(4, 13, 21), (15, 25, 21), (51, 70, 17)] {
        for x in a..b {
            for y in 6..6 + h {
                if x != a && x != b - 1 && y != 7 && y != 4 + h {
                    continue;
                }
                data[(y * 90 + x) * 4..(y * 90 + x) * 4 + 3].fill(0);
            }
        }
    }
    let mut rects = vec![];
    refine(
        &data,
        90,
        RECT {
            left: 0,
            top: 0,
            right: 48,
            bottom: 34,
        },
        None,
        &mut rects,
    );
    refine(
        &data,
        90,
        RECT {
            left: 48,
            top: 0,
            right: 84,
            bottom: 34,
        },
        None,
        &mut rects,
    );
    assert!(rects.iter().all(|r| r.left > 25));
    assert!(rects.iter().any(|r| r.left <= 51 && r.right >= 70));
}

#[test]
fn auto_keeps_small_digits_but_rejects_navigation_symbols() {
    let mut data = vec![255; 96 * 30 * 4];
    for (i, symbol) in [
        [
            "00110", "01110", "10110", "10110", "11111", "00110", "00110",
        ],
        [
            "01110", "10001", "10001", "01110", "10001", "10001", "01110",
        ],
        [
            "01000", "00100", "00010", "00001", "00010", "00100", "01000",
        ],
        [
            "00100", "00100", "00100", "11111", "00100", "00100", "00100",
        ],
    ]
    .iter()
    .enumerate()
    {
        for (y, row) in symbol.iter().enumerate() {
            for (x, v) in row.bytes().enumerate() {
                if v == b'1' {
                    for dy in 0..2 {
                        for dx in 0..2 {
                            let p = ((7 + 2 * y + dy) * 96 + 7 + i * 24 + x * 2 + dx) * 4;
                            data[p..p + 3].fill(0);
                        }
                    }
                }
            }
        }
        let mut rects = Vec::new();
        let left = i as i32 * 24;
        refine(
            &data,
            96,
            RECT {
                left,
                top: 0,
                right: left + 24,
                bottom: 30,
            },
            None,
            &mut rects,
        );
        assert_eq!(rects.len(), usize::from(i < 2), "glyph {i}");
    }
}

#[test]
fn stem_needs_a_flag_not_just_a_vertical_bar() {
    for bg in [0u8, 255] {
        let mut data = vec![bg; 80 * 32 * 4];
        for y in 7..23 {
            for offset in [20, 50] {
                let flag = if offset == 20 {
                    match y {
                        8 => 1,
                        9 => 3,
                        10 => 2,
                        11 => 1,
                        _ => 0,
                    }
                } else {
                    0
                };
                for x in offset - flag..offset + 2 {
                    let p = (y * 80 + x) * 4;
                    data[p..p + 3].fill(255 - bg);
                }
            }
        }
        let mut out = vec![RECT {
            left: 1,
            right: 9,
            top: 6,
            bottom: 24,
        }];
        recover_stems(&data, 80, &mut out);
        assert_eq!(out.len(), 2);
        assert!(out[1].left <= 17 && out[1].right >= 22);
    }
}

#[test]
fn edge_fragments_need_a_cluster_and_slash_must_not_be_a_cross() {
    for bg in [0u8, 255] {
        let mut data = vec![bg; 128 * 64 * 4];
        let mut ink =
            |x: usize, y: usize| data[(y * 128 + x) * 4..(y * 128 + x) * 4 + 3].fill(255 - bg);
        for i in 0..3 {
            for x in 0..4 {
                for y in 0..3 {
                    ink(8 + i * 9 + x, y);
                    ink(8 + i * 9 + x, 63 - y);
                    ink(94 + x, y);
                }
            }
        }
        for y in 0..18 {
            ink(55 - y / 3, 16 + y);
            ink(85 - y / 3, 16 + y);
            ink(80 + y / 3, 16 + y);
        }
        let mut out = vec![];
        recover_edges(&data, 128, &mut out);
        recover_stems(&data, 128, &mut out);
        let hit = |x, y| {
            out.iter()
                .any(|r| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
        };
        assert!(hit(14, 0) && hit(14, 63) && hit(52, 25));
        assert!(!hit(95, 1) && !hit(83, 25));
    }
}
