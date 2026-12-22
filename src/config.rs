use serde::{Deserialize, Serialize};
use std::ffi::c_void;
use std::fs;
use std::mem::size_of;
use std::path::{Path, PathBuf};

use windows::core::PCWSTR;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegGetValueW, RegOpenKeyExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_DWORD, REG_OPTION_NON_VOLATILE, REG_SZ,
    RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
};

use crate::i18n::{AppLang, Tr, UiLang};

pub const HK_MOD_ALT: u32 = 0x0001;
pub const HK_MOD_CTRL: u32 = 0x0002;
pub const HK_MOD_SHIFT: u32 = 0x0004;
pub const HK_MOD_WIN: u32 = 0x0008;

pub const CONFIG_REGISTRY_SUBKEY: &str = "Software\\PitroyTech\\WinPrintScreenEnhance";

pub const DEFAULT_SMART_BORDER_RGB: u32 = 0x0078D4;
pub const DEFAULT_VIDEO_BORDER_RGB: u32 = 0xF43F5E;
pub const DEFAULT_SMART_GLOW_SIZE: u8 = 40;
pub const SMART_BORDER_PRESETS: [u32; 6] = [
    0x0078D4, // Microsoft Fluent Blue (Default)
    0x0EA5E9, // Sky Cyan
    0x10B981, // Emerald Green
    0xF59E0B, // Amber Gold
    0xF43F5E, // Coral Red
    0x8B5CF6, // Fluent Violet
];

/// Kiểu đường bao quanh khung bắt Chụp thông minh (`Nét liền` hoặc `Nét đứt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SmartBorderStyle {
    #[default]
    Solid,
    Dashed,
}

impl SmartBorderStyle {
    pub fn as_reg_str(self) -> &'static str {
        match self {
            SmartBorderStyle::Solid => "Solid",
            SmartBorderStyle::Dashed => "Dashed",
        }
    }

    pub fn from_reg_str(s: &str) -> Self {
        match s.trim() {
            "Dashed" | "dashed" => SmartBorderStyle::Dashed,
            _ => SmartBorderStyle::Solid,
        }
    }
}

/// Chế độ giao diện Sáng / Tối (`System` = tự động đồng bộ theo Windows 11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AppThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

impl AppThemeMode {
    pub const ALL: [AppThemeMode; 3] = [
        AppThemeMode::System,
        AppThemeMode::Light,
        AppThemeMode::Dark,
    ];

    pub fn label(self, lang: UiLang) -> &'static str {
        let t = Tr(lang);
        match self {
            AppThemeMode::System => t.theme_mode_system(),
            AppThemeMode::Light => t.theme_mode_light(),
            AppThemeMode::Dark => t.theme_mode_dark(),
        }
    }

    pub fn fluent_glyph(self) -> &'static str {
        match self {
            AppThemeMode::System => "\u{E790}", // Color / System Theme
            AppThemeMode::Light => "\u{E706}",  // Brightness / Sun
            AppThemeMode::Dark => "\u{E708}",   // QuietHours / Moon
        }
    }

    pub fn next_cycle(self) -> Self {
        match self {
            AppThemeMode::System => AppThemeMode::Light,
            AppThemeMode::Light => AppThemeMode::Dark,
            AppThemeMode::Dark => AppThemeMode::System,
        }
    }

    pub fn as_reg_str(self) -> &'static str {
        match self {
            AppThemeMode::System => "System",
            AppThemeMode::Light => "Light",
            AppThemeMode::Dark => "Dark",
        }
    }

    pub fn from_reg_str(s: &str) -> Self {
        match s.trim() {
            "Light" | "light" => AppThemeMode::Light,
            "Dark" | "dark" => AppThemeMode::Dark,
            _ => AppThemeMode::System,
        }
    }
}

/// 6 Nhóm cài đặt tổ chức theo đúng luồng thao tác người dùng:
/// `Phím tắt` -> `Chụp ảnh` -> `Quay phim` -> `Giao diện` -> `Chung`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HubTab {
    #[default]
    Hotkeys,
    Screenshot,
    ScreenRecord,
    Ocr,
    Appearance,
    General,
}

impl HubTab {
    pub const ALL: [HubTab; 6] = [
        HubTab::Hotkeys,
        HubTab::Screenshot,
        HubTab::ScreenRecord,
        HubTab::Ocr,
        HubTab::Appearance,
        HubTab::General,
    ];

    pub fn nav_label(&self, lang: UiLang) -> &'static str {
        let t = Tr(lang);
        match self {
            HubTab::Hotkeys => t.tab_hotkeys(),
            HubTab::Screenshot => t.tab_screenshot(),
            HubTab::ScreenRecord => t.tab_screen_record(),
            HubTab::Ocr => "OCR",
            HubTab::Appearance => t.tab_appearance(),
            HubTab::General => t.tab_general(),
        }
    }

    pub fn nav_icon(&self) -> &'static str {
        match self {
            HubTab::Hotkeys => "\u{E765}",      // Keyboard
            HubTab::Screenshot => "\u{E722}",   // Camera / Screenshot
            HubTab::ScreenRecord => "\u{E714}", // Video / ScreenRecord
            HubTab::Ocr => "\u{EE6F}",
            HubTab::Appearance => "\u{E790}",   // Color / Palette
            HubTab::General => "\u{E713}",      // Settings
        }
    }

    pub fn header_title(&self, lang: UiLang) -> &'static str {
        self.nav_label(lang)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[repr(u32)]
pub enum OcrEngine { Auto = 0, Tiny = 1, ViSynth = 2 }

impl OcrEngine {
    fn legacy(tiny:bool)->Self {
        if tiny {Self::Tiny} else {Self::ViSynth}
    }
}

impl<'de> Deserialize<'de> for OcrEngine {
    fn deserialize<D:serde::Deserializer<'de>>(d:D)->Result<Self,D::Error>{
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Value { Legacy(bool), Name(String) }
        Ok(match Value::deserialize(d)? {
            Value::Legacy(tiny)=>Self::legacy(tiny),
            Value::Name(s) if s=="Tiny"=>Self::Tiny,
            Value::Name(s) if s=="ViSynth"=>Self::ViSynth,
            _=>Self::Auto,
        })
    }
}

/// 4 chế độ chọn 1 sau khi hoàn tất chụp ảnh màn hình (`.png`) — triệt tiêu hoàn toàn xung đột giữa 3 công tắc rời cũ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AfterScreenshotAction {
    /// Chép Clipboard + hiện thông báo Hero Toast Windows 11; nhấn thông báo sẽ mở ảnh trong Snipping Tool.
    #[default]
    NotifyToOpenSnippingTool,
    /// Chép Clipboard + mở ngay ảnh trong Snipping Tool để OCR/chỉnh sửa.
    OpenSnippingToolNow,
    /// Chỉ chép vào Clipboard im lặng (không thông báo, không mở Snipping Tool, không tạo tệp PNG).
    ClipboardOnly,
    /// Chép Clipboard + tạo và lưu ngay tệp `.png` vào thư mục lưu ảnh.
    CreateAndSaveImageNow,
}

impl AfterScreenshotAction {
    pub const ALL: [AfterScreenshotAction; 4] = [
        AfterScreenshotAction::NotifyToOpenSnippingTool,
        AfterScreenshotAction::OpenSnippingToolNow,
        AfterScreenshotAction::ClipboardOnly,
        AfterScreenshotAction::CreateAndSaveImageNow,
    ];

