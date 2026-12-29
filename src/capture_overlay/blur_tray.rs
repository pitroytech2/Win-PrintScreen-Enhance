//! The blur toolbar: which buttons it shows, where they sit and what they say.
use super::*;

/// Text and image blur are separate layers, so each unblur tool only touches its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlurMode {
    #[default]
    Auto,
    Manual,
    Unblur,
    Image,
    ImageUnblur,
}

impl BlurMode {
    pub const ALL: [Self; 5] = [
        Self::Auto,
        Self::Manual,
        Self::Unblur,
        Self::Image,
        Self::ImageUnblur,
    ];
    pub fn image(self) -> bool {
        matches!(self, Self::Image | Self::ImageUnblur)
    }
    pub fn name(self, lang: UiLang) -> &'static str {
        let t = Tr(lang);
        match self {
            Self::Auto => t.blur_text_auto(),
            Self::Manual => t.blur_text_manual(),
            Self::Unblur => t.unblur_text(),
            Self::Image => t.blur_image(),
            Self::ImageUnblur => t.unblur_image(),
        }
    }
    /// "Name · how to use it": shown as the tooltip and as the hint under the toolbar.
    pub fn tip(self, lang: UiLang) -> String {
        let t = Tr(lang);
        let how = match self {
            Self::Auto => t.how_blur_text_auto(),
            Self::Manual => t.how_blur_text_manual(),
            Self::Unblur => t.how_unblur_text(),
            Self::Image => t.how_blur_image(),
            Self::ImageUnblur => t.how_unblur_image(),
        };
        format!("{} · {how}", self.name(lang))
    }
    fn width(self, lang: UiLang) -> i32 {
        let (vi, en) = match self {
            Self::Auto => (150, 136),
            Self::Manual => (144, 138),
            Self::Unblur => (110, 110),
            Self::Image => (116, 106),
            Self::ImageUnblur => (108, 118),
        };
        if lang == UiLang::Vi {
            vi
        } else {
            en
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Mode(BlurMode),
    /// Choose a frame or the brush for the image tools.
    Frame,
    Brush,
    Slider,
    Notes,
    Ok,
    Snip,
}

const GRIP_DIP: i32 = 27;
const LINE_DIP: i32 = 13;
const FRAME_DIP: i32 = 56;
const BRUSH_DIP: i32 = 50;
const SLIDER_DIP: i32 = 124;
const PANEL_GAP_DIP: i32 = 12;
const NOTES_DIP: i32 = 140;
const OK_DIP: i32 = 62;
const SNIP_DIP: i32 = toolbar::SNIP_DIP;
const EDGE_DIP: i32 = 3;

/// Everything that decides which buttons are on the toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shown {
    pub lang: UiLang,
    pub brush: bool,
    /// An image tool is selected.
    pub image: bool,
    pub text_blurred: bool,
    pub image_blurred: bool,
    /// OK and Snipping Tool. Off beside the note toolbar, which has its own.
    pub finish: bool,
}

impl Default for Shown {
    fn default() -> Self {
        Self {
            lang: UiLang::Vi,
            brush: false,
            image: false,
            text_blurred: false,
            image_blurred: false,
            finish: true,
        }
    }
}

pub struct Slots {
    pub items: Vec<(Item, RECT)>,
    /// Light line between the text tools and the image tools.
    pub line_x: i32,
    pub tools: RECT,
    pub finish: RECT,
}

