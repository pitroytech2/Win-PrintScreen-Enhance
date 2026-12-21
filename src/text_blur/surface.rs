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
        if !(7..=42).contains(&h) || (r - l) * 2 < 3 * h || y < t - 2 || y >= b + 2 {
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