    pub fn label(self, lang: UiLang) -> &'static str {
        let t = Tr(lang);
        match self {
            Self::NotifyToOpenSnippingTool => t.after_shot_notify_snip(),
            Self::OpenSnippingToolNow => t.after_shot_open_snip_now(),
            Self::ClipboardOnly => t.after_shot_clipboard_only(),
            Self::CreateAndSaveImageNow => t.after_shot_save_image_now(),
        }
    }

    pub fn fluent_glyph(self) -> &'static str {
        match self {
            Self::NotifyToOpenSnippingTool => "\u{EA8F}", // Notification
            Self::OpenSnippingToolNow => "\u{F406}",      // ScreenSketch
            Self::ClipboardOnly => "\u{E8C8}",            // Copy / Clipboard
            Self::CreateAndSaveImageNow => "\u{E896}",    // Download / Save
        }
    }

    pub fn sends_notification(self) -> bool {
        matches!(self, Self::NotifyToOpenSnippingTool)
    }

    pub fn auto_opens_snipping_tool(self) -> bool {
        matches!(self, Self::OpenSnippingToolNow)
    }

    pub fn auto_saves_image(self) -> bool {
        matches!(self, Self::CreateAndSaveImageNow)
    }

    pub fn as_reg_str(self) -> &'static str {
        match self {
            Self::NotifyToOpenSnippingTool => "NotifyToOpenSnippingTool",
            Self::OpenSnippingToolNow => "OpenSnippingToolNow",
            Self::ClipboardOnly => "ClipboardOnly",
            Self::CreateAndSaveImageNow => "CreateAndSaveImageNow",
        }
    }

    pub fn from_reg_str(s: &str) -> Self {
        match s.trim() {
            "OpenSnippingToolNow" => Self::OpenSnippingToolNow,
            "ClipboardOnly" => Self::ClipboardOnly,
            "CreateAndSaveImageNow" => Self::CreateAndSaveImageNow,
            _ => Self::NotifyToOpenSnippingTool,
        }
    }
}

/// 2 chế độ chọn 1 sau khi dừng quay màn hình (`.mp4`) — bỏ tùy chọn chỉ lưu Clipboard vì dữ liệu video lớn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AfterVideoAction {
    /// Quay xong mở thẳng trình cắt Video (Trim) gốc của Windows 11.
    #[default]
    OpenVideoTrimNow,
    /// Quay xong tạo và lưu thẳng tệp `.mp4` vào thư mục lưu video.
    CreateAndSaveVideoNow,
}

impl AfterVideoAction {
    pub const ALL: [AfterVideoAction; 2] = [
        AfterVideoAction::OpenVideoTrimNow,
        AfterVideoAction::CreateAndSaveVideoNow,
    ];

    pub fn label(self, lang: UiLang) -> &'static str {
        let t = Tr(lang);
        match self {
            Self::OpenVideoTrimNow => t.after_vid_open_trim_now(),
            Self::CreateAndSaveVideoNow => t.after_vid_save_video_now(),
        }
    }

    pub fn fluent_glyph(self) -> &'static str {
        match self {
            Self::OpenVideoTrimNow => "\u{E714}",      // Video Trim
            Self::CreateAndSaveVideoNow => "\u{E896}", // Save MP4
        }
    }

    pub fn auto_opens_video_trim(self) -> bool {
        matches!(self, Self::OpenVideoTrimNow)
    }

    pub fn auto_saves_video(self) -> bool {
        matches!(self, Self::CreateAndSaveVideoNow)
    }

    pub fn as_reg_str(self) -> &'static str {
        match self {
            Self::OpenVideoTrimNow => "OpenVideoTrimNow",
            Self::CreateAndSaveVideoNow => "CreateAndSaveVideoNow",
        }
    }

    pub fn from_reg_str(s: &str) -> Self {
        match s.trim() {
            "CreateAndSaveVideoNow" => Self::CreateAndSaveVideoNow,
            _ => Self::OpenVideoTrimNow,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SnipMode {
    #[default]
    Smart,
    Rectangle,
    Window,
    FullScreen,
    Freeform,
}

impl SnipMode {
    pub const ALL: [SnipMode; 5] = [
        SnipMode::Smart,
        SnipMode::Rectangle,
        SnipMode::Window,
        SnipMode::FullScreen,
        SnipMode::Freeform,
    ];

    pub fn label(&self, lang: UiLang) -> &'static str {
        let t = Tr(lang);
        match self {
            SnipMode::Smart => t.mode_smart(),
            SnipMode::Rectangle => t.mode_rectangle(),
            SnipMode::Window => t.mode_window(),
            SnipMode::FullScreen => t.mode_fullscreen(),
            SnipMode::Freeform => t.mode_freeform(),
        }
    }

    pub fn fluent_glyph(&self) -> &'static str {
        match self {
            SnipMode::Smart => "\u{EF20}",
            SnipMode::Rectangle => "\u{F407}",
            SnipMode::Window => "\u{F7ED}",
            SnipMode::FullScreen => "\u{E9A6}",
            SnipMode::Freeform => "\u{F408}",
        }
    }

    fn as_reg_str(&self) -> &'static str {
        match self {
            SnipMode::Smart => "Smart",
            SnipMode::Rectangle => "Rectangle",
            SnipMode::Window => "Window",
            SnipMode::FullScreen => "FullScreen",
            SnipMode::Freeform => "Freeform",
        }
    }

    fn from_reg_str(s: &str) -> Self {
        match s {
            "Rectangle" => SnipMode::Rectangle,
            "Window" => SnipMode::Window,
            "FullScreen" => SnipMode::FullScreen,
            "Freeform" => SnipMode::Freeform,
            _ => SnipMode::Smart,
        }
    }
}

/// Kiểu chụp khi kích hoạt bằng phím tắt riêng.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureHotkeySlot {
    Smart,
    Rectangle,
    Window,
    FullScreen,
    Freeform,
    Video,
}

impl CaptureHotkeySlot {
    pub const ALL: [CaptureHotkeySlot; 6] = [
        CaptureHotkeySlot::Smart,
        CaptureHotkeySlot::Rectangle,
        CaptureHotkeySlot::Window,
        CaptureHotkeySlot::FullScreen,
        CaptureHotkeySlot::Freeform,
        CaptureHotkeySlot::Video,
    ];

    pub fn row_label(&self, lang: UiLang) -> &'static str {
        let t = Tr(lang);
        match self {
            CaptureHotkeySlot::Smart => t.hk_slot_smart(),
            CaptureHotkeySlot::Rectangle => t.hk_slot_rectangle(),
            CaptureHotkeySlot::Window => t.hk_slot_window(),
            CaptureHotkeySlot::FullScreen => t.hk_slot_fullscreen(),
            CaptureHotkeySlot::Freeform => t.hk_slot_freeform(),
            CaptureHotkeySlot::Video => t.hk_slot_video(),
        }
    }

    pub fn fluent_glyph(&self) -> &'static str {
        match self {
            CaptureHotkeySlot::Smart => "\u{EF20}",
            CaptureHotkeySlot::Rectangle => "\u{F407}",
            CaptureHotkeySlot::Window => "\u{F7ED}",
            CaptureHotkeySlot::FullScreen => "\u{E9A6}",
            CaptureHotkeySlot::Freeform => "\u{F408}",
            CaptureHotkeySlot::Video => "\u{E714}",
        }
    }

    /// Mã `wParam` truyền qua `WM_APP_TRIGGER_CAPTURE` (`0` = theo `default_snip_mode`).
    pub fn trigger_wparam(&self) -> usize {
        match self {
            CaptureHotkeySlot::Smart => 1,
            CaptureHotkeySlot::Rectangle => 2,
            CaptureHotkeySlot::Window => 3,
            CaptureHotkeySlot::FullScreen => 4,
            CaptureHotkeySlot::Freeform => 5,
            CaptureHotkeySlot::Video => 6,
        }
    }

    pub fn from_trigger_wparam(wp: usize) -> Option<Self> {
        match wp {
            1 => Some(CaptureHotkeySlot::Smart),
            2 => Some(CaptureHotkeySlot::Rectangle),
            3 => Some(CaptureHotkeySlot::Window),
            4 => Some(CaptureHotkeySlot::FullScreen),
            5 => Some(CaptureHotkeySlot::Freeform),
            6 => Some(CaptureHotkeySlot::Video),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct HotkeyBinding {
    pub mods: u32,
    pub vk: u32,
}

impl HotkeyBinding {
    pub const fn none() -> Self {
        Self { mods: 0, vk: 0 }
    }

    pub const fn new(mods: u32, vk: u32) -> Self {
        Self { mods, vk }
    }

    pub fn is_active(&self) -> bool {
        self.vk != 0
    }

    pub fn format_label(&self, lang: UiLang) -> String {
        format_hotkey(self.mods, self.vk, lang)
    }

    fn encode_reg(&self) -> String {
        if self.vk == 0 {
            String::new()
        } else {
            format!("{}:{}", self.mods, self.vk)
        }
    }

    fn decode_reg(s: &str) -> Self {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return Self::none();
        }
        let mut parts = trimmed.split(':');
        let Some(m) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
            return Self::none();
        };
        let Some(k) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
            return Self::none();
        };
        if k == 0 {
            Self::none()
        } else {
            Self { mods: m, vk: k }
        }
    }
}

