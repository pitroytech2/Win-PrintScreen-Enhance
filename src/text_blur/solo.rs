//! Bounded retry for a user-drawn box with no OCR hit or adjoining mask.
//! Works on a frozen BGRA crop, not the desktop or the already blurred buffer.
use windows::Win32::Foundation::RECT;

// Index zero denotes non-text. Letter classes fold case and tone marks;
// only the bounds, not a transcription, are returned to the overlay.
const CLASSES: &[u8; 54] = br" 0123456789abcdefghijklmnopqrstuvwxyz@#$%&?!/\*()[]{}=";

fn classify(input: &[f32; 257]) -> Option<u8> {
    let bytes: &[u8; 179160] = include_bytes!("../../assets/solo.bin");
    let mut weights = bytes
        .chunks_exact(4)
        .map(|p| f32::from_le_bytes(p.try_into().unwrap()));
    let mut layer = |src: &[f32], dst: &mut [f32]| {
        for v in dst.iter_mut() {
            *v = src.iter().map(|x| x * weights.next().unwrap()).sum();
        }
        for v in dst {
            *v += weights.next().unwrap();
        }
    };
    let mut a = [0.; 128];
    layer(input, &mut a);
    let mut b = [0.; 64];
    layer(&a.map(|x| x.max(0.)), &mut b);
    let mut logits = [0.; 54];
    layer(&b.map(|x| x.max(0.)), &mut logits);
    let (id, &best) = logits
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))?;
    // Reject uncertain text vs. icon decisions, even if several letters tie.
    let label = CLASSES[id];
    let margin = if label.is_ascii_digit() { 1.0 } else { 6.0 };
    (id != 0 && best - logits[0] >= margin).then_some(label)
}

