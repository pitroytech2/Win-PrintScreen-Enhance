//! Editing flow for lines, arrows, marker, plain text and step numbers.
use super::*;
use crate::annotations::{measure_text, next_number, size_presets, snap_45, step_size};

const WHEEL_NOTCH: i32 = 120;
/// Wheel notches closer together than this are undone as one step.
const SIZE_EDIT_GAP_MS: u64 = 800;

pub(super) fn mark_name(lang: UiLang, tool: AnnotationTool) -> &'static str {
    let (vi, en) = match tool {
        AnnotationTool::Line => ("Đường thẳng", "Line"),
        AnnotationTool::Arrow => ("Mũi tên", "Arrow"),
        AnnotationTool::Marker => ("Bút dạ quang", "Highlighter"),
        AnnotationTool::Text => ("Chữ", "Text"),
        AnnotationTool::Number => ("Đánh số 1, 2, 3", "Step number"),
        _ => ("", ""),
    };
    if lang == UiLang::Vi {
        vi
    } else {
        en
    }
}

impl OverlaySession {
    pub(super) fn tool_rgb(&self, tool: AnnotationTool) -> u32 {
        if tool == AnnotationTool::Marker {
            self.marker_rgb
        } else {
            self.highlight_rgb
        }
    }

    fn set_tool_rgb(&mut self, tool: AnnotationTool, rgb: u32) {
        if tool == AnnotationTool::Marker {
            self.marker_rgb = rgb;
        } else {
            self.highlight_rgb = rgb;
        }
    }

    /// Tool family that color and size changes apply to: the selected mark, else the active tool.
    pub(super) fn focus_tool(&self) -> AnnotationTool {
        self.selected_annot_idx
            .and_then(|i| self.annotations.get(i))
            .map_or(self.annot_tool, |it| it.tool())
    }

    pub(super) fn select_mark_tool(&mut self, tool: AnnotationTool) {
        self.commit_active_thinking_edit();
        self.annot_tool = tool;
        self.selected_annot_idx = None;
        if tool == AnnotationTool::Text {
            self.prepare_note_input();
        }
        self.rebuild_post_bar_layout();
        self.invalidate_full();
    }

    pub(super) fn apply_color(&mut self, rgb: u32) {
        self.set_tool_rgb(self.focus_tool(), rgb);
        if let Some(color) = self
            .selected_annot_idx
            .and_then(|i| self.annotations.get_mut(i))
            .and_then(|it| it.rgb_mut())
        {
            *color = rgb;
        }
    }

    /// Recolor the text being typed without leaving the editor.
    pub(super) fn recolor_open_text(&mut self, rgb: u32) -> bool {
        let editing_text = self
            .editing_annot_idx
            .and_then(|i| self.annotations.get(i))
            .is_some_and(|it| it.tool() == AnnotationTool::Text);
        if editing_text {
            self.apply_color(rgb);
            self.rebuild_post_bar_layout();
            self.schedule_adjust_clipboard_sync();
            self.invalidate_full();
        }
        editing_text
    }

    /// Start a line, arrow, text or number at `pt`. False when another tool is active.
    pub(super) fn begin_mark(&mut self, pt: POINT) -> bool {
        let tool = self.annot_tool;
        let rgb = self.tool_rgb(tool);
        let size = self.tool_sizes.get(tool);
        let is_stamp = matches!(tool, AnnotationTool::Text | AnnotationTool::Number);
        if is_stamp && self.selection_local.is_some_and(|sel| !pt_in_rect(pt, &sel)) {
            // A stamp outside the captured area would never reach the image.
            self.selected_annot_idx = None;
            self.rebuild_post_bar_layout();
            self.invalidate_full();
            return true;
        }
        let item = match tool {
            AnnotationTool::Line | AnnotationTool::Arrow => AnnotationItem::Line {
                from: pt,
                to: pt,
                arrow: tool == AnnotationTool::Arrow,
                rgb,
                thick: size,
            },
            AnnotationTool::Number => AnnotationItem::Number {
                center: pt,
                n: next_number(&self.annotations),
                rgb,
                size,
            },
            AnnotationTool::Text => {
                let (w, h) = measure_text("", size, 0, self.post_bar_scale);
                let sel_w = self.selection_local.map_or(0, |sel| sel.right - sel.left);
                let top = pt.y - h / 2;
                AnnotationItem::Text {
                    rect_local: RECT {
                        left: pt.x,
                        top,
                        right: pt.x + w,
                        bottom: top + h,
                    },
                    text: String::new(),
                    rgb,
                    size,
                    wrap: (sel_w as f32 / self.post_bar_scale) as i32,
                }
            }
            _ => return false,
        };
        self.pending_pre_action_snapshot = Some(self.annotations.clone());
        self.selected_annot_idx = None;
        self.annotations.push(item);
        if tool == AnnotationTool::Text {
            self.start_editing_thinking_cloud(self.annotations.len() - 1, false);
            return true;
        }
        self.phase = if tool == AnnotationTool::Number {
            OverlayPhase::PlacingNumber
        } else {
            OverlayPhase::DrawingLine
        };
        unsafe {
            SetCapture(self.hwnd);
        }
        self.rebuild_post_bar_layout();
        self.invalidate_full();
        true
    }