/// Phong cách thanh chọn chế độ ở đỉnh màn hình (hiện tại là Mặc định, mở rộng thêm về sau).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TopBarStyle {
    #[default]
    DefaultWin11,
}

impl TopBarStyle {
    fn as_reg_str(&self) -> &'static str {
        match self {
            TopBarStyle::DefaultWin11 => "DefaultWin11",
        }
    }

    fn from_reg_str(_s: &str) -> Self {
        TopBarStyle::DefaultWin11
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PostCaptureTheme {
    #[default]
    Win11Fluent,
    MacOs,
    LinuxGnome,
    HuaweiHarmony,
}

impl PostCaptureTheme {
    pub fn short_label(&self) -> &'static str {
        match self {
            PostCaptureTheme::Win11Fluent => "Windows 11",
            PostCaptureTheme::MacOs => "macOS",
            PostCaptureTheme::LinuxGnome => "Linux",
            PostCaptureTheme::HuaweiHarmony => "Huawei",
        }
    }

    pub fn next_cycle(&self) -> Self {
        match self {
            PostCaptureTheme::Win11Fluent => PostCaptureTheme::MacOs,
            PostCaptureTheme::MacOs => PostCaptureTheme::LinuxGnome,
            PostCaptureTheme::LinuxGnome => PostCaptureTheme::HuaweiHarmony,
            PostCaptureTheme::HuaweiHarmony => PostCaptureTheme::Win11Fluent,
        }
    }

    fn as_reg_str(&self) -> &'static str {
        match self {
            PostCaptureTheme::Win11Fluent => "Win11Fluent",
            PostCaptureTheme::MacOs => "MacOs",
            PostCaptureTheme::LinuxGnome => "LinuxGnome",
            PostCaptureTheme::HuaweiHarmony => "HuaweiHarmony",
        }
    }

    fn from_reg_str(s: &str) -> Self {
        match s {
            "MacOs" => PostCaptureTheme::MacOs,
            "LinuxGnome" => PostCaptureTheme::LinuxGnome,
            "HuaweiHarmony" => PostCaptureTheme::HuaweiHarmony,
            _ => PostCaptureTheme::Win11Fluent,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormBarAnchor {
    pub x_bp: i32,
    pub y_bp: i32,
}

impl NormBarAnchor {
    pub fn from_unit(fx: f32, fy: f32) -> Self {
        Self {
            x_bp: (fx.clamp(0.0, 1.0) * 10000.0).round() as i32,
            y_bp: (fy.clamp(0.0, 1.0) * 10000.0).round() as i32,
        }
    }

    pub fn to_unit(self) -> (f32, f32) {
        (
            (self.x_bp.clamp(0, 10000) as f32) / 10000.0,
            (self.y_bp.clamp(0, 10000) as f32) / 10000.0,
        )
    }

    fn encode_reg(opt: Option<Self>) -> String {
        match opt {
            Some(a) => format!("{},{}", a.x_bp, a.y_bp),
            None => String::new(),
        }
    }

    fn decode_reg(s: &str) -> Option<Self> {
        let mut parts = s.trim().split(',');
        let x = parts.next()?.parse::<i32>().ok()?;
        let y = parts.next()?.parse::<i32>().ok()?;
        Some(Self {
            x_bp: x.clamp(0, 10000),
            y_bp: y.clamp(0, 10000),
        })
    }
}

/// Nền của 4 góc bo tròn (và vùng rìa ngoài) khi chụp cửa sổ trên Windows 11.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WindowCornerBg {
    #[default]
    Transparent,
    White,
}

impl WindowCornerBg {
    pub fn as_reg_str(self) -> &'static str {
        match self {
            WindowCornerBg::Transparent => "Transparent",
            WindowCornerBg::White => "White",
        }
    }

    pub fn from_reg_str(s: &str) -> Self {
        match s.trim() {
            "White" | "white" => WindowCornerBg::White,
            _ => WindowCornerBg::Transparent,
        }
    }
}

/// Định dạng đặt tên tệp PNG khi lưu ảnh chụp màn hình.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SaveNameFormat {
    /// Chỉ ngày-tháng-năm, tự kèm `(2)`, `(3)`... nếu trùng trong ngày (`2026-12-02.png`, `2026-12-02 (2).png`).
    #[default]
    DateOnlySeq,
    /// Đầy đủ ngày-tháng-năm và giờ-phút-giây (`2026-12-02_14-30-05.png`).
    DateTimeFull,
    /// Tiền tố `Screenshot_` + ngày giờ đầy đủ (`Screenshot_2026-12-02_14-30-05.png`).
    PrefixDateTime,
    /// Chuẩn đánh số nối tiếp kiểu Windows (`Screenshot (1).png`, `Screenshot (2).png`...).
    WinSequential,
}

impl SaveNameFormat {
    pub const ALL: [SaveNameFormat; 4] = [
        SaveNameFormat::DateOnlySeq,
        SaveNameFormat::DateTimeFull,
        SaveNameFormat::PrefixDateTime,
        SaveNameFormat::WinSequential,
    ];

