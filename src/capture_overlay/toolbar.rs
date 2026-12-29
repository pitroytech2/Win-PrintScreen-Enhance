use super::*;

pub(super) const BAR_HEIGHT: i32 = 34;
/// Tick plus "OK" on the button that copies the image and closes.
const OK_DIP: i32 = 62;
// Reserve space for both unblur buttons, so showing them never changes the scale.
const EDITOR_WIDTH: i32 = 26 + 21 * 36 + (OK_DIP - 34) + SNIP_DIP + 20 + 16 + 4 * 7;
pub(super) const SNIP_DIP: i32 = 120;
/// The Snipping Tool button and the gap before it. Toolbars centre without this part.
pub(super) const SNIP_TAIL_DIP: i32 = SNIP_DIP + 12;
pub(super) fn bar_scale(mon: RECT, scale: f32) -> f32 {
    scale.min(((mon.right - mon.left - 28) as f32 / EDITOR_WIDTH as f32).max(0.5))
}

pub(super) fn grip_color(light: bool, dragging: bool) -> Rgba {
    if dragging {
        if light {
            Rgba::rgba(70, 74, 82, 185)
        } else {
            Rgba::rgba(230, 232, 240, 185)
        }
    } else if light {
        Rgba::rgba(105, 110, 118, 115)
    } else {
        Rgba::rgba(210, 214, 224, 115)
    }
}

pub(super) fn panel(buf: &mut [u8], w: i32, h: i32, rect: RECT, s: f32, bg: Rgba, stroke: Rgba) {
    draw_soft_shadow(buf, w, h, rect, 8. * s, 7. * s, 2. * s, 36);
    fill_round_rect_aa(buf, w, h, rect, 8. * s, bg, Some((s, stroke)));
}

pub(super) const TIMER_GUIDE: usize = 807;
pub(super) fn opacity(ms: u64) -> f32 {
    let t = (ms.saturating_sub(5000) as f32 / 300.).min(1.);
    1. - t * t * (3. - 2. * t)
}

// The same image, blue ring and speech balloon on all three surfaces.
pub(super) fn edit_icon(buf: &mut [u8], w: i32, h: i32, r: RECT, s: f32, fg: Rgba, bg: Rgba) {
    let cx = (r.left + r.right) / 2;
    let cy = (r.top + r.bottom) / 2;
    let px = |n: f32| (n * s).round() as i32;
    let rect = |l: f32, t: f32, rr: f32, b: f32| RECT {
        left: cx + px(l),
        top: cy + px(t),
        right: cx + px(rr),
        bottom: cy + px(b),
    };
    let clear = Rgba::rgba(0, 0, 0, 0);
    fill_round_rect_aa(
        buf,
        w,
        h,
        rect(-8., -7., 8., 6.),
        2. * s,
        clear,
        Some((1.3 * s, fg)),
    );
    for (x, y, xx, yy) in [
        (-5., 3., -1., -1.),
        (-1., -1., 1., 1.),
        (1., 1., 3., -1.),
        (3., -1., 6., 2.),
    ] {
        for i in 0..=10 {
            let t = i as f32 / 10.;
            let x = x + (xx - x) * t;
            let y = y + (yy - y) * t;
            fill_round_rect_aa(
                buf,
                w,
                h,
                rect(x - 0.7, y - 0.7, x + 0.7, y + 0.7),
                s,
                fg,
                None,
            );
        }
    }
    fill_round_rect_aa(
        buf,
        w,
        h,
        rect(-11., 1., 0., 9.),
        2.6 * s,
        bg,
        Some((1.2 * s, fg)),
    );
    for x in [-8., -5.5, -3.] {
        fill_round_rect_aa(buf, w, h, rect(x - 0.65, 4., x + 0.65, 5.5), s, fg, None);
    }
    fill_round_rect_aa(buf, w, h, rect(-9., 8., -7., 10.), 0.6 * s, fg, None);
    fill_round_rect_aa(
        buf,
        w,
        h,
        rect(3., -11., 12., -2.),
        4.5 * s,
        bg,
        Some((
            1.9 * s,
            if fg.0 > 230 && bg.0 < 80 {
                fg
            } else {
                Rgba::rgb(0, 132, 245)
            },
        )),
    );
}

