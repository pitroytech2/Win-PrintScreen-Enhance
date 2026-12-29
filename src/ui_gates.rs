use crate::config::{
    is_valid_save_dir_path, AfterScreenshotAction, AppConfig, CaptureHotkeySlot,
};
use crate::i18n::{Tr, UiLang};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlGate {
    pub enabled: bool,
    pub tooltip: String,
    pub highlight_recommended: bool,
}

impl ControlGate {
    pub fn open(hint: impl Into<String>) -> Self {
        Self {
            enabled: true,
            tooltip: hint.into(),
            highlight_recommended: false,
        }
    }

    pub fn open_highlighted(hint: impl Into<String>) -> Self {
        Self {
            enabled: true,
            tooltip: hint.into(),
            highlight_recommended: true,
        }
    }

    pub fn locked(reason: impl Into<String>) -> Self {
        Self {
            enabled: false,
            tooltip: reason.into(),
            highlight_recommended: false,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TopBarGateInput {
    pub lang: UiLang,
    pub handoff_busy: bool,
    pub color_picker_active: bool,
    pub video_mode: bool,
}

#[derive(Debug, Clone)]
pub struct TopBarUiGates {
    pub seg_snip: ControlGate,
    pub seg_record: ControlGate,
    pub video_full_screen: ControlGate,
    pub mode_dropdown: ControlGate,
    pub toggle_adjust: ControlGate,
    pub color_picker: ControlGate,
    pub text_extractor: ControlGate,
    pub close_btn: ControlGate,
}

pub fn compute_top_bar_gates(inp: TopBarGateInput) -> TopBarUiGates {
    let t = Tr(inp.lang);
    if inp.handoff_busy {
        let msg = t.gate_processing();
        return TopBarUiGates {
            seg_snip: ControlGate::locked(msg),
            seg_record: ControlGate::locked(msg),
            video_full_screen: ControlGate::locked(msg),
            mode_dropdown: ControlGate::locked(msg),
            toggle_adjust: ControlGate::locked(msg),
            color_picker: ControlGate::locked(msg),
            text_extractor: ControlGate::locked(msg),
            close_btn: ControlGate::locked(msg),
        };
    }

    TopBarUiGates {
        seg_snip: if inp.video_mode {
            ControlGate::open(t.tip_switch_to_snip())
        } else {
            ControlGate::open("")
        },
        seg_record: if inp.video_mode {
            ControlGate::open("")
        } else {
            ControlGate::open(t.tip_record_screen())
        },
        video_full_screen: ControlGate::open(t.tip_record_fullscreen()),
        mode_dropdown: if inp.color_picker_active {
            ControlGate::locked(t.gate_color_picker_active())
        } else {
            ControlGate::open(t.tip_snip_mode())
        },
        toggle_adjust: if inp.color_picker_active {
            ControlGate::locked(t.gate_color_picker_active())
        } else {
            ControlGate::open(t.tip_toggle_toolbar())
        },
        color_picker: ControlGate::open(t.tip_color_picker()),
        text_extractor: if inp.video_mode {
            ControlGate::locked(t.tip_text_extractor())
        } else {
            ControlGate::open(t.tip_text_extractor())
        },
        close_btn: ControlGate::open(t.tip_close_esc()),
    }
}

#[derive(Debug, Clone)]
pub struct HubRuntimeState {
    pub saved_config: AppConfig,
    pub draft_config: AppConfig,
    pub app_paused: bool,
    pub overlay_active: bool,
    pub video_recording_active: bool,
    pub handoff_busy: bool,
    pub recording_slot: Option<CaptureHotkeySlot>,
    pub folder_dialog_open: bool,
    pub update_busy: bool,
    pub snipping_tool_available: bool,
}

#[derive(Debug, Clone)]
pub struct HubUiGates {
    #[cfg_attr(not(test), allow(dead_code))]
    pub is_dirty_vs_saved: bool,
    pub nav_tab_hotkeys: ControlGate,
    pub nav_tab_screenshot: ControlGate,
    pub nav_tab_screen_record: ControlGate,
    pub nav_tab_appearance: ControlGate,
    pub nav_tab_general: ControlGate,
    pub btn_quit_app: ControlGate,

    // Tab 1: Phím tắt / Shortcuts
    pub tgl_intercept_prtscn: ControlGate,
    pub tgl_intercept_win_shift_s: ControlGate,
    pub btn_hk_slots: [ControlGate; 6],

    // Tab 2: Chụp ảnh / Screenshot
    pub combo_default_mode: ControlGate,
    pub seg_flow_capture_now: ControlGate,
    pub seg_flow_blur: ControlGate,
    pub seg_flow_quick_notes: ControlGate,
    pub tgl_ctrl_click_multi_win: ControlGate,
    pub tgl_capture_show_cursor: ControlGate,
    pub seg_corner_transparent: ControlGate,
    pub seg_corner_white: ControlGate,
    pub seg_shadow_remove: ControlGate,
    pub seg_shadow_keep: ControlGate,
    pub radio_after_screenshot: [ControlGate; 4],
    pub combo_save_name_format: ControlGate,
    pub btn_pick_save_dir: ControlGate,
    pub btn_open_save_dir: ControlGate,

    // Tab 3: Quay phim / Screen Recording
    pub tgl_record_sys_audio: ControlGate,
    pub tgl_record_mic_audio: ControlGate,
    pub tgl_record_show_cursor: ControlGate,
    pub radio_after_video: [ControlGate; 2],
    pub combo_video_save_name_format: ControlGate,
    pub btn_pick_video_save_dir: ControlGate,
    pub btn_open_video_save_dir: ControlGate,

    // Tab 4: Giao diện / Appearance
    pub swatch_smart_colors: [ControlGate; 6],
    pub btn_smart_custom_color: ControlGate,
    pub swatch_video_colors: [ControlGate; 6],
    pub btn_video_custom_color: ControlGate,
    pub seg_smart_border_solid: ControlGate,
    pub seg_smart_border_dashed: ControlGate,
    pub tgl_smart_border_glow: ControlGate,
    pub slider_smart_glow_size: ControlGate,
    pub seg_theme_win11: ControlGate,
    pub seg_theme_mac: ControlGate,
    pub seg_theme_gnome: ControlGate,
    pub seg_theme_huawei: ControlGate,
    pub seg_pos_reset_each: ControlGate,
    pub seg_pos_remember_last: ControlGate,

    // Tab 5: Chung / General (gồm cả Giới thiệu) + Đáy Sidebar ([Cập nhật] [VI/EN] [◐/☀/🌙])
    pub tgl_start_with_windows: ControlGate,
    pub tgl_start_minimized: ControlGate,
    pub tgl_close_to_tray: ControlGate,
    pub combo_theme_mode: ControlGate,
    pub combo_language: ControlGate,
    pub btn_open_config_json: ControlGate,
    pub btn_open_config_reg: ControlGate,
    pub btn_open_github: ControlGate,
    pub btn_open_releases: ControlGate,
    pub btn_report_issue: ControlGate,
    pub btn_check_update: ControlGate,
    pub btn_cycle_language: ControlGate,
    pub btn_cycle_theme_mode: ControlGate,

    // Footer
    pub btn_reset_defaults: ControlGate,
}

pub fn compute_hub_ui_gates(state: &HubRuntimeState) -> HubUiGates {
    let lang = state.draft_config.ui_lang();
    let t = Tr(lang);
    let is_dirty = state.draft_config != state.saved_config;
    let matches_factory = state.draft_config == AppConfig::factory_default();
    let save_dir_valid = is_valid_save_dir_path(&state.draft_config.save_directory);
    let video_save_dir_valid = is_valid_save_dir_path(&state.draft_config.video_save_directory);

    let busy_reason = if state.overlay_active {
        Some(t.gate_overlay_open())
    } else if state.video_recording_active {
        Some(t.gate_video_recording_active())
    } else if state.handoff_busy {
        Some(t.gate_processing())
    } else if state.folder_dialog_open {
        Some(t.gate_folder_dialog_open())
    } else if state.recording_slot.is_some() {
        Some(t.gate_recording_hotkey())
    } else {
        None
    };

    let nav_gate = || -> ControlGate {
        if state.recording_slot.is_some() {
            ControlGate::locked(t.gate_cancel_record_before_tab())
        } else if state.folder_dialog_open {
            ControlGate::locked(t.gate_folder_dialog_open())
        } else {
            ControlGate::open("")
        }
    };

    let gate_open_or_busy = || -> ControlGate {
        match busy_reason {
            Some(r) => ControlGate::locked(r),
            None => ControlGate::open(""),
        }
    };

    let hk_toggle_gate = || -> ControlGate {
        if let Some(r) = busy_reason {
            ControlGate::locked(r)
        } else if state.app_paused {
            ControlGate::locked(t.gate_app_paused())
        } else {
            ControlGate::open("")
        }
    };

    let btn_quit_app = if state.overlay_active {
        ControlGate::locked(t.gate_overlay_open())
    } else if state.video_recording_active {
        ControlGate::locked(t.gate_video_recording_active())
    } else if state.handoff_busy {
        ControlGate::locked(t.gate_processing())
    } else if state.folder_dialog_open {
        ControlGate::locked(t.gate_folder_dialog_open())
    } else if state.update_busy {
        ControlGate::locked(t.gate_update_busy())
    } else {
        ControlGate::open(t.tip_quit_app())
    };

    let btn_hk_slots = std::array::from_fn(|i| {
        let slot = CaptureHotkeySlot::ALL[i];
        if state.overlay_active {
            ControlGate::locked(t.gate_overlay_open())
        } else if state.video_recording_active {
            ControlGate::locked(t.gate_video_recording_active())
        } else if state.handoff_busy {
            ControlGate::locked(t.gate_processing())
        } else if state.folder_dialog_open {
            ControlGate::locked(t.gate_folder_dialog_open())
        } else if state.app_paused {
            ControlGate::locked(t.gate_app_paused())
        } else if state.recording_slot == Some(slot) {
            ControlGate::open_highlighted(t.hk_recording_prompt())
        } else if state.recording_slot.is_some() {
            ControlGate::locked(t.gate_recording_other_row())
        } else {
            ControlGate::open("")
        }
    });

    let radio_after_screenshot = std::array::from_fn(|i| {
        let act = AfterScreenshotAction::ALL[i];
        if let Some(r) = busy_reason {
            ControlGate::locked(r)
        } else if matches!(act, AfterScreenshotAction::OpenSnippingToolNow)
            && !state.snipping_tool_available
        {
            ControlGate::locked(t.gate_snipping_tool_missing())
        } else {
            ControlGate::open("")
        }
    });

    let radio_after_video = std::array::from_fn(|_| gate_open_or_busy());

    let btn_pick_save_dir = if state.folder_dialog_open {
        ControlGate::locked(t.gate_folder_dialog_open())
    } else {
        gate_open_or_busy()
    };

    let btn_open_save_dir = if let Some(r) = busy_reason {
        ControlGate::locked(r)
    } else if !save_dir_valid {
        ControlGate::locked(t.gate_save_dir_missing())
    } else {
        ControlGate::open("")
    };

    let btn_pick_video_save_dir = if state.folder_dialog_open {
        ControlGate::locked(t.gate_folder_dialog_open())
    } else {
        gate_open_or_busy()
    };

    let btn_open_video_save_dir = if let Some(r) = busy_reason {
        ControlGate::locked(r)
    } else if !video_save_dir_valid {
        ControlGate::locked(t.gate_video_save_dir_missing())
    } else {
        ControlGate::open("")
    };

    let btn_reset_defaults = if let Some(r) = busy_reason {
        ControlGate::locked(r)
    } else if matches_factory {
        ControlGate::locked(t.gate_already_default())
    } else {
        ControlGate::open(t.tip_reset_defaults())
    };

    let btn_check_update = if state.update_busy {
        ControlGate::locked(t.gate_update_busy())
    } else if let Some(r) = busy_reason {
        ControlGate::locked(r)
    } else {
        ControlGate::open(t.tip_check_update())
    };

    let btn_cycle_language = if let Some(r) = busy_reason {
        ControlGate::locked(r)
    } else {
        ControlGate::open(t.tip_cycle_language(state.draft_config.language.dropdown_label(lang)))
    };

    let btn_cycle_theme_mode = if let Some(r) = busy_reason {
        ControlGate::locked(r)
    } else {
        ControlGate::open(t.tip_cycle_theme_mode(state.draft_config.theme_mode.label(lang)))
    };

    let slider_smart_glow_size = if let Some(r) = busy_reason {
        ControlGate::locked(r)
    } else if !state.draft_config.smart_border_glow {
        ControlGate::locked(t.gate_glow_disabled())
    } else {
        ControlGate::open("")
    };

    HubUiGates {
        is_dirty_vs_saved: is_dirty,
        nav_tab_hotkeys: nav_gate(),
        nav_tab_screenshot: nav_gate(),
        nav_tab_screen_record: nav_gate(),
        nav_tab_appearance: nav_gate(),
        nav_tab_general: nav_gate(),
        btn_quit_app,
        tgl_intercept_prtscn: hk_toggle_gate(),
        tgl_intercept_win_shift_s: hk_toggle_gate(),
        btn_hk_slots,
        combo_default_mode: gate_open_or_busy(),
        seg_flow_capture_now: gate_open_or_busy(),
        seg_flow_blur: gate_open_or_busy(),
        seg_flow_quick_notes: gate_open_or_busy(),
        tgl_ctrl_click_multi_win: hk_toggle_gate(),
        tgl_capture_show_cursor: gate_open_or_busy(),
        seg_corner_transparent: gate_open_or_busy(),
        seg_corner_white: gate_open_or_busy(),
        seg_shadow_remove: gate_open_or_busy(),
        seg_shadow_keep: gate_open_or_busy(),
        radio_after_screenshot,
        combo_save_name_format: gate_open_or_busy(),
        btn_pick_save_dir,
        btn_open_save_dir,
        tgl_record_sys_audio: gate_open_or_busy(),
        tgl_record_mic_audio: gate_open_or_busy(),
        tgl_record_show_cursor: gate_open_or_busy(),
        radio_after_video,
        combo_video_save_name_format: gate_open_or_busy(),
        btn_pick_video_save_dir,
        btn_open_video_save_dir,
        swatch_smart_colors: std::array::from_fn(|_| gate_open_or_busy()),
        btn_smart_custom_color: gate_open_or_busy(),
        swatch_video_colors: std::array::from_fn(|_| gate_open_or_busy()),
        btn_video_custom_color: gate_open_or_busy(),
        seg_smart_border_solid: gate_open_or_busy(),
        seg_smart_border_dashed: gate_open_or_busy(),
        tgl_smart_border_glow: gate_open_or_busy(),
        slider_smart_glow_size,
        seg_theme_win11: gate_open_or_busy(),
        seg_theme_mac: gate_open_or_busy(),
        seg_theme_gnome: gate_open_or_busy(),
        seg_theme_huawei: gate_open_or_busy(),
        seg_pos_reset_each: gate_open_or_busy(),
        seg_pos_remember_last: gate_open_or_busy(),
        tgl_start_with_windows: gate_open_or_busy(),
        tgl_start_minimized: gate_open_or_busy(),
        tgl_close_to_tray: gate_open_or_busy(),
        combo_theme_mode: gate_open_or_busy(),
        combo_language: gate_open_or_busy(),
        btn_open_config_json: gate_open_or_busy(),
        btn_open_config_reg: gate_open_or_busy(),
        btn_open_github: nav_gate(),
        btn_open_releases: nav_gate(),
        btn_report_issue: nav_gate(),
        btn_check_update,
        btn_cycle_language,
        btn_cycle_theme_mode,
        btn_reset_defaults,
    }
}

#[derive(Debug, Clone, Copy)]
pub struct OverlayGateInput {
    pub lang: UiLang,
    pub has_valid_selection: bool,
    pub snipping_tool_available: bool,
    pub handoff_busy: bool,
    /// `0`: Tắt · `1`: Khoanh khung (Chữ nhật / Elip) · `2`: Khoanh tự do
    pub highlight_mode: u8,
    pub thinking_tool_active: bool,
    pub undo_count: usize,
    pub redo_count: usize,
}

#[derive(Debug, Clone)]
pub struct OverlayUiGates {
    pub act_annotate_highlight: ControlGate,
    pub act_annotate_thinking: ControlGate,
    pub act_undo_annotation: ControlGate,
    pub act_redo_annotation: ControlGate,
    pub act_open_snip_ocr: ControlGate,
    pub act_copy_only: ControlGate,
    pub act_save_png: ControlGate,
    pub act_reselect: ControlGate,
    pub act_cancel: ControlGate,
}

pub fn compute_overlay_ui_gates(inp: OverlayGateInput) -> OverlayUiGates {
    let t = Tr(inp.lang);
    if inp.handoff_busy {
        let msg = t.gate_processing();
        return OverlayUiGates {
            act_annotate_highlight: ControlGate::locked(msg),
            act_annotate_thinking: ControlGate::locked(msg),
            act_undo_annotation: ControlGate::locked(msg),
            act_redo_annotation: ControlGate::locked(msg),
            act_open_snip_ocr: ControlGate::locked(msg),
            act_copy_only: ControlGate::locked(msg),
            act_save_png: ControlGate::locked(msg),
            act_reselect: ControlGate::locked(msg),
            act_cancel: ControlGate::locked(msg),
        };
    }

    if !inp.has_valid_selection {
        let msg = t.gate_no_selection();
        return OverlayUiGates {
            act_annotate_highlight: ControlGate::locked(msg),
            act_annotate_thinking: ControlGate::locked(msg),
            act_undo_annotation: ControlGate::locked(msg),
            act_redo_annotation: ControlGate::locked(msg),
            act_open_snip_ocr: ControlGate::locked(msg),
            act_copy_only: ControlGate::locked(msg),
            act_save_png: ControlGate::locked(msg),
            act_reselect: ControlGate::locked(msg),
            act_cancel: ControlGate::open(t.tip_close_esc()),
        };
    }

    let act_annotate_highlight = if inp.highlight_mode > 0 {
        ControlGate::open_highlighted(t.tip_annotate_highlight(inp.highlight_mode))
    } else {
        ControlGate::open(t.tip_annotate_highlight(0))
    };

    let act_annotate_thinking = if inp.thinking_tool_active {
        ControlGate::open_highlighted(t.tip_annotate_thinking(true))
    } else {
        ControlGate::open(t.tip_annotate_thinking(false))
    };

    let act_undo_annotation = if inp.undo_count > 0 {
        ControlGate::open(t.tip_undo_annotation())
    } else {
        ControlGate::locked(t.gate_no_annotations_to_undo())
    };

    let act_redo_annotation = if inp.redo_count > 0 {
        ControlGate::open(t.tip_redo_annotation())
    } else {
        ControlGate::locked(t.gate_no_annotations_to_redo())
    };

    let act_open_snip_ocr = if inp.snipping_tool_available {
        ControlGate::open_highlighted(t.tip_open_snip_enter_theme())
    } else {
        ControlGate::locked(t.gate_snipping_tool_missing())
    };

    let act_copy_only = if !inp.snipping_tool_available {
        ControlGate::open_highlighted(t.tip_ok_copy())
    } else {
        ControlGate::open(t.tip_ok_copy())
    };

    OverlayUiGates {
        act_annotate_highlight,
        act_annotate_thinking,
        act_undo_annotation,
        act_redo_annotation,
        act_open_snip_ocr,
        act_copy_only,
        act_save_png: ControlGate::open(t.tip_save_png_ctrl_s()),
        act_reselect: ControlGate::open(t.tip_retake_right_click()),
        act_cancel: ControlGate::open(t.tip_close_esc()),
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RecorderHudGateInput {
    pub lang: UiLang,
    pub sys_audio_on: bool,
    pub mic_audio_on: bool,
    pub is_paused: bool,
    pub finalizing_busy: bool,
}

#[derive(Debug, Clone)]
pub struct RecorderHudUiGates {
    pub drag_grip: ControlGate,
    pub toggle_sys_audio: ControlGate,
    pub toggle_mic_audio: ControlGate,
    pub toggle_pause: ControlGate,
    pub stop_and_finish: ControlGate,
    pub discard_recording: ControlGate,
}

pub fn compute_recorder_hud_gates(inp: RecorderHudGateInput) -> RecorderHudUiGates {
    let t = Tr(inp.lang);
    if inp.finalizing_busy {
        let msg = t.gate_finalizing_video();
        return RecorderHudUiGates {
            drag_grip: ControlGate::locked(msg),
            toggle_sys_audio: ControlGate::locked(msg),
            toggle_mic_audio: ControlGate::locked(msg),
            toggle_pause: ControlGate::locked(msg),
            stop_and_finish: ControlGate::locked(msg),
            discard_recording: ControlGate::locked(msg),
        };
    }

    RecorderHudUiGates {
        drag_grip: ControlGate::open(t.tip_drag_bar()),
        toggle_sys_audio: ControlGate::open(t.tip_sys_audio_state(inp.sys_audio_on)),
        toggle_mic_audio: ControlGate::open(t.tip_mic_audio_state(inp.mic_audio_on)),
        toggle_pause: ControlGate::open(t.tip_hud_pause_resume(inp.is_paused)),
        stop_and_finish: ControlGate::open_highlighted(t.tip_hud_stop_finish()),
        discard_recording: ControlGate::open(t.tip_hud_discard()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::PostCaptureTheme;

    #[test]
    fn dirty_gate_tracks_changes_and_factory_reset() {
        let base = AppConfig::factory_default();
        let mut st = HubRuntimeState {
            saved_config: base.clone(),
            draft_config: base,
            app_paused: false,
            overlay_active: false,
            video_recording_active: false,
            handoff_busy: false,
            recording_slot: None,
            folder_dialog_open: false,
            update_busy: false,
            snipping_tool_available: true,
        };

        let g_clean = compute_hub_ui_gates(&st);
        assert!(!g_clean.is_dirty_vs_saved);
        assert!(!g_clean.btn_reset_defaults.enabled);
        assert_eq!(st.draft_config.smart_border_glow_size, 40);
        assert!(st.draft_config.ctrl_click_multi_window);
        assert!(!st.draft_config.capture_show_cursor);
        assert!(st.draft_config.record_show_cursor);
        assert!(g_clean.tgl_ctrl_click_multi_win.enabled);
        assert!(g_clean.tgl_capture_show_cursor.enabled);
        assert!(g_clean.btn_cycle_language.enabled);
        assert!(!g_clean.btn_cycle_language.tooltip.is_empty());
        assert!(g_clean.btn_cycle_theme_mode.enabled);
        assert!(!g_clean.btn_cycle_theme_mode.tooltip.is_empty());
        assert!(st.draft_config.after_video_action.auto_opens_video_trim());
        assert!(st.draft_config.after_screenshot_action.sends_notification());
        assert_ne!(st.draft_config.save_directory, st.draft_config.video_save_directory);
        assert!(g_clean.tgl_record_show_cursor.enabled);
        assert!(g_clean.radio_after_screenshot.iter().all(|c| c.enabled));
        assert!(g_clean.radio_after_video.iter().all(|c| c.enabled));
        assert!(g_clean.btn_pick_video_save_dir.enabled);
        assert!(g_clean.btn_open_video_save_dir.enabled);
        assert!(g_clean.tgl_record_sys_audio.enabled);
        assert!(g_clean.swatch_video_colors[0].enabled);
        assert!(g_clean.btn_video_custom_color.enabled);

        st.draft_config.video_save_directory.clear();
        let g_invalid_vid_dir = compute_hub_ui_gates(&st);
        assert!(!g_invalid_vid_dir.btn_open_video_save_dir.enabled);
        assert!(!g_invalid_vid_dir.btn_open_video_save_dir.tooltip.is_empty());
        assert!(g_invalid_vid_dir.btn_open_save_dir.enabled);

        st.draft_config.video_border_rgb = 0x10B981;
        let g_vid_dirty = compute_hub_ui_gates(&st);
        assert!(g_vid_dirty.is_dirty_vs_saved);
        assert!(g_vid_dirty.btn_reset_defaults.enabled);

        st.draft_config.post_capture_theme = PostCaptureTheme::HuaweiHarmony;
        let g_dirty = compute_hub_ui_gates(&st);
        assert!(g_dirty.is_dirty_vs_saved);
        assert!(g_dirty.btn_reset_defaults.enabled);
    }

    #[test]
    fn busy_gate_locks_controls_during_capture() {
        let base = AppConfig::factory_default();
        let st = HubRuntimeState {
            saved_config: base.clone(),
            draft_config: base,
            app_paused: false,
            overlay_active: true,
            video_recording_active: false,
            handoff_busy: false,
            recording_slot: None,
            folder_dialog_open: false,
            update_busy: false,
            snipping_tool_available: true,
        };
        let g = compute_hub_ui_gates(&st);
        assert!(!g.tgl_start_with_windows.enabled);
        assert!(!g.seg_theme_mac.enabled);
        assert!(!g.radio_after_screenshot[0].enabled);
        assert!(!g.radio_after_video[0].enabled);
        assert!(!g.swatch_video_colors[0].enabled);
        assert!(!g.btn_video_custom_color.enabled);
        assert!(!g.btn_quit_app.enabled);
    }

    #[test]
    fn paused_gate_locks_hotkeys_with_reason_but_allows_quit() {
        let base = AppConfig::factory_default();
        let st = HubRuntimeState {
            saved_config: base.clone(),
            draft_config: base,
            app_paused: true,
            overlay_active: false,
            video_recording_active: false,
            handoff_busy: false,
            recording_slot: None,
            folder_dialog_open: false,
            update_busy: false,
            snipping_tool_available: true,
        };
        let g = compute_hub_ui_gates(&st);
        assert!(!g.tgl_intercept_prtscn.enabled);
        assert!(!g.tgl_intercept_win_shift_s.enabled);
        assert!(!g.tgl_ctrl_click_multi_win.enabled);
        assert!(!g.btn_hk_slots[0].enabled);
        assert!(!g.tgl_intercept_prtscn.tooltip.is_empty());
        assert!(g.btn_quit_app.enabled);
    }

    #[test]
    fn recorder_hud_gates_lock_during_finalization_and_explain_audio_toggles() {
        let g_live = compute_recorder_hud_gates(RecorderHudGateInput {
            lang: UiLang::Vi,
            sys_audio_on: true,
            mic_audio_on: false,
            is_paused: false,
            finalizing_busy: false,
        });
        assert!(g_live.stop_and_finish.enabled);
        assert!(g_live.stop_and_finish.highlight_recommended);
        assert!(g_live.toggle_sys_audio.tooltip.contains("Đang bật"));
        assert!(g_live.toggle_mic_audio.tooltip.contains("Đang tắt"));

        let g_fin = compute_recorder_hud_gates(RecorderHudGateInput {
            lang: UiLang::Vi,
            sys_audio_on: true,
            mic_audio_on: false,
            is_paused: false,
            finalizing_busy: true,
        });
        assert!(!g_fin.stop_and_finish.enabled);
        assert!(!g_fin.toggle_pause.enabled);
        assert!(!g_fin.stop_and_finish.tooltip.is_empty());
    }

    #[test]
    fn overlay_compat_gate_highlights_copy_fallback_when_snipping_tool_missing() {
        let g = compute_overlay_ui_gates(OverlayGateInput {
            lang: UiLang::En,
            has_valid_selection: true,
            snipping_tool_available: false,
            handoff_busy: false,
            highlight_mode: 0,
            thinking_tool_active: false,
            undo_count: 0,
            redo_count: 0,
        });
        assert!(!g.act_open_snip_ocr.enabled);
        assert!(g.act_copy_only.enabled);
        assert!(g.act_copy_only.highlight_recommended);
        assert!(g.act_annotate_highlight.enabled);
        assert!(g.act_annotate_thinking.enabled);
        assert!(!g.act_undo_annotation.enabled);
        assert!(!g.act_undo_annotation.tooltip.is_empty());
        assert!(!g.act_redo_annotation.enabled);
        assert!(!g.act_redo_annotation.tooltip.is_empty());

        let g_with_ann = compute_overlay_ui_gates(OverlayGateInput {
            lang: UiLang::Vi,
            has_valid_selection: true,
            snipping_tool_available: true,
            handoff_busy: false,
            highlight_mode: 2,
            thinking_tool_active: false,
            undo_count: 2,
            redo_count: 1,
        });
        assert!(g_with_ann.act_annotate_highlight.highlight_recommended);
        assert!(g_with_ann.act_undo_annotation.enabled);
        assert!(g_with_ann.act_redo_annotation.enabled);
    }
}
