use windows::Win32::Foundation::RECT;

// The network is trained on synthetic screen glyphs and UI symbols.
// Normalize to the same binary 12x12 grid and aspect feature as training.
pub(crate) fn glyph_logit(w: usize, h: usize, ink: impl Fn(usize, usize) -> bool) -> f32 {
    let bytes: &[u8; 68612] = include_bytes!("../../assets/glyph.bin");
    let mut input = [0.; 145];
    for i in 0..144 {
        input[i] = u8::from(ink(
            (2 * (i % 12) + 1) * w / 24,
            (2 * (i / 12) + 1) * h / 24,
        )) as f32;
    }
    input[144] = w as f32 / h as f32;
    predict(bytes, &input)
}

pub(super) fn patch_logit(input: &[f32; 257]) -> f32 {
    let bytes: &[u8; 111620] = include_bytes!("../../assets/patch.bin");
    predict(bytes, input)
}

fn predict(bytes: &[u8], input: &[f32]) -> f32 {
    let mut weights = bytes
        .chunks_exact(4)
        .map(|v| f32::from_le_bytes(v.try_into().unwrap()));
    let mut dense = |src: &[f32], dst: &mut [f32]| {
        for v in dst.iter_mut() {
            *v = src.iter().map(|x| x * weights.next().unwrap()).sum();
        }
        for v in dst.iter_mut() {
            *v += weights.next().unwrap();
        }
    };
    let mut a = [0.; 96];
    dense(input, &mut a);
    let mut b = [0.; 32];
    dense(&a.map(|x| x.max(0.)), &mut b);
    let mut score = [0.];
    dense(&b.map(|x| x.max(0.)), &mut score);
    score[0]
}

pub(super) fn isolated_glyphs(data: &[u8], stride: usize, out: &mut Vec<RECT>) {
    let height = data.len() / 4 / stride;
    if stride < 10 || height < 10 {
        return;
    }
    // Limit work on photos; only follow small high-contrast components.
    let luma: Vec<u8> = data.chunks_exact(4).map(|p| p[1]).collect();
    let mut seen = vec![false; luma.len()];
    let mut stack = Vec::with_capacity(1024);
    let mut budget = 2048;
    for y in 2..height - 2 {
        for x in 2..stride - 2 {
            let p = y * stride + x;
            if seen[p]
                || luma[p].abs_diff(luma[p - 1]) < 10
                || luma[p].abs_diff(luma[p - stride]) < 10
            {
                continue;
            }
            let bright = luma[p] >= 128;
            if (luma[p - 1] >= 128) == bright || (luma[p - stride] >= 128) == bright {
                continue;
            }
            stack.clear();
            stack.push(p);
            seen[p] = true;
            let (mut l, mut t, mut r, mut b) = (x, y, x, y);
            let mut count = 0;
            while let Some(i) = stack.pop() {
                let (u, v) = (i % stride, i / stride);
                l = l.min(u);
                r = r.max(u);
                t = t.min(v);
                b = b.max(v);
                count += 1;
                if l < 2 || t < 2 || r + 2 >= stride || b + 2 >= height || r - l > 42 || b - t > 35
                {
                    break;
                }
                for j in [
                    i - 1,
                    i + 1,
                    i - stride,
                    i + stride,
                    i - stride - 1,
                    i - stride + 1,
                    i + stride - 1,
                    i + stride + 1,
                ] {
                    if !seen[j] && (luma[j] >= 128) == bright {
                        stack.push(j);
                        seen[j] = true;
                    }
                }
            }
            let (w, h) = (r - l + 1, b - t + 1);
            if l < 2
                || t < 2
                || r + 2 >= stride
                || b + 2 >= height
                || !(8..=34).contains(&h)
                || w * 3 < h
                || w * 2 > h * 3
                || count * 5 < w * h
                || count * 4 > w * h * 3
            {
                continue;
            }
            let (cx, cy) = (((l + r) / 2) as i32, ((t + b) / 2) as i32);
            if budget == 0 {
                return;
            }
            budget -= 1;
            if out
                .iter()
                .any(|q| q.left <= cx && cx < q.right && q.top <= cy && cy < q.bottom)
            {
                continue;
            }
            // A dense underline can be part of an icon. Leave space above
            // the body for detached tones and vowel marks.
            let underline = (l..=r)
                .filter(|&i| (luma[(b + 2) * stride + i] >= 128) == bright)
                .count();
            if (w * 10 >= h * 9 && h >= 18) || underline * 3 >= w {
                continue;
            }

            // Colored icons have a consistent tint. ClearType fringes on
            // opposite sides of neutral strokes tend to cancel.
            let mut rgb = [0usize; 3];
            for row in t..=b {
                for p in data[(row * stride + l) * 4..(row * stride + r + 1) * 4].chunks_exact(4) {
                    for c in 0..3 {
                        rgb[c] += p[c] as usize;
                    }
                }
            }
            if rgb.iter().max().unwrap() - rgb.iter().min().unwrap() > w * h * 32 {
                continue;
            }
            let score = glyph_logit(w, h, |u, v| {
                (luma[(v + t) * stride + u + l] >= 128) == bright
            });
            // Glyph VI logits use a lower cutoff after the color and shape checks.
            if score > 0.8 {
                out.push(word_envelope(&luma, stride, l, t, r, b, bright));
            }
        }
    }
}