pub(crate) fn find(data: &[u8], area: RECT, s: RECT) -> Vec<RECT> {
    let (w, h) = (s.right - s.left, s.bottom - s.top);
    let stride = (area.right - area.left) as usize;
    if !(5..=144).contains(&w)
        || !(8..=80).contains(&h)
        || s.left < area.left
        || s.top < area.top
        || s.right > area.right
        || s.bottom > area.bottom
        || data.len() != stride * (area.bottom - area.top) as usize * 4
    {
        return vec![];
    }
    let px = |x: i32, y: i32| {
        let i = ((y - area.top) as usize * stride + (x - area.left) as usize) * 4;
        &data[i..i + 3]
    };
    let gray = |x, y| {
        let p = px(x, y);
        ((p[0] as u16 + 2 * p[1] as u16 + p[2] as u16) / 4) as u8
    };
    let mut border = Vec::with_capacity((2 * (w + h)) as usize);
    for x in s.left..s.right {
        border.extend([gray(x, s.top), gray(x, s.bottom - 1)]);
    }
    for y in s.top..s.bottom {
        border.extend([gray(s.left, y), gray(s.right - 1, y)]);
    }
    border.sort_unstable();
    let bg = border[border.len() / 2];
    if border.iter().filter(|v| v.abs_diff(bg) > 26).count() * 5 > border.len() {
        return vec![];
    }
    let contrast = |x, y| gray(x, y).abs_diff(bg);
    let peaks: Vec<_> = (s.left..s.right)
        .map(|x| (s.top..s.bottom).map(|y| contrast(x, y)).max().unwrap())
        .collect();
    // Split brackets of a scan icon can individually resemble letters.
    // Test their symmetry before classifying separate columns.
    let Some(first) = peaks.iter().position(|v| *v >= 36) else {
        return vec![];
    };
    let last = peaks.iter().rposition(|v| *v >= 36).unwrap();
    let mid = (first + last) / 2;
    if last - first >= 12 && peaks[mid] < 36 {
        let mut ink = 0;
        let mut mismatch = 0;
        for u in first..mid {
            for v in s.top..s.bottom {
                let a = contrast(s.left + u as i32, v) >= 70;
                let b = contrast(s.left + (first + last - u) as i32, v) >= 70;
                ink += i32::from(a || b);
                mismatch += i32::from(a != b);
            }
        }
        if ink >= 16 && mismatch * 8 < ink {
            return vec![];
        }
    }
    let mut out = vec![];
    let mut x = 0usize;
    let mut attempts = 0;
    while x < peaks.len() {
        if peaks[x] < 36 {
            x += 1;
            continue;
        }
        let start = x;
        while x < peaks.len() && peaks[x] >= 36 {
            x += 1;
        }
        let peak = *peaks[start..x].iter().max().unwrap();
        if peak < 48 {
            continue;
        }
        let on = |u, v| contrast(u, v) >= peak / 2;
        let (mut l, mut r, mut t, mut b) = (s.right, s.left, s.bottom, s.top);
        let mut count = 0;
        let mut colored = 0;
        let mut rgb = [0i32; 3];
        for u in s.left + start as i32..s.left + x as i32 {
            for v in s.top..s.bottom {
                if !on(u, v) {
                    continue;
                }
                l = l.min(u);
                r = r.max(u + 1);
                t = t.min(v);
                b = b.max(v + 1);
                count += 1;
                let p = px(u, v);
                if p[0].max(p[1]).max(p[2]) - p[0].min(p[1]).min(p[2]) > 120 {
                    colored += 1;
                }
                for c in 0..3 {
                    rgb[c] += px(u, v)[c] as i32;
                }
            }
        }
        let (gw, gh) = (r - l, b - t);
        if colored * 2 > count
            || !(6..=52).contains(&gh)
            || gw < 2
            || gw > gh * 2
            || count * 10 < gw * gh
            || count * 5 > gw * gh * 4
            || rgb.iter().max().unwrap() - rgb.iter().min().unwrap() > count * 42
        {
            continue;
        }
        attempts += 1;
        if attempts > 10 {
            return vec![];
        }
        let accepted = [50, 35, 65].into_iter().any(|level| {
            let mut input = [0.; 257];
            for i in 0..256i32 {
                let diff = contrast(
                    l + (2 * (i % 16) + 1) * gw / 32,
                    t + (2 * (i / 16) + 1) * gh / 32,
                );
                input[i as usize] =
                    u8::from(i32::from(diff) * 100 >= i32::from(peak) * level) as f32;
            }
            input[256] = gw as f32 / gh as f32;
            // Alternate thresholds rescue faint digits only. For letters
            // and punctuation, weaker silhouettes can turn arrows into brackets.
            classify(&input).is_some_and(|label| level == 50 || label.is_ascii_digit())
        });
        if accepted {
            out.push(RECT {
                left: (l - 2).max(s.left),
                right: (r + 2).min(s.right),
                top: (t - 2).max(s.top),
                bottom: (b + 2).min(s.bottom),
            });
        }
    }
    out
}

#[test]
#[ignore = "Run tools/solo_fixtures.py and set SS_SOLO_FIXTURES to its output"]
fn isolated_font_benchmark() {
    let data = std::fs::read(std::env::var_os("SS_SOLO_FIXTURES").unwrap()).unwrap();
    let rect = RECT {
        left: 0,
        top: 0,
        right: 48,
        bottom: 48,
    };
    let mut counts = [0; 5];
    let mut hits = [0; 5];
    let mut digits = [0; 10];
    let mut negatives = [0; 12];
    for sample in data.chunks_exact(2306) {
        let group = sample[0] as usize;
        let index = sample[1] as usize;
        let bgra: Vec<u8> = sample[2..].iter().flat_map(|&v| [v, v, v, 255]).collect();
        let boxes = find(&bgra, rect, rect);
        counts[group] += 1;
        let hit = if group == 4 {
            !boxes.is_empty()
        } else {
            sample[2..].iter().enumerate().all(|(i, v)| {
                v.abs_diff(sample[2]) < 64
                    || boxes.iter().any(|r| {
                        let x = (i % 48) as i32;
                        let y = (i / 48) as i32;
                        x >= r.left && x < r.right && y >= r.top && y < r.bottom
                    })
            })
        };
        if hit {
            hits[group] += 1;
            if group == 0 {
                digits[index] += 1;
            } else if group == 4 {
                negatives[index] += 1;
            }
        }
    }
    println!("solo {hits:?}/{counts:?} digits {digits:?}, icons {negatives:?}");
    assert!(counts.iter().all(|n| *n > 0));
    assert_eq!(digits[7], 18);
    assert_eq!(hits[4], 0, "icon classified as text");
}
