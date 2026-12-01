use crate::config::{is_valid_save_dir_path, AppConfig, CaptureHotkeySlot};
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
    pub snipping_tool_available: bool,
    pub handoff_busy: bool,
    pub color_picker_active: bool,
    pub video_mode: bool,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct TopBarUiGates {
    pub drag_grip: ControlGate,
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
            drag_grip: ControlGate::locked(msg),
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
        drag_grip: ControlGate::open(t.tip_drag_bar()),
        seg_snip: if inp.video_mode {
            ControlGate::open(t.tip_switch_to_snip())
        } else {
            ControlGate::open("")
        },
        seg_record: if !inp.snipping_tool_available {
            ControlGate::locked(t.gate_snipping_tool_missing())
        } else if inp.video_mode {
            ControlGate::open("")
        } else {
            ControlGate::open(t.tip_record_screen())
        },
        video_full_screen: if inp.snipping_tool_available {
            ControlGate::open(t.tip_record_fullscreen())
        } else {
            ControlGate::locked(t.gate_snipping_tool_missing())
        },
        mode_dropdown: ControlGate::open(t.tip_snip_mode()),
        toggle_adjust: if inp.color_picker_active {
            ControlGate::locked(t.gate_color_picker_active())
        } else {
            ControlGate::open(t.tip_toggle_toolbar())
        },
        color_picker: ControlGate::open(t.tip_color_picker()),
        text_extractor: if inp.snipping_tool_available {
            ControlGate::open(t.tip_text_extractor())
        } else {
            ControlGate::locked(t.gate_snipping_tool_missing())
        },
        close_btn: ControlGate::open(t.tip_close_esc()),
    }
}