// Starting from an accepted component, find thin adjoining stems in its
// body band, then include accents above and dots below the reconstructed word.
// Input bounds are inclusive. Output uses half-open screen coordinates.
fn word_envelope(
    luma: &[u8],
    stride: usize,
    l: usize,
    t: usize,
    r: usize,
    b: usize,
    bright: bool,
) -> RECT {
    let height = luma.len() / stride;
    let h = b - t + 1;
    let gap = (h / 4).clamp(2, 4);
    let ink = |x, y| {
        if bright {
            luma[y * stride + x] >= 100
        } else {
            luma[y * stride + x] <= 155
        }
    };
    let col = |x| (t..=b).any(|y| ink(x, y));
    let mut left = l;
    let mut right = r;
    for x in (l.saturating_sub(h * 2)..l).rev() {
        if left - x > gap + 1 {
            break;
        }
        if col(x) {
            left = x;
        }
    }
    for x in r + 1..(r + h * 2 + 1).min(stride) {
        if x - right > gap + 1 {
            break;
        }
        if col(x) {
            right = x;
        }
    }
    // Don't cut a long run in the middle or extend into a solid panel.
    if left > 0 && col(left - 1) {
        left = l;
    }
    if right + 1 < stride && col(right + 1) {
        right = r;
    }
    let mut top = t;
    let mut bottom = b;
    let row = |y| (left..=right).any(|x| ink(x, y));
    for y in (t.saturating_sub((h * 2 / 3).min(9))..t).rev() {
        if top - y > 3 {
            break;
        }
        if row(y) {
            top = y;
        }
    }
    for y in b + 1..(b + h / 2 + 1).min(height) {
        if y - bottom > 3 {
            break;
        }
        if row(y) {
            bottom = y;
        }
    }
    RECT {
        left: left.saturating_sub(1) as i32,
        right: (right + 2).min(stride) as i32,
        top: top.saturating_sub(1) as i32,
        bottom: (bottom + 2).min(height) as i32,
    }
}
#[test]
fn flat_frames_and_borders_cannot_generate_isolated_letters() {
    for (w, h) in [(5, 5), (64, 32), (10, 10)] {
        let mut data = vec![0; w * h * 4];
        for p in 0..w * h {
            if p % w == 0 || p % w == w - 1 || p / w == 0 || p / w == h - 1 {
                data[4 * p..4 * p + 3].fill(255);
            }
        }
        let mut out = Vec::new();
        isolated_glyphs(&data, w, &mut out);
        assert!(out.is_empty());
    }
}

#[test]
fn extend_keeps_detached_marks_and_adjacent_stems_but_stops_before_next_word() {
    for bg in [0u8, 255] {
        let mut luma = vec![bg; 64 * 40];
        for (l, t, r, b) in [
            (19, 14, 28, 26),
            (14, 11, 16, 26),
            (21, 8, 25, 12),
            (23, 28, 26, 30),
            (35, 14, 41, 26),
        ] {
            for y in t..b {
                luma[y * 64 + l..y * 64 + r].fill(255 - bg);
            }
        }
        let r = word_envelope(&luma, 64, 19, 14, 27, 25, bg == 0);
        assert!(r.left <= 14 && r.right >= 28 && r.top <= 8 && r.bottom >= 30);
        assert!(r.right <= 35);
    }
}