impl Shown {
    fn cells(self) -> Vec<(Option<Item>, i32)> {
        let mode = |m: BlurMode| (Some(Item::Mode(m)), m.width(self.lang));
        let mut cells = vec![(None, GRIP_DIP), mode(BlurMode::Auto), mode(BlurMode::Manual)];
        if self.text_blurred {
            cells.push(mode(BlurMode::Unblur));
        }
        cells.extend([(None, LINE_DIP), mode(BlurMode::Image)]);
        if self.image_blurred {
            cells.push(mode(BlurMode::ImageUnblur));
        }
        if self.image {
            cells.extend([(Some(Item::Frame), FRAME_DIP), (Some(Item::Brush), BRUSH_DIP)]);
        }
        if self.brush {
            cells.push((Some(Item::Slider), SLIDER_DIP));
        }
        cells.extend([(None, PANEL_GAP_DIP), (Some(Item::Notes), NOTES_DIP)]);
        if self.finish {
            cells.extend([
                (Some(Item::Ok), OK_DIP),
                (None, EDGE_DIP + PANEL_GAP_DIP),
                (Some(Item::Snip), SNIP_DIP),
            ]);
        }
        cells
    }
    pub fn dip(self) -> i32 {
        self.cells().iter().map(|(_, w)| w).sum()
    }
    /// Width on the right that does not count when centring.
    pub fn tail_dip(self) -> i32 {
        if self.finish {
            toolbar::SNIP_TAIL_DIP
        } else {
            0
        }
    }
    /// Reserve the widest layout, so showing a button never changes the scale.
    pub fn fitted_scale(self, mon: RECT, scale: f32) -> f32 {
        let widest = Self {
            brush: true,
            image: true,
            text_blurred: true,
            image_blurred: true,
            ..self
        };
        toolbar::bar_scale(mon, scale)
            .min((mon.right - mon.left).max(1) as f32 / (widest.dip() + 16) as f32)
    }
    pub fn slots(self, bar: RECT) -> Slots {
        let total = self.dip();
        let px = |dip: i32| bar.left + ((bar.right - bar.left) * dip + total / 2) / total;
        let span = |a: i32, b: i32| RECT {
            left: px(a),
            right: px(b),
            ..bar
        };
        let mut items = Vec::new();
        let (mut x, mut line, mut notes, mut ok) = (0, 0, 0, None);
        for (item, w) in self.cells() {
            match item {
                Some(item) => items.push((item, span(x, x + w))),
                None if w == LINE_DIP => line = x + w / 2,
                None => {}
            }
            match item {
                Some(Item::Notes) => notes = x,
                Some(Item::Ok) => ok = Some(x + w + EDGE_DIP),
                _ => {}
            }
            x += w;
        }
        Slots {
            items,
            line_x: px(line),
            tools: span(0, notes - PANEL_GAP_DIP),
            finish: span(notes, ok.unwrap_or(notes + NOTES_DIP)),
        }
    }
}

impl OverlaySession {
    /// The unified note toolbar replaces this one; the other styles sit beside it.
    fn blur_tray_visible(&self) -> bool {
        self.review.is_some() && !(self.notes_from_ocr && self.unified())
    }

    /// `Err(())` when the toolbar is not on screen, so other tooltips stay in charge.
    pub(in crate::capture_overlay) fn blur_tray_tooltip(
        &self,
    ) -> Result<Option<TooltipVisualSpec>, ()> {
        let Some(r) = self.review.as_ref().filter(|_| self.blur_tray_visible()) else {
            return Err(());
        };
        let bar = r.tool.bar;
        let over = r.tool.pointer.filter(|&p| pt_in_rect(p, &bar));
        let Some(p) = over.filter(|_| !r.tool.busy() && r.drag.is_none()) else {
            return if self.notes_from_ocr { Err(()) } else { Ok(None) };
        };
        let t = Tr(self.lang);
        let item = r.tool.hit(p);
        let (text, rect) = match item {
            Some(item) => {
                let text = match item {
                    Item::Mode(mode) => mode.tip(self.lang),
                    Item::Frame => t.tip_image_frame().to_string(),
                    Item::Brush => t.tip_image_brush().to_string(),
                    Item::Slider => t.tip_brush_size().to_string(),
                    Item::Notes => t.tip_quick_notes().to_string(),
                    Item::Ok => t.tip_ok_copy().to_string(),
                    Item::Snip if self.snipping_tool_available => {
                        t.toast_btn_open_snipping_tool().to_string()
                    }
                    Item::Snip => t.gate_snipping_tool_missing().to_string(),
                };
                (text, r.tool.item_rect(item).unwrap_or(bar))
            }
            None if pt_in_rect(p, &eraser::grip(bar)) => {
                (t.tip_drag_blur_bar().to_string(), eraser::grip(bar))
            }
            None => return Ok(None),
        };
        let scale = r.tool.shown().fitted_scale(self.active_mon_local, self.top_bar_scale);
        let sc = |v: f32| (v * scale).round() as i32;
        // The hint sits under the bar, so the tooltip goes above it whenever it fits.
        let above = bar.top - sc(35.) >= self.active_mon_local.top + sc(6.);
        let below = r.tool.hint.map_or(bar.bottom, |h| h.bottom) + sc(7.);
        Ok(Some(TooltipVisualSpec {
            anchor: TooltipAnchorId::BlurTray(item),
            center_x: (rect.left + rect.right) / 2,
            top_y: if above { bar.top - sc(35.) } else { below },
            above_bar: above,
            scale,
            text,
        }))
    }

    /// Leave the blur step with a final action, as Enter does.
    pub(super) fn finish_review(&mut self, action: Option<PostBarBtnId>) {
        unsafe { crosshair() };
        if self.photo.is_none() {
            self.review = None;
        }
        self.instant_ocr_mode = false;
        match action {
            Some(id) => self.execute_post_action(id),
            None => self.execute_default_confirm(),
        }
    }

