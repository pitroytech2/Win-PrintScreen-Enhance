use serde::{Deserialize, Serialize};

#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

/// Tùy chọn ngôn ngữ lưu trong cấu hình (`System` = tự động theo ngôn ngữ hiển thị của Windows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AppLang {
    #[default]
    System,
    Vi,
    En,
}

/// Ngôn ngữ hiển thị thực tế sau khi phân giải `AppLang`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiLang {
    Vi,
    En,
}

impl AppLang {
    pub const ALL: [AppLang; 3] = [AppLang::System, AppLang::Vi, AppLang::En];

    pub fn resolve(self) -> UiLang {
        match self {
            AppLang::System => detect_windows_ui_lang(),
            AppLang::Vi => UiLang::Vi,
            AppLang::En => UiLang::En,
        }
    }

    pub fn as_reg_str(self) -> &'static str {
        match self {
            AppLang::System => "System",
            AppLang::Vi => "Vi",
            AppLang::En => "En",
        }
    }

    pub fn from_reg_str(s: &str) -> Self {
        match s.trim() {
            "Vi" | "vi" | "vi-VN" => AppLang::Vi,
            "En" | "en" | "en-US" => AppLang::En,
            _ => AppLang::System,
        }
    }

    pub fn dropdown_label(self, ui: UiLang) -> &'static str {
        match (self, ui) {
            (AppLang::System, UiLang::Vi) => "Theo Windows",
            (AppLang::System, UiLang::En) => "Use system setting",
            (AppLang::Vi, _) => "Tiếng Việt",
            (AppLang::En, _) => "English",
        }
    }

    pub fn fluent_glyph(self) -> &'static str {
        match self {
            AppLang::System => "\u{E774}", // Globe
            AppLang::Vi | AppLang::En => "\u{F2B7}", // LocaleLanguage
        }
    }
}

/// Phát hiện ngôn ngữ giao diện Windows hiện tại (`LANG_VIETNAMESE = 0x2A`).
pub fn detect_windows_ui_lang() -> UiLang {
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    let primary = lang_id & 0x03FF;
    if primary == 0x002A {
        UiLang::Vi
    } else {
        UiLang::En
    }
}

/// Bộ từ điển giao diện chuẩn hóa ASD-STE100 (ngắn gọn, nhất quán động từ, không mở ngoặc song ngữ thừa).
/// Kiểm tra đầy đủ 100% khóa ở thời điểm biên dịch (`rustc` exhaustive match).
#[derive(Debug, Clone, Copy)]
pub struct Tr(pub UiLang);

