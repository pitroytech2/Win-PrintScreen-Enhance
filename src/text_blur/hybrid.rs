//! Local second pass for small UI labels. Keep screen coordinates throughout.
use super::*;
use rusto_core::engine::TextRecognizer;

struct Patch {
    ink: RECT,
    bg: u8,
    peak: u8,
    logit: f32,
    grip: bool,
}

fn gray(data: &[u8], stride: usize, x: i32, y: i32) -> u8 {
    let i = (y as usize * stride + x as usize) * 4;
    ((data[i] as u16 + 2 * data[i + 1] as u16 + data[i + 2] as u16) / 4) as u8
}

// Measure local contrast rather than thresholding at 128. Extend vertically
// to include detached tone marks, but stop at the first unrelated row.
fn inspect(data: &[u8], stride: usize, rect: RECT) -> Option<Patch> {
    let height = (data.len() / 4 / stride) as i32;
    if rect.left < 0 || rect.top < 0 || rect.right > stride as i32 || rect.bottom > height {
        return None;
    }
    let w = rect.right - rect.left;
    let h = rect.bottom - rect.top;
    if !(4..=100).contains(&w) || !(6..=54).contains(&h) || w > h * 4 + 6 {
        return None;
    }
    let left = (rect.left - 1).max(0);
    let right = (rect.right + 1).min(stride as i32);
    let mut border = Vec::with_capacity((2 * h) as usize);
    for y in rect.top..rect.bottom {
        border.extend([
            gray(data, stride, left, y),
            gray(data, stride, right - 1, y),
        ]);
    }
    border.sort_unstable();
    let bg = border[border.len() / 2];
    if border.iter().filter(|b| b.abs_diff(bg) > 30).count() * 5 > border.len() {
        return None;
    }
    let diff = |x, y| gray(data, stride, x, y).abs_diff(bg);
    let mut peak = 0;
    for y in rect.top..rect.bottom {
        for x in left..right {
            peak = peak.max(diff(x, y));
        }
    }
    if peak < 48 {
        return None;
    }
    let on = |x, y| diff(x, y) >= peak / 3;
    let mut ink = RECT {
        left: right,
        top: rect.bottom,
        right: left,
        bottom: rect.top,
    };
    let mut rows = 0;
    let mut last = false;
    let mut colored = 0;
    let mut count = 0;
    for y in rect.top..rect.bottom {
        let mut row = false;
        for x in left..right {
            if on(x, y) {
                row = true;
                let i = (y as usize * stride + x as usize) * 4;
                colored += i32::from(data[i].abs_diff(data[i + 2]) > 100);
                count += 1;
                ink.left = ink.left.min(x);
                ink.right = ink.right.max(x + 1);
                ink.top = ink.top.min(y);
                ink.bottom = ink.bottom.max(y + 1);
            }
        }
        rows += i32::from(row && !last);
        last = row;
    }
    let (iw, ih) = (ink.right - ink.left, ink.bottom - ink.top);
    if iw < 2 || ih < 5 || colored * 2 > count {
        return None;
    }
    let col = |x| (ink.top..ink.bottom).any(|y| on(x, y));
    let grip = rows == 3
        && iw < ih
        && !(ink.left..ink.right).all(col)
        && (ink.top..ink.bottom).all(|y| on(ink.left + iw / 4, y) == on(ink.right - 1 - iw / 4, y));
    let mut input = [0.; 257];
    for (i, v) in input[..256].iter_mut().enumerate() {
        let x = ink.left + (2 * (i as i32 % 16) + 1) * iw / 32;
        let y = ink.top + (2 * (i as i32 / 16) + 1) * ih / 32;
        *v = diff(x, y) as f32 / peak as f32;
    }
    input[256] = iw as f32 / ih as f32;
    let logit = glyph::patch_logit(&input);
    let row = |y| (ink.left..ink.right).any(|x| on(x, y));
    for sign in [-1, 1] {
        let edge = if sign < 0 { ink.top } else { ink.bottom - 1 };
        let mut found = false;
        for dist in 1..=(ih / 2).clamp(3, 8) {
            let y = edge + sign * dist;
            if y < 0 || y >= height {
                break;
            }
            if row(y) {
                if dist > 3 && !found {
                    break;
                }
                found = true;
                ink.top = ink.top.min(y);
                ink.bottom = ink.bottom.max(y + 1);
            } else if found {
                break;
            }
        }
    }
    Some(Patch {
        ink,
        bg,
        peak,
        logit,
        grip,
    })
}

fn padded(r: RECT, w: i32, h: i32) -> RECT {
    RECT {
        left: (r.left - 2).max(0),
        right: (r.right + 2).min(w),
        top: (r.top - 2).max(0),
        bottom: (r.bottom + 2).min(h),
    }
}