impl OverlaySession {
    pub(super) fn unified(&self) -> bool {
        !self.video_mode && self.post_theme == PostCaptureTheme::Win11Fluent
    }
    pub(super) fn restart_guide(&mut self) {
        self.guide_start = overlay_now_ms();
        unsafe {
            let _ = SetTimer(self.hwnd, TIMER_GUIDE, 5000, None);
        }
    }
    pub(super) fn guide_tick(&mut self) {
        let age = overlay_now_ms().saturating_sub(self.guide_start);
        unsafe {
            if opacity(age) == 0. {
                let _ = KillTimer(self.hwnd, TIMER_GUIDE);
            } else {
                let _ = SetTimer(self.hwnd, TIMER_GUIDE, 24, None);
            }
        }
        self.invalidate_full();
    }
    fn guide_text(&self) -> String {
        if !self.is_top_bar_visible() {
            if let Some(hint) = self.mark_guide() {
                return hint;
            }
        }
        self.fixed_guide_text().into()
    }
    fn fixed_guide_text(&self) -> &'static str {
        let vi = self.lang == UiLang::Vi;
        let tr = |a: &'static str, b: &'static str| if vi { a } else { b };
        if self.is_top_bar_visible() {
            if self.video_mode {
                return tr(
                    "Quay phim · Kéo chọn vùng quay",
                    "Record · Drag to select an area",
                );
            }
            if self.color_picker_active {
                return tr(
                    "Lấy màu · Nhấp để sao chép mã màu",
                    "Color picker · Click to copy the color",
                );
            }
            if self.instant_ocr_mode {
                return tr(
                    "OCR · Chọn vùng ảnh để làm mờ chữ",
                    "OCR · Select an area to blur text",
                );
            }
            if self.guide_edit && self.config.freeze_and_adjust {
                return tr(
                    "Ghi chú nhanh · Chọn vùng để ghi chú",
                    "Quick notes · Select an area to annotate",
                );
            }
            return match self.active_mode {
                SnipMode::Smart => tr(
                    "Chụp thông minh · Nhấp chọn cửa sổ hoặc kéo chọn vùng",
                    "Smart Select · Click a window or drag a region",
                ),
                SnipMode::Window => tr("Cửa sổ · Nhấp để chụp", "Window · Click to capture"),
                SnipMode::Rectangle => tr("Chữ nhật · Kéo chọn vùng", "Rectangle · Drag to select"),
                SnipMode::Freeform => tr(
                    "Tự do · Vẽ quanh vùng cần chụp",
                    "Freeform · Outline the capture area",
                ),
                SnipMode::FullScreen => tr("Toàn màn hình", "Full screen"),
            };
        }
        tr(
            "Ghi chú · Kéo để tạo bong bóng",
            "Note · Drag to add a speech bubble",
        )
    }
    pub(super) unsafe fn draw_context_guide(&mut self, dc: HDC) {
        self.guide_rect = RECT::default();
        let top = self.is_top_bar_visible();
        if self.mode_menu_open
            || (!top
                && (!self.unified()
                    || self.phase != OverlayPhase::AdjustingSelection
                        && self.phase != OverlayPhase::DraggingPostBar))
        {
            return;
        }
        if !top && self.notes_from_ocr && !self.config.ocr_hint {
            return;
        }
        let alpha = opacity(overlay_now_ms().saturating_sub(self.guide_start));
        if alpha <= 0. {
            return;
        }
        let (bar, s) = if top {
            (self.top_bar_rect, self.top_bar_scale)
        } else {
            (self.post_bar_rect, self.post_bar_scale)
        };
        let mon = self.active_mon_local;
        let height = (23. * s).round() as i32;
        let gap = (4. * s).round() as i32;
        // Clear the color row and stay centered on it, not on the wider main bar.
        let row = self.annot_subbar_rect;
        let has_row = !top && row.bottom > row.top;
        let (low, high, cx) = if has_row {
            let cx = (row.left + row.right) / 2;
            (bar.bottom.max(row.bottom), bar.top.min(row.top), cx)
        } else {
            (bar.bottom, bar.top, (bar.left + bar.right) / 2)
        };
        let half = (cx - bar.left).min(bar.right - cx);
        let y = if low + gap + height <= mon.bottom {
            low + gap
        } else {
            high - gap - height
        };
        let rect = RECT {
            left: cx - half,
            right: cx + half,
            top: y,
            bottom: y + height,
        };
        let label = self.guide_text();
        self.guide_rect = guide(
            dc,
            self.back_dib.as_mut_slice(),
            self.vw,
            self.vh,
            rect,
            s,
            &label,
            alpha,
        );
    }
}