#[allow(dead_code)]
impl Tr {
    // ── Điều hướng & Khung cửa sổ Cài đặt ──
    pub fn tab_hotkeys(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Phím tắt",
            UiLang::En => "Shortcuts",
        }
    }

    pub fn tab_when_capturing(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Khi chụp",
            UiLang::En => "Capture",
        }
    }

    pub fn tab_after_capture(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Sau khi chụp",
            UiLang::En => "After capture",
        }
    }

    pub fn tab_appearance(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Giao diện",
            UiLang::En => "Appearance",
        }
    }

    pub fn tab_general(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chung",
            UiLang::En => "General",
        }
    }

    pub fn tab_about(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Giới thiệu",
            UiLang::En => "About",
        }
    }

    pub fn btn_quit_app(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Thoát ứng dụng",
            UiLang::En => "Quit app",
        }
    }

    pub fn btn_reset_defaults(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Khôi phục mặc định",
            UiLang::En => "Reset defaults",
        }
    }

    pub fn footer_autosave_idle(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Tự động lưu vào Registry và config.json",
            UiLang::En => "Auto-saved to Registry and config.json",
        }
    }

    pub fn status_saved_ok(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đã lưu cài đặt.",
            UiLang::En => "Settings saved.",
        }
    }

    pub fn status_defaults_restored(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đã khôi phục cài đặt mặc định.",
            UiLang::En => "Default settings restored.",
        }
    }

    // ── Tab 1: Phím tắt / Shortcuts ──
    pub fn row_use_printscreen(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Dùng phím PrintScreen",
            UiLang::En => "Use PrintScreen key",
        }
    }

    pub fn row_use_win_shift_s(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Dùng tổ hợp Win + Shift + S",
            UiLang::En => "Use Win + Shift + S",
        }
    }

    pub fn hk_slot_smart(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chụp thông minh",
            UiLang::En => "Smart select",
        }
    }

    pub fn hk_slot_rectangle(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chụp vùng chữ nhật",
            UiLang::En => "Rectangle snip",
        }
    }

    pub fn hk_slot_window(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chụp cửa sổ",
            UiLang::En => "Window snip",
        }
    }

    pub fn hk_slot_fullscreen(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chụp toàn màn hình",
            UiLang::En => "Full-screen snip",
        }
    }

    pub fn hk_slot_freeform(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chụp vùng tự do",
            UiLang::En => "Freeform snip",
        }
    }

    pub fn hk_slot_video(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Quay màn hình",
            UiLang::En => "Screen recording",
        }
    }

    pub fn hk_unassigned(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Không dùng",
            UiLang::En => "None",
        }
    }

    pub fn hk_recording_btn(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Nhấn phím...",
            UiLang::En => "Press keys...",
        }
    }

    pub fn hk_recording_prompt(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Nhấn tổ hợp phím mới · Delete để xóa · Esc để hủy",
            UiLang::En => "Press shortcut · Delete to clear · Esc to cancel",
        }
    }

    pub fn hk_need_modifier_hint(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Giữ Ctrl, Alt hoặc Shift kèm phím (hoặc dùng F1–F12).",
            UiLang::En => "Hold Ctrl, Alt, or Shift with a key (or press F1–F12).",
        }
    }

    pub fn hk_cleared_for(self, mode_name: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Đã xóa phím tắt: {}.", mode_name),
            UiLang::En => format!("Cleared shortcut: {}.", mode_name),
        }
    }

    // ── Kiểu chụp (Dùng chung Dropdown Cài đặt & Menu Overlay) ──
    pub fn mode_smart(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chụp thông minh",
            UiLang::En => "Smart select",
        }
    }

    pub fn mode_rectangle(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Vùng chữ nhật",
            UiLang::En => "Rectangle",
        }
    }

    pub fn mode_window(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Cửa sổ",
            UiLang::En => "Window",
        }
    }

    pub fn mode_fullscreen(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Toàn màn hình",
            UiLang::En => "Full screen",
        }
    }

    pub fn mode_freeform(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Vùng tự do",
            UiLang::En => "Freeform",
        }
    }

    // ── Tab 2: Khi chụp / Capture ──
    pub fn row_default_capture_mode(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chế độ chụp mặc định",
            UiLang::En => "Default capture mode",
        }
    }

    pub fn sec_after_selecting_area(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Sau khi chọn vùng chụp",
            UiLang::En => "After selecting area",
        }
    }

    pub fn row_copy_only(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chỉ chép vào Clipboard",
            UiLang::En => "Copy to clipboard only",
        }
    }

    pub fn row_copy_and_adjust(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chép vào Clipboard và hiện thanh chỉnh sửa",
            UiLang::En => "Copy to clipboard and show toolbar",
        }
    }

    pub fn sec_window_capture(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Khi chụp cửa sổ",
            UiLang::En => "Window capture",
        }
    }

    pub fn row_window_corner_bg(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Nền góc bo tròn",
            UiLang::En => "Rounded-corner background",
        }
    }

    pub fn seg_corner_transparent(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Trong suốt",
            UiLang::En => "Transparent",
        }
    }

    pub fn seg_corner_white(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Màu trắng",
            UiLang::En => "White",
        }
    }

    pub fn row_window_shadow(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đổ bóng cửa sổ",
            UiLang::En => "Window drop shadow",
        }
    }

    pub fn seg_shadow_remove(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Bỏ bóng",
            UiLang::En => "Remove",
        }
    }

    pub fn seg_shadow_keep(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Giữ bóng",
            UiLang::En => "Keep",
        }
    }

    // ── Tab 3: Sau khi chụp / After capture ──
    pub fn row_send_notification(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Hiện thông báo sau khi chụp",
            UiLang::En => "Show notification after capture",
        }
    }

    pub fn row_auto_open_snipping_tool(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Mở ngay trong Snipping Tool",
            UiLang::En => "Open immediately in Snipping Tool",
        }
    }

    pub fn row_auto_save_png(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Tự động lưu tệp PNG",
            UiLang::En => "Auto-save screenshots as PNG",
        }
    }

    pub fn row_save_name_format(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Định dạng tên tệp",
            UiLang::En => "File name format",
        }
    }

    pub fn fmt_date_seq_label(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Ngày tháng + STT",
            UiLang::En => "Date + sequence",
        }
    }

    pub fn fmt_datetime_full_label(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Ngày giờ đầy đủ",
            UiLang::En => "Full date & time",
        }
    }

    pub fn fmt_prefix_datetime_label(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Screenshot + Ngày giờ",
            UiLang::En => "Screenshot + Date & time",
        }
    }

    pub fn fmt_win_seq_label(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Screenshot + STT",
            UiLang::En => "Screenshot + sequence",
        }
    }

    pub fn fmt_preview_date_seq(self, ymd: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Ví dụ: {}.png (trùng tên tự thêm (2), (3)...)", ymd),
            UiLang::En => format!("Example: {}.png (adds (2), (3) if duplicate)", ymd),
        }
    }

    pub fn fmt_preview_datetime_full(self, ymd_hms: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Ví dụ: {}.png", ymd_hms),
            UiLang::En => format!("Example: {}.png", ymd_hms),
        }
    }

    pub fn fmt_preview_prefix_datetime(self, ymd_hms: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Ví dụ: Screenshot_{}.png", ymd_hms),
            UiLang::En => format!("Example: Screenshot_{}.png", ymd_hms),
        }
    }

    pub fn fmt_preview_win_seq(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Ví dụ: Screenshot (1).png, Screenshot (2).png...",
            UiLang::En => "Example: Screenshot (1).png, Screenshot (2).png...",
        }
    }

    pub fn row_save_folder(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Thư mục lưu",
            UiLang::En => "Save folder",
        }
    }

    pub fn btn_browse_folder(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chọn...",
            UiLang::En => "Browse...",
        }
    }

    pub fn btn_open(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Mở",
            UiLang::En => "Open",
        }
    }

    // ── Tab 4: Giao diện / Appearance ──
    pub fn row_app_theme(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chế độ màu",
            UiLang::En => "App theme",
        }
    }

    pub fn theme_mode_system(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Theo Windows",
            UiLang::En => "Use system setting",
        }
    }

    pub fn theme_mode_light(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Sáng",
            UiLang::En => "Light",
        }
    }

    pub fn theme_mode_dark(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Tối",
            UiLang::En => "Dark",
        }
    }

    pub fn row_top_bar_style(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Khung chọn chế độ chụp",
            UiLang::En => "Top capture bar",
        }
    }

    pub fn top_bar_default_win11(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Như mặc định",
            UiLang::En => "Windows 11 default",
        }
    }

    pub fn row_post_capture_toolbar(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Khung chọn sau khi chụp (Phím T đổi nhanh)",
            UiLang::En => "Post-capture toolbar (Press T to switch)",
        }
    }

    pub fn row_bar_position_memory(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Vị trí khung chọn ở lần chụp tiếp",
            UiLang::En => "Toolbar position on next capture",
        }
    }

    pub fn seg_pos_reset(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Về mặc định",
            UiLang::En => "Reset",
        }
    }

    pub fn seg_pos_remember(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Nhớ lần trước",
            UiLang::En => "Remember",
        }
    }

    pub fn sec_smart_border(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Viền Chụp thông minh",
            UiLang::En => "Smart Select border",
        }
    }

    pub fn sec_app_during_capture(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Khi chọn vùng chụp",
            UiLang::En => "During capture",
        }
    }

    pub fn sec_app_after_capture(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Sau khi chọn vùng chụp",
            UiLang::En => "After capture",
        }
    }

    pub fn row_smart_border_color(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Màu viền khung bắt",
            UiLang::En => "Border color",
        }
    }

    pub fn btn_custom_color(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Màu khác...",
            UiLang::En => "Custom...",
        }
    }

    pub fn row_smart_border_style(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Kiểu đường bao quanh",
            UiLang::En => "Border line style",
        }
    }

    pub fn seg_border_solid(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Nét liền",
            UiLang::En => "Solid",
        }
    }

    pub fn seg_border_dashed(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Nét đứt",
            UiLang::En => "Dashed",
        }
    }

    pub fn row_smart_border_glow(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Hiệu ứng phát sáng viền (Glow)",
            UiLang::En => "Border glow effect",
        }
    }

    pub fn row_smart_glow_thickness(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Độ dày hiệu ứng Glow",
            UiLang::En => "Glow thickness",
        }
    }

    pub fn gate_glow_disabled(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Hãy bật Hiệu ứng phát sáng viền (Glow) để chỉnh độ dày.",
            UiLang::En => "Turn on Border glow effect to adjust thickness.",
        }
    }

    // ── Tab 5: Chung / General ──
    pub fn row_language(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Ngôn ngữ hiển thị",
            UiLang::En => "Display language",
        }
    }

    pub fn row_start_with_windows(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Khởi động cùng Windows",
            UiLang::En => "Start with Windows",
        }
    }

    pub fn row_start_minimized(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Khởi động thu nhỏ vào khay hệ thống",
            UiLang::En => "Start minimized to system tray",
        }
    }

    pub fn row_close_to_tray(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Thu nhỏ vào khay khi đóng cửa sổ",
            UiLang::En => "Minimize to tray when closing window",
        }
    }

    pub fn row_config_storage(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Nơi lưu cấu hình",
            UiLang::En => "Configuration storage",
        }
    }

    pub fn btn_open_file(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Mở tệp",
            UiLang::En => "Open file",
        }
    }

    // ── Tab 6: Giới thiệu / About ──
    pub fn about_author_license_sub(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Phát triển bởi PitroyTech · Miễn phí & Mã nguồn mở (MIT License)",
            UiLang::En => "Developed by PitroyTech · Free & Open Source (MIT License)",
        }
    }

    pub fn row_github_community(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Mã nguồn, bản phát hành & góp ý",
            UiLang::En => "Source code, releases & feedback",
        }
    }

    pub fn btn_open_github(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "GitHub",
            UiLang::En => "GitHub",
        }
    }

    pub fn btn_open_releases(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Bản phát hành",
            UiLang::En => "Releases",
        }
    }

    pub fn btn_report_issue(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Báo lỗi",
            UiLang::En => "Issues",
        }
    }

    // ── Cập nhật thủ công (Manual Self-Updater) ──
    pub fn sec_software_update(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Cập nhật phần mềm",
            UiLang::En => "Software update",
        }
    }

    pub fn row_current_version(self, ver: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Phiên bản hiện tại: v{}", ver),
            UiLang::En => format!("Current version: v{}", ver),
        }
    }

    pub fn upd_sub_idle(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chỉ kiểm tra khi nhấn nút · Tự tải và thay thế tệp hiện tại nếu có bản mới",
            UiLang::En => "Manual check only · Auto-downloads and replaces current file if newer",
        }
    }

    pub fn upd_sub_checking(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đang kiểm tra bản mới trên GitHub...",
            UiLang::En => "Checking GitHub Releases...",
        }
    }

    pub fn upd_sub_uptodate(self, ver: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Bạn đang dùng bản mới nhất ({}).", ver),
            UiLang::En => format!("You are on the latest version ({}).", ver),
        }
    }

    pub fn upd_sub_downloading(self, ver: &str, pct: u8) -> String {
        match self.0 {
            UiLang::Vi => format!("Đang tải bản cập nhật {}... {}%", ver, pct),
            UiLang::En => format!("Downloading update {}... {}%", ver, pct),
        }
    }

    pub fn upd_sub_restarting(self, ver: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Đang thay thế tệp và khởi động lại bản {}...", ver),
            UiLang::En => format!("Replacing executable and restarting {}...", ver),
        }
    }

    pub fn btn_check_update(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Kiểm tra cập nhật",
            UiLang::En => "Check for updates",
        }
    }

    pub fn btn_checking_update(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đang kiểm tra...",
            UiLang::En => "Checking...",
        }
    }

    pub fn btn_downloading_pct(self, pct: u8) -> String {
        match self.0 {
            UiLang::Vi => format!("Đang tải {}%", pct),
            UiLang::En => format!("Downloading {}%", pct),
        }
    }

    pub fn status_post_updated(self, ver: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Đã cập nhật thành công lên v{}.", ver),
            UiLang::En => format!("Updated successfully to v{}.", ver),
        }
    }

    pub fn upd_err_network(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Không kết nối được GitHub. Hãy kiểm tra mạng.",
            UiLang::En => "Cannot reach GitHub. Check your internet connection.",
        }
    }

    pub fn upd_err_no_public_release(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chưa có bản phát hành công khai trên GitHub.",
            UiLang::En => "No public release available on GitHub yet.",
        }
    }

    pub fn upd_err_http(self, code: u32) -> String {
        match self.0 {
            UiLang::Vi => format!("Máy chủ GitHub trả về mã HTTP {}.", code),
            UiLang::En => format!("GitHub returned HTTP status {}.", code),
        }
    }

    pub fn upd_err_invalid_response(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Dữ liệu phản hồi từ GitHub không hợp lệ.",
            UiLang::En => "Invalid release metadata from GitHub.",
        }
    }

    pub fn upd_err_asset_missing(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Không tìm thấy tệp .exe trong bản phát hành mới.",
            UiLang::En => "No .exe asset found in the latest release.",
        }
    }

    pub fn upd_err_download_failed(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Tải tệp cập nhật thất bại.",
            UiLang::En => "Failed to download update binary.",
        }
    }

    pub fn upd_err_corrupt_binary(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Tệp tải về không hợp lệ (đã hủy thay thế an toàn).",
            UiLang::En => "Downloaded file is invalid (aborted safely).",
        }
    }

    pub fn upd_err_checksum_mismatch(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Sai mã kiểm tra SHA-256 (đã hủy thay thế an toàn).",
            UiLang::En => "SHA-256 checksum mismatch (aborted safely).",
        }
    }

    pub fn upd_err_write_denied(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Không có quyền ghi tại thư mục chứa tệp .exe hiện tại.",
            UiLang::En => "No write permission in the current .exe folder.",
        }
    }

    // ── Menu Khay hệ thống (System Tray) ──
    pub fn tray_take_screenshot(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chụp màn hình (PrtScn)",
            UiLang::En => "Take screenshot (PrtScn)",
        }
    }

    pub fn tray_settings(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Cài đặt",
            UiLang::En => "Settings",
        }
    }

    pub fn tray_enable_hotkeys(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Bật PrintScreen & Win+Shift+S",
            UiLang::En => "Enable PrintScreen & Win+Shift+S",
        }
    }

    pub fn tray_quit(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Thoát",
            UiLang::En => "Quit",
        }
    }

    // ── Cổng trạng thái & Tooltip (UI Gates + Overlay) ──
    pub fn gate_processing(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đang xử lý...",
            UiLang::En => "Processing...",
        }
    }

    pub fn gate_overlay_open(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Màn hình chụp đang mở.",
            UiLang::En => "Capture overlay is open.",
        }
    }

    pub fn gate_recording_hotkey(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đang ghi phím tắt (Esc để hủy).",
            UiLang::En => "Recording shortcut (Esc to cancel).",
        }
    }

    pub fn gate_recording_other_row(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đang ghi phím tắt ở dòng khác.",
            UiLang::En => "Recording shortcut on another row.",
        }
    }

    pub fn gate_cancel_record_before_tab(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Nhấn Esc hủy ghi phím tắt trước khi chuyển mục.",
            UiLang::En => "Press Esc to cancel shortcut recording first.",
        }
    }

    pub fn gate_snipping_tool_missing(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chưa cài Windows 11 Snipping Tool.",
            UiLang::En => "Windows 11 Snipping Tool is not installed.",
        }
    }

    pub fn gate_folder_dialog_open(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Hộp thoại chọn thư mục đang mở.",
            UiLang::En => "Folder picker is already open.",
        }
    }

    pub fn gate_save_dir_missing(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Thư mục lưu chưa tồn tại.",
            UiLang::En => "Save folder does not exist yet.",
        }
    }

    pub fn gate_already_default(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đang ở cấu hình mặc định.",
            UiLang::En => "Already using default settings.",
        }
    }

    pub fn gate_color_picker_active(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đang bật Ống hút màu.",
            UiLang::En => "Color picker is active.",
        }
    }

    pub fn gate_no_selection(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chưa chọn vùng chụp.",
            UiLang::En => "No capture area selected.",
        }
    }

    // ── Nhãn nút & Tooltip trên Lớp phủ Chụp / Quay (Overlay) ──
    pub fn tip_drag_bar(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Kéo để di chuyển · Nhấp đúp về mặc định",
            UiLang::En => "Drag to move · Double-click to reset",
        }
    }

    pub fn tip_switch_to_snip(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chuyển sang chụp ảnh",
            UiLang::En => "Switch to snipping",
        }
    }

    pub fn tip_record_screen(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Quay màn hình",
            UiLang::En => "Record screen",
        }
    }

    pub fn tip_record_fullscreen(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chọn quay toàn màn hình",
            UiLang::En => "Select full screen for recording",
        }
    }

    pub fn tip_snip_mode(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chế độ chụp",
            UiLang::En => "Snipping mode",
        }
    }

    pub fn tip_toggle_toolbar(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Hiện thanh chỉnh sửa sau khi chọn vùng",
            UiLang::En => "Show toolbar after selecting area",
        }
    }

    pub fn tip_color_picker(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Hút mã màu #HEX",
            UiLang::En => "Pick color (#HEX)",
        }
    }

    pub fn tip_text_extractor(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Trích xuất chữ (OCR)",
            UiLang::En => "Extract text (OCR)",
        }
    }

    pub fn tip_close_esc(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đóng (Esc)",
            UiLang::En => "Close (Esc)",
        }
    }

    pub fn tip_open_snip_enter_theme(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Mở Snipping Tool (Enter · Phím T đổi giao diện)",
            UiLang::En => "Open in Snipping Tool (Enter · T to switch style)",
        }
    }

    pub fn tip_save_png_ctrl_s(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Lưu PNG (Ctrl + S)",
            UiLang::En => "Save PNG (Ctrl + S)",
        }
    }

    pub fn tip_retake_right_click(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chụp lại (Chuột phải)",
            UiLang::En => "Retake (Right-click)",
        }
    }

    pub fn tip_start_video_enter(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Bắt đầu quay trong Windows 11 (Enter)",
            UiLang::En => "Start recording in Windows 11 (Enter)",
        }
    }

    pub fn tip_switch_region_to_photo(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chuyển vùng này sang Chụp ảnh",
            UiLang::En => "Switch selection to photo snip",
        }
    }

    pub fn tip_reselect_video_area(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chọn lại vùng quay (Chuột phải)",
            UiLang::En => "Reselect recording area (Right-click)",
        }
    }

    pub fn tip_open_snip_enter(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Mở Snipping Tool (Enter)",
            UiLang::En => "Open in Snipping Tool (Enter)",
        }
    }

    pub fn tip_copy_and_close_enter(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Sao chép và đóng (Enter)",
            UiLang::En => "Copy and close (Enter)",
        }
    }

    pub fn ov_btn_start(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Bắt đầu",
            UiLang::En => "Start",
        }
    }

    pub fn ov_btn_copy(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Sao chép",
            UiLang::En => "Copy",
        }
    }

    pub fn ov_btn_save(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Lưu",
            UiLang::En => "Save",
        }
    }

    pub fn ov_btn_retake(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chụp lại",
            UiLang::En => "Retake",
        }
    }

    pub fn ov_btn_ocr(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Nhận chữ OCR",
            UiLang::En => "Extract text",
        }
    }

    pub fn ov_btn_done(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Xong",
            UiLang::En => "Done",
        }
    }

    pub fn ov_fallback_window_title(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Cửa sổ",
            UiLang::En => "Window",
        }
    }

    pub fn ov_color_copied_title(self, hex: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Đã chép mã màu {}", hex),
            UiLang::En => format!("Copied color {}", hex),
        }
    }

    pub fn ov_color_copied_sub(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Nhấn Ctrl + V để dán.",
            UiLang::En => "Press Ctrl + V to paste.",
        }
    }

    pub fn status_sent_video(self, w: i32, h: i32) -> String {
        match self.0 {
            UiLang::Vi => format!("Đã chuyển vùng {}×{} px sang Quay màn hình", w, h),
            UiLang::En => format!("Sent {}×{} px area to Screen Recorder", w, h),
        }
    }

    pub fn status_opened_snip(self, w: u32, h: u32) -> String {
        match self.0 {
            UiLang::Vi => format!("Đã mở {}×{} px trong Snipping Tool", w, h),
            UiLang::En => format!("Opened {}×{} px in Snipping Tool", w, h),
        }
    }

    pub fn status_saved_img(self, w: u32, h: u32) -> String {
        match self.0 {
            UiLang::Vi => format!("Đã lưu ảnh {}×{} px", w, h),
            UiLang::En => format!("Saved {}×{} px screenshot", w, h),
        }
    }

    pub fn status_saved_named_img(self, fname: &str, w: u32, h: u32) -> String {
        match self.0 {
            UiLang::Vi => format!("Đã lưu {} ({}×{} px)", fname, w, h),
            UiLang::En => format!("Saved {} ({}×{} px)", fname, w, h),
        }
    }

    pub fn status_copied_img(self, w: u32, h: u32) -> String {
        match self.0 {
            UiLang::Vi => format!("Đã chép {}×{} px vào Clipboard", w, h),
            UiLang::En => format!("Copied {}×{} px to clipboard", w, h),
        }
    }

    pub fn status_captured_img(self, w: u32, h: u32) -> String {
        match self.0 {
            UiLang::Vi => format!("Đã chụp vùng {}×{} px", w, h),
            UiLang::En => format!("Captured {}×{} px area", w, h),
        }
    }

    // ── Thông báo Windows 11 Hero Toast (Chuẩn chữ gốc Snipping Tool) ──
    pub fn toast_copied_title(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đã chép ảnh chụp vào Clipboard",
            UiLang::En => "Screenshot copied to clipboard",
        }
    }

    pub fn toast_saved_title(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đã lưu ảnh chụp màn hình",
            UiLang::En => "Screenshot saved",
        }
    }

    pub fn toast_captured_title(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đã chụp màn hình",
            UiLang::En => "Screenshot captured",
        }
    }

    pub fn toast_autosave_off_sub(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Tự động lưu đang tắt.",
            UiLang::En => "Automatic save is turned off.",
        }
    }

    pub fn toast_saved_file_sub(self, filename: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Đã lưu: {}", filename),
            UiLang::En => format!("Saved: {}", filename),
        }
    }

    pub fn toast_btn_open_snipping_tool(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Mở trong Snipping Tool",
            UiLang::En => "Open in Snipping Tool",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn en_vi_catalog_has_non_empty_ste100_strings() {
        for lang in [UiLang::Vi, UiLang::En] {
            let t = Tr(lang);
            let samples = [
                t.tab_hotkeys(),
                t.tab_when_capturing(),
                t.tab_after_capture(),
                t.tab_appearance(),
                t.tab_general(),
                t.btn_quit_app(),
                t.btn_reset_defaults(),
                t.row_use_printscreen(),
                t.row_use_win_shift_s(),
                t.hk_slot_smart(),
                t.hk_slot_rectangle(),
                t.hk_slot_window(),
                t.hk_slot_fullscreen(),
                t.hk_slot_freeform(),
                t.hk_slot_video(),
                t.row_default_capture_mode(),
                t.sec_after_selecting_area(),
                t.row_copy_only(),
                t.row_copy_and_adjust(),
                t.row_send_notification(),
                t.row_auto_open_snipping_tool(),
                t.row_auto_save_png(),
                t.row_save_folder(),
                t.row_app_theme(),
                t.row_top_bar_style(),
                t.row_post_capture_toolbar(),
                t.row_bar_position_memory(),
                t.row_language(),
                t.row_start_with_windows(),
                t.row_start_minimized(),
                t.row_close_to_tray(),
                t.row_config_storage(),
                t.toast_copied_title(),
                t.toast_autosave_off_sub(),
                t.toast_btn_open_snipping_tool(),
            ];
            for s in samples {
                assert!(!s.trim().is_empty());
            }
        }
        assert_ne!(Tr(UiLang::Vi).tab_hotkeys(), Tr(UiLang::En).tab_hotkeys());
        assert_ne!(
            Tr(UiLang::Vi).toast_copied_title(),
            Tr(UiLang::En).toast_copied_title()
        );
    }
}