    pub fn label(self, lang: UiLang) -> &'static str {
        let t = Tr(lang);
        match self {
            SaveNameFormat::DateOnlySeq => t.fmt_date_seq_label(),
            SaveNameFormat::DateTimeFull => t.fmt_datetime_full_label(),
            SaveNameFormat::PrefixDateTime => t.fmt_prefix_datetime_label(),
            SaveNameFormat::WinSequential => t.fmt_win_seq_label(),
        }
    }

    pub fn fluent_glyph(self) -> &'static str {
        match self {
            SaveNameFormat::DateOnlySeq => "\u{E787}",    // Calendar
            SaveNameFormat::DateTimeFull => "\u{E823}",   // Recent / Clock
            SaveNameFormat::PrefixDateTime => "\u{E8A5}", // Document
            SaveNameFormat::WinSequential => "\u{E8EC}",  // Tag / Numbered
        }
    }

    pub fn preview_png_text(self, lang: UiLang) -> String {
        let (ymd, ymd_hms) = crate::snipping_bridge::sample_local_date_strings();
        let t = Tr(lang);
        match self {
            SaveNameFormat::DateOnlySeq => t.fmt_preview_png_date_seq(&ymd),
            SaveNameFormat::DateTimeFull => t.fmt_preview_png_datetime_full(&ymd_hms),
            SaveNameFormat::PrefixDateTime => t.fmt_preview_png_prefix_datetime(&ymd_hms),
            SaveNameFormat::WinSequential => t.fmt_preview_png_win_seq().to_string(),
        }
    }

    pub fn preview_mp4_text(self, lang: UiLang) -> String {
        let (ymd, ymd_hms) = crate::snipping_bridge::sample_local_date_strings();
        let t = Tr(lang);
        match self {
            SaveNameFormat::DateOnlySeq => t.fmt_preview_mp4_date_seq(&ymd),
            SaveNameFormat::DateTimeFull => t.fmt_preview_mp4_datetime_full(&ymd_hms),
            SaveNameFormat::PrefixDateTime => t.fmt_preview_mp4_prefix_datetime(&ymd_hms),
            SaveNameFormat::WinSequential => t.fmt_preview_mp4_win_seq().to_string(),
        }
    }

    pub fn as_reg_str(self) -> &'static str {
        match self {
            SaveNameFormat::DateOnlySeq => "DateOnlySeq",
            SaveNameFormat::DateTimeFull => "DateTimeFull",
            SaveNameFormat::PrefixDateTime => "PrefixDateTime",
            SaveNameFormat::WinSequential => "WinSequential",
        }
    }

    pub fn from_reg_str(s: &str) -> Self {
        match s.trim() {
            "DateTimeFull" => SaveNameFormat::DateTimeFull,
            "PrefixDateTime" => SaveNameFormat::PrefixDateTime,
            "WinSequential" => SaveNameFormat::WinSequential,
            _ => SaveNameFormat::DateOnlySeq,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    // 1. Phím tắt (Phím hệ thống + Phím tắt riêng cho từng loại chụp + Tổ hợp Ctrl+Click đa cửa sổ)
    pub intercept_print_screen: bool,
    pub intercept_win_shift_s: bool,
    pub ctrl_click_multi_window: bool,
    pub hk_smart: HotkeyBinding,
    pub hk_rectangle: HotkeyBinding,
    pub hk_window: HotkeyBinding,
    pub hk_fullscreen: HotkeyBinding,
    pub hk_freeform: HotkeyBinding,
    pub hk_video: HotkeyBinding,

    // 2. Khi chụp / quay
    pub default_snip_mode: SnipMode,
    /// `true` = Chụp kèm con trỏ chuột khi chụp ảnh tĩnh (mặc định `false`).
    pub capture_show_cursor: bool,
    #[serde(alias="ocr_tiny")]
    pub ocr_engine: OcrEngine,
    pub ocr_hint: bool,
    pub ocr_default: bool,
    pub ocr_block: bool,
    pub ocr_pixel: u32,
    /// `false` = Chỉ chép vào Clipboard; `true` = Chép vào Clipboard và hiện thanh chỉnh sửa.
    pub freeze_and_adjust: bool,
    pub auto_copy_clipboard: bool,
    pub window_corner_bg: WindowCornerBg,
    pub window_shadow: bool,
    pub record_system_audio: bool,
    pub record_mic_audio: bool,
    /// `true` = Vẽ kèm con trỏ chuột vào khung hình video MP4 khi quay (mặc định `true`).
    pub record_show_cursor: bool,

    // 3. Sau khi chụp / quay & Lưu trữ
    pub after_screenshot_action: AfterScreenshotAction,
    pub after_video_action: AfterVideoAction,
    pub save_name_format: SaveNameFormat,
    pub video_save_name_format: SaveNameFormat,
    /// Thư mục lưu ảnh chụp màn hình `.png` (mặc định `Pictures\Screenshots`).
    pub save_directory: String,
    /// Thư mục lưu video quay màn hình `.mp4` (mặc định `Videos\Screen Recordings`).
    pub video_save_directory: String,

    // 4. Giao diện
    pub theme_mode: AppThemeMode,
    pub top_bar_style: TopBarStyle,
    pub post_capture_theme: PostCaptureTheme,
    /// `false` = Tự động về mặc định ở lần chụp tiếp; `true` = Nhớ vị trí lần trước.
    pub remember_bar_positions: bool,
    pub top_bar_anchor: Option<NormBarAnchor>,
    pub post_bar_anchor: Option<NormBarAnchor>,
    /// Màu viền `0xRRGGBB` của chế độ Chụp ảnh (mặc định `0x0078D4`).
    pub smart_border_rgb: u32,
    /// Màu viền `0xRRGGBB` của chế độ Quay phim (mặc định `0xF43F5E`).
    pub video_border_rgb: u32,
    /// Kiểu đường bao quanh dùng chung cho cả Chụp & Quay (`Solid` = Nét liền, `Dashed` = Nét đứt).
    pub smart_border_style: SmartBorderStyle,
    /// Bật / tắt vầng phát sáng tỏa ra (Glow) dùng chung cho cả Chụp & Quay.
    pub smart_border_glow: bool,
    /// Độ dày vầng phát sáng Glow dùng chung (`0..=100`, mặc định `40%`, `0` = tắt hẳn độ dày).
    pub smart_border_glow_size: u8,

    // 5. Chung
    pub language: AppLang,
    pub start_with_windows: bool,
    pub start_minimized_to_tray: bool,
    pub close_to_tray: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterSelection {
    Capture,
    Blur,
    Notes,
}

impl AppConfig {
    pub fn after_selection(&self) -> AfterSelection {
        // Existing profiles can have both flags set. The overlay prefers OCR.
        if self.ocr_default {
            AfterSelection::Blur
        } else if self.freeze_and_adjust {
            AfterSelection::Notes
        } else {
            AfterSelection::Capture
        }
    }

    pub fn set_after_selection(&mut self, action: AfterSelection) {
        self.ocr_default = action == AfterSelection::Blur;
        self.freeze_and_adjust = action == AfterSelection::Notes;
    }

    /// Bộ cài đặt mặc định chuẩn xuất xưởng (`v0.8.0`):
    /// - Giống 100% thao tác gốc Windows 11 ngay lần chạy đầu (nhả chuột chép Clipboard ngay + bắn Hero Toast),
    /// - Không tự chiếm phím tắt ứng dụng bên thứ ba (6 ô phím phụ mặc định `None`),
    /// - Tự động theo ngôn ngữ hiển thị & chế độ Sáng/Tối của Windows 11.
    pub fn factory_default() -> Self {
        Self {
            intercept_print_screen: true,
            intercept_win_shift_s: true,
            ctrl_click_multi_window: true,
            hk_smart: HotkeyBinding::none(),
            hk_rectangle: HotkeyBinding::none(),
            hk_window: HotkeyBinding::none(),
            hk_fullscreen: HotkeyBinding::none(),
            hk_freeform: HotkeyBinding::none(),
            hk_video: HotkeyBinding::none(),

            default_snip_mode: SnipMode::Smart,
            capture_show_cursor: false,
            ocr_engine: OcrEngine::Auto,
            ocr_hint: true,
            ocr_default: false,
            ocr_block: false,
            ocr_pixel: 0,
            freeze_and_adjust: false,
            auto_copy_clipboard: true,
            window_corner_bg: WindowCornerBg::Transparent,
            window_shadow: false,
            record_system_audio: true,
            record_mic_audio: true,
            record_show_cursor: true,

            after_screenshot_action: AfterScreenshotAction::NotifyToOpenSnippingTool,
            after_video_action: AfterVideoAction::OpenVideoTrimNow,
            save_name_format: SaveNameFormat::DateOnlySeq,
            video_save_name_format: SaveNameFormat::DateOnlySeq,
            save_directory: default_captures_dir().to_string_lossy().into_owned(),
            video_save_directory: default_video_recordings_dir().to_string_lossy().into_owned(),

            theme_mode: AppThemeMode::System,
            top_bar_style: TopBarStyle::DefaultWin11,
            post_capture_theme: PostCaptureTheme::Win11Fluent,
            remember_bar_positions: false,
            top_bar_anchor: None,
            post_bar_anchor: None,
            smart_border_rgb: DEFAULT_SMART_BORDER_RGB,
            video_border_rgb: DEFAULT_VIDEO_BORDER_RGB,
            smart_border_style: SmartBorderStyle::Solid,
            smart_border_glow: true,
            smart_border_glow_size: DEFAULT_SMART_GLOW_SIZE,

            language: AppLang::System,
            start_with_windows: false,
            start_minimized_to_tray: false,
            close_to_tray: true,
        }
    }

    pub fn ui_lang(&self) -> UiLang {
        self.language.resolve()
    }

    pub fn hotkey_for_slot(&self, slot: CaptureHotkeySlot) -> HotkeyBinding {
        match slot {
            CaptureHotkeySlot::Smart => self.hk_smart,
            CaptureHotkeySlot::Rectangle => self.hk_rectangle,
            CaptureHotkeySlot::Window => self.hk_window,
            CaptureHotkeySlot::FullScreen => self.hk_fullscreen,
            CaptureHotkeySlot::Freeform => self.hk_freeform,
            CaptureHotkeySlot::Video => self.hk_video,
        }
    }

    pub fn set_hotkey_for_slot(&mut self, slot: CaptureHotkeySlot, binding: HotkeyBinding) {
        if binding.is_active() {
            for other in CaptureHotkeySlot::ALL {
                if other != slot && self.hotkey_for_slot(other) == binding {
                    self.write_slot_raw(other, HotkeyBinding::none());
                }
            }
        }
        self.write_slot_raw(slot, binding);
    }

    fn write_slot_raw(&mut self, slot: CaptureHotkeySlot, binding: HotkeyBinding) {
        match slot {
            CaptureHotkeySlot::Smart => self.hk_smart = binding,
            CaptureHotkeySlot::Rectangle => self.hk_rectangle = binding,
            CaptureHotkeySlot::Window => self.hk_window = binding,
            CaptureHotkeySlot::FullScreen => self.hk_fullscreen = binding,
            CaptureHotkeySlot::Freeform => self.hk_freeform = binding,
            CaptureHotkeySlot::Video => self.hk_video = binding,
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self::factory_default()
    }
}

pub fn format_hotkey(mods: u32, vk: u32, lang: UiLang) -> String {
    if vk == 0 {
        return Tr(lang).hk_unassigned().to_string();
    }
    let mut parts: Vec<String> = Vec::new();
    if (mods & HK_MOD_CTRL) != 0 {
        parts.push("Ctrl".to_string());
    }
    if (mods & HK_MOD_ALT) != 0 {
        parts.push("Alt".to_string());
    }
    if (mods & HK_MOD_SHIFT) != 0 {
        parts.push("Shift".to_string());
    }
    if (mods & HK_MOD_WIN) != 0 {
        parts.push("Win".to_string());
    }
    parts.push(vk_to_name(vk));
    parts.join(" + ")
}

pub fn vk_to_name(vk: u32) -> String {
    match vk {
        0x2C => "PrtScn".to_string(),
        0x20 => "Space".to_string(),
        0x09 => "Tab".to_string(),
        0xC0 => "`".to_string(),
        0xBC => ",".to_string(),
        0xBE => ".".to_string(),
        0xBF => "/".to_string(),
        0xBA => ";".to_string(),
        0xDE => "'".to_string(),
        0xDB => "[".to_string(),
        0xDD => "]".to_string(),
        0xBD => "-".to_string(),
        0xBB => "=".to_string(),
        0x70..=0x7B => format!("F{}", vk - 0x6F),
        0x30..=0x39 => char::from_u32(vk).unwrap_or('?').to_string(),
        0x41..=0x5A => char::from_u32(vk).unwrap_or('?').to_string(),
        _ => format!("0x{:02X}", vk),
    }
}

pub fn app_data_root() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        PathBuf::from(local)
            .join("PitroyTech")
            .join("WinPrintScreenEnhance")
    } else {
        PathBuf::from(".").join("WinPrintScreenEnhanceData")
    }
}

pub fn default_captures_dir() -> PathBuf {
    unsafe {
        use windows::core::GUID;
        use windows::Win32::System::Com::CoTaskMemFree;
        use windows::Win32::UI::Shell::{SHGetKnownFolderPath, KF_FLAG_DEFAULT};

        // 1. Ưu tiên đọc đúng thư mục KnownFolder `FOLDERID_Screenshots` của Windows (kể cả khi người dùng đồng bộ OneDrive hoặc dời sang ổ D:)
        const FOLDERID_SCREENSHOTS: GUID = GUID::from_u128(0xb7bede81_df94_4682_a7d8_57a52620b86f);
        if let Ok(pwstr) = SHGetKnownFolderPath(&FOLDERID_SCREENSHOTS, KF_FLAG_DEFAULT, None) {
            let s = pwstr.to_string().unwrap_or_default();
            CoTaskMemFree(Some(pwstr.0 as *const c_void));
            if !s.trim().is_empty() {
                return PathBuf::from(s);
            }
        }

        // 2. Dự phòng `FOLDERID_Pictures\Screenshots`
        const FOLDERID_PICTURES: GUID = GUID::from_u128(0x33e28130_4e1e_4676_835a_98395c3bc3bb);
        if let Ok(pwstr) = SHGetKnownFolderPath(&FOLDERID_PICTURES, KF_FLAG_DEFAULT, None) {
            let s = pwstr.to_string().unwrap_or_default();
            CoTaskMemFree(Some(pwstr.0 as *const c_void));
            if !s.trim().is_empty() {
                return PathBuf::from(s).join("Screenshots");
            }
        }
    }

    if let Ok(profile) = std::env::var("USERPROFILE") {
        if !profile.trim().is_empty() {
            return PathBuf::from(profile).join("Pictures").join("Screenshots");
        }
    }
    app_data_root().join("Captures")
}

/// Thư mục lưu video quay màn hình mặc định theo chuẩn Windows 11 Snipping Tool (`FOLDERID_Videos\Screen Recordings`).
pub fn default_video_recordings_dir() -> PathBuf {
    unsafe {
        use windows::core::GUID;
        use windows::Win32::System::Com::CoTaskMemFree;
        use windows::Win32::UI::Shell::{SHGetKnownFolderPath, KF_FLAG_DEFAULT};

        // Đọc đúng thư mục gốc `FOLDERID_Videos` của người dùng (kể cả khi đã dời sang ổ D: hoặc đồng bộ OneDrive)
        const FOLDERID_VIDEOS: GUID = GUID::from_u128(0x18989b1d_99b5_455b_841c_ab7c74e4ddfc);
        if let Ok(pwstr) = SHGetKnownFolderPath(&FOLDERID_VIDEOS, KF_FLAG_DEFAULT, None) {
            let s = pwstr.to_string().unwrap_or_default();
            CoTaskMemFree(Some(pwstr.0 as *const c_void));
            if !s.trim().is_empty() {
                return PathBuf::from(s).join("Screen Recordings");
            }
        }
    }

    if let Ok(profile) = std::env::var("USERPROFILE") {
        if !profile.trim().is_empty() {
            return PathBuf::from(profile)
                .join("Videos")
                .join("Screen Recordings");
        }
    }
    app_data_root().join("Recordings")
}

pub fn config_file_path() -> PathBuf {
    app_data_root().join("config.json")
}

pub fn load_config() -> AppConfig {
    if let Some((mut reg_cfg, schema_ver)) = load_config_from_registry() {
        reg_cfg.auto_copy_clipboard = true;
        reg_cfg.smart_border_rgb &= 0x00FF_FFFF;
        reg_cfg.video_border_rgb &= 0x00FF_FFFF;
        reg_cfg.smart_border_glow_size = reg_cfg.smart_border_glow_size.min(100);
        if schema_ver < 14 && reg_cfg.smart_border_glow_size == 100 {
            reg_cfg.smart_border_glow_size = DEFAULT_SMART_GLOW_SIZE;
        }
        if reg_cfg.save_directory.trim().is_empty() {
            reg_cfg.save_directory = default_captures_dir().to_string_lossy().into_owned();
        }
        if reg_cfg.video_save_directory.trim().is_empty() {
            reg_cfg.video_save_directory =
                default_video_recordings_dir().to_string_lossy().into_owned();
        }
        if schema_ver < 20 || !config_file_path().exists() {
            let _ = save_config(&reg_cfg);
        }
        return reg_cfg;
    }

    let primary_json = config_file_path();
    if let Ok(raw) = fs::read_to_string(&primary_json) {
        let clean = raw.trim_start_matches('\u{feff}');
        if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(clean) {
            cfg.auto_copy_clipboard = true;
            if cfg.save_directory.trim().is_empty() {
                cfg.save_directory = default_captures_dir().to_string_lossy().into_owned();
            }
            if cfg.video_save_directory.trim().is_empty() {
                cfg.video_save_directory =
                    default_video_recordings_dir().to_string_lossy().into_owned();
            }
            let _ = save_config_to_registry(&cfg);
            return cfg;
        }
    }

    let cfg = AppConfig::factory_default();
    let _ = save_config(&cfg);
    cfg
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let mut normalized = cfg.clone();
    normalized.auto_copy_clipboard = true;
    if !normalized.remember_bar_positions {
        normalized.top_bar_anchor = None;
        normalized.post_bar_anchor = None;
    }
    let reg_res = save_config_to_registry(&normalized);
    let json_res = save_config_json_only(&normalized);
    reg_res.and(json_res)
}

fn save_config_json_only(cfg: &AppConfig) -> Result<(), String> {
    let dir = app_data_root();
    fs::create_dir_all(&dir).map_err(|e| format!("Config dir error: {}", e))?;
    if cfg.after_screenshot_action.auto_saves_image() && !cfg.save_directory.trim().is_empty() {
        let _ = fs::create_dir_all(cfg.save_directory.trim());
    }
    if cfg.after_video_action.auto_saves_video() && !cfg.video_save_directory.trim().is_empty() {
        let _ = fs::create_dir_all(cfg.video_save_directory.trim());
    }
    let json = serde_json::to_string_pretty(cfg).map_err(|e| format!("JSON serialize error: {}", e))?;
    let tmp_path = dir.join("config.json.tmp");
    fs::write(&tmp_path, json).map_err(|e| format!("Write temp error: {}", e))?;
    fs::rename(&tmp_path, config_file_path())
        .map_err(|e| format!("Update config.json error: {}", e))?;
    Ok(())
}

fn save_config_to_registry(cfg: &AppConfig) -> Result<(), String> {
    unsafe {
        let subkey: Vec<u16> = format!("{}\0", CONFIG_REGISTRY_SUBKEY)
            .encode_utf16()
            .collect();
        let mut hk = HKEY::default();
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hk,
            None,
        )
        .ok()
        .map_err(|e| format!("Registry open error: {}", e))?;

        write_reg_dword(hk, "SchemaVersion", 20);
        write_reg_dword(hk, "InterceptPrintScreen", u32::from(cfg.intercept_print_screen));
        write_reg_dword(hk, "InterceptWinShiftS", u32::from(cfg.intercept_win_shift_s));
        write_reg_dword(
            hk,
            "CtrlClickMultiWindow",
            u32::from(cfg.ctrl_click_multi_window),
        );

        write_reg_sz_val(hk, "HotkeySmart", &cfg.hk_smart.encode_reg());
        write_reg_sz_val(hk, "HotkeyRectangle", &cfg.hk_rectangle.encode_reg());
        write_reg_sz_val(hk, "HotkeyWindow", &cfg.hk_window.encode_reg());
        write_reg_sz_val(hk, "HotkeyFullScreen", &cfg.hk_fullscreen.encode_reg());
        write_reg_sz_val(hk, "HotkeyFreeform", &cfg.hk_freeform.encode_reg());
        write_reg_sz_val(hk, "HotkeyVideo", &cfg.hk_video.encode_reg());

        write_reg_sz_val(hk, "DefaultSnipMode", cfg.default_snip_mode.as_reg_str());
        write_reg_dword(hk, "CaptureShowCursor", u32::from(cfg.capture_show_cursor));
        write_reg_dword(hk, "OcrEngine", cfg.ocr_engine as u32);
        write_reg_dword(hk, "OcrHint", u32::from(cfg.ocr_hint));
        write_reg_dword(hk, "OcrDefault", u32::from(cfg.ocr_default));
        write_reg_dword(hk, "OcrBlock", u32::from(cfg.ocr_block));
        write_reg_dword(hk, "OcrPixel", u32::from(cfg.ocr_pixel));
        write_reg_dword(hk, "FreezeAndAdjust", u32::from(cfg.freeze_and_adjust));
        write_reg_dword(hk, "AutoCopyClipboard", 1);
        write_reg_sz_val(hk, "WindowCornerBg", cfg.window_corner_bg.as_reg_str());
        write_reg_dword(hk, "WindowShadow", u32::from(cfg.window_shadow));
        write_reg_dword(hk, "RecordSystemAudio", u32::from(cfg.record_system_audio));
        write_reg_dword(hk, "RecordMicAudio", u32::from(cfg.record_mic_audio));
        write_reg_dword(hk, "RecordShowCursor", u32::from(cfg.record_show_cursor));

        write_reg_sz_val(
            hk,
            "AfterScreenshotAction",
            cfg.after_screenshot_action.as_reg_str(),
        );
        write_reg_sz_val(hk, "AfterVideoAction", cfg.after_video_action.as_reg_str());
        write_reg_dword(
            hk,
            "SendWinNotification",
            u32::from(cfg.after_screenshot_action.sends_notification()),
        );
        write_reg_dword(
            hk,
            "AutoOpenSnippingTool",
            u32::from(cfg.after_screenshot_action.auto_opens_snipping_tool()),
        );
        write_reg_dword(
            hk,
            "AutoSaveFile",
            u32::from(cfg.after_screenshot_action.auto_saves_image()),
        );
        write_reg_dword(
            hk,
            "AutoOpenVideoTrim",
            u32::from(cfg.after_video_action.auto_opens_video_trim()),
        );
        write_reg_dword(
            hk,
            "AutoSaveVideoFile",
            u32::from(cfg.after_video_action.auto_saves_video()),
        );
        write_reg_sz_val(hk, "SaveNameFormat", cfg.save_name_format.as_reg_str());
        write_reg_sz_val(
            hk,
            "VideoSaveNameFormat",
            cfg.video_save_name_format.as_reg_str(),
        );
        write_reg_sz_val(hk, "SaveDirectory", &cfg.save_directory);
        write_reg_sz_val(hk, "VideoSaveDirectory", &cfg.video_save_directory);

        write_reg_sz_val(hk, "ThemeMode", cfg.theme_mode.as_reg_str());
        write_reg_sz_val(hk, "TopBarStyle", cfg.top_bar_style.as_reg_str());
        write_reg_sz_val(hk, "PostCaptureTheme", cfg.post_capture_theme.as_reg_str());
        write_reg_dword(hk, "RememberBarPositions", u32::from(cfg.remember_bar_positions));
        write_reg_sz_val(hk, "TopBarAnchor", &NormBarAnchor::encode_reg(cfg.top_bar_anchor));
        write_reg_sz_val(hk, "PostBarAnchor", &NormBarAnchor::encode_reg(cfg.post_bar_anchor));
        write_reg_dword(hk, "SmartBorderRgb", cfg.smart_border_rgb & 0x00FF_FFFF);
        write_reg_dword(hk, "VideoBorderRgb", cfg.video_border_rgb & 0x00FF_FFFF);
        write_reg_sz_val(hk, "SmartBorderStyle", cfg.smart_border_style.as_reg_str());
        write_reg_dword(hk, "SmartBorderGlow", u32::from(cfg.smart_border_glow));
        write_reg_dword(
            hk,
            "SmartBorderGlowSize",
            u32::from(cfg.smart_border_glow_size.min(100)),
        );

        write_reg_sz_val(hk, "Language", cfg.language.as_reg_str());
        write_reg_dword(hk, "StartWithWindows", u32::from(cfg.start_with_windows));
        write_reg_dword(hk, "StartMinimizedToTray", u32::from(cfg.start_minimized_to_tray));
        write_reg_dword(hk, "CloseToTray", u32::from(cfg.close_to_tray));
        write_reg_sz_val(hk, "ConfigJsonPath", &config_file_path().to_string_lossy());

        let _ = RegCloseKey(hk);
        Ok(())
    }
}