fn covers(out: &[RECT], r: RECT) -> bool {
    let (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
    out.iter()
        .any(|a| a.left <= x && x < a.right && a.top <= y && y < a.bottom)
}

fn near_text(original: &[RECT], r: &RECT) -> bool {
    let mid = (r.top + r.bottom) / 2;
    original.iter().any(|q| {
        q.top < mid
            && mid < q.bottom
            && ((q.right - r.left).abs() <= 5 || (q.left - r.right).abs() <= 5)
            && q.right - q.left > 8
    })
}

pub(super) fn validate(data: &[u8], stride: usize, boxes: &mut Vec<RECT>) {
    // Do not veto punctuation, short words joined to a line, or clipped labels.
    let original = boxes.clone();
    boxes.retain_mut(|r| {
        let Some(p) = inspect(data, stride, *r) else {
            return true;
        };
        let w = p.ink.right - p.ink.left;
        let h = p.ink.bottom - p.ink.top;
        if p.grip && w < h {
            return false;
        }
        if p.logit < -6.
            && w <= 2 * h + 4
            && r.top > 0
            && r.bottom < (data.len() / 4 / stride) as i32
        {
            if !near_text(&original, r) {
                return false;
            }
        }
        if p.logit > 0.0 && p.ink.bottom - p.ink.top <= r.bottom - r.top + 4 {
            r.top = r.top.min(p.ink.top);
            r.bottom = r.bottom.max(p.ink.bottom);
        }
        true
    });
}

// Small gaps between aligned text boxes may hold an undetected word.
// Probe a bounded strip only; never fill a gap without recognizing ink.
fn gaps(boxes: &[RECT], rejected: &mut Vec<RECT>) {
    let mut row = boxes.to_vec();
    row.sort_unstable_by_key(|r| r.left);
    for (i, a) in row.iter().enumerate() {
        let h = a.bottom - a.top;
        if !(9..=48).contains(&h) {
            continue;
        }
        let start = row.partition_point(|q| q.left < a.right);
        for b in row[start.max(i + 1)..].iter().take(16) {
            let gap = b.left - a.right;
            if gap > 80 {
                break;
            }
            if (a.top + a.bottom - b.top - b.bottom).abs() > h / 2
                || (h - (b.bottom - b.top)).abs() > h / 2
            {
                continue;
            }
            if gap >= 5 && gap <= h * 5 / 2 {
                rejected.push(RECT {
                    left: a.right,
                    right: b.left,
                    top: a.top.min(b.top),
                    bottom: a.bottom.max(b.bottom),
                });
            }
            break;
        }
    }
}

pub(super) fn refine_boxes(
    data: &[u8],
    stride: usize,
    boxes: &mut Vec<RECT>,
    mut rejected: Vec<RECT>,
) {
    let height = (data.len() / 4 / stride) as i32;
    let mut pending = vec![];
    // Give bounded interior holes priority over unrelated rejected boxes.
    let mut candidates = Vec::new();
    gaps(boxes, &mut candidates);
    let gap_count = candidates.len();
    candidates.append(&mut rejected);
    for (index, r) in candidates.into_iter().enumerate() {
        if pending.len() >= 48 {
            break;
        }
        if covers(boxes, r) {
            continue;
        }
        let Some(p) = inspect(data, stride, r) else {
            continue;
        };
        if p.grip || covers(boxes, p.ink) {
            continue;
        }
        let w = p.ink.right - p.ink.left;
        let h = p.ink.bottom - p.ink.top;
        if p.logit < 0. && !(w * 2 >= 3 * h && w < 4 * h) {
            continue;
        }
        let in_line = index < gap_count
            && p.logit > 4.
            && w < h * 3
            && h * 3 >= (r.bottom - r.top)
            && h <= r.bottom - r.top
            && (w < h || w * 4 > 5 * h);
        if (in_line || p.logit > 8. && w < h) && h >= 7 && h <= 32 {
            boxes.push(padded(p.ink, stride as i32, height));
        } else {
            pending.push(p);
        }
    }
    if !pending.is_empty() {
        let _ = verify(data, stride, height, boxes, &pending);
    }
}

fn verify(
    data: &[u8],
    stride: usize,
    height: i32,
    boxes: &mut Vec<RECT>,
    pending: &[Patch],
) -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let mut cfg = InitializeConfig::default();
    vi_config(&mut cfg, dir.path())?;
    let mut reader = TextRecognizer::new(cfg.rec)?;
    let mut inputs = Vec::new();
    for p in pending {
        let r = p.ink;
        let (w, h) = ((r.right - r.left + 4) as u32, (r.bottom - r.top + 4) as u32);
        let mut rgb = vec![255; (w * h * 3) as usize];
        for y in r.top..r.bottom {
            for x in r.left..r.right {
                let i = (((y - r.top + 2) as u32 * w + (x - r.left + 2) as u32) * 3) as usize;
                let diff = gray(data, stride, x, y).abs_diff(p.bg);
                rgb[i..i + 3].fill(255 - (255 * diff.min(p.peak) as u16 / p.peak as u16) as u8);
            }
        }
        inputs.push(Mat::from_rgb_stride(w, h, w as usize * 3, &rgb)?);
    }
    // A second, high-contrast rendering for small, ambiguous labels.
    // Keep the original as well: hard thresholding can lose tone marks.
    let mut candidates: Vec<_> = pending.iter().collect();
    for p in pending {
        if p.ink.bottom - p.ink.top > 18 || p.logit < 0. {
            continue;
        }
        let r = p.ink;
        let w = (r.right - r.left + 4) as usize * 2;
        let h = (r.bottom - r.top + 4) as usize * 2;
        let mut rgb = vec![255; w * h * 3];
        for y in 4..h - 4 {
            for x in 4..w - 4 {
                let diff = gray(
                    data,
                    stride,
                    r.left + (x / 2) as i32 - 2,
                    r.top + (y / 2) as i32 - 2,
                )
                .abs_diff(p.bg);
                if diff >= p.peak / 2 {
                    rgb[(y * w + x) * 3..(y * w + x + 1) * 3].fill(0);
                }
            }
        }
        inputs.push(Mat::from_rgb_stride(w as u32, h as u32, w * 3, &rgb)?);
        candidates.push(p);
    }
    let rec = reader.run(&inputs, false)?;
    for ((p, text), score) in candidates.into_iter().zip(rec.txts).zip(rec.scores) {
        let t = text.trim();
        if (p.logit >= 0. || (score > 0.95 && t.chars().count() >= 3))
            && score >= 0.83
            && !t.is_empty()
            && t.chars().all(char::is_alphanumeric)
            && (t.chars().any(|c| !c.is_ascii() || c.is_ascii_digit()) || t.len() >= 2)
            && !covers(boxes, p.ink)
        {
            boxes.push(padded(p.ink, stride as i32, height));
        }
    }
    Ok(())
}
// Use topology on compact candidates, not absolute UI positions.
// The scanner has three equal upright bars above a split bracket;
// a volume control has a mirror-symmetric horn and shorter sound waves.
fn control_outline(w: i32, h: i32, on: impl Fn(i32, i32) -> bool) -> bool {
    if !(16..=64).contains(&w) || !(12..=56).contains(&h) || w < h || w > 2 * h {
        return false;
    }
    let rows: Vec<_> = (0..h)
        .map(|y| (0..w).filter(|&x| on(x, y)).collect::<Vec<_>>())
        .collect();
    let runs = |row: &[i32]| row.chunk_by(|a, b| *b == *a + 1).count();
    if rows[0].len() * 3 <= w as usize
        && runs(&rows[0]) == 3
        && rows[..(h / 3) as usize].iter().all(|r| r == &rows[0])
        && rows[(h / 2) as usize..]
            .iter()
            .any(|r| runs(r) == 2 && r.last().unwrap() - r[0] > w * 2 / 3)
    {
        return true;
    }
    let Some(top) = rows.iter().position(|r| !r.is_empty()) else {
        return false;
    };
    let last = rows.iter().rposition(|r| !r.is_empty()).unwrap();
    let height = last - top + 1;
    if height < 9 {
        return false;
    }
    let cols: Vec<_> = (0..w)
        .map(|x| (top..=last).filter(|&y| on(x, y as i32)).count())
        .collect();
    // Dashed selection frame: a hollow centre, three disconnected
    // strokes along each side and both horizontal rails. A corner may
    // carry a plus sign above the top rail.
    if height >= 14 && (w - h).abs() <= 5 {
        let rail = |row: &Vec<i32>| runs(row) >= 3 && row.last().unwrap() - row[0] >= w / 2;
        let sides = (0..w)
            .filter(|&x| {
                let mut n = 0;
                for y in top..=last {
                    if on(x, y as i32) && (y == top || !on(x, y as i32 - 1)) {
                        n += 1;
                    }
                }
                n >= 3
            })
            .collect::<Vec<_>>();
        if sides.first().is_some_and(|&x| x < w / 3)
            && sides.last().is_some_and(|&x| x >= 2 * w / 3)
            && rows[top..top + height / 3].iter().any(rail)
            && rows[last - height / 3..=last].iter().any(rail)
            && rows[top + height / 3..=last - height / 3]
                .iter()
                .flatten()
                .all(|&x| x < w / 3 || x >= 2 * w / 3)
        {
            return true;
        }
    }
    // Five equally spaced vertical bars of a voice-input waveform.
    if height >= 12 && (w - h).abs() <= 4 {
        let bars: Vec<_> = cols.split(|&n| n == 0).filter(|b| !b.is_empty()).collect();
        if let [a, b, c, d, e] = bars.as_slice() {
            let peak = |bar: &[usize]| *bar.iter().max().unwrap();
            if bars.iter().all(|bar| bar.len() * 5 <= height)
                && peak(a).max(peak(e)) * 3 <= height
                && peak(b).abs_diff(peak(d)) <= 2
                && peak(b) * 3 >= height
                && peak(b) * 4 <= height * 3
                && peak(c) == height
            {
                return true;
            }
        }
    }
    let stem = cols.iter().position(|&n| n == height);
    if let Some(x) = stem {
        if x > cols.len() / 2
            && x * 4 < cols.len() * 3
            && rows[(top + last) / 2]
                .last()
                .is_some_and(|&u| u as usize > x + 3)
            && cols[x + 1..].contains(&0)
            && rows[top].len() * 3 < w as usize
        {
            let total: usize = rows.iter().map(Vec::len).sum();
            let mirror: usize = (top..=last)
                .map(|y| {
                    rows[y]
                        .iter()
                        .filter(|&&x| on(x, (top + last - y) as i32))
                        .count()
                })
                .sum();
            if mirror * 10 > total * 9 {
                return true;
            }
        }
    }
    // A freehand zigzag has two upper peaks, one lower turn and
    // an open tail at the left. Avoid rejecting closed letter pairs.
    let left = cols.iter().position(|&n| n != 0).unwrap();
    let right = cols.iter().rposition(|&n| n != 0).unwrap();
    let peak = &rows[top + height / 5];
    let bottom = &rows[last];
    right - left >= height * 3 / 2
        && cols[left..=right].iter().all(|&n| n > 0 && n < height)
        && runs(peak) == 2
        && runs(bottom) == 1
        && bottom[0] as usize > left + (right - left) / 2
        && runs(&rows[(top + last) / 2]) == 3
        && rows[last - 2]
            .first()
            .is_some_and(|&x| x as usize <= left + 1)
        && peak.first().is_some_and(|&x| x as usize > left + 1)
}