    pub(in crate::capture_overlay) unsafe fn draw_review_controls(&mut self, dc: HDC) {
        let notes_open = self.notes_from_ocr;
        let Some(r) = &mut self.review else { return };
        let area = r.area;
        let (vw, vh, th) = (self.vw, self.vh, self.theme);
        let buf = self.back_dib.as_mut_slice();
        r.tool.shown.lang = self.lang;
        if !notes_open {
            r.tool.shown.finish = true;
        }
        let mon = self.active_mon_local;
        let s = r.tool.shown().fitted_scale(mon, self.top_bar_scale);
        let label = if notes_open {
            Tr(self.lang).hint_quick_notes().to_string()
        } else {
            r.label(self.lang)
        };

        let font = make_fluent_text_font((13. * s) as i32, FW_NORMAL.0 as i32);
        let prev = SelectObject(dc, font);
        let w = measure_text_px(dc, &label) + (32. * s) as i32;
        let show = self.config.ocr_hint || r.pending.is_some() || r.words.is_empty();
        if !notes_open {
            r.tool.arrange(mon, area, w, s, show);
        }
        let bar = r.tool.bar;
        let slots = r.tool.shown().slots(bar);
        SetBkMode(dc, TRANSPARENT);
        for rect in [slots.tools, slots.finish] {
            toolbar::panel(buf, vw, vh, rect, s, th.flyout_bg, th.flyout_stroke);
        }
        let ready = r.ready();
        if let Some(panel) = r.tool.hint {
            let alpha = if ready {
                toolbar::opacity(overlay_now_ms().saturating_sub(self.guide_start))
            } else {
                1.
            };
            r.tool.hint_hidden = alpha <= 0.;
            toolbar::guide(dc, buf, vw, vh, panel, s, &label, alpha);
        }

        let handle = eraser::grip(bar);
        let cy = (bar.top + bar.bottom) / 2;
        draw_drag_grip_dots(
            buf,
            vw,
            vh,
            (handle.left + handle.right) / 2,
            cy,
            s,
            toolbar::grip_color(th.is_light, r.tool.moving.is_some()),
        );
        let sc = |v: f32| (v * s).round() as i32;
        draw_v_divider(buf, vw, vh, slots.line_x, bar.top + sc(9.), bar.bottom - sc(9.), th.divider);

        let hovered = r.tool.pointer.and_then(|p| r.tool.hit(p));
        let active = r.active_mode();
        for &(item, rect) in &slots.items {
            let hover = hovered == Some(item);
            let tile = RECT {
                left: rect.left + sc(2.),
                top: rect.top + sc(3.),
                right: rect.right - sc(2.),
                bottom: rect.bottom - sc(3.),
            };
            match item {
                Item::Mode(mode) => {
                    if hover {
                        fill_round_rect_aa(buf, vw, vh, tile, 5. * s, th.item_hover, None);
                    }
                    let icon = toolbar::mode_icon_dip(mode);
                    let ink = th.text_primary;
                    let (icon, text) = labelled(dc, tile, s, icon, mode.name(self.lang), ink);
                    toolbar::mode_icon(dc, buf, vw, vh, icon, s, &th, mode);
                    if mode == active && !notes_open {
                        toolbar::underline(buf, vw, vh, text, s, th.accent_indicator);
                    }
                }
                Item::Frame | Item::Brush => {
                    let brush = item == Item::Brush;
                    let chosen = r.tool.image_brush == brush;
                    let fill = if chosen || hover { th.item_hover } else { th.flyout_bg };
                    fill_round_rect_aa(buf, vw, vh, tile, 5. * s, fill, None);
                    let t = Tr(self.lang);
                    let name = if brush { t.image_brush() } else { t.image_frame() };
                    SetTextColor(dc, th.text_primary.to_colorref());
                    draw_centered_glyph(dc, name, tile);
                    if chosen && !notes_open {
                        toolbar::underline(buf, vw, vh, tile, s, th.accent_indicator);
                    }
                }
                Item::Slider => draw_slider(dc, buf, vw, vh, rect, s, &r.tool, &th),
                Item::Notes => {
                    if (hover || notes_open) && ready {
                        let a = if r.tool.pressing == Some(item) { 65 } else { 32 };
                        let tint = Rgba::rgba(0, 120, 212, a);
                        fill_round_rect_aa(buf, vw, vh, tile, 5. * s, tint, None);
                    }
                    let ink = if ready { th.text_primary } else { th.text_disabled };
                    let name = Tr(self.lang).seg_flow_quick_notes();
                    let (icon, _) = labelled(dc, tile, s, 26., name, ink);
                    toolbar::edit_icon(buf, vw, vh, icon, s, ink, th.flyout_bg);
                }
                Item::Ok => {
                    let ink = if ready {
                        toolbar::ok_fill(buf, vw, vh, tile, 5. * s, hover);
                        Rgba::rgb(255, 255, 255)
                    } else {
                        th.text_disabled
                    };
                    toolbar::ok_button(dc, tile, s, ink, Tr(self.lang).ov_btn_ok());
                }
                Item::Snip => {
                    let on = ready && self.snipping_tool_available;
                    let (fill, ink) = match (on, hover) {
                        (false, _) => (th.disabled_bg, th.text_disabled),
                        (true, true) => (th.accent_hover, th.text_on_accent),
                        (true, false) => (th.accent, th.text_on_accent),
                    };
                    toolbar::panel(buf, vw, vh, rect, s, fill, th.flyout_stroke);
                    let (icon, _) = labelled(dc, rect, s, 20., "Snipping Tool", ink);
                    toolbar::symbol(dc, icon, s, 16., ink, "\u{F406}");
                }
            }
        }
        if let Some(p) = r.tool.pointer.filter(|_| !notes_open && r.tool.active(area)) {
            let rad = r.tool.radius(s);
            let ring = RECT {
                left: p.x - rad,
                top: p.y - rad,
                right: p.x + rad,
                bottom: p.y + rad,
            };
            let color = match r.tool.brush_mode() {
                BlurMode::Unblur | BlurMode::ImageUnblur => GREEN,
                _ => BLUE,
            };
            let clear = Rgba::rgba(0, 0, 0, 0);
            fill_round_rect_aa(buf, vw, vh, ring, rad as f32, clear, Some((1.5 * s, color)));
        }
        SelectObject(dc, prev);
        let _ = DeleteObject(font);
    }
}