// The hint is drawn only on the preview. Blend it back into the exact
// underlying pixels during the fade, independent of the screenshot theme.
pub(super) unsafe fn guide(
    dc: HDC,
    buf: &mut [u8],
    w: i32,
    h: i32,
    r: RECT,
    s: f32,
    text: &str,
    alpha: f32,
) -> RECT {
    if alpha <= 0. || r.right <= r.left || r.bottom <= r.top {
        return RECT::default();
    }
    let font = make_fluent_text_font((12.5 * s).round() as i32, FW_SEMIBOLD.0 as i32);
    let old = SelectObject(dc, font);
    let half = (measure_text_px(dc, text) + 6) / 2;
    let cx = (r.left + r.right) / 2;
    let rc = RECT {
        left: (cx - half).max(r.left),
        right: (cx + half).min(r.right),
        ..r
    };
    let clip = inflate_rect(rc, 3, w, h);
    let _ = windows::Win32::Graphics::Gdi::GdiFlush();
    let mut saved = Vec::new();
    for y in clip.top..clip.bottom {
        let off = y as usize * w as usize * 4;
        saved.extend_from_slice(&buf[off + clip.left as usize * 4..off + clip.right as usize * 4]);
    }
    let light = saved
        .chunks_exact(4)
        .step_by(5)
        .map(|p| p[1] as usize)
        .sum::<usize>()
        > saved.len() / 20 * 145;
    let (ink, edge) = if light {
        (Rgba::rgb(30, 34, 42), Rgba::rgb(245, 245, 245))
    } else {
        (Rgba::rgb(235, 237, 242), Rgba::rgb(26, 28, 33))
    };
    SetBkMode(dc, TRANSPARENT);
    let prev = SetTextColor(dc, edge.to_colorref());
    for (x, y) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
        draw_centered_glyph(
            dc,
            text,
            RECT {
                left: rc.left + x,
                top: rc.top + y,
                right: rc.right + x,
                bottom: rc.bottom + y,
            },
        );
    }
    SetTextColor(dc, ink.to_colorref());
    draw_centered_glyph(dc, text, rc);
    SetTextColor(dc, prev);
    SelectObject(dc, old);
    let _ = DeleteObject(font);
    let _ = windows::Win32::Graphics::Gdi::GdiFlush();
    let mut prior = saved.into_iter();
    for y in clip.top..clip.bottom {
        let off = y as usize * w as usize * 4;
        for p in &mut buf[off + clip.left as usize * 4..off + clip.right as usize * 4] {
            let base = prior.next().unwrap() as f32;
            *p = (base + (*p as f32 - base) * alpha * 0.89).round() as u8;
        }
    }
    rc
}