// UI symbols often pass both the detector and the isolated glyph fallback.
// Inspect only the proposed mask; never infer a control from screen position.
pub(super) fn exclude_controls(data: &[u8], stride: usize, boxes: &mut Vec<RECT>) {
    filter_controls(data, stride, boxes, false);
}

pub(super) fn filter_controls(
    data: &[u8],
    stride: usize,
    boxes: &mut Vec<RECT>,
    compact_only: bool,
) {
    filter_candidates(data, stride, boxes, compact_only, 0);
}

// Use the whole row as context when judging new glyphs, without reclassifying
// the words that have already passed the recognizer and control filter.
pub(super) fn filter_extra(data: &[u8], stride: usize, boxes: &mut Vec<RECT>, trusted: usize) {
    filter_candidates(data, stride, boxes, false, trusted);
}

fn filter_candidates(
    data: &[u8],
    stride: usize,
    boxes: &mut Vec<RECT>,
    compact_only: bool,
    mut trusted: usize,
) {
    let original = boxes.clone();
    boxes.retain(|r| {
        if trusted > 0 {
            trusted -= 1;
            return true;
        }
        if r.left < 0
            || r.top < 0
            || r.right > stride as i32
            || r.bottom > (data.len() / 4 / stride) as i32
        {
            return false;
        }
        let w = r.right - r.left;
        let h = r.bottom - r.top;
        // Keep broad spans confirmed by a recognizer: touching letters
        // can look like a continuous freehand line.
        if compact_only
            && w * 2 > 3 * h
            && !(h >= 26 && w <= 2 * h)
            && !(h >= 44 && w >= 3 * h && w <= 1200)
        {
            return true;
        }
        if w <= 2 && h > 12 {
            return false;
        }
        if h < 6 || w < 6 || h > 110 || w > 1200 {
            return true;
        }
        let px = |x, y| gray(data, stride, r.left + x, r.top + y);
        let bg = px(0, h / 2);
        let on = |x, y| px(x, y).abs_diff(bg) > 75;
        if control_outline(w, h, on) {
            return false;
        }
        if h >= 44 && w >= h * 3 && (0..w).filter(|&x| on(x, h / 2)).count() as i32 * 2 < w {
            // Widely separated hollow controls sometimes share a single
            // detector box. Require broad blank margins on both sides too.
            let filled = |x| (0..h).any(|y| on(x, y));
            if !(0..h / 3).any(|x| filled(x) || filled(w - 1 - x)) {
                let occupied: Vec<_> = (0..w).filter(|&x| filled(x)).collect();
                let groups: Vec<_> = occupied.chunk_by(|a, b| *b - *a < h / 2).collect();
                if groups.len() >= 3
                    && groups
                        .iter()
                        .all(|g| g.len() as i32 >= h / 3 && g.len() as i32 <= h)
                {
                    return false;
                }
            }
            // A toolbar's upper/lower frame can join a row of separate icons.
            if [0, 1, h - 2, h - 1]
                .into_iter()
                .any(|y| (0..w).filter(|&x| on(x, y)).count() as i32 * 10 > w * 9)
            {
                return false;
            }
        }
        if w >= 16 && (w - h).abs() <= 3 {
            // Uniform circular perimeter plus a filled/checkered center.
            let radius = (w.min(h) - 2) as f32 / 2.;
            let ring = (0..24)
                .filter(|i| {
                    let angle = *i as f32 * std::f32::consts::PI / 12.;
                    let (dy, dx) = angle.sin_cos();
                    [radius - 0.5, radius - 1.5].into_iter().any(|rad| {
                        let x = ((w - 1) as f32 / 2. + dx * rad).round() as i32;
                        let y = ((h - 1) as f32 / 2. + dy * rad).round() as i32;
                        on(x, y)
                    })
                })
                .count();
            if ring >= 22 && (0..w / 2).any(|u| on(w / 4 + u, h / 2)) {
                return false;
            }
        }
        // A horizontal arrow has a full-width shaft but few other pixels.
        if w >= h && w <= h * 3 && h <= 28 {
            let mut count = 0;
            let mut longest = 0;
            let mut diagonal = true;
            for y in 0..h {
                let mut span = 0;
                for x in 0..w {
                    if on(x, y) {
                        span += 1;
                        count += 1;
                        longest = longest.max(span);
                        if (x - y).abs() > 3 && (w - 1 - x - y).abs() > 3 {
                            diagonal = false
                        }
                    } else {
                        span = 0
                    }
                }
            }
            if (longest * 3 >= w * 2 && count * 3 <= w * 7 && h <= w * 2 / 3)
                || (diagonal && (w - h).abs() <= 1 && count > 2 * w && count < w * 5 && w <= 20)
            {
                return false;
            }
        }
        // A hollow horizontal oval is an icon, not a narrow zero. Only
        // reject isolated, closed outlines with no internal strokes.
        if (12..=32).contains(&w) && w >= h && w <= h + 4 && !near_text(&original, r) {
            if let Some(p) = inspect(data, stride, *r) {
                let a = p.ink;
                let (iw, ih) = (a.right - a.left, a.bottom - a.top);
                if iw > ih && iw <= ih + 3 && ih >= 8 {
                    let mark = |x, y| gray(data, stride, x, y).abs_diff(p.bg) > p.peak / 3;
                    let hollow = (a.top + ih / 3..a.bottom - ih / 3).all(|y| {
                        (a.left..a.left + iw / 3).any(|x| mark(x, y))
                            && (a.right - iw / 3..a.right).any(|x| mark(x, y))
                            && !(a.left + iw / 3..a.right - iw / 3).any(|x| mark(x, y))
                    });
                    if hollow
                        && [a.top, a.bottom - 1].iter().all(|&y| {
                            let n = (a.left..a.right).filter(|&x| mark(x, y)).count() as i32;
                            n >= 2 && n * 3 <= iw * 2 && mark(a.left + iw / 2, y)
                        })
                    {
                        return false;
                    }
                }
            }
        }
        // Large tinted arcs around a control, or a color swatch followed by
        // a menu chevron. A text label in one color is not an outline.
        if h >= 26 && w >= 26 && w <= 2 * h && bg > 210 {
            let mut upper = false;
            let mut lower = false;
            let mut band = 0;
            let mut inner = 0;
            let mut tint = [0i32; 3];
            for y in 0..h {
                for x in 0..w {
                    let i = ((r.top + y) as usize * stride + (r.left + x) as usize) * 4;
                    let color = &data[i..i + 3];
                    if color.iter().max().unwrap() - color.iter().min().unwrap() > 135 {
                        for j in 0..3 {
                            tint[j] += color[j] as i32;
                        }
                        if y < h / 5 || y >= h - h / 5 || x < w / 5 || x >= w - w / 5 {
                            upper |= y < h / 2;
                            lower |= y >= h / 2;
                            band += 1
                        } else {
                            inner += 1
                        }
                    }
                }
            }
            if upper
                && lower
                && band >= h * 2
                && band * 2 > inner * 3
                && tint.iter().max().unwrap() - tint.iter().min().unwrap() > (band + inner) * 95
            {
                return false;
            }
        }
        if compact_only && w * 2 > 3 * h {
            return true;
        }
        if w >= h && w <= 2 * h && h >= 10 {
            let runs = (0..w)
                .filter(|&x| (0..h).any(|y| on(x, y)) && (x == 0 || !(0..h).any(|y| on(x - 1, y))))
                .count();
            // Continuous freehand curves have neither separate characters
            // nor tall stems. Measure the actual ink, not detector padding.
            if runs == 1 && w >= 20 && bg > 190 && w >= h && !near_text(&original, r) {
                let tallest = (0..w)
                    .map(|x| (0..h).filter(|&y| on(x, y)).count())
                    .max()
                    .unwrap_or(0);
                let rows = (0..h).filter(|&y| (0..w).any(|x| on(x, y))).count();
                if rows >= 16 && tallest * 2 < rows {
                    return false;
                }
            }
            if runs == 1
                && inspect(data, stride, *r).is_some_and(|p| p.logit < -6.)
                && !near_text(&original, r)
            {
                return false;
            }
        }
        if h >= 42 && bg > 200 {
            // Separate large, widely spaced tool glyphs from a text line.
            let empty = (0..w).filter(|&x| !(0..h).any(|y| on(x, y))).count() as i32;
            if empty * 2 > w && w >= h {
                return false;
            }
        }
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn probe_only_close_aligned_gaps() {
        let rect = |left, top| RECT {
            left,
            top,
            right: left + 20,
            bottom: top + 16,
        };
        let mut candidates = Vec::new();
        gaps(
            &[rect(0, 0), rect(22, 20), rect(32, 0), rect(96, 0)],
            &mut candidates,
        );
        assert_eq!(candidates.len(), 1);
        let gap = candidates[0];
        assert_eq!((gap.left, gap.top, gap.right, gap.bottom), (20, 0, 32, 16));
        assert!(inspect(&[255; 40 * 20 * 4], 40, gap).is_none());
    }
}

// Separate selection geometry from block rendering. Keep detached tone marks
// in the same column projection as their bases and split only at whitespace.
pub(super) fn split_words(data: &[u8], stride: usize, boxes: &mut Vec<RECT>) {
    let mut words = Vec::with_capacity(boxes.len());
    for r in boxes.drain(..) {
        let h = r.bottom - r.top;
        if !(10..=80).contains(&h) || r.right - r.left < h * 2 {
            words.push(r);
            continue;
        }
        let mut runs = Vec::new();
        let mut start = None;
        for x in r.left..=r.right {
            let ink = x < r.right && {
                let (mut low, mut high) = (255, 0);
                // Ignore adjacent line pixels at the top/bottom only
                // for gap detection. The output retains the full height.
                let pad = if h >= 25 { h / 7 } else { 0 };
                for y in r.top + pad..r.bottom - pad {
                    let v = gray(data, stride, x, y);
                    low = low.min(v);
                    high = high.max(v);
                }
                high - low > 42
            };
            if ink {
                start.get_or_insert(x);
            } else if let Some(l) = start.take() {
                runs.push((l, x));
            }
        }
        let mut spaces: Vec<_> = runs.windows(2).map(|p| p[1].0 - p[0].1).collect();
        spaces.sort_unstable();
        let pitch = spaces.get(spaces.len() / 3).copied().unwrap_or(1);
        let threshold = (h / 6).clamp(3, 9).max((pitch + 2).min(5));
        let mut left = r.left;
        if let Some(&(first, _)) = runs.first() {
            if first - left > h / 2
                && (r.left..first).all(|x| {
                    let mut lo = 255;
                    let mut hi = 0;
                    for y in r.top..r.bottom {
                        let c = gray(data, stride, x, y);
                        lo = lo.min(c);
                        hi = hi.max(c);
                    }
                    hi - lo <= 42
                })
            {
                left = first - 2;
            }
        }
        for pair in runs.windows(2) {
            let (end, next) = (pair[0].1, pair[1].0);
            if next - end >= threshold && end - left >= h / 2 && r.right - next >= h / 2 {
                // Share the whitespace at its midpoint: keep complete coverage
                // during a full sweep without overlapping adjacent hit targets.
                let cut = (end + next) / 2;
                words.push(RECT {
                    left,
                    right: cut,
                    ..r
                });
                left = cut;
            }
        }
        words.push(RECT { left, ..r });
    }
    *boxes = words;
}

#[cfg(test)]
#[test]
fn split_close_words_without_detaching_accents() {
    let mut image = vec![0; 80 * 24 * 4];
    for x in [4, 12, 20, 32, 40, 48, 56] {
        for y in (8..21).chain(3..5) {
            image[(y * 80 + x) * 4..(y * 80 + x + 6) * 4].fill(230);
        }
    }
    let mut words = vec![RECT {
        left: 2,
        top: 1,
        right: 65,
        bottom: 23,
    }];
    split_words(&image, 80, &mut words);
    assert_eq!(words.len(), 2);
    assert!(words[0].right == 29 && words[1].left == 29 && words.iter().all(|r| r.top < 3));
}

#[test]
fn v4_split_even_with_adjacent_row_noise() {
    let mut pixels = vec![0; 96 * 36 * 4];
    for x in (4..43).chain(51..90) {
        for y in 9..31 {
            pixels[(96 * y + x) * 4..(96 * y + x + 1) * 4].fill(255);
        }
    }
    for x in 40..53 {
        pixels[x * 4..x * 4 + 4].fill(255);
    }
    let mut boxes = vec![RECT {
        left: 0,
        top: 0,
        right: 96,
        bottom: 36,
    }];
    split_words(&pixels, 96, &mut boxes);
    assert_eq!(boxes.len(), 2);
}

#[test]
#[ignore = "SS_V4_POINTS local icon crops"]
fn v4_protect_icons() {
    for (path, (x, y)) in std::env::var("SS_V4_POINTS").unwrap().split(';').zip([
        (231, 733),
        (46, 63),
        (392, 459),
        (31, 26),
    ]) {
        let mut dec = png::Decoder::new(std::fs::File::open(path).unwrap());
        dec.set_transformations(png::Transformations::EXPAND);
        let mut reader = dec.read_info().unwrap();
        let mut buf = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).unwrap();
        let pixels: Vec<_> = buf[..info.buffer_size()]
            .chunks_exact(info.color_type.samples())
            .flat_map(|p| [p[2], p[1], p[0], 255])
            .collect();
        let boxes = recognize(OcrEngine::Auto, &pixels, info.width, info.height).unwrap();
        assert!(
            !boxes
                .iter()
                .any(|r| r.left <= x && x < r.right && r.top <= y && y < r.bottom),
            "icon {x} {y}"
        );
    }
}

// Examine the nearest unclaimed island on each side of a text anchor.
// Never propagate from a recovered label or join it to the original word.
pub(super) fn recover_row_labels(data: &[u8], stride: usize, boxes: &mut Vec<RECT>) {
    let height = (data.len() / 4 / stride) as i32;
    let width = stride as i32;
    let initial = boxes.len();
    for i in 0..initial.min(2048) {
        let a = boxes[i];
        let h = a.bottom - a.top;
        if !(10..=36).contains(&h) || a.right - a.left < 7 {
            continue;
        }
        let cy = (a.top + a.bottom) / 2;
        let top = (a.top - (h / 2).min(6)).max(0);
        let bottom = (a.bottom + (h / 2).min(6)).min(height);
        for step in [-1, 1] {
            let Some((p, first)) = row_candidate(data, stride, boxes, a, step, top, bottom) else {
                continue;
            };
            let bg = p.bg;
            let px = |x, y| gray(data, stride, x, y);
            let r = p.ink;
            let (iw, ih) = (r.right - r.left, r.bottom - r.top);
            if p.grip
                || p.peak < 90
                || ih < 7
                || ih * 2 < h
                || ih * 4 > h * 5 + 4
                || (r.top + r.bottom - 2 * cy).abs() > h / 2
                || r.top <= top
                || r.bottom >= bottom
                || boxes.iter().any(|b| {
                    b.left < r.right && r.left < b.right && b.top < r.bottom && r.top < b.bottom
                })
            {
                continue;
            }
            let peers = boxes[..initial]
                .iter()
                .filter(|b| {
                    (b.top + b.bottom - 2 * cy).abs() <= h / 2
                        && (b.bottom - b.top - h).abs() <= h / 3
                        && (b.left - a.left).abs() <= h * 18
                        && b.right - b.left >= 6
                })
                .take(3)
                .count();
            if first > h && peers < 3 {
                continue;
            }
            let on = |x, y| px(x, y).abs_diff(bg) as i32 * 2 >= p.peak as i32;
            let runs = |y| {
                (r.left..r.right)
                    .filter(|&x| on(x, y) && (x == r.left || !on(x - 1, y)))
                    .count()
            };
            let stems = (r.top..r.bottom).filter(|&y| runs(y) >= 3).count() as i32;
            let tall = (r.left..r.right)
                .any(|x| (r.top..r.bottom).filter(|&y| on(x, y)).count() as i32 * 2 >= ih);
            // A detached accent may leave only two branched scan lines
            // in a tiny word. Do not relax this for connected toolbar icons.
            let accent = (r.top + 1..r.top + ih / 2)
                .any(|y| runs(y) == 0 && (r.top..y).any(|v| runs(v) > 0));
            let multi = (stems * 3 >= ih || (accent && stems >= 2 && p.logit > 8. && peers >= 3))
                && iw >= ih
                && (tall || p.logit > 6.);
            // A narrow pair can share one continuous column band (e.g. tỷ).
            // Only trust it immediately beside a line of established words.
            let pair = iw < ih
                && iw * 3 >= ih * 2
                && peers >= 3
                && first * 2 <= h
                && p.logit >= 10.
                && tall
                && stems * 5 >= ih;
            let narrow = iw < ih
                && p.logit > 2.
                && peers >= 3
                && (r.top..r.bottom).filter(|&y| runs(y) == 2).count() as i32 * 2 >= ih;
            let plausible =
                p.logit >= -5. || (iw * 2 >= ih * 3 && (r.top..r.bottom).any(|y| runs(y) >= 4));
            // For a row of narrow individual entries, ask the solo model about
            // thin digits. A separator or caret alone is not enough evidence.
            let digit = iw * 5 <= ih * 4
                && peers >= 3
                && boxes[..initial]
                    .iter()
                    .filter(|b| {
                        b.right - b.left < b.bottom - b.top
                            && (b.top + b.bottom - 2 * cy).abs() <= h / 3
                            && (b.left - a.left).abs() <= h * 18
                    })
                    .take(3)
                    .count()
                    == 3
                && !solo::find(
                    data,
                    RECT {
                        left: 0,
                        top: 0,
                        right: width,
                        bottom: height,
                    },
                    padded(r, width, height),
                )
                .is_empty();
            if (multi && plausible) || narrow || digit || pair {
                boxes.push(padded(r, width, height));
            }
        }
        // A two-word suffix may sit below a taller row. Require fresh
        // independent glyph evidence at each step, never merge the gap.
        let mut prev = a;
        for _ in 0..2 {
            let Some(r) = compact_tail(data, stride, boxes, prev) else {
                break;
            };
            if boxes.iter().any(|b| {
                b.left < r.right && b.right > r.left && b.top < r.bottom && b.bottom > r.top
            }) {
                break;
            }
            prev = padded(r, width, height);
            boxes.push(prev);
        }
    }
}

// Stop at the first change of surface, an existing mask or a full word gap.
// Require blank columns at the far end; a clipped control is not a label.
fn row_candidate(
    data: &[u8],
    stride: usize,
    boxes: &[RECT],
    a: RECT,
    step: i32,
    top: i32,
    bottom: i32,
) -> Option<(Patch, i32)> {
    let width = stride as i32;
    let cy = (a.top + a.bottom) / 2;
    let h = a.bottom - a.top;
    let edge = if step < 0 { a.left } else { a.right - 1 };
    let px = |x, y| gray(data, stride, x, y);
    let bg = px(edge, top);
    let mut first = 0;
    let mut last = 0;
    let mut blank = 0;
    let mut complete = false;
    for distance in 1..=10 * h {
        let x = edge + step * distance;
        if !(1..width - 1).contains(&x)
            || px(x, top).abs_diff(bg) > 18
            || px(x, bottom - 1).abs_diff(bg) > 18
        {
            break;
        }
        if (top..bottom).any(|y| px(x, y).abs_diff(bg) > 48) {
            if first == 0 {
                if distance > h * 7
                    || boxes
                        .iter()
                        .any(|b| b.left <= x && x < b.right && b.top <= cy && cy < b.bottom)
                {
                    break;
                }
                first = distance;
            }
            last = distance;
            blank = 0;
        } else {
            blank += 1;
            if first != 0 && blank >= (h / 6).clamp(3, 5) {
                complete = true;
                break;
            }
        }
    }
    if !complete || last - first < 1 || last - first > 3 * h {
        return None;
    }
    let x1 = edge + step * first;
    let x2 = edge + step * last;
    let rect = RECT {
        left: x1.min(x2) - 1,
        right: x1.max(x2) + 2,
        top,
        bottom,
    };
    if covers(boxes, rect) {
        return None;
    }
    let p = inspect(data, stride, rect)?;

    if p.bg.abs_diff(bg) > 18 {
        return None;
    }
    Some((p, first))
}
// A tightly spaced row above can contaminate the wide search strip.
// Retry only a close neighbour on a flat surface at the baseline.
fn compact_tail(data: &[u8], stride: usize, boxes: &[RECT], a: RECT) -> Option<RECT> {
    let h = a.bottom - a.top;
    if !(12..=28).contains(&h) {
        return None;
    }
    let bottom = (a.bottom + 5).min((data.len() / 4 / stride) as i32);
    let (p, dist) = row_candidate(data, stride, boxes, a, 1, (a.top - 3).max(0), bottom)?;
    let r = p.ink;
    if dist > h / 2
        || p.logit < 7.
        || r.top <= a.top - 3
        || r.bottom >= bottom
        || p.grip
        || p.peak < 85
        || (r.bottom - a.bottom).abs() > 4
        || r.right - r.left < h / 2
        || r.bottom - r.top < h / 2
    {
        return None;
    }
    let on = |x, y| gray(data, stride, x, y).abs_diff(p.bg) as i32 * 2 >= p.peak as i32;
    let strokes = (r.top..r.bottom)
        .filter(|&y| {
            (r.left..r.right)
                .filter(|&x| on(x, y) && (x == r.left || !on(x - 1, y)))
                .count()
                >= 3
        })
        .count() as i32;
    if strokes * 3 < r.bottom - r.top
        || !(r.left..r.right).any(|x| {
            (r.top..r.bottom).filter(|&y| on(x, y)).count() as i32 * 3 >= (r.bottom - r.top) * 2
        })
    {
        return None;
    }
    Some(r)
}

#[test]
fn neighbours_require_text_not_an_empty_gap_or_control() {
    let mut data = vec![255u8; 120 * 48 * 4];
    let a = RECT {
        left: 4,
        top: 6,
        right: 40,
        bottom: 42,
    };
    let b = RECT {
        left: 80,
        right: 116,
        ..a
    };
    for shape in 0..4 {
        for y in 0..48i32 {
            for x in 0..120i32 {
                let dx = x - 60;
                let dy = y - 24;
                let ink = match shape {
                    1 => (95..=150).contains(&(dx * dx + dy * dy)),
                    2 => dx.abs() <= 10 && (dy - dx.abs() + 5).abs() <= 2,
                    3 => dx.abs() <= 14 && dy.abs() <= 14 && dy % 5 < 2,
                    _ => false,
                };
                let i = ((y * 120 + x) * 4) as usize;
                data[i..i + 3].copy_from_slice(if ink && shape == 3 {
                    &[20, 20, 215]
                } else if ink {
                    &[15; 3]
                } else {
                    &[255; 3]
                });
            }
        }
        let mut boxes = vec![a, b];
        recover_neighbours(&data, 120, &mut boxes);
        assert_eq!(boxes, vec![a, b]);
    }
}

// Try a short omission between two existing words before the first sweep.
// Never use a rescued word as an anchor or paint the entire gap.
pub(super) fn recover_neighbours(data: &[u8], stride: usize, boxes: &mut Vec<RECT>) {
    if boxes.len() < 2 {
        return;
    }
    let mut windows = Vec::new();
    gaps(boxes, &mut windows);
    let height = (data.len() / 4 / stride) as i32;
    let mut added = Vec::new();
    for gap in windows
        .into_iter()
        .filter(|g| g.right - g.left >= 9)
        .take(256)
    {
        let h = gap.bottom - gap.top;
        if gap.right - gap.left > 2 * h || covers(boxes, gap) {
            continue;
        }
        let Some(p) = inspect(data, stride, gap) else {
            continue;
        };
        let r = p.ink;
        let (iw, ih) = (r.right - r.left, r.bottom - r.top);
        if p.grip
            || p.logit < 7.0
            || p.peak < 80
            || ih < 8
            || ih * 2 < h
            || ih > h + 2
            || iw * 2 < ih
            || iw > ih * 2
            || (r.top + r.bottom - gap.top - gap.bottom).abs() > h / 3
            || r.left < gap.left + 2
            || r.right > gap.right - 2
            || (r.left - gap.left).max(gap.right - r.right) > h / 2
        {
            continue;
        }
        let mark = |x, y| gray(data, stride, x, y).abs_diff(p.bg) as i32 * 2 >= p.peak as i32;
        // Require separate stems in the same scanline. Exclude rings,
        // arrows, separators and multicolour graphics on either theme.
        let mut branches = 0;
        let mut tinted = 0;
        let mut ink = 0;
        for y in r.top..r.bottom {
            let mut runs = 0;
            for x in r.left..r.right {
                if !mark(x, y) {
                    continue;
                }
                runs += i32::from(x == r.left || !mark(x - 1, y));
                let i = (y as usize * stride + x as usize) * 4;
                let c = &data[i..i + 3];
                tinted += i32::from(c.iter().max().unwrap() - c.iter().min().unwrap() > 95);
                ink += 1;
            }
            branches += i32::from(runs >= 3);
        }
        if branches * 5 < ih || tinted * 5 > ink {
            continue;
        }
        let candidate = padded(r, stride as i32, height);
        if !boxes.iter().chain(&added).any(|b| {
            b.left < candidate.right
                && b.right > candidate.left
                && b.top < candidate.bottom
                && b.bottom > candidate.top
        }) {
            added.push(candidate);
        }
    }
    exclude_controls(data, stride, &mut added);
    boxes.extend(added);
}