fn load_config_from_registry() -> Option<(AppConfig, u32)> {
    unsafe {
        let subkey: Vec<u16> = format!("{}\0", CONFIG_REGISTRY_SUBKEY)
            .encode_utf16()
            .collect();
        let mut hk = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            KEY_READ,
            &mut hk,
        )
        .is_err()
        {
            return None;
        }

        let schema = read_reg_dword(&subkey, "SchemaVersion");
        let _ = RegCloseKey(hk);
        let schema_ver = schema?;

        let def = AppConfig::factory_default();

        // Khi nâng cấp từ SchemaVersion <= 7, xóa phím mặc định cũ `Alt + S` (`1:83`) nếu người dùng chưa tự đổi,
        // giữ nguyên nếu người dùng đã gán phím tắt riêng khác.
        let hk_smart = if schema_ver >= 8 {
            read_reg_sz_val(&subkey, "HotkeySmart")
                .map(|s| HotkeyBinding::decode_reg(&s))
                .unwrap_or(def.hk_smart)
        } else if schema_ver == 7 {
            let parsed = read_reg_sz_val(&subkey, "HotkeySmart")
                .map(|s| HotkeyBinding::decode_reg(&s))
                .unwrap_or(def.hk_smart);
            if parsed == HotkeyBinding::new(HK_MOD_ALT, 0x53) {
                HotkeyBinding::none()
            } else {
                parsed
            }
        } else {
            HotkeyBinding::none()
        };

        let remember_bar_positions = if schema_ver >= 8 {
            read_reg_dword(&subkey, "RememberBarPositions")
                .map(|v| v != 0)
                .unwrap_or(def.remember_bar_positions)
        } else {
            def.remember_bar_positions
        };

        Some((AppConfig {
            intercept_print_screen: read_reg_dword(&subkey, "InterceptPrintScreen")
                .map(|v| v != 0)
                .unwrap_or(def.intercept_print_screen),
            intercept_win_shift_s: read_reg_dword(&subkey, "InterceptWinShiftS")
                .map(|v| v != 0)
                .unwrap_or(def.intercept_win_shift_s),
            ctrl_click_multi_window: if schema_ver >= 17 {
                read_reg_dword(&subkey, "CtrlClickMultiWindow")
                    .map(|v| v != 0)
                    .unwrap_or(def.ctrl_click_multi_window)
            } else {
                def.ctrl_click_multi_window
            },
            hk_smart,
            hk_rectangle: read_reg_sz_val(&subkey, "HotkeyRectangle")
                .map(|s| HotkeyBinding::decode_reg(&s))
                .unwrap_or_default(),
            hk_window: read_reg_sz_val(&subkey, "HotkeyWindow")
                .map(|s| HotkeyBinding::decode_reg(&s))
                .unwrap_or_default(),
            hk_fullscreen: read_reg_sz_val(&subkey, "HotkeyFullScreen")
                .map(|s| HotkeyBinding::decode_reg(&s))
                .unwrap_or_default(),
            hk_freeform: read_reg_sz_val(&subkey, "HotkeyFreeform")
                .map(|s| HotkeyBinding::decode_reg(&s))
                .unwrap_or_default(),
            hk_video: read_reg_sz_val(&subkey, "HotkeyVideo")
                .map(|s| HotkeyBinding::decode_reg(&s))
                .unwrap_or_default(),

            default_snip_mode: read_reg_sz_val(&subkey, "DefaultSnipMode")
                .map(|s| SnipMode::from_reg_str(&s))
                .unwrap_or(def.default_snip_mode),
            capture_show_cursor: if schema_ver >= 18 {
                read_reg_dword(&subkey, "CaptureShowCursor")
                    .map(|v| v != 0)
                    .unwrap_or(def.capture_show_cursor)
            } else {
                def.capture_show_cursor
            },
            ocr_engine: match read_reg_dword(&subkey, "OcrEngine") {
                Some(1)=>OcrEngine::Tiny,
                Some(2)=>OcrEngine::ViSynth,
                Some(_)=>OcrEngine::Auto,
                None=>read_reg_dword(&subkey,"OcrTiny")
                    .map(|v|OcrEngine::legacy(v!=0)).unwrap_or(def.ocr_engine),
            },
            ocr_hint: read_reg_dword(&subkey, "OcrHint").map(|v| v != 0).unwrap_or(def.ocr_hint),
            ocr_default: read_reg_dword(&subkey, "OcrDefault").map(|v| v != 0).unwrap_or(def.ocr_default),
            ocr_block: read_reg_dword(&subkey, "OcrBlock").map(|v| v != 0).unwrap_or(def.ocr_block),
            ocr_pixel: read_reg_dword(&subkey, "OcrPixel").map(|v| if [4,8,12,16].contains(&v) { v } else { 0 }).unwrap_or(def.ocr_pixel),
            freeze_and_adjust: if schema_ver >= 8 {
                read_reg_dword(&subkey, "FreezeAndAdjust")
                    .map(|v| v != 0)
                    .unwrap_or(def.freeze_and_adjust)
            } else {
                def.freeze_and_adjust
            },
            auto_copy_clipboard: true,
            window_corner_bg: read_reg_sz_val(&subkey, "WindowCornerBg")
                .map(|s| WindowCornerBg::from_reg_str(&s))
                .unwrap_or(def.window_corner_bg),
            window_shadow: read_reg_dword(&subkey, "WindowShadow")
                .map(|v| v != 0)
                .unwrap_or(def.window_shadow),
            record_system_audio: if schema_ver >= 13 {
                read_reg_dword(&subkey, "RecordSystemAudio")
                    .map(|v| v != 0)
                    .unwrap_or(def.record_system_audio)
            } else {
                def.record_system_audio
            },
            record_mic_audio: if schema_ver >= 20 {
                read_reg_dword(&subkey, "RecordMicAudio")
                    .map(|v| v != 0)
                    .unwrap_or(def.record_mic_audio)
            } else {
                def.record_mic_audio
            },
            record_show_cursor: if schema_ver >= 16 {
                read_reg_dword(&subkey, "RecordShowCursor")
                    .map(|v| v != 0)
                    .unwrap_or(def.record_show_cursor)
            } else {
                def.record_show_cursor
            },

            after_screenshot_action: if schema_ver >= 19 {
                read_reg_sz_val(&subkey, "AfterScreenshotAction")
                    .map(|s| AfterScreenshotAction::from_reg_str(&s))
                    .unwrap_or(def.after_screenshot_action)
            } else {
                let old_open_snip = read_reg_dword(&subkey, "AutoOpenSnippingTool")
                    .map(|v| v != 0)
                    .unwrap_or(false);
                let old_save = read_reg_dword(&subkey, "AutoSaveFile")
                    .map(|v| v != 0)
                    .unwrap_or(false);
                let old_notify = read_reg_dword(&subkey, "SendWinNotification")
                    .map(|v| v != 0)
                    .unwrap_or(true);
                if old_open_snip {
                    AfterScreenshotAction::OpenSnippingToolNow
                } else if old_save && !old_notify {
                    AfterScreenshotAction::CreateAndSaveImageNow
                } else if old_notify {
                    AfterScreenshotAction::NotifyToOpenSnippingTool
                } else if old_save {
                    AfterScreenshotAction::CreateAndSaveImageNow
                } else {
                    AfterScreenshotAction::ClipboardOnly
                }
            },
            after_video_action: if schema_ver >= 19 {
                read_reg_sz_val(&subkey, "AfterVideoAction")
                    .map(|s| AfterVideoAction::from_reg_str(&s))
                    .unwrap_or(def.after_video_action)
            } else {
                let old_open_trim = read_reg_dword(&subkey, "AutoOpenVideoTrim")
                    .map(|v| v != 0)
                    .unwrap_or(true);
                if old_open_trim {
                    AfterVideoAction::OpenVideoTrimNow
                } else {
                    AfterVideoAction::CreateAndSaveVideoNow
                }
            },
            save_name_format: read_reg_sz_val(&subkey, "SaveNameFormat")
                .map(|s| SaveNameFormat::from_reg_str(&s))
                .unwrap_or(def.save_name_format),
            video_save_name_format: if schema_ver >= 19 {
                read_reg_sz_val(&subkey, "VideoSaveNameFormat")
                    .map(|s| SaveNameFormat::from_reg_str(&s))
                    .unwrap_or(def.video_save_name_format)
            } else {
                read_reg_sz_val(&subkey, "SaveNameFormat")
                    .map(|s| SaveNameFormat::from_reg_str(&s))
                    .unwrap_or(def.video_save_name_format)
            },
            save_directory: read_reg_sz_val(&subkey, "SaveDirectory")
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(def.save_directory),
            video_save_directory: if schema_ver >= 16 {
                read_reg_sz_val(&subkey, "VideoSaveDirectory")
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(def.video_save_directory)
            } else {
                def.video_save_directory
            },

            theme_mode: read_reg_sz_val(&subkey, "ThemeMode")
                .map(|s| AppThemeMode::from_reg_str(&s))
                .unwrap_or(def.theme_mode),
            top_bar_style: read_reg_sz_val(&subkey, "TopBarStyle")
                .map(|s| TopBarStyle::from_reg_str(&s))
                .unwrap_or(def.top_bar_style),
            post_capture_theme: read_reg_sz_val(&subkey, "PostCaptureTheme")
                .map(|s| PostCaptureTheme::from_reg_str(&s))
                .unwrap_or(def.post_capture_theme),
            remember_bar_positions,
            top_bar_anchor: if remember_bar_positions {
                read_reg_sz_val(&subkey, "TopBarAnchor").and_then(|s| NormBarAnchor::decode_reg(&s))
            } else {
                None
            },
            post_bar_anchor: if remember_bar_positions {
                read_reg_sz_val(&subkey, "PostBarAnchor")
                    .and_then(|s| NormBarAnchor::decode_reg(&s))
            } else {
                None
            },
            smart_border_rgb: read_reg_dword(&subkey, "SmartBorderRgb")
                .map(|v| v & 0x00FF_FFFF)
                .unwrap_or(def.smart_border_rgb),
            video_border_rgb: if schema_ver >= 14 {
                read_reg_dword(&subkey, "VideoBorderRgb")
                    .map(|v| v & 0x00FF_FFFF)
                    .unwrap_or(def.video_border_rgb)
            } else {
                def.video_border_rgb
            },
            smart_border_style: read_reg_sz_val(&subkey, "SmartBorderStyle")
                .map(|s| SmartBorderStyle::from_reg_str(&s))
                .unwrap_or(def.smart_border_style),
            smart_border_glow: read_reg_dword(&subkey, "SmartBorderGlow")
                .map(|v| v != 0)
                .unwrap_or(def.smart_border_glow),
            smart_border_glow_size: read_reg_dword(&subkey, "SmartBorderGlowSize")
                .map(|v| v.min(100) as u8)
                .unwrap_or(def.smart_border_glow_size),

            language: read_reg_sz_val(&subkey, "Language")
                .map(|s| AppLang::from_reg_str(&s))
                .unwrap_or(def.language),
            start_with_windows: read_reg_dword(&subkey, "StartWithWindows")
                .map(|v| v != 0)
                .unwrap_or(def.start_with_windows),
            start_minimized_to_tray: read_reg_dword(&subkey, "StartMinimizedToTray")
                .map(|v| v != 0)
                .unwrap_or(def.start_minimized_to_tray),
            close_to_tray: read_reg_dword(&subkey, "CloseToTray")
                .map(|v| v != 0)
                .unwrap_or(def.close_to_tray),
        }, schema_ver))
    }
}

