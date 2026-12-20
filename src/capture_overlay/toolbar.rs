use super::*;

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
        Some((1.9 * s, Rgba::rgb(0, 132, 245))),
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
    fn guide_text(&self) -> &'static str {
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
                    "Chỉnh sửa · Chọn vùng để ghi chú",
                    "Edit · Select an area to annotate",
                );
            }
            return match self.active_mode {
                SnipMode::Smart => tr(
                    "Smart Select · Nhấp chọn cửa sổ hoặc kéo chọn vùng",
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
        if self.palette_open {
            return tr(
                "Chọn màu · Nhấp vào màu muốn dùng",
                "Color · Choose a swatch",
            );
        }
        match self.annot_tool {
            AnnotationTool::ThinkingCloud => tr(
                "Ghi chú · Kéo để tạo bong bóng",
                "Note · Drag to add a speech balloon",
            ),
            AnnotationTool::HighlightFreehand => {
                tr("Vẽ tự do · Giữ và rê chuột", "Freehand · Drag to draw")
            }
            _ if self.highlight_shape == HighlightShape::Ellipse => {
                tr("Khoanh tròn · Kéo để vẽ elip", "Ellipse · Drag to draw")
            }
            _ => tr(
                "Khoanh vùng · Kéo để vẽ khung",
                "Rectangle · Drag to draw a frame",
            ),
        }
    }
    pub(super) unsafe fn draw_context_guide(&mut self, dc: HDC) {
        self.guide_rect = RECT::default();
        let top = self.is_top_bar_visible();
        if self.mode_menu_open
            || self.palette_open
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
        let y = if bar.bottom + gap + height <= mon.bottom {
            bar.bottom + gap
        } else {
            bar.top - gap - height
        };
        let rect = RECT {
            left: bar.left,
            right: bar.right,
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
            label,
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
        let items = [
            (
                BlurAuto,
                "\u{EE6F}",
                tip("Làm mờ tự động", "Auto blur"),
                false,
            ),
            (BlurManual, "", tip("Tự xóa", "Manual brush"), false),
            (
                ToggleEditor,
                "",
                tip("Thu gọn chỉnh sửa", "Collapse editor"),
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
            (
                Freehand,
                "",
                g.act_annotate_highlight,
                self.annot_tool == AnnotationTool::HighlightFreehand,
            ),
            (
                ToggleToolThinking,
                "\u{E8BD}",
                g.act_annotate_thinking,
                self.annot_tool == AnnotationTool::ThinkingCloud,
            ),
            (Palette, "", tip("Chọn màu", "Color"), self.palette_open),
            (UndoAnnotation, "\u{E7A7}", g.act_undo_annotation, false),
            (RedoAnnotation, "\u{E7A6}", g.act_redo_annotation, false),
            (CopyOnly, "\u{E8C8}", g.act_copy_only, false),
            (SavePng, "\u{E74E}", g.act_save_png, false),
            (Reselect, "\u{E722}", g.act_reselect, false),
            (OpenSnipOcr, "\u{F406}", g.act_open_snip_ocr, false),
            (Cancel, "\u{E711}", g.act_cancel, false),
        ];
        let item_width = |id| match id {
            OpenSnipOcr => 134,
            Palette => 46,
            _ => 34,
        };
        let divider = |id| matches!(id, ToggleEditor | UndoAnnotation | CopyOnly | Cancel);
        let total = 30
            + items
                .iter()
                .map(|(id, ..)| item_width(*id) + 2 + if divider(*id) { 7 } else { 0 })
                .sum::<i32>();
        let s = self
            .post_bar_scale
            .min(((mon.right - mon.left - 28) as f32 / total as f32).max(0.5));
        self.post_bar_scale = s;
        let sc = |v: i32| (v as f32 * s).round() as i32;
        let mut x = 26;
        let mut divs = [0; 4];
        let mut next_div = 0;
        for (id, glyph, gate, active) in items {
            if divider(id) {
                divs[next_div] = sc(x + 3);
                next_div += 1;
                x += 7;
            }
            let pill = id == OpenSnipOcr;
            let w = item_width(id);
            let rect = RECT {
                left: sc(x),
                top: sc(5),
                right: sc(x + w),
                bottom: sc(39),
            };
            self.post_buttons.push(PostBarBtnBox {
                id,
                rect,
                gate,
                glyph,
                text: if pill { "Snipping Tool" } else { "" },
                visual: if pill {
                    PostBtnVisual::Win11AccentPill
                } else {
                    PostBtnVisual::Win11IconBtn
                },
                is_active_toggle: active,
            });
            x += w + 2;
        }
        let (w, h) = (sc(x + 4), sc(44));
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
            top: t + sc(5),
            bottom: t + sc(39),
        };
        self.post_divider3_x = l + divs[0];
        self.post_divider_x = l + divs[1];
        self.post_divider2_x = l + divs[2];
        for b in &mut self.post_buttons {
            b.rect.left += l;
            b.rect.right += l;
            b.rect.top += t;
            b.rect.bottom += t;
        }
    }
}

pub(super) fn mosaic_icon(buf: &mut [u8], w: i32, h: i32, r: RECT, s: f32, tint: Rgba) {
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
            ToggleEditor => edit_icon(buf, w, h, rect, s, fg, self.theme.card_bg),
            BlurManual => mosaic_icon(buf, w, h, rect, s, fg),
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
            Palette => {
                let rgb = if self.annot_tool == AnnotationTool::ThinkingCloud {
                    THINKING_CLOUD_STYLES[self.thinking_style_idx].0
                } else {
                    self.highlight_rgb
                };
                let color = Rgba::rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);
                let rad = sc(8.);
                fill_round_rect_aa(
                    buf,
                    w,
                    h,
                    box_at(x - sc(6.), y, rad, rad),
                    rad as f32,
                    color,
                    Some((s, fg)),
                );
                for i in -4i32..=4 {
                    fill_round_rect_aa(
                        buf,
                        w,
                        h,
                        box_at(
                            x + sc(10. + i as f32),
                            y + sc((2 - i.abs()) as f32),
                            sc(1.).max(1),
                            sc(1.).max(1),
                        ),
                        s,
                        fg,
                        None,
                    );
                }
            }
            _ => return false,
        }
        true
    }
}