/// Draw the label and return where the icon and the label are, centred together.
unsafe fn labelled(
    dc: HDC,
    r: RECT,
    s: f32,
    icon: f32,
    text: &str,
    ink: Rgba,
) -> (RECT, RECT) {
    let size = (icon * s).round() as i32;
    let gap = (5. * s).round() as i32;
    let tw = measure_text_px(dc, text);
    let left = (r.left + r.right - size - gap - tw) / 2;
    let icon = RECT {
        left,
        right: left + size,
        ..r
    };
    let label = RECT {
        left: icon.right + gap,
        right: icon.right + gap + tw,
        ..r
    };
    let old = SetTextColor(dc, ink.to_colorref());
    draw_centered_glyph(dc, text, label);
    SetTextColor(dc, old);
    (icon, label)
}

#[allow(clippy::too_many_arguments)]
unsafe fn draw_slider(
    dc: HDC,
    buf: &mut [u8],
    vw: i32,
    vh: i32,
    rect: RECT,
    s: f32,
    tool: &eraser::Tool,
    th: &FluentTheme,
) {
    let (start, thumb, end) = tool.slider_positions();
    let cy = (rect.top + rect.bottom) / 2;
    let accent = Rgba::rgb(0, 120, 212);
    let fg = th.text_primary;
    let line = (1.5 * s).round().max(1.) as i32;
    let rest = Rgba::rgba(fg.0, fg.1, fg.2, 86);
    for (left, right, tint) in [(start, end, rest), (start, thumb, accent)] {
        if right > left {
            let track = RECT {
                left,
                right,
                top: cy - line,
                bottom: cy + line,
            };
            fill_round_rect_aa(buf, vw, vh, track, line as f32, tint, None);
        }
    }
    let k = (8. * s).round() as i32;
    let knob = RECT {
        left: thumb - k,
        right: thumb + k,
        top: cy - k,
        bottom: cy + k,
    };
    draw_soft_shadow(buf, vw, vh, knob, k as f32, 3. * s, s, 65);
    let rim = Some((2. * s, Rgba::rgb(255, 255, 255)));
    fill_round_rect_aa(buf, vw, vh, knob, k as f32, accent, rim);
    SetTextColor(dc, fg.to_colorref());
    let size = RECT {
        left: end + k,
        right: rect.right - (3. * s) as i32,
        ..rect
    };
    draw_centered_glyph(dc, &format!("Ø{}", 2 * tool.radius(1.)), size);
}

#[cfg(test)]
#[path = "blur_tray_checks.rs"]
mod checks;