unsafe fn write_reg_dword(hk: HKEY, name: &str, val: u32) {
    let wname: Vec<u16> = format!("{}\0", name).encode_utf16().collect();
    let bytes = std::slice::from_raw_parts(&val as *const u32 as *const u8, size_of::<u32>());
    let _ = RegSetValueExW(hk, PCWSTR(wname.as_ptr()), 0, REG_DWORD, Some(bytes));
}

unsafe fn write_reg_sz_val(hk: HKEY, name: &str, val: &str) {
    let wname: Vec<u16> = format!("{}\0", name).encode_utf16().collect();
    let wval: Vec<u16> = val.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = std::slice::from_raw_parts(wval.as_ptr() as *const u8, wval.len() * 2);
    let _ = RegSetValueExW(hk, PCWSTR(wname.as_ptr()), 0, REG_SZ, Some(bytes));
}

unsafe fn read_reg_dword(subkey_utf16: &[u16], name: &str) -> Option<u32> {
    let wname: Vec<u16> = format!("{}\0", name).encode_utf16().collect();
    let mut out: u32 = 0;
    let mut cb = size_of::<u32>() as u32;
    if RegGetValueW(
        HKEY_CURRENT_USER,
        PCWSTR(subkey_utf16.as_ptr()),
        PCWSTR(wname.as_ptr()),
        RRF_RT_REG_DWORD,
        None,
        Some(&mut out as *mut u32 as *mut c_void),
        Some(&mut cb),
    )
    .is_ok()
    {
        Some(out)
    } else {
        None
    }
}