impl OverlaySession {
    pub(super) fn layout_editor(&mut self, sel: RECT, mon: RECT, g: OverlayUiGates) {
        use PostBarBtnId::*;
        let vi = self.lang == UiLang::Vi;
        let tip = |a: &str, b: &str| ControlGate::open(if vi { a } else { b });
        let shape =
            |sh| self.annot_tool == AnnotationTool::HighlightShape && self.highlight_shape == sh;
        let mark = |tool| {
            (
                Tool(tool),
                "",
                ControlGate::open(marks::mark_name(self.lang, tool)),
                self.annot_tool == tool,
            )
        };
        let (text_blurred, image_blurred) =
            self.review.as_ref().map_or((false, false), |r| r.blurred());
        let blur = BlurMode::ALL
            .into_iter()
            .filter(|mode| match mode {
                BlurMode::Unblur => text_blurred,
                BlurMode::ImageUnblur => image_blurred,
                _ => true,
            })
            .map(|mode| (Blur(mode), "", ControlGate::open(&mode.tip(self.lang)), false));
        let editor = [
            (
                ToggleEditor,
                "",
                tip("Thu gọn ghi chú nhanh", "Collapse quick notes"),
                true,
            ),
            (
                Shape(HighlightShape::RoundedRect),
                "",
                tip("Khoanh khung", "Rectangle"),
                shape(HighlightShape::RoundedRect),
            ),
            (
                Shape(HighlightShape::Ellipse),
                "",
                tip("Khoanh tròn", "Ellipse"),
                shape(HighlightShape::Ellipse),
            ),
            mark(AnnotationTool::Line),
            mark(AnnotationTool::Arrow),
            (
                Freehand,
                "",
                g.act_annotate_highlight,
                self.annot_tool == AnnotationTool::HighlightFreehand,
            ),
            mark(AnnotationTool::Marker),
            mark(AnnotationTool::Text),
            mark(AnnotationTool::Number),
            (
                ToggleToolThinking,
                "\u{E8BD}",
                g.act_annotate_thinking,
                self.annot_tool == AnnotationTool::ThinkingCloud,
            ),
            (UndoAnnotation, "\u{E7A7}", g.act_undo_annotation, false),
            (RedoAnnotation, "\u{E7A6}", g.act_redo_annotation, false),
            (CopyOnly, OK_GLYPH, g.act_copy_only, false),
            (SavePng, "\u{E74E}", g.act_save_png, false),
            (Reselect, "\u{E722}", g.act_reselect, false),
            (Cancel, "\u{E711}", g.act_cancel, false),
            (OpenSnipOcr, "\u{F406}", g.act_open_snip_ocr, false),
        ];
        let items: Vec<_> = blur.chain(editor).collect();
        let item_width = |id| match id {
            OpenSnipOcr => SNIP_DIP,
            CopyOnly => OK_DIP,
            _ => 34,
        };
        let spacing = |id| match id {
            ToggleEditor => 20, // 4 DIP padding on each side of a 12 DIP gap.
            OpenSnipOcr => 16,  // 4 DIP trailing padding and a 12 DIP gap.
            // A light line splits frames and strokes from the text tools.
            Tool(AnnotationTool::Text) | UndoAnnotation | CopyOnly | Cancel => 7,
            _ => 0,
        };
        let trailing = |id| if id == OpenSnipOcr { 0 } else { 2 };
        let total = 26
            + items
                .iter()
                .map(|(id, ..)| item_width(*id) + spacing(*id) + trailing(*id))
                .sum::<i32>();
        debug_assert!(total <= EDITOR_WIDTH);
        let s = bar_scale(mon, self.post_bar_scale);
        self.post_bar_scale = s;
        let sc = |v: i32| (v as f32 * s).round() as i32;
        let mut x = 26;
        let mut divs = [0; 5];
        let mut next_div = 0;
        for (id, glyph, gate, active) in items {
            if spacing(id) > 0 && id != OpenSnipOcr {
                divs[next_div] = sc(x + spacing(id) / 2);
                next_div += 1;
            }
            x += spacing(id);
            let pill = id == OpenSnipOcr;
            let w = item_width(id);
            let rect = RECT {
                left: sc(x),
                top: if pill { 0 } else { sc(3) },
                right: sc(x + w),
                bottom: if pill {
                    sc(BAR_HEIGHT)
                } else {
                    sc(BAR_HEIGHT) - sc(3)
                },
            };
            self.post_buttons.push(PostBarBtnBox {
                id,
                rect,
                gate,
                glyph,
                text: match id {
                    OpenSnipOcr => "Snipping Tool",
                    CopyOnly => Tr(self.lang).ov_btn_ok(),
                    _ => "",
                },
                visual: if pill {
                    PostBtnVisual::Win11AccentPill
                } else {
                    PostBtnVisual::Win11IconBtn
                },
                is_active_toggle: active,
            });
            x += w + trailing(id);
        }
        let (w, h) = (sc(x), sc(BAR_HEIGHT));
        let (l, t) = self.place_post_bar_near_selection(&sel, &mon, w, h, sc(10));
        self.post_bar_rect = RECT {
            left: l,
            right: l + w,
            top: t,
            bottom: t + h,
        };
        self.post_grip_rect = RECT {
            left: l + sc(4),
            right: l + sc(23),
            top: t + sc(3),
            bottom: t + sc(BAR_HEIGHT) - sc(3),
        };
        self.post_divider3_x = l + divs[0];
        self.post_group_divider_x = l + divs[1];
        self.post_divider_x = l + divs[2];
        self.post_divider2_x = l + divs[3];
        self.post_close_divider_x = l + divs[4];
        for b in &mut self.post_buttons {
            b.rect.left += l;
            b.rect.right += l;
            b.rect.top += t;
            b.rect.bottom += t;
        }
    }
}

