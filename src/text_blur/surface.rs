//! Find light lettering on solid, chromatic controls. A foreground column
//! needs matching background above and below: a rounded edge is not ink.
use super::RECT;

pub(crate) enum Surface {
    Plain,
    Graphic,
    Label(RECT),
}

pub(crate) fn surface(data: &[u8], area: RECT, x: i32, y: i32, radius: i32) -> Surface {
    let stride = (area.right - area.left) as usize;
    let rgb = |u: i32, v: i32| {
        let i = ((v - area.top) as usize * stride + (u - area.left) as usize) * 4;
        [data[i], data[i + 1], data[i + 2]]
    };
    let chroma = |p: [u8; 3]| p[0].max(p[1]).max(p[2]) - p[0].min(p[1]).min(p[2]);
    let mut hist = [0u16; 512];
    let (mut total, mut colored, mut peak, mut bg) = (0, 0, 0, [0; 3]);
    let probe = radius.clamp(9, 18);
    for v in ((y - probe).max(area.top)..(y + probe + 1).min(area.bottom)).step_by(2) {
        for u in ((x - probe).max(area.left)..(x + probe + 1).min(area.right)).step_by(2) {
            let p = rgb(u, v);
            total += 1;
            if chroma(p) < 105 {
                continue;
            }
            colored += 1;
            let bin =
                ((p[0] as usize >> 5) * 64) + ((p[1] as usize >> 5) * 8) + (p[2] as usize >> 5);
            hist[bin] += 1;
            if hist[bin] > peak {
                peak = hist[bin];
                bg = p;
            }
        }
    }
    if colored * 10 <= total {
        return Surface::Plain;
    }
    if (peak as i32) * 3 < total || (peak as i32) * 3 < colored * 2 {
        return Surface::Graphic;
    }
    let same = |p: [u8; 3]| (0..3).all(|i| bg[i].abs_diff(p[i]) < 32);
    let mut cols = Vec::new();
    let top = (y - 32).max(area.top);
    let bottom = (y + 33).min(area.bottom);
    for u in (x - 96).max(area.left)..(x + 97).min(area.right) {
        let mut start = None;
        let mut ink = None;
        let mut span = None;
        for v in top..bottom {
            let p = rgb(u, v);
            if same(p) {
                if let (Some(t), Some(_)) = (start, ink) {
                    if t <= y + probe && v >= y - probe {
                        let (a, _) = span.unwrap_or((t, v));
                        span = Some((a, v));
                    }
                }
                start = Some(v + 1);
                ink = None;
            } else if p.iter().all(|&c| c > 160) {
                ink = Some(v);
            }
        }
        if let Some((t, b)) = span {
            cols.push((u, t, b));
        }
    }
    // Group narrow strokes into separate words, never a whole button.
    for word in cols.chunk_by(|a, b| b.0 - a.0 <= 5) {
        let l = word[0].0;
        let r = word.last().unwrap().0 + 1;
        if x < l - 2 || x >= r + 2 {
            continue;
        }
        let t = word.iter().map(|c| c.1).min().unwrap();
        let b = word.iter().map(|c| c.2).max().unwrap();
        let h = b - t;
        if !(7..=42).contains(&h) || y < t - 2 || y >= b + 2 {
            continue;
        }
        // An isolated 8 has one connected stem group but two closed counters.
        // Check the individual rows, not just total hollow area as for zero.
        let w = r - l;
        if h >= 12 && w * 2 >= h && w * 5 <= h * 4 && word.len() == w as usize {
            let white = |u, v| rgb(u, v).iter().all(|&c| c > 160);
            let mid = l + w / 2;
            let mut gaps = [0, 0];
            let mut count = 0;
            let mut inside = false;
            for v in t..b {
                let closed = same(rgb(mid, v))
                    && (l..mid).any(|u| white(u, v))
                    && (mid + 1..r).any(|u| white(u, v));
                if closed {
                    if !inside {
                        count += 1;
                    }
                    if count > 2 {
                        break;
                    }
                    gaps[count - 1] += 1;
                }
                inside = closed;
            }
            if count == 2
                && gaps.iter().all(|&n| n >= 2)
                && [t, t + h / 2, b - 1].iter().all(|&v| white(mid, v))
            {
                return Surface::Label(RECT {
                    left: (l - 1).max(area.left),
                    top: t,
                    right: (r + 1).min(area.right),
                    bottom: b,
                });
            }
        }
        if w * 2 < 3 * h {
            continue;
        }
        let stems = word
            .chunk_by(|a, b| b.0 == a.0 + 1)
            .filter(|run| run.iter().any(|c| (c.2 - c.1) * 2 >= h))
            .count();
        if stems < 2 {
            continue;
        }
        return Surface::Label(RECT {
            left: (l - 1).max(area.left),
            top: t,
            right: (r + 1).min(area.right),
            bottom: b,
        });
    }
    Surface::Graphic
}