unsafe fn read_reg_sz_val(subkey_utf16: &[u16], name: &str) -> Option<String> {
    let wname: Vec<u16> = format!("{}\0", name).encode_utf16().collect();
    let mut buf = [0u16; 520];
    let mut cb = (buf.len() * 2) as u32;
    if RegGetValueW(
        HKEY_CURRENT_USER,
        PCWSTR(subkey_utf16.as_ptr()),
        PCWSTR(wname.as_ptr()),
        RRF_RT_REG_SZ,
        None,
        Some(buf.as_mut_ptr() as *mut c_void),
        Some(&mut cb),
    )
    .is_ok()
    {
        let len = ((cb as usize) / 2).saturating_sub(1);
        Some(String::from_utf16_lossy(&buf[..len]))
    } else {
        None
    }
}

pub fn persist_bar_positions_only(
    top_anchor: Option<NormBarAnchor>,
    post_anchor: Option<NormBarAnchor>,
) {
    let mut disk_cfg = load_config();
    if !disk_cfg.remember_bar_positions {
        return;
    }
    if disk_cfg.top_bar_anchor != top_anchor || disk_cfg.post_bar_anchor != post_anchor {
        disk_cfg.top_bar_anchor = top_anchor;
        disk_cfg.post_bar_anchor = post_anchor;
        let _ = save_config(&disk_cfg);
    }
}

