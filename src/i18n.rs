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

    pub fn short_badge(self) -> &'static str {
        match self.resolve() {
            UiLang::Vi => "VI",
            UiLang::En => "EN",
        }
    }

    pub fn toggle_en_vi(self) -> Self {
        match self.resolve() {
            UiLang::Vi => AppLang::En,
            UiLang::En => AppLang::Vi,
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

impl Tr {
    // ── Điều hướng & Khung cửa sổ Cài đặt ──
    pub fn tab_hotkeys(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Phím tắt",
            UiLang::En => "Shortcuts",
        }
    }

    pub fn tab_screenshot(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chụp ảnh",
            UiLang::En => "Screenshot",
        }
    }

    pub fn tab_screen_record(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Quay phim",
            UiLang::En => "Recording",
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

    pub fn row_ctrl_click_multi_win(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Giữ Ctrl và nhấp để chọn nhiều cửa sổ",
            UiLang::En => "Hold Ctrl and click to select multiple windows",
        }
    }

    pub fn sub_ctrl_click_multi_win(self) -> &'static str {
        match self.0 {
            UiLang::Vi => {
                "Chỉ ở Chụp thông minh & Chụp cửa sổ · Phần ngoài các cửa sổ tự động trong suốt"
            }
            UiLang::En => {
                "Smart Select & Window snip only · Areas outside selected windows stay transparent"
            }
        }
    }

    pub fn hk_slot_smart(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chụp thông minh",
            UiLang::En => "Smart Select",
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
            UiLang::En => "Smart Select",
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

    // ── Tab 2: Khi chụp / quay ──
    pub fn row_default_capture_mode(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chế độ chụp ảnh mặc định",
            UiLang::En => "Default screenshot mode",
        }
    }

    pub fn row_capture_show_cursor(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chụp cả con trỏ chuột",
            UiLang::En => "Include mouse cursor in screenshots",
        }
    }

    pub fn row_record_sys_audio(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Thu âm thanh hệ thống (Loa máy)",
            UiLang::En => "Record system audio",
        }
    }

    pub fn row_record_mic_audio(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Thu âm Microphone",
            UiLang::En => "Record microphone",
        }
    }

    pub fn row_record_show_cursor(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Hiển thị con trỏ chuột khi quay",
            UiLang::En => "Show mouse cursor when recording",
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

    // ── Định dạng tên tệp lưu (.png / .mp4) ──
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

    pub fn fmt_preview_png_date_seq(self, ymd: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Ví dụ: {}.png (trùng thêm (2), (3)...)", ymd),
            UiLang::En => format!("Example: {}.png (adds (2), (3)...)", ymd),
        }
    }

    pub fn fmt_preview_png_datetime_full(self, ymd_hms: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Ví dụ: {}.png", ymd_hms),
            UiLang::En => format!("Example: {}.png", ymd_hms),
        }
    }

    pub fn fmt_preview_png_prefix_datetime(self, ymd_hms: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Ví dụ: Screenshot_{}.png", ymd_hms),
            UiLang::En => format!("Example: Screenshot_{}.png", ymd_hms),
        }
    }

    pub fn fmt_preview_png_win_seq(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Ví dụ: Screenshot (1).png, Screenshot (2).png...",
            UiLang::En => "Example: Screenshot (1).png, Screenshot (2).png...",
        }
    }

    pub fn fmt_preview_mp4_date_seq(self, ymd: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Ví dụ: {}.mp4 (trùng thêm (2), (3)...)", ymd),
            UiLang::En => format!("Example: {}.mp4 (adds (2), (3)...)", ymd),
        }
    }

    pub fn fmt_preview_mp4_datetime_full(self, ymd_hms: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Ví dụ: {}.mp4", ymd_hms),
            UiLang::En => format!("Example: {}.mp4", ymd_hms),
        }
    }

    pub fn fmt_preview_mp4_prefix_datetime(self, ymd_hms: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Ví dụ: Recording_{}.mp4", ymd_hms),
            UiLang::En => format!("Example: Recording_{}.mp4", ymd_hms),
        }
    }

    pub fn fmt_preview_mp4_win_seq(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Ví dụ: Recording (1).mp4, Recording (2).mp4...",
            UiLang::En => "Example: Recording (1).mp4, Recording (2).mp4...",
        }
    }

    pub fn sec_hk_custom_modes(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Phím tắt gọi nhanh từng chế độ",
            UiLang::En => "Mode-specific shortcuts",
        }
    }

    pub fn row_after_area_selected(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Sau khi chọn vùng chụp",
            UiLang::En => "After selecting area",
        }
    }

    pub fn seg_flow_capture_now(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chụp ngay",
            UiLang::En => "Capture now",
        }
    }

    pub fn seg_flow_blur(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Làm mờ chữ, ảnh",
            UiLang::En => "Blur text, images",
        }
    }

    pub fn seg_flow_open_notes(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Mở Ghi chú nhanh",
            UiLang::En => "Open Quick notes",
        }
    }

    pub fn seg_flow_quick_notes(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Ghi chú nhanh",
            UiLang::En => "Quick notes",
        }
    }

    pub fn sec_screenshot_details(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chi tiết khi chụp ảnh",
            UiLang::En => "Screenshot details",
        }
    }

    pub fn sec_after_screenshot_only(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Sau khi chụp ảnh xong",
            UiLang::En => "After capture",
        }
    }

    pub fn sec_image_storage(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Lưu trữ ảnh (.png)",
            UiLang::En => "Image storage (.png)",
        }
    }

    pub fn after_shot_notify_snip(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Nhấn thông báo để mở Snipping Tool",
            UiLang::En => "Click the notification to open Snipping Tool",
        }
    }

    pub fn after_shot_open_snip_now(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Mở ngay Snipping Tool",
            UiLang::En => "Open Snipping Tool immediately",
        }
    }

    pub fn after_shot_clipboard_only(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chỉ sao chép vào Clipboard",
            UiLang::En => "Copy to clipboard only",
        }
    }

    pub fn after_shot_save_image_now(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Tạo và lưu ảnh ngay",
            UiLang::En => "Create and save image immediately",
        }
    }

    pub fn row_image_save_name_format(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Định dạng đặt tên tệp ảnh",
            UiLang::En => "Image file name format",
        }
    }

    pub fn sec_after_recording_only(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Sau khi quay xong",
            UiLang::En => "After recording",
        }
    }

    pub fn sec_video_storage(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Lưu trữ video (.mp4)",
            UiLang::En => "Video storage (.mp4)",
        }
    }

    pub fn after_vid_open_trim_now(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Mở ngay trình cắt video",
            UiLang::En => "Open the video trimmer immediately",
        }
    }

    pub fn after_vid_save_video_now(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Tạo và lưu video ngay",
            UiLang::En => "Create and save video immediately",
        }
    }

    pub fn row_video_save_name_format(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Định dạng đặt tên tệp video",
            UiLang::En => "Video file name format",
        }
    }

    pub fn sec_border_appearance(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Viền vùng chọn (chụp ảnh và quay phim)",
            UiLang::En => "Selection border (screenshots and recordings)",
        }
    }

    pub fn sec_toolbar_appearance(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Thanh công cụ",
            UiLang::En => "Toolbar",
        }
    }

    pub fn sec_app_theme_and_lang(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Giao diện & Ngôn ngữ ứng dụng",
            UiLang::En => "App theme & Language",
        }
    }

    pub fn row_app_theme_mode(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chế độ màu giao diện",
            UiLang::En => "App color theme",
        }
    }

    pub fn sec_settings_storage(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Lưu cài đặt",
            UiLang::En => "Settings storage",
        }
    }

    pub fn sec_about_app(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Giới thiệu",
            UiLang::En => "About",
        }
    }

    pub fn tip_cycle_language(self, cur: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Ngôn ngữ: {} (Nhấp để đổi Tiếng Việt / English)", cur),
            UiLang::En => format!("Language: {} (Click to switch English / Tiếng Việt)", cur),
        }
    }

    pub fn status_language_switched(self, cur: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Đã chuyển ngôn ngữ sang {}.", cur),
            UiLang::En => format!("Switched display language to {}.", cur),
        }
    }

    pub fn row_save_folder(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Thư mục lưu ảnh (.png)",
            UiLang::En => "Screenshot folder (.png)",
        }
    }

    pub fn row_video_save_folder(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Thư mục lưu video (.mp4)",
            UiLang::En => "Recording folder (.mp4)",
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

    // ── Chế độ màu Sáng/Tối & Giao diện khung chụp ──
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

    pub fn row_post_capture_toolbar(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Kiểu thanh công cụ (nhấn T để đổi)",
            UiLang::En => "Toolbar style (press T to switch)",
        }
    }

    pub fn row_bar_position_memory(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Vị trí thanh công cụ khi chụp lần tới",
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

    pub fn row_smart_border_color(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Màu viền chụp ảnh",
            UiLang::En => "Screenshot border color",
        }
    }

    pub fn row_video_border_color(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Màu viền quay phim",
            UiLang::En => "Video border color",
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
            UiLang::En => "Turn on the border glow effect to adjust thickness.",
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
            UiLang::Vi => "PitroyTech · Mã nguồn MIT · Mô hình OCR: Apache 2.0",
            UiLang::En => "PitroyTech · MIT code · OCR models: Apache 2.0",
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
            UiLang::Vi => "Cập nhật",
            UiLang::En => "Update",
        }
    }

    pub fn btn_checking_update(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đang kiểm...",
            UiLang::En => "Checking...",
        }
    }

    pub fn btn_downloading_pct(self, pct: u8) -> String {
        match self.0 {
            UiLang::Vi => format!("Tải {}%", pct),
            UiLang::En => format!("{}%", pct),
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

    pub fn tray_start_with_windows(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Khởi động cùng Windows",
            UiLang::En => "Start with Windows",
        }
    }

    pub fn tray_pause_app(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Tạm dừng Win PrintScreen Enhance",
            UiLang::En => "Pause Win PrintScreen Enhance",
        }
    }

    pub fn tray_quit(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Thoát",
            UiLang::En => "Quit",
        }
    }

    pub fn status_paused_restored_win(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đã tạm dừng · Đã trả lại phím chụp gốc cho Windows.",
            UiLang::En => "Paused · Restored screenshot shortcuts to Windows.",
        }
    }

    pub fn status_resumed_active(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đã tiếp tục bắt phím chụp màn hình.",
            UiLang::En => "Resumed screenshot shortcuts.",
        }
    }

    pub fn status_autostart_on(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đã bật Khởi động cùng Windows.",
            UiLang::En => "Enabled Start with Windows.",
        }
    }

    pub fn status_autostart_off(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đã tắt Khởi động cùng Windows.",
            UiLang::En => "Disabled Start with Windows.",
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
            UiLang::Vi => "Đường dẫn thư mục lưu ảnh không hợp lệ.",
            UiLang::En => "Screenshot save folder path is invalid.",
        }
    }

    pub fn gate_video_save_dir_missing(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đường dẫn thư mục lưu video không hợp lệ.",
            UiLang::En => "Video save folder path is invalid.",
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
            UiLang::Vi => "Đang bật công cụ lấy màu.",
            UiLang::En => "Color picker is active.",
        }
    }

    pub fn gate_no_selection(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chưa chọn vùng chụp.",
            UiLang::En => "No capture area selected.",
        }
    }

    pub fn gate_app_paused(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đang tạm dừng — Bỏ chọn 'Tạm dừng' ở menu khay hệ thống để chỉnh phím tắt.",
            UiLang::En => "Paused — Uncheck 'Pause' in the tray menu to edit shortcuts.",
        }
    }

    pub fn gate_update_busy(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đang kiểm tra hoặc tải bản cập nhật — vui lòng chờ hoàn tất.",
            UiLang::En => "Update in progress — please wait.",
        }
    }

    pub fn gate_video_recording_active(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đang quay màn hình — Hãy nhấn Dừng quay trước.",
            UiLang::En => "Screen recording in progress — Stop recording first.",
        }
    }

    pub fn gate_finalizing_video(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đang đóng gói video MP4...",
            UiLang::En => "Finalizing MP4 video...",
        }
    }

    pub fn tray_stop_recording(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "⏹ Dừng quay màn hình",
            UiLang::En => "⏹ Stop screen recording",
        }
    }

    pub fn tip_quit_app(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Thoát hẳn ứng dụng và trả lại phím chụp gốc cho Windows",
            UiLang::En => "Quit app and restore default Windows shortcuts",
        }
    }

    pub fn tip_reset_defaults(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Khôi phục toàn bộ cài đặt về mặc định xuất xưởng",
            UiLang::En => "Reset all settings to factory defaults",
        }
    }

    pub fn tip_check_update(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Kiểm tra và tự cập nhật bản mới từ GitHub",
            UiLang::En => "Check for updates on GitHub",
        }
    }

    pub fn tip_cycle_theme_mode(self, mode_label: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Chế độ màu: {} · Nhấp để đổi Sáng / Tối / Theo Windows", mode_label),
            UiLang::En => format!("Theme: {} · Click to switch Light / Dark / System", mode_label),
        }
    }

    pub fn status_theme_switched(self, mode_label: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Chế độ màu: {}.", mode_label),
            UiLang::En => format!("App theme: {}.", mode_label),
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
            UiLang::Vi => "Quay màn hình (Chụp thông minh)",
            UiLang::En => "Record screen (Smart Select)",
        }
    }

    pub fn tip_sys_audio_state(self, enabled: bool) -> &'static str {
        match (self.0, enabled) {
            (UiLang::Vi, true) => "Thu âm thanh hệ thống: Đang bật (Nhấp để tắt)",
            (UiLang::Vi, false) => "Thu âm thanh hệ thống: Đang tắt (Nhấp để bật)",
            (UiLang::En, true) => "System audio: On (Click to mute)",
            (UiLang::En, false) => "System audio: Muted (Click to unmute)",
        }
    }

    pub fn tip_mic_audio_state(self, enabled: bool) -> &'static str {
        match (self.0, enabled) {
            (UiLang::Vi, true) => "Thu âm Microphone: Đang bật (Nhấp để tắt)",
            (UiLang::Vi, false) => "Thu âm Microphone: Đang tắt (Nhấp để bật)",
            (UiLang::En, true) => "Microphone: On (Click to mute)",
            (UiLang::En, false) => "Microphone: Muted (Click to unmute)",
        }
    }

    pub fn tip_hud_pause_resume(self, paused: bool) -> &'static str {
        match (self.0, paused) {
            (UiLang::Vi, false) => "Tạm dừng quay",
            (UiLang::Vi, true) => "Tiếp tục quay",
            (UiLang::En, false) => "Pause recording",
            (UiLang::En, true) => "Resume recording",
        }
    }

    pub fn tip_hud_stop_finish(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Dừng và lưu video MP4",
            UiLang::En => "Stop and save MP4 video",
        }
    }

    pub fn tip_hud_discard(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Hủy bỏ và xóa bản quay này",
            UiLang::En => "Discard recording",
        }
    }

    pub fn hud_btn_stop(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Dừng",
            UiLang::En => "Stop",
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

    pub fn blur_text_auto(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Xóa chữ tự động",
            UiLang::En => "Auto text blur",
        }
    }

    pub fn blur_text_manual(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Xóa chữ thủ công",
            UiLang::En => "Manual text blur",
        }
    }

    pub fn unblur_text(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Bỏ mờ chữ",
            UiLang::En => "Unblur text",
        }
    }

    pub fn blur_image(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Làm mờ ảnh",
            UiLang::En => "Blur image",
        }
    }

    pub fn unblur_image(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Bỏ mờ ảnh",
            UiLang::En => "Unblur image",
        }
    }

    pub fn how_blur_text_auto(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Kéo qua chữ cần làm mờ",
            UiLang::En => "Drag over text to blur it",
        }
    }

    pub fn how_blur_text_manual(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Rê cọ qua chữ còn sót",
            UiLang::En => "Brush over missed text",
        }
    }

    pub fn how_unblur_text(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Rê cọ để hiện lại chữ",
            UiLang::En => "Brush to bring text back",
        }
    }

    pub fn how_blur_image(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Kéo khung hoặc tô cọ lên chỗ cần làm mờ",
            UiLang::En => "Drag a frame or brush over any area",
        }
    }

    pub fn how_unblur_image(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Kéo khung hoặc tô cọ để hiện lại ảnh",
            UiLang::En => "Drag a frame or brush to bring the image back",
        }
    }

    pub fn hint_blur_image_release(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Làm mờ ảnh · Thả chuột để làm mờ cả vùng màu cam",
            UiLang::En => "Blur image · Release to blur the whole orange area",
        }
    }

    pub fn hint_unblur_image_release(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Bỏ mờ ảnh · Thả chuột để hiện lại vùng màu xanh",
            UiLang::En => "Unblur image · Release to bring back the green area",
        }
    }

    pub fn hint_smart_sweep(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Quét nhanh · Rê ngang rồi thả để làm mờ vùng xanh",
            UiLang::En => "Quick sweep · Move along the line, then release to blur the blue area",
        }
    }

    pub fn hint_ocr_scanning(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đang tìm chữ… · Kéo để chọn chữ · Esc để hủy",
            UiLang::En => "Finding text… · Drag to select text · Esc to cancel",
        }
    }

    pub fn hint_ocr_failed(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Không tìm được chữ · Esc để hủy",
            UiLang::En => "Text detection failed · Esc to cancel",
        }
    }

    pub fn hint_no_text(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Không thấy chữ · Dùng Làm mờ ảnh để che vùng bất kỳ",
            UiLang::En => "No text found · Use Blur image to cover any area",
        }
    }

    pub fn hint_quick_notes(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Ghi chú nhanh · Ctrl+Z để hoàn tác · Enter để hoàn tất",
            UiLang::En => "Quick notes · Ctrl+Z to undo · Enter to finish",
        }
    }

    pub fn tip_quick_notes(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Ghi chú nhanh · Thêm khung, mũi tên, chữ và số",
            UiLang::En => "Quick notes · Add frames, arrows, text and numbers",
        }
    }

    pub fn image_frame(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Khung",
            UiLang::En => "Frame",
        }
    }

    pub fn image_brush(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Cọ",
            UiLang::En => "Brush",
        }
    }

    pub fn tip_image_frame(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Khung · Kéo khung chữ nhật trên ảnh",
            UiLang::En => "Frame · Drag a rectangle on the image",
        }
    }

    pub fn tip_image_brush(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Cọ · Tô tự do trên ảnh",
            UiLang::En => "Brush · Paint freely on the image",
        }
    }

    pub fn tip_brush_size(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Cỡ cọ · Kéo để đổi",
            UiLang::En => "Brush size · Drag to change",
        }
    }

    pub fn tip_drag_blur_bar(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Kéo để di chuyển · Tab để đổi chỗ",
            UiLang::En => "Drag to move · Tab to switch sides",
        }
    }

    pub fn tip_toggle_toolbar(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Ghi chú nhanh sau khi chọn vùng",
            UiLang::En => "Quick notes after selecting an area",
        }
    }

    pub fn tip_color_picker(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Lấy màu (HEX)",
            UiLang::En => "Color picker (HEX)",
        }
    }

    pub fn tip_text_extractor(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Làm mờ chữ và ảnh · Enter để hoàn tất",
            UiLang::En => "Blur text and images · Enter to finish",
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
            UiLang::Vi => "Lưu PNG (Ctrl+S)",
            UiLang::En => "Save PNG (Ctrl+S)",
        }
    }

    pub fn tip_retake_right_click(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chụp lại (Chuột phải)",
            UiLang::En => "Retake (Right-click)",
        }
    }

    pub fn tip_annotate_highlight(self, mode: u8) -> &'static str {
        match (self.0, mode) {
            (UiLang::Vi, 1) => "Đang bật Khoanh khung · Nhấp lần nữa để chuyển sang Vẽ tự do (Phím R)",
            (UiLang::Vi, 2) => "Đang bật Vẽ tự do · Nhấp lần nữa để về Khoanh khung (Phím R)",
            (UiLang::Vi, _) => "Khoanh vùng nhấn mạnh · Nhấp để bật Khoanh khung / Vẽ tự do (Phím R)",
            (UiLang::En, 1) => "Shape highlight active · Click again for Freehand draw (Press R)",
            (UiLang::En, 2) => "Freehand highlight active · Click again for Shape highlight (Press R)",
            (UiLang::En, _) => "Highlight region · Click for Shape / Freehand mode (Press R)",
        }
    }

    pub fn tip_annotate_thinking(self, active: bool) -> &'static str {
        match (self.0, active) {
            (UiLang::Vi, false) => "Thêm bong bóng ghi chú (B)",
            (UiLang::Vi, true) => "Ghi chú · Kéo từ điểm cần chú thích để tạo bong bóng",
            (UiLang::En, false) => "Add a speech bubble (B)",
            (UiLang::En, true) => "Note · Drag from the target to create a speech bubble",
        }
    }

    pub fn tip_undo_annotation(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Hoàn tác (Ctrl+Z)",
            UiLang::En => "Undo (Ctrl+Z)",
        }
    }

    pub fn tip_redo_annotation(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Làm lại (Ctrl+Shift+Z)",
            UiLang::En => "Redo (Ctrl+Shift+Z)",
        }
    }

    pub fn gate_no_annotations_to_undo(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chưa có thao tác nào để hoàn tác.",
            UiLang::En => "Nothing to undo.",
        }
    }

    pub fn gate_no_annotations_to_redo(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Chưa có thao tác nào để làm lại.",
            UiLang::En => "Nothing to redo.",
        }
    }

    pub fn ov_btn_highlight(self, is_freehand: bool) -> &'static str {
        match (self.0, is_freehand) {
            (UiLang::Vi, false) => "Khoanh",
            (UiLang::Vi, true) => "Tự do",
            (UiLang::En, false) => "Box",
            (UiLang::En, true) => "Free",
        }
    }

    pub fn ov_btn_thinking(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Ghi chú",
            UiLang::En => "Note",
        }
    }

    pub fn ov_thinking_placeholder(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Nhập ghi chú...",
            UiLang::En => "Type note...",
        }
    }

    pub fn ov_shape_rect(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Khung vuông",
            UiLang::En => "Rectangle",
        }
    }

    pub fn ov_shape_ellipse(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Khung tròn",
            UiLang::En => "Ellipse",
        }
    }

    pub fn ov_shape_freehand(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Vẽ tự do",
            UiLang::En => "Freehand",
        }
    }

    pub fn tip_delete_selected_annot(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Xóa ghi chú đang chọn (Delete / Backspace)",
            UiLang::En => "Delete selected annotation (Delete / Backspace)",
        }
    }

    pub fn menu_annot_edit_text(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Sửa nội dung chữ\tNhấp đúp",
            UiLang::En => "Edit text\tDouble-click",
        }
    }

    pub fn menu_annot_delete_item(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Xóa ghi chú này\tDelete",
            UiLang::En => "Delete annotation\tDelete",
        }
    }

    pub fn menu_annot_delete_all(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Xóa toàn bộ ghi chú",
            UiLang::En => "Clear all annotations",
        }
    }

    pub fn tip_start_video_enter(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Bắt đầu quay video MP4 (Enter)",
            UiLang::En => "Start MP4 recording (Enter)",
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

    pub fn ov_btn_ok(self) -> &'static str {
        "OK"
    }

    pub fn tip_ok_copy(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Xong: chép ảnh rồi đóng (Ctrl + C)",
            UiLang::En => "Done: copy and close (Ctrl + C)",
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
            UiLang::Vi => "Nhấn Ctrl+V để dán.",
            UiLang::En => "Press Ctrl+V to paste.",
        }
    }

    pub fn status_recording_started(self, w: i32, h: i32) -> String {
        match self.0 {
            UiLang::Vi => format!("Đang quay màn hình {}×{} px...", w, h),
            UiLang::En => format!("Recording {}×{} px area...", w, h),
        }
    }

    pub fn video_recovery(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Video chưa lưu vào thư mục đích. Tệp tạm",
            UiLang::En => "Video not saved to destination. Temporary file",
        }
    }

    pub fn status_video_saved_named(self, fname: &str, dur_str: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Đã lưu video {} ({})", fname, dur_str),
            UiLang::En => format!("Saved video {} ({})", fname, dur_str),
        }
    }

    pub fn status_video_copied_clipboard(self, w: u32, h: u32, dur_str: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Đã chép video {}×{} px ({}) vào Clipboard", w, h, dur_str),
            UiLang::En => format!("Copied {}×{} px video ({}) to clipboard", w, h, dur_str),
        }
    }

    pub fn status_video_opened_snip(self, w: u32, h: u32, dur_str: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Đang mở hậu kỳ video {}×{} px ({})", w, h, dur_str),
            UiLang::En => format!("Opening {}×{} px video ({}) in editor", w, h, dur_str),
        }
    }

    pub fn status_video_discarded(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Đã hủy bản quay màn hình",
            UiLang::En => "Screen recording discarded",
        }
    }

    pub fn toast_video_saved_title(self, dur_str: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Đã quay xong video màn hình ({})", dur_str),
            UiLang::En => format!("Screen recording saved ({})", dur_str),
        }
    }

    pub fn toast_video_copied_title(self, dur_str: &str) -> String {
        match self.0 {
            UiLang::Vi => format!("Đã chép video vào Clipboard ({})", dur_str),
            UiLang::En => format!("Video copied to clipboard ({})", dur_str),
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

    pub fn toast_btn_edit_video(self) -> &'static str {
        match self.0 {
            UiLang::Vi => "Cắt & Sửa Video",
            UiLang::En => "Trim & Edit Video",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_labels_match_in_settings_and_overlay() {
        for lang in [UiLang::Vi, UiLang::En] {
            let t = Tr(lang);
            assert_eq!(t.hk_slot_smart(), t.mode_smart());
            assert!(t.tip_toggle_toolbar().contains(t.seg_flow_quick_notes()));
            assert!(t.tip_undo_annotation().contains("Ctrl+Z"));
            assert!(t.tip_redo_annotation().contains("Ctrl+Shift+Z"));
        }
    }

    #[test]
    fn en_vi_catalog_has_non_empty_ste100_strings() {
        for lang in [UiLang::Vi, UiLang::En] {
            let t = Tr(lang);
            let samples = [
                t.tab_hotkeys(),
                t.tab_screenshot(),
                t.tab_screen_record(),
                t.tab_appearance(),
                t.tab_general(),
                t.btn_quit_app(),
                t.btn_reset_defaults(),
                t.btn_check_update(),
                t.row_use_printscreen(),
                t.row_use_win_shift_s(),
                t.sec_hk_custom_modes(),
                t.row_ctrl_click_multi_win(),
                t.sub_ctrl_click_multi_win(),
                t.hk_slot_smart(),
                t.hk_slot_rectangle(),
                t.hk_slot_window(),
                t.hk_slot_fullscreen(),
                t.hk_slot_freeform(),
                t.hk_slot_video(),
                t.row_default_capture_mode(),
                t.row_after_area_selected(),
                t.seg_flow_capture_now(),
                t.seg_flow_quick_notes(),
                t.sec_screenshot_details(),
                t.sec_after_screenshot_only(),
                t.sec_image_storage(),
                t.after_shot_notify_snip(),
                t.after_shot_open_snip_now(),
                t.after_shot_clipboard_only(),
                t.after_shot_save_image_now(),
                t.row_image_save_name_format(),
                t.sec_after_recording_only(),
                t.sec_video_storage(),
                t.after_vid_open_trim_now(),
                t.after_vid_save_video_now(),
                t.row_video_save_name_format(),
                t.row_record_sys_audio(),
                t.row_record_mic_audio(),
                t.row_record_show_cursor(),
                t.row_save_folder(),
                t.row_video_save_folder(),
                t.sec_border_appearance(),
                t.sec_toolbar_appearance(),
                t.row_smart_border_color(),
                t.row_video_border_color(),
                t.row_post_capture_toolbar(),
                t.row_bar_position_memory(),
                t.sec_app_theme_and_lang(),
                t.row_app_theme_mode(),
                t.row_language(),
                t.row_start_with_windows(),
                t.row_start_minimized(),
                t.row_close_to_tray(),
                t.sec_settings_storage(),
                t.sec_about_app(),
                t.row_config_storage(),
                t.toast_copied_title(),
                t.toast_autosave_off_sub(),
                t.toast_btn_open_snipping_tool(),
                t.toast_btn_edit_video(),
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