    /// Follow the pointer while a new line or number is held down.
    pub(super) fn drag_new_mark(&mut self, pt: POINT) {
        let straight = is_vk_down(VK_SHIFT.0 as i32);
        match self.annotations.last_mut() {
            Some(AnnotationItem::Line { from, to, .. }) => {
                *to = if straight { snap_45(*from, pt) } else { pt };
            }
            Some(AnnotationItem::Number { center, .. }) => *center = pt,
            _ => {}
        }
    }

    pub(super) fn finish_new_mark(&mut self) {
        let keep = match self.annotations.last() {
            Some(AnnotationItem::Line { from, to, .. }) => {
                (to.x - from.x).abs() + (to.y - from.y).abs() >= 6
            }
            Some(AnnotationItem::Number { .. }) => true,
            _ => false,
        };
        let before = self.pending_pre_action_snapshot.take();
        if keep {
            self.selected_annot_idx = Some(self.annotations.len() - 1);
            if let Some(prev) = before {
                self.push_undo_snapshot(prev);
            }
            self.schedule_adjust_clipboard_sync();
        } else {
            self.annotations.pop();
            self.annot_cache.clear();
        }
        self.phase = OverlayPhase::AdjustingSelection;
        self.rebuild_post_bar_layout();
    }

    /// Move an existing mark, or one end of a line. False for the older item kinds.
    pub(super) fn drag_existing_mark(
        &mut self,
        idx: usize,
        kind: AnnotationHitKind,
        pt: POINT,
    ) -> bool {
        let straight = is_vk_down(VK_SHIFT.0 as i32);
        let (dx, dy) = (pt.x - self.press_local.x, pt.y - self.press_local.y);
        let (Some(item), Some(origin)) =
            (self.annotations.get_mut(idx), &self.annot_drag_origin_item)
        else {
            return false;
        };
        if !matches!(
            origin.tool(),
            AnnotationTool::Line | AnnotationTool::Arrow | AnnotationTool::Text | AnnotationTool::Number
        ) {
            return false;
        }
        match (item, kind) {
            (AnnotationItem::Line { from, to, .. }, AnnotationHitKind::DragTailTip) => {
                *to = if straight { snap_45(*from, pt) } else { pt };
            }
            (AnnotationItem::Line { from, to, .. }, AnnotationHitKind::DragLineStart) => {
                *from = if straight { snap_45(*to, pt) } else { pt };
            }
            // Text being edited may already differ from the origin, so move only its frame.
            (AnnotationItem::Text { rect_local, .. }, _) => {
                if let AnnotationItem::Text { rect_local: start, .. } = origin {
                    let (w, h) = (rect_local.right - rect_local.left, rect_local.bottom - rect_local.top);
                    let (left, top) = (start.left + dx, start.top + dy);
                    *rect_local = RECT { left, top, right: left + w, bottom: top + h };
                }
            }
            (item, _) => {
                *item = origin.clone();
                item.translate(dx, dy);
            }
        }
        true
    }