pub fn persist_audio_toggles_only(record_system_audio: bool, record_mic_audio: bool) {
    let mut disk_cfg = load_config();
    if disk_cfg.record_system_audio != record_system_audio
        || disk_cfg.record_mic_audio != record_mic_audio
    {
        disk_cfg.record_system_audio = record_system_audio;
        disk_cfg.record_mic_audio = record_mic_audio;
        let _ = save_config(&disk_cfg);
    }
}

pub fn is_valid_save_dir_path(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    let p = Path::new(trimmed);
    p.is_absolute() && !trimmed.contains(['<', '>', '|', '"', '?', '*'])
}

#[test]
fn ocr_preferences_survive_upgrade_and_roundtrip(){
    let mut cfg:AppConfig=serde_json::from_str("{}").unwrap();
    assert_eq!(cfg.ocr_engine,OcrEngine::Auto);
    assert!(!cfg.ocr_default && cfg.ocr_hint);
    for (old,engine) in [(true,OcrEngine::Tiny),(false,OcrEngine::ViSynth)]{
        let migrated: AppConfig=serde_json::from_value(serde_json::json!({"ocr_tiny":old})).unwrap();
        assert_eq!(migrated.ocr_engine,engine);
    }
    cfg.ocr_engine=OcrEngine::ViSynth;
    cfg.ocr_default=true;
    cfg.ocr_hint=false;
    cfg.ocr_block=true;
    cfg.ocr_pixel=12;
    let saved=serde_json::to_vec(&cfg).unwrap();
    assert_eq!(serde_json::from_slice::<AppConfig>(&saved).unwrap(),cfg);
    assert!(HubTab::ALL.contains(&HubTab::Ocr));
}

#[test]
fn after_selection_choices_are_exclusive() {
    use AfterSelection::*;
    let mut cfg = AppConfig::factory_default();
    assert_eq!(cfg.after_selection(), Capture);
    cfg.freeze_and_adjust = true;
    cfg.ocr_default = true;
    assert_eq!(cfg.after_selection(), Blur);
    for action in [Notes, Blur, Capture, Blur, Notes] {
        cfg.set_after_selection(action);
        assert_eq!(cfg.after_selection(), action);
        assert!(!(cfg.freeze_and_adjust && cfg.ocr_default));
    }
}