pub(super) fn underline(buf: &mut [u8], w: i32, h: i32, r: RECT, s: f32, color: Rgba) {
    let x = (r.left + r.right) / 2;
    let a = (7. * s).round() as i32;
    fill_round_rect_aa(
        buf,
        w,
        h,
        RECT {
            left: x - a,
            right: x + a,
            top: r.bottom - (3. * s).round().max(2.) as i32 - 1,
            bottom: r.bottom - 1,
        },
        1.5 * s,
        color,
        None,
    );
}

/// Icon width beside a label.
pub(super) fn mode_icon_dip(mode: BlurMode) -> f32 {
    match mode {
        BlurMode::Auto => 26.,
        BlurMode::Unblur => 22.,
        _ => 18.,
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn mode_icon(
    dc: HDC,
    buf: &mut [u8],
    w: i32,
    h: i32,
    rect: RECT,
    s: f32,
    theme: &FluentTheme,
    mode: BlurMode,
) {
    let fg = theme.text_primary;
    match mode {
        BlurMode::Auto => {
            auto_mosaic(buf, w, h, rect, s, theme.is_light);
            symbol(dc, rect, s, 16., fg, "\u{EE6F}");
        }
        BlurMode::Manual => mosaic_icon(buf, w, h, rect, s, fg),
        BlurMode::Unblur => unblur_text_icon(dc, buf, w, h, rect, s, fg),
        BlurMode::Image => picture_icon(buf, w, h, rect, s, fg, false),
        BlurMode::ImageUnblur => picture_icon(buf, w, h, rect, s, fg, true),
    }
}

/// A square holding "OCR": the O and half of the C are blurred, the rest is sharp.
unsafe fn unblur_text_icon(dc: HDC, buf: &mut [u8], w: i32, h: i32, r: RECT, s: f32, fg: Rgba) {
    let side = (22. * s).round() as i32;
    let left = (r.left + r.right - side) / 2;
    let top = (r.top + r.bottom - side) / 2;
    let frame = RECT { left, top, right: left + side, bottom: top + side };
    let clear = Rgba::rgba(0, 0, 0, 0);
    fill_round_rect_aa(buf, w, h, frame, 4. * s, clear, Some((1.2 * s, fg)));

    let Ok(mut ink) = DibBuffer::new(dc, side, side) else { return };
    let mem = CreateCompatibleDC(dc);
    let bitmap = SelectObject(mem, ink.hbitmap);
    let font = make_fluent_text_font((7.8 * s).round() as i32, 700);
    let old = SelectObject(mem, font);
    SetBkMode(mem, TRANSPARENT);
    SetTextColor(mem, Rgba::rgb(255, 255, 255).to_colorref());
    draw_centered_glyph(mem, "OCR", RECT { left: 0, top: 0, right: side, bottom: side });
    let _ = windows::Win32::Graphics::Gdi::GdiFlush();
    let cover: Vec<f32> = ink
        .as_mut_slice()
        .chunks_exact(4)
        .map(|p| (p[0] as f32 + p[1] as f32 + p[2] as f32) / 765.)
        .collect();
    SelectObject(mem, old);
    SelectObject(mem, bitmap);
    let _ = DeleteObject(font);
    let _ = DeleteDC(mem);

    let at = |x: i32, y: i32| {
        let inside = (0..side).contains(&x) && (0..side).contains(&y);
        if inside { cover[(y * side + x) as usize] } else { 0. }
    };
    let reach = (1.1 * s).round().max(1.) as i32;
    for y in 0..side {
        for x in 0..side {
            let (px, py) = (left + x, top + y);
            if px < 0 || py < 0 || px >= w || py >= h {
                continue;
            }
            let a = if x * 2 < side {
                let near = (-reach..=reach).flat_map(|j| (-reach..=reach).map(move |i| (i, j)));
                near.map(|(i, j)| at(x + i, y + j)).sum::<f32>() / ((2 * reach + 1).pow(2) as f32)
            } else {
                at(x, y)
            };
            let i = ((py * w + px) * 4) as usize;
            for (c, tint) in [fg.2, fg.1, fg.0].into_iter().enumerate() {
                let base = buf[i + c] as f32;
                buf[i + c] = (base + (tint as f32 - base) * a.min(1.)).round() as u8;
            }
        }
    }
}

/// A picture frame filled with tiles; once `half` is set the right side is a clear picture.
fn picture_icon(buf: &mut [u8], w: i32, h: i32, r: RECT, s: f32, fg: Rgba, half: bool) {
    let cx = (r.left + r.right) as f32 / 2.;
    let cy = (r.top + r.bottom) as f32 / 2.;
    let area = |l: f32, t: f32, rr: f32, b: f32| RECT {
        left: (cx + l * s).round() as i32,
        top: (cy + t * s).round() as i32,
        right: (cx + rr * s).round() as i32,
        bottom: (cy + b * s).round() as i32,
    };
    let clear = Rgba::rgba(0, 0, 0, 0);
    fill_round_rect_aa(buf, w, h, area(-9., -7.5, 9., 7.5), 3. * s, clear, Some((1.3 * s, fg)));
    let shades = [230, 90, 170, 60, 70, 200, 80, 220, 180, 60, 240, 100];
    for (k, a) in shades.into_iter().enumerate() {
        let (col, row) = ((k % 4) as f32, (k / 4) as f32);
        if half && col >= 2. {
            continue;
        }
        let (x, y) = (-6. + col * 3., -4.5 + row * 3.);
        let tile = Rgba::rgba(fg.0, fg.1, fg.2, a);
        fill_round_rect_aa(buf, w, h, area(x, y, x + 3., y + 3.), 0., tile, None);
    }
    if half {
        fill_round_rect_aa(buf, w, h, area(3., -4.5, 6., -1.5), 1.5 * s, fg, None);
        // Mountain: solid columns under two slopes.
        let base = area(1., 0., 7., 4.8);
        for x in base.left..base.right {
            let t = (x - base.left) as f32 / (base.right - base.left).max(1) as f32;
            let rise = 1. - (t * 2. - 1.).abs();
            let column = RECT {
                left: x,
                right: x + 1,
                top: base.bottom - ((base.bottom - base.top) as f32 * rise).round() as i32,
                bottom: base.bottom,
            };
            if column.top < column.bottom {
                fill_round_rect_aa(buf, w, h, column, 0., fg, None);
            }
        }
    }
}

pub(super) const OK_GLYPH: &str = "\u{E73E}";

/// Solid green so the closing step stands apart from the blue tools around it.
pub(super) fn ok_fill(buf: &mut [u8], vw: i32, vh: i32, rect: RECT, radius: f32, hovered: bool) {
    let green = if hovered { Rgba::rgb(22, 150, 72) } else { Rgba::rgb(16, 124, 58) };
    fill_round_rect_aa(buf, vw, vh, rect, radius, green, None);
}

/// Tick on the left, label on the right. The caller selects the text font.
pub(super) unsafe fn ok_button(dc: HDC, rect: RECT, s: f32, fg: Rgba, label: &str) {
    let sc = |v: f32| (v * s).round() as i32;
    let tick = RECT { left: rect.left + sc(8.), right: rect.left + sc(28.), ..rect };
    symbol(dc, tick, s, 15., fg, OK_GLYPH);
    let mut text = RECT { left: rect.left + sc(32.), ..rect };
    let mut wide: Vec<u16> = label.encode_utf16().collect();
    let previous = SetTextColor(dc, fg.to_colorref());
    DrawTextW(dc, &mut wide, &mut text, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX);
    SetTextColor(dc, previous);
}

pub(super) unsafe fn symbol(dc: HDC, rect: RECT, s: f32, size: f32, fg: Rgba, glyph: &str) {
    let font = make_fluent_icon_font((size * s).round().max(1.) as i32);
    let old = SelectObject(dc, font);
    let previous = SetTextColor(dc, fg.to_colorref());
    draw_centered_glyph(dc, glyph, rect);
    SetTextColor(dc, previous);
    SelectObject(dc, old);
    let _ = DeleteObject(font);
}

fn auto_mosaic(buf: &mut [u8], vw: i32, vh: i32, rect: RECT, scale: f32, light: bool) {
    let cx = (rect.left + rect.right) / 2;
    let cy = (rect.top + rect.bottom) / 2;
    // Neutral mosaic behind the glyph; only the active indicator uses blue.
    for row in -4i32..=4 {
        for col in -4i32..=4 {
            if row * row + col * col > 19 {
                continue;
            }
            let level = ((row * 17 + col * 23 + row * col * 7).rem_euclid(5) * 11) as u8;
            let gray = if light { 193 + level } else { 62 + level };
            let edge = |n: i32| ((n as f32 - 0.5) * 3.0 * scale).round() as i32;
            let tile = RECT {
                left: cx + edge(col),
                right: cx + edge(col + 1),
                top: cy + edge(row),
                bottom: cy + edge(row + 1),
            };
            fill_round_rect_aa(buf, vw, vh, tile, 0.0, Rgba::rgb(gray, gray, gray), None);
        }
    }
}

fn mosaic_icon(buf: &mut [u8], w: i32, h: i32, r: RECT, s: f32, tint: Rgba) {
    let x = (r.left + r.right) / 2;
    let y = (r.top + r.bottom) / 2;
    let rad = (8. * s).round() as i32;
    fill_round_rect_aa(
        buf,
        w,
        h,
        RECT {
            left: x - rad,
            right: x + rad,
            top: y - rad,
            bottom: y + rad,
        },
        rad as f32,
        Rgba::rgba(0, 0, 0, 0),
        Some((1.3 * s, tint)),
    );
    for (k, opacity) in [220, 90, 145, 65, 255, 175, 205, 120, 230]
        .into_iter()
        .enumerate()
    {
        let dx = k as i32 % 3;
        let dy = k as i32 / 3;
        let edge = |v: i32| ((v as f32 - 1.5) * 2.7 * s).round() as i32;
        let cell = RECT {
            left: x + edge(dx),
            right: x + edge(dx + 1),
            top: y + edge(dy),
            bottom: y + edge(dy + 1),
        };
        fill_round_rect_aa(
            buf,
            w,
            h,
            cell,
            0.,
            Rgba::rgba(tint.0, tint.1, tint.2, opacity),
            None,
        );
    }
}

impl OverlaySession {
    pub(super) fn editor_icon(&mut self, id: PostBarBtnId, rect: RECT, fg: Rgba) -> bool {
        use PostBarBtnId::*;
        let s = self.post_bar_scale;
        let sc = |v: f32| (v * s).round() as i32;
        let (w, h) = (self.vw, self.vh);
        let buf = self.back_dib.as_mut_slice();
        let (x, y) = ((rect.left + rect.right) / 2, (rect.top + rect.bottom) / 2);
        let box_at = |cx: i32, cy: i32, a: i32, b: i32| RECT {
            left: cx - a,
            right: cx + a,
            top: cy - b,
            bottom: cy + b,
        };
        match id {
            ToggleEditor => edit_icon(
                buf,
                w,
                h,
                rect,
                s,
                self.theme.text_on_accent,
                self.theme.accent,
            ),
            Shape(shape) => {
                let rad = if shape == HighlightShape::Ellipse {
                    7.5
                } else {
                    2.
                };
                fill_round_rect_aa(
                    buf,
                    w,
                    h,
                    box_at(x, y, sc(8.), sc(7.)),
                    rad * s,
                    Rgba::rgba(0, 0, 0, 0),
                    Some((1.5 * s, fg)),
                );
            }
            Freehand => draw_freehand_wave_glyph(buf, w, h, rect, s, fg),
            Tool(tool) => draw_mark_glyph(buf, w, h, rect, s, fg, self.marker_rgb, tool),
            _ => return false,
        }
        true
    }
}

#[test]
fn note_icon_has_clear_center_and_lower_left_tail() {
    let mut pixels = vec![255; 48 * 48 * 4];
    draw_thinking_cloud_button_glyph(
        &mut pixels,
        48,
        48,
        RECT {
            left: 0,
            top: 0,
            right: 48,
            bottom: 48,
        },
        2.,
        Rgba::rgb(0, 0, 0),
    );
    let ink = |x: usize, y: usize| pixels[(48 * y + x) * 4] < 128;
    assert!(!ink(24, 24));
    assert!(
        (38..44).any(|y| (5..13).any(|x| ink(x, y))),
        "missing lower-left tail"
    );
    assert!((0..48).all(|y| !ink(0, y) && !ink(47, y)));
}