    /// Keep growing text inside the captured area while there is room on its left.
    pub(super) fn fit_text_mark(&mut self, idx: usize) {
        let scale = self.post_bar_scale;
        let sel = self.selection_local;
        let Some(item) = self.annotations.get_mut(idx) else {
            return;
        };
        item.refit_text(scale);
        let AnnotationItem::Text { rect_local: rc, .. } = item else {
            return;
        };
        if let Some(sel) = sel {
            let over = (rc.right - sel.right).min(rc.left - sel.left).max(0);
            rc.left -= over;
            rc.right -= over;
        }
    }

    /// Mouse wheel on the editor: change the size of the selected mark and of its tool.
    pub(super) fn wheel_size(&mut self, delta: i16) {
        if self.video_mode
            || !(self.is_drawing_mark() || self.phase == OverlayPhase::AdjustingSelection)
        {
            return;
        }
        // Precision touchpads send fractions of a notch.
        if (self.wheel_rest > 0) != (delta > 0) {
            self.wheel_rest = 0;
        }
        self.wheel_rest += delta as i32;
        let notches = self.wheel_rest / WHEEL_NOTCH;
        self.wheel_rest %= WHEEL_NOTCH;
        if notches == 0 {
            return;
        }
        let (tool, now) = self.focus_size();
        if let Some(v) = now.and_then(|v| step_size(tool, v, notches)) {
            self.apply_size(v);
        }
    }

    fn is_drawing_mark(&self) -> bool {
        matches!(
            self.phase,
            OverlayPhase::DrawingHighlight
                | OverlayPhase::DrawingFreehand
                | OverlayPhase::DrawingLine
                | OverlayPhase::PlacingNumber
        )
    }

    /// The mark being drawn, else the selected one.
    fn size_target(&self) -> Option<usize> {
        if self.is_drawing_mark() {
            self.annotations.len().checked_sub(1)
        } else {
            self.selected_annot_idx.filter(|&i| i < self.annotations.len())
        }
    }

    /// What the size controls act on, and its current size.
    pub(super) fn focus_size(&self) -> (AnnotationTool, Option<i32>) {
        match self.size_target() {
            Some(i) => (self.annotations[i].tool(), self.annotations[i].size()),
            None => {
                let sized = !size_presets(self.annot_tool).is_empty();
                (self.annot_tool, sized.then(|| self.tool_sizes.get(self.annot_tool)))
            }
        }
    }

    /// Set the size of the focused mark and of its tool. Keeps an open text editor open.
    pub(super) fn apply_size(&mut self, value: i32) {
        let (tool, Some(now)) = self.focus_size() else {
            return;
        };
        self.tool_sizes.set(tool, value);
        if let Some(idx) = self.size_target().filter(|_| now != value) {
            let before = self.annotations.clone();
            self.annotations[idx].set_size(value, self.post_bar_scale);
            self.fit_text_mark(idx);
            if !self.is_drawing_mark() && self.editing_annot_idx.is_none() {
                let at = overlay_now_ms();
                let same_gesture = self
                    .last_size_edit
                    .is_some_and(|(i, t)| i == idx && at.saturating_sub(t) < SIZE_EDIT_GAP_MS);
                if !same_gesture {
                    self.push_undo_snapshot(before);
                }
                self.last_size_edit = Some((idx, at));
            }
            self.schedule_adjust_clipboard_sync();
        }
        self.rebuild_post_bar_layout();
        self.restart_guide();
        self.invalidate_full();
    }