// A detector can return just the date at the end of a button. Probe
// the original surface independently, not only completely rejected quads.
pub(super) fn recover_buttons(data: &[u8], width: u32, height: u32, boxes: &mut Vec<RECT>) {
    let (w, h) = (width as i32, height as i32);
    if w < 48 || h < 24 {
        return;
    }
    let area = RECT {
        left: 0,
        top: 0,
        right: w,
        bottom: h,
    };
    let rgb = |x: i32, y: i32| {
        let i = (y as usize * width as usize + x as usize) * 4;
        [data[i], data[i + 1], data[i + 2]]
    };
    let mut budget = 128;
    for y in (7..h - 7).step_by(2) {
        for x in (20..w - 20).step_by(3) {
            let p = rgb(x, y);
            if p[0] < 190 || p[1] < 190 || p[2] < 190 {
                continue;
            }
            let bg = rgb(x, y - 6);
            let low = *bg.iter().min().unwrap();
            if low > 105 || bg.iter().max().unwrap() - low < 125 {
                continue;
            }
            let same = |u, v| rgb(u, v).iter().zip(bg).all(|(a, b)| a.abs_diff(b) < 20);
            // The page below a button is also bright. Do not spend the
            // probe budget on its entire lower edge.
            if !same(x, y - 3)
                || !(8..=38).step_by(3).any(|dy| y + dy < h && same(x, y + dy))
                || !(-18..=18).step_by(3).all(|dx| same(x + dx, y - 6))
            {
                continue;
            }
            if budget == 0 {
                return;
            }
            budget -= 1;
            let r = match surface(data, area, x, y + 5, 14) {
                Surface::Label(r) => r,
                _ => {
                    // A single digit has no second stem group. Require a
                    // closed vertical counter, not a chevron or round icon.
                    let Some(r) =
                        upright_zero(x, y, w, h, same, |u, v| rgb(u, v).iter().all(|&c| c > 175))
                    else {
                        continue;
                    };
                    r
                }
            };
            let (rw, rh) = (r.right - r.left, r.bottom - r.top);
            if !(10..=36).contains(&rh)
                || rw > rh * 8
                || r.top < 4
                || r.bottom + 4 >= h
                || !(r.left..r.right).all(|u| same(u, r.top - 4) && same(u, r.bottom + 3))
            {
                continue;
            }
            if boxes.iter().any(|q| {
                q.left <= r.left + 2
                    && q.right >= r.right - 2
                    && q.top <= r.top
                    && q.bottom >= r.bottom
            }) {
                continue;
            }
            boxes.push(r);
        }
    }
}

fn upright_zero(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    same: impl Fn(i32, i32) -> bool,
    white: impl Fn(i32, i32) -> bool,
) -> Option<RECT> {
    let mut left = x;
    let mut right = x + 1;
    let mut bottom = y;
    let mut hollow = 0;
    for v in y..(y + 33).min(h) {
        let mut cols = (x - 12..=x + 12).filter(|&u| white(u, v));
        let Some(l) = cols.next() else { break };
        let r = cols.last().unwrap_or(l);
        left = left.min(l);
        right = right.max(r + 1);
        bottom = v + 1;
        if r - l >= 5 && same((l + r) / 2, v) {
            hollow += 1;
        }
    }
    let (iw, ih) = (right - left, bottom - y);
    if ih < 12
        || iw * 2 < ih
        || iw * 5 > ih * 4
        || hollow * 2 < ih
        || left < 4
        || right + 4 >= w
        || !white((left + right) / 2, y)
        || !white((left + right) / 2, bottom - 1)
        || !(y..bottom).all(|v| same(left - 3, v) && same(right + 2, v))
    {
        return None;
    }
    Some(RECT {
        left: left - 1,
        right: right + 1,
        top: y - 1,
        bottom: bottom + 1,
    })
}