#[derive(Debug, Clone)]
pub struct HubRuntimeState {
    pub saved_config: AppConfig,
    pub draft_config: AppConfig,
    pub overlay_active: bool,
    pub handoff_busy: bool,
    pub recording_slot: Option<CaptureHotkeySlot>,
    pub folder_dialog_open: bool,
    pub update_busy: bool,
    pub snipping_tool_available: bool,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct HubUiGates {
    pub is_dirty_vs_saved: bool,
    pub nav_tab_hotkeys: ControlGate,
    pub nav_tab_when_capturing: ControlGate,
    pub nav_tab_after_capture: ControlGate,
    pub nav_tab_appearance: ControlGate,
    pub nav_tab_general: ControlGate,
    pub nav_tab_about: ControlGate,
    pub btn_quit_app: ControlGate,

    // Tab 1: Phím tắt / Shortcuts
    pub tgl_intercept_prtscn: ControlGate,
    pub tgl_intercept_win_shift_s: ControlGate,
    pub btn_hk_slots: [ControlGate; 6],

    // Tab 2: Khi chụp / Capture
    pub combo_default_mode: ControlGate,
    pub tgl_flow_copy_only: ControlGate,
    pub tgl_flow_copy_and_adjust: ControlGate,
    pub seg_corner_transparent: ControlGate,
    pub seg_corner_white: ControlGate,
    pub seg_shadow_remove: ControlGate,
    pub seg_shadow_keep: ControlGate,

    // Tab 3: Sau khi chụp / After capture
    pub tgl_send_win_notification: ControlGate,
    pub tgl_auto_open_snip: ControlGate,
    pub tgl_auto_save_file: ControlGate,
    pub combo_save_name_format: ControlGate,
    pub btn_pick_save_dir: ControlGate,
    pub btn_open_save_dir: ControlGate,

    // Tab 4: Giao diện / Appearance
    pub combo_theme_mode: ControlGate,
    pub combo_top_bar_style: ControlGate,
    pub seg_theme_win11: ControlGate,
    pub seg_theme_mac: ControlGate,
    pub seg_theme_gnome: ControlGate,
    pub seg_theme_huawei: ControlGate,
    pub seg_pos_reset_each: ControlGate,
    pub seg_pos_remember_last: ControlGate,
    pub swatch_smart_colors: [ControlGate; 6],
    pub btn_smart_custom_color: ControlGate,
    pub seg_smart_border_solid: ControlGate,
    pub seg_smart_border_dashed: ControlGate,
    pub tgl_smart_border_glow: ControlGate,
    pub slider_smart_glow_size: ControlGate,

    // Tab 5: Chung / General & Tab 6: Giới thiệu / About
    pub combo_language: ControlGate,
    pub tgl_start_with_windows: ControlGate,
    pub tgl_start_minimized: ControlGate,
    pub tgl_close_to_tray: ControlGate,
    pub btn_open_config_json: ControlGate,
    pub btn_open_config_reg: ControlGate,
    pub btn_open_github: ControlGate,
    pub btn_open_releases: ControlGate,
    pub btn_report_issue: ControlGate,
    pub btn_check_update: ControlGate,

    // Footer
    pub btn_reset_defaults: ControlGate,
}

pub fn compute_hub_ui_gates(state: &HubRuntimeState) -> HubUiGates {
    let lang = state.draft_config.ui_lang();
    let t = Tr(lang);
    let is_dirty = state.draft_config != state.saved_config;
    let matches_factory = state.draft_config == AppConfig::factory_default();
    let save_dir_valid = is_valid_save_dir_path(&state.draft_config.save_directory);

    let busy_reason = if state.overlay_active {
        Some(t.gate_overlay_open())
    } else if state.handoff_busy {
        Some(t.gate_processing())
    } else if state.recording_slot.is_some() {
        Some(t.gate_recording_hotkey())
    } else {
        None
    };

    let nav_gate = || -> ControlGate {
        if state.recording_slot.is_some() {
            ControlGate::locked(t.gate_cancel_record_before_tab())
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

    let btn_quit_app = if state.overlay_active || state.handoff_busy {
        ControlGate::locked(t.gate_processing())
    } else {
        ControlGate::open("")
    };

    let btn_hk_slots = std::array::from_fn(|i| {
        let slot = CaptureHotkeySlot::ALL[i];
        if state.overlay_active {
            ControlGate::locked(t.gate_overlay_open())
        } else if state.handoff_busy {
            ControlGate::locked(t.gate_processing())
        } else if state.recording_slot == Some(slot) {
            ControlGate::open_highlighted(t.hk_recording_prompt())
        } else if state.recording_slot.is_some() {
            ControlGate::locked(t.gate_recording_other_row())
        } else {
            ControlGate::open("")
        }
    });

    let tgl_auto_open_snip = if !state.snipping_tool_available {
        ControlGate::locked(t.gate_snipping_tool_missing())
    } else {
        gate_open_or_busy()
    };

    let btn_pick_save_dir = if state.folder_dialog_open {
        ControlGate::locked(t.gate_folder_dialog_open())
    } else {
        gate_open_or_busy()
    };

    let btn_open_save_dir = if state.recording_slot.is_some() {
        ControlGate::locked(t.gate_recording_hotkey())
    } else if !save_dir_valid {
        ControlGate::locked(t.gate_save_dir_missing())
    } else {
        ControlGate::open("")
    };

    let btn_reset_defaults = if let Some(r) = busy_reason {
        ControlGate::locked(r)
    } else if matches_factory {
        ControlGate::locked(t.gate_already_default())
    } else {
        ControlGate::open("")
    };

    let btn_check_update = if state.update_busy {
        ControlGate::locked(t.gate_processing())
    } else if let Some(r) = busy_reason {
        ControlGate::locked(r)
    } else {
        ControlGate::open(t.upd_sub_idle())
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
        nav_tab_when_capturing: nav_gate(),
        nav_tab_after_capture: nav_gate(),
        nav_tab_appearance: nav_gate(),
        nav_tab_general: nav_gate(),
        nav_tab_about: nav_gate(),
        btn_quit_app,
        tgl_intercept_prtscn: gate_open_or_busy(),
        tgl_intercept_win_shift_s: gate_open_or_busy(),
        btn_hk_slots,
        combo_default_mode: gate_open_or_busy(),
        tgl_flow_copy_only: gate_open_or_busy(),
        tgl_flow_copy_and_adjust: gate_open_or_busy(),
        seg_corner_transparent: gate_open_or_busy(),
        seg_corner_white: gate_open_or_busy(),
        seg_shadow_remove: gate_open_or_busy(),
        seg_shadow_keep: gate_open_or_busy(),
        tgl_send_win_notification: gate_open_or_busy(),
        tgl_auto_open_snip,
        tgl_auto_save_file: gate_open_or_busy(),
        combo_save_name_format: gate_open_or_busy(),
        btn_pick_save_dir,
        btn_open_save_dir,
        combo_theme_mode: gate_open_or_busy(),
        combo_top_bar_style: gate_open_or_busy(),
        seg_theme_win11: gate_open_or_busy(),
        seg_theme_mac: gate_open_or_busy(),
        seg_theme_gnome: gate_open_or_busy(),
        seg_theme_huawei: gate_open_or_busy(),
        seg_pos_reset_each: gate_open_or_busy(),
        seg_pos_remember_last: gate_open_or_busy(),
        swatch_smart_colors: std::array::from_fn(|_| gate_open_or_busy()),
        btn_smart_custom_color: gate_open_or_busy(),
        seg_smart_border_solid: gate_open_or_busy(),
        seg_smart_border_dashed: gate_open_or_busy(),
        tgl_smart_border_glow: gate_open_or_busy(),
        slider_smart_glow_size,
        combo_language: gate_open_or_busy(),
        tgl_start_with_windows: gate_open_or_busy(),
        tgl_start_minimized: gate_open_or_busy(),
        tgl_close_to_tray: gate_open_or_busy(),
        btn_open_config_json: gate_open_or_busy(),
        btn_open_config_reg: gate_open_or_busy(),
        btn_open_github: nav_gate(),
        btn_open_releases: nav_gate(),
        btn_report_issue: nav_gate(),
        btn_check_update,
        btn_reset_defaults,
    }
}

#[derive(Debug, Clone, Copy)]
pub struct OverlayGateInput {
    pub lang: UiLang,
    pub has_valid_selection: bool,
    pub snipping_tool_available: bool,
    pub handoff_busy: bool,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct OverlayUiGates {
    pub post_drag_grip: ControlGate,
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
            post_drag_grip: ControlGate::locked(msg),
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
            post_drag_grip: ControlGate::open(""),
            act_open_snip_ocr: ControlGate::locked(msg),
            act_copy_only: ControlGate::locked(msg),
            act_save_png: ControlGate::locked(msg),
            act_reselect: ControlGate::locked(msg),
            act_cancel: ControlGate::open(t.tip_close_esc()),
        };
    }

    let act_open_snip_ocr = if inp.snipping_tool_available {
        ControlGate::open_highlighted(t.tip_open_snip_enter_theme())
    } else {
        ControlGate::locked(t.gate_snipping_tool_missing())
    };

    let act_copy_only = if !inp.snipping_tool_available {
        ControlGate::open_highlighted("Ctrl + C")
    } else {
        ControlGate::open("Ctrl + C")
    };

    OverlayUiGates {
        post_drag_grip: ControlGate::open(t.tip_drag_bar()),
        act_open_snip_ocr,
        act_copy_only,
        act_save_png: ControlGate::open(t.tip_save_png_ctrl_s()),
        act_reselect: ControlGate::open(t.tip_retake_right_click()),
        act_cancel: ControlGate::open(t.tip_close_esc()),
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
            overlay_active: false,
            handoff_busy: false,
            recording_slot: None,
            folder_dialog_open: false,
            update_busy: false,
            snipping_tool_available: true,
        };

        let g_clean = compute_hub_ui_gates(&st);
        assert!(!g_clean.is_dirty_vs_saved);
        assert!(!g_clean.btn_reset_defaults.enabled);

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
            overlay_active: true,
            handoff_busy: false,
            recording_slot: None,
            folder_dialog_open: false,
            update_busy: false,
            snipping_tool_available: true,
        };
        let g = compute_hub_ui_gates(&st);
        assert!(!g.tgl_start_with_windows.enabled);
        assert!(!g.seg_theme_mac.enabled);
        assert!(!g.tgl_send_win_notification.enabled);
    }

    #[test]
    fn overlay_compat_gate_highlights_copy_fallback_when_snipping_tool_missing() {
        let g = compute_overlay_ui_gates(OverlayGateInput {
            lang: UiLang::En,
            has_valid_selection: true,
            snipping_tool_available: false,
            handoff_busy: false,
        });
        assert!(!g.act_open_snip_ocr.enabled);
        assert!(g.act_copy_only.enabled);
        assert!(g.act_copy_only.highlight_recommended);
    }
}