    pub(super) fn size_tip(&self) -> &'static str {
        let vi = self.lang == UiLang::Vi;
        match (self.focus_size().0, vi) {
            (AnnotationTool::Text, true) => "Cỡ chữ (lăn chuột để chỉnh kỹ)",
            (AnnotationTool::Text, false) => "Font size (wheel for fine steps)",
            (AnnotationTool::Number, true) => "Cỡ số (lăn chuột để chỉnh kỹ)",
            (AnnotationTool::Number, false) => "Badge size (wheel for fine steps)",
            (_, true) => "Độ dày (lăn chuột để chỉnh kỹ)",
            (_, false) => "Thickness (wheel for fine steps)",
        }
    }

    /// Four growing dots, or growing letters for text, plus the exact current value.
    pub(super) unsafe fn draw_size_controls(&mut self, dc: HDC, fg: Rgba, card: Rgba, hover: Rgba) {
        let s = self.post_bar_scale;
        let (vw, vh) = (self.vw, self.vh);
        let (tool, _) = self.focus_size();
        let center = DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX;
        let label = |rc: RECT, dip: f32, weight: i32, text: &str| {
            let font = make_fluent_text_font((dip * s).round() as i32, weight);
            let old = SelectObject(dc, font);
            let previous = SetTextColor(dc, fg.to_colorref());
            let mut wide: Vec<u16> = text.encode_utf16().collect();
            let mut rc = rc;
            DrawTextW(dc, &mut wide, &mut rc, center);
            SetTextColor(dc, previous);
            SelectObject(dc, old);
            let _ = DeleteObject(font);
        };
        for (idx, b) in self.annot_sub_buttons.iter().enumerate() {
            let AnnotSubAction::SelectSize(value) = b.action else {
                continue;
            };
            let level = size_presets(tool).iter().position(|v| *v == value).unwrap_or(0);
            let buf = self.back_dib.as_mut_slice();
            if b.selected {
                let edge = Some((1.1, self.theme.accent_indicator));
                fill_round_rect_aa(buf, vw, vh, b.rect, 5.0 * s, card, edge);
            } else if self.hovered_annot_sub_idx == Some(idx) {
                fill_round_rect_aa(buf, vw, vh, b.rect, 5.0 * s, hover, None);
            }
            if tool == AnnotationTool::Text {
                label(b.rect, [10., 13., 16., 20.][level], FW_SEMIBOLD.0 as i32, "A");
            } else {
                let half = (([4., 7., 10., 14.][level] * s) / 2.0_f32).round().max(1.) as i32;
                let (cx, cy) = ((b.rect.left + b.rect.right) / 2, (b.rect.top + b.rect.bottom) / 2);
                let dot = RECT {
                    left: cx - half,
                    top: cy - half,
                    right: cx + half,
                    bottom: cy + half,
                };
                fill_round_rect_aa(buf, vw, vh, dot, half as f32, fg, None);
            }
        }
        if let Some((rc, value)) = self.annot_size_label {
            label(rc, 12.5, FW_NORMAL.0 as i32, &value.to_string());
        }
    }

    /// Hint under the toolbar. The exact size is shown on the row above it.
    pub(super) fn mark_guide(&self) -> Option<String> {
        let tool = self.focus_tool();
        if matches!(tool, AnnotationTool::None | AnnotationTool::ThinkingCloud) {
            return None;
        }
        let vi = self.lang == UiLang::Vi;
        let pick = |a: &'static str, b: &'static str| if vi { a } else { b };
        let action = match tool {
            AnnotationTool::Line => pick("Đường thẳng · Kéo để vẽ", "Line · Drag to draw"),
            AnnotationTool::Arrow => pick("Mũi tên · Kéo tới chỗ cần chỉ", "Arrow · Drag to the target"),
            AnnotationTool::Marker => pick("Bút dạ quang · Kéo qua chỗ cần tô", "Highlighter · Drag over the area"),
            AnnotationTool::Text => pick("Chữ · Nhấp vào ảnh để gõ", "Text · Click the image to type"),
            AnnotationTool::Number => pick("Đánh số · Nhấp để đặt số tiếp theo", "Steps · Click to place the next number"),
            AnnotationTool::HighlightFreehand => pick("Vẽ tự do · Giữ và rê chuột", "Freehand · Drag to draw"),
            _ if self.highlight_shape == HighlightShape::Ellipse => {
                pick("Khoanh tròn · Kéo để vẽ elip", "Ellipse · Drag to draw")
            }
            _ => pick("Khoanh khung · Kéo để vẽ hình chữ nhật", "Rectangle · Drag to draw a frame"),
        };
        let wheel = match tool {
            AnnotationTool::Text => pick("Lăn chuột đổi cỡ chữ", "Wheel changes the font size"),
            AnnotationTool::Number => pick("Lăn chuột đổi cỡ", "Wheel changes the size"),
            _ => pick("Lăn chuột đổi độ dày", "Wheel changes the thickness"),
        };
        Some(format!("{action} · {wheel}"))
    }
}
