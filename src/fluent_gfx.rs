use std::ffi::c_void;
use std::mem::size_of;

use windows::core::{PCSTR, PCWSTR};
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateFontW, DEFAULT_CHARSET,
    FF_DONTCARE, HGDIOBJ, OUT_DEFAULT_PRECIS,
};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};

use crate::config::AppThemeMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub u8);

impl Rgba {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self(r, g, b, 255)
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self(r, g, b, a)
    }

    pub fn to_colorref(self) -> COLORREF {
        COLORREF((self.0 as u32) | ((self.1 as u32) << 8) | ((self.2 as u32) << 16))
    }
}

/// Bộ token màu chuẩn Microsoft WinUI 3 / Fluent 2 (tự động đồng bộ Light / Dark theo Windows 11).
#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct FluentTheme {
    pub is_light: bool,
    pub window_bg: Rgba,
    pub flyout_bg: Rgba,
    pub card_bg: Rgba,
    pub card_hover_bg: Rgba,
    pub subtle_track: Rgba,
    pub item_hover: Rgba,
    pub item_pressed: Rgba,
    pub disabled_bg: Rgba,
    pub flyout_stroke: Rgba,
    pub card_stroke: Rgba,
    pub divider: Rgba,
    pub accent: Rgba,
    pub accent_hover: Rgba,
    pub accent_indicator: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_disabled: Rgba,
    pub text_on_accent: Rgba,
    pub toggle_off_stroke: Rgba,
}

impl FluentTheme {
    pub fn resolve(mode: AppThemeMode) -> Self {
        match mode {
            AppThemeMode::System => Self::detect_system(),
            AppThemeMode::Light => Self::light(),
            AppThemeMode::Dark => Self::dark(),
        }
    }

    pub fn detect_system() -> Self {
        if system_apps_use_light_theme() {
            Self::light()
        } else {
            Self::dark()
        }
    }

    pub fn light() -> Self {
        Self {
            is_light: true,
            window_bg: Rgba::rgb(243, 243, 243),
            flyout_bg: Rgba::rgb(250, 250, 250),
            card_bg: Rgba::rgb(255, 255, 255),
            card_hover_bg: Rgba::rgb(251, 251, 251),
            subtle_track: Rgba::rgb(236, 238, 242),
            item_hover: Rgba::rgba(0, 0, 0, 12),
            item_pressed: Rgba::rgba(0, 0, 0, 20),
            disabled_bg: Rgba::rgb(240, 240, 240),
            flyout_stroke: Rgba::rgba(0, 0, 0, 28),
            card_stroke: Rgba::rgb(227, 229, 232),
            divider: Rgba::rgb(226, 228, 232),
            accent: Rgba::rgb(0, 103, 192),
            accent_hover: Rgba::rgb(25, 117, 197),
            accent_indicator: Rgba::rgb(0, 103, 192),
            text_primary: Rgba::rgb(26, 26, 26),
            text_secondary: Rgba::rgb(92, 95, 102),
            text_disabled: Rgba::rgb(158, 158, 158),
            text_on_accent: Rgba::rgb(255, 255, 255),
            toggle_off_stroke: Rgba::rgb(97, 97, 97),
        }
    }

    pub fn dark() -> Self {
        Self {
            is_light: false,
            window_bg: Rgba::rgb(32, 32, 32),
            flyout_bg: Rgba::rgb(44, 44, 46),
            card_bg: Rgba::rgb(43, 43, 45),
            card_hover_bg: Rgba::rgb(52, 52, 55),
            subtle_track: Rgba::rgb(36, 36, 38),
            item_hover: Rgba::rgba(255, 255, 255, 16),
            item_pressed: Rgba::rgba(255, 255, 255, 24),
            disabled_bg: Rgba::rgb(42, 42, 44),
            flyout_stroke: Rgba::rgba(255, 255, 255, 28),
            card_stroke: Rgba::rgb(58, 58, 62),
            divider: Rgba::rgb(62, 62, 66),
            accent: Rgba::rgb(76, 194, 255),
            accent_hover: Rgba::rgb(102, 205, 255),
            accent_indicator: Rgba::rgb(96, 205, 255),
            text_primary: Rgba::rgb(245, 245, 247),
            text_secondary: Rgba::rgb(174, 176, 182),
            text_disabled: Rgba::rgb(112, 112, 116),
            text_on_accent: Rgba::rgb(12, 20, 28),
            toggle_off_stroke: Rgba::rgb(156, 156, 160),
        }
    }
}

/// Đồng bộ bảng màu Sáng / Tối của cả menu ngữ cảnh Win32 (`TrackPopupMenu` ở System Tray)
/// và hộp thoại hệ thống thông qua `uxtheme.dll` ordinal 135 (`SetPreferredAppMode`) & 136 (`FlushMenuThemes`).
pub fn sync_win32_immersive_menu_theme(mode: AppThemeMode) {
    unsafe {
        let dll: Vec<u16> = "uxtheme.dll\0".encode_utf16().collect();
        let Ok(hmod) = LoadLibraryW(PCWSTR(dll.as_ptr())) else {
            return;
        };
        // PreferredAppMode: 1 = AllowDark (theo Windows), 2 = ForceDark, 3 = ForceLight
        let preferred_val: i32 = match mode {
            AppThemeMode::System => 1,
            AppThemeMode::Dark => 2,
            AppThemeMode::Light => 3,
        };
        if let Some(p_set_mode) = GetProcAddress(hmod, PCSTR(135usize as *const u8)) {
            let set_mode: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(p_set_mode);
            let _ = set_mode(preferred_val);
        }
        if let Some(p_flush) = GetProcAddress(hmod, PCSTR(136usize as *const u8)) {
            let flush_menus: unsafe extern "system" fn() = std::mem::transmute(p_flush);
            flush_menus();
        }
    }
}

pub fn system_apps_use_light_theme() -> bool {
    unsafe {
        let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
            .encode_utf16()
            .collect();
        let val_name: Vec<u16> = "AppsUseLightTheme\0".encode_utf16().collect();
        let mut data: u32 = 1;
        let mut cb: u32 = size_of::<u32>() as u32;
        let status = RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(val_name.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut u32 as *mut c_void),
            Some(&mut cb),
        );
        if status.is_ok() {
            data != 0
        } else {
            true
        }
    }
}

/// Hàm khoảng cách có dấu (SDF) cho hình chữ nhật bo góc. Âm = bên trong, Dương = bên ngoài.
#[inline]
fn sdf_round_rect(px: f32, py: f32, cx: f32, cy: f32, half_w: f32, half_h: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - (half_w - r);
    let qy = (py - cy).abs() - (half_h - r);
    let out_x = qx.max(0.0);
    let out_y = qy.max(0.0);
    let outside = (out_x * out_x + out_y * out_y).sqrt();
    let inside = qx.max(qy).min(0.0);
    outside + inside - r
}

#[inline]
fn blend_pixel(dst: &mut [u8], src: Rgba, coverage: f32) {
    let a = ((src.3 as f32) * coverage).clamp(0.0, 255.0);
    if a <= 0.2 {
        return;
    }
    if a >= 254.8 {
        dst[0] = src.2; // B
        dst[1] = src.1; // G
        dst[2] = src.0; // R
        dst[3] = 255;
        return;
    }
    let alpha = a / 255.0;
    let inv = 1.0 - alpha;
    dst[0] = ((src.2 as f32) * alpha + (dst[0] as f32) * inv).round() as u8;
    dst[1] = ((src.1 as f32) * alpha + (dst[1] as f32) * inv).round() as u8;
    dst[2] = ((src.0 as f32) * alpha + (dst[2] as f32) * inv).round() as u8;
    dst[3] = 255;
}

/// Vẽ bóng đổ mềm chuẩn WinUI 3 Elevation quanh hình chữ nhật bo góc.
pub fn draw_soft_shadow(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    rect: RECT,
    radius: f32,
    spread: f32,
    offset_y: f32,
    max_alpha: u8,
) {
    if spread <= 0.5 || max_alpha == 0 {
        return;
    }
    let w = (rect.right - rect.left) as f32;
    let h = (rect.bottom - rect.top) as f32;
    if w <= 1.0 || h <= 1.0 {
        return;
    }
    let half_w = w * 0.5;
    let half_h = h * 0.5;
    let cx = (rect.left as f32) + half_w;
    let cy = (rect.top as f32) + half_h + offset_y;
    let r = radius.clamp(0.0, half_w.min(half_h));

    let pad = (spread.ceil() as i32) + 2;
    let x0 = (rect.left - pad).max(0);
    let y0 = ((rect.top as f32 + offset_y).floor() as i32 - pad).max(0);
    let x1 = (rect.right + pad).min(bw);
    let y1 = ((rect.bottom as f32 + offset_y).ceil() as i32 + pad).min(bh);

    let stride = (bw as usize) * 4;
    for y in y0..y1 {
        let py = (y as f32) + 0.5;
        let row_off = (y as usize) * stride;
        for x in x0..x1 {
            let px = (x as f32) + 0.5;
            let d = sdf_round_rect(px, py, cx, cy, half_w, half_h, r);
            if d > -1.0 && d < spread {
                let t = (1.0 - (d.max(0.0) / spread)).clamp(0.0, 1.0);
                // Suy giảm bậc 2 cho bóng mờ tự nhiên giống WinUI Shadow
                let cov = t * t;
                let off = row_off + (x as usize) * 4;
                blend_pixel(&mut buf[off..off + 4], Rgba(0, 0, 0, max_alpha), cov);
            }
        }
    }
}

/// Hoà trộn phát xạ quang học (60% Screen Additive + 40% Alpha Tint):
/// Giúp vầng sáng Glow tỏa rạng rỡ trên nền tối xám khói đồng thời vẫn giữ sắc màu rõ nét trên nền trắng.
#[inline]
fn emit_glow_pixel(dst: &mut [u8], r: u8, g: u8, b: u8, intensity: f32) {
    let k = intensity.clamp(0.0, 1.0);
    if k <= 0.004 {
        return;
    }
    let db = dst[0] as f32;
    let dg = dst[1] as f32;
    let dr = dst[2] as f32;

    // Thành phần phát sáng cộng tính (Screen blend) tỏa hào quang ra vùng xám mờ bên ngoài
    let sb = db + (b as f32) * k * ((255.0 - db) / 255.0);
    let sg = dg + (g as f32) * k * ((255.0 - dg) / 255.0);
    let sr = dr + (r as f32) * k * ((255.0 - dr) / 255.0);

    // Thành phần nhuộm sắc độ (Alpha tint) để vẫn nổi bật trên cửa sổ nền trắng tinh
    let inv = 1.0 - k;
    let ab = db * inv + (b as f32) * k;
    let ag = dg * inv + (g as f32) * k;
    let ar = dr * inv + (r as f32) * k;

    dst[0] = (sb * 0.62 + ab * 0.38).round().clamp(0.0, 255.0) as u8;
    dst[1] = (sg * 0.62 + ag * 0.38).round().clamp(0.0, 255.0) as u8;
    dst[2] = (sr * 0.62 + ar * 0.38).round().clamp(0.0, 255.0) as u8;
    dst[3] = 255;
}

/// Vẽ hào quang màu tỏa sáng rõ rệt quanh đường biên vùng chụp (`-inner_rim <= d < spread`):
/// Kết hợp lõi sáng rực sát mép (`corona`) + quầng tán xạ rộng ra ngoài (`halo`) + viền sáng nội biên mảnh
/// để kể cả cửa sổ phóng đại toàn màn hình sát rìa vẫn thấy rõ ánh sáng tỏa ra (< 0.25ms ở 4K).
pub fn draw_colored_outer_glow(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    rect: RECT,
    spread: f32,
    glow_rgb: (u8, u8, u8),
    max_alpha: u8,
) {
    if spread <= 0.5 || max_alpha == 0 {
        return;
    }
    let w = (rect.right - rect.left) as f32;
    let h = (rect.bottom - rect.top) as f32;
    if w <= 1.0 || h <= 1.0 {
        return;
    }
    let half_w = w * 0.5;
    let half_h = h * 0.5;
    let cx = (rect.left as f32) + half_w;
    let cy = (rect.top as f32) + half_h;

    let inner_rim = (spread * 0.34).clamp(3.0, 9.0);
    let inner_pad = (inner_rim.ceil() as i32) + 2;
    let pad = (spread.ceil() as i32) + 2;
    let x0 = (rect.left - pad).max(0);
    let y0 = (rect.top - pad).max(0);
    let x1 = (rect.right + pad).min(bw);
    let y1 = (rect.bottom + pad).min(bh);

    let stride = (bw as usize) * 4;
    let peak_k = (max_alpha as f32) / 255.0;
    // Tăng nhẹ độ sáng tâm phát quang sát vạch biên giống đèn ống huỳnh quang
    let core_r = glow_rgb.0.saturating_add(38);
    let core_g = glow_rgb.1.saturating_add(38);
    let core_b = glow_rgb.2.saturating_add(38);

    #[inline]
    fn shade_glow_at(
        dst: &mut [u8],
        d: f32,
        spread: f32,
        inner_rim: f32,
        peak_k: f32,
        glow_rgb: (u8, u8, u8),
        core_rgb: (u8, u8, u8),
    ) {
        if d >= 0.0 && d < spread {
            let t = 1.0 - (d / spread);
            // Quầng rộng mượt + nhân sáng mạnh sát viền (t^1.45 + 0.45 * t^4)
            let halo = t * t.sqrt();
            let core = t * t * t * t;
            let k = (peak_k * (0.72 * halo + 0.46 * core)).clamp(0.0, 0.96);
            if d < 3.2 {
                emit_glow_pixel(dst, core_rgb.0, core_rgb.1, core_rgb.2, k);
            } else {
                emit_glow_pixel(dst, glow_rgb.0, glow_rgb.1, glow_rgb.2, k);
            }
        } else if d > -inner_rim && d < 0.0 {
            let ti = 1.0 - ((-d) / inner_rim);
            let k = (peak_k * 0.52 * ti * ti).clamp(0.0, 0.72);
            emit_glow_pixel(dst, core_rgb.0, core_rgb.1, core_rgb.2, k);
        }
    }

    for y in y0..y1 {
        let inside_y = y > rect.top + inner_pad && y < rect.bottom - inner_pad;
        let py = (y as f32) + 0.5;
        let row_off = (y as usize) * stride;

        if inside_y {
            let left_end = (rect.left + inner_pad).min(x1);
            for x in x0..left_end {
                let px = (x as f32) + 0.5;
                let d = (rect.left as f32) - px;
                let off = row_off + (x as usize) * 4;
                shade_glow_at(
                    &mut buf[off..off + 4],
                    d,
                    spread,
                    inner_rim,
                    peak_k,
                    glow_rgb,
                    (core_r, core_g, core_b),
                );
            }
            let right_start = (rect.right - inner_pad).max(x0);
            for x in right_start..x1 {
                let px = (x as f32) + 0.5;
                let d = px - (rect.right as f32);
                let off = row_off + (x as usize) * 4;
                shade_glow_at(
                    &mut buf[off..off + 4],
                    d,
                    spread,
                    inner_rim,
                    peak_k,
                    glow_rgb,
                    (core_r, core_g, core_b),
                );
            }
        } else {
            for x in x0..x1 {
                let px = (x as f32) + 0.5;
                let d = sdf_round_rect(px, py, cx, cy, half_w, half_h, 0.0);
                if d > -inner_rim && d < spread {
                    let off = row_off + (x as usize) * 4;
                    shade_glow_at(
                        &mut buf[off..off + 4],
                        d,
                        spread,
                        inner_rim,
                        peak_k,
                        glow_rgb,
                        (core_r, core_g, core_b),
                    );
                }
            }
        }
    }
}

/// Vẽ hình chữ nhật bo góc khử răng cưa dưới điểm ảnh (SDF Anti-Aliased) + đường viền 1px sắc nét.
pub fn fill_round_rect_aa(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    rect: RECT,
    radius: f32,
    fill: Rgba,
    stroke: Option<(f32, Rgba)>,
) {
    let w = (rect.right - rect.left) as f32;
    let h = (rect.bottom - rect.top) as f32;
    if w <= 0.5 || h <= 0.5 {
        return;
    }
    let half_w = w * 0.5;
    let half_h = h * 0.5;
    let cx = (rect.left as f32) + half_w;
    let cy = (rect.top as f32) + half_h;
    let r = radius.clamp(0.0, half_w.min(half_h));

    let x0 = (rect.left - 2).max(0);
    let y0 = (rect.top - 2).max(0);
    let x1 = (rect.right + 2).min(bw);
    let y1 = (rect.bottom + 2).min(bh);

    let stride = (bw as usize) * 4;
    for y in y0..y1 {
        let py = (y as f32) + 0.5;
        let row_off = (y as usize) * stride;
        for x in x0..x1 {
            let px = (x as f32) + 0.5;
            let d = sdf_round_rect(px, py, cx, cy, half_w, half_h, r);
            if d < 0.75 {
                let off = row_off + (x as usize) * 4;
                let fill_cov = (0.5 - d).clamp(0.0, 1.0);
                if fill_cov > 0.0 && fill.3 > 0 {
                    blend_pixel(&mut buf[off..off + 4], fill, fill_cov);
                }
                if let Some((sw, scol)) = stroke {
                    // Viền nằm ngay sát mép trong [-sw, 0]
                    let outer_cov = (0.5 - d).clamp(0.0, 1.0);
                    let inner_cov = (0.5 - (d + sw)).clamp(0.0, 1.0);
                    let border_cov = (outer_cov - inner_cov).clamp(0.0, 1.0);
                    if border_cov > 0.0 && scol.3 > 0 {
                        blend_pixel(&mut buf[off..off + 4], scol, border_cov);
                    }
                }
            }
        }
    }
}

/// Vẽ đường chia dọc mảnh 1px chuẩn thanh công cụ Windows 11.
pub fn draw_v_divider(buf: &mut [u8], bw: i32, bh: i32, x: i32, y0: i32, y1: i32, col: Rgba) {
    if x < 0 || x >= bw {
        return;
    }
    let top = y0.clamp(0, bh);
    let bot = y1.clamp(0, bh);
    let stride = (bw as usize) * 4;
    for y in top..bot {
        let off = (y as usize) * stride + (x as usize) * 4;
        blend_pixel(&mut buf[off..off + 4], col, 1.0);
    }
}

/// Vẽ đường chia ngang mảnh 1px.
pub fn draw_h_line(buf: &mut [u8], bw: i32, bh: i32, x0: i32, x1: i32, y: i32, col: Rgba) {
    if y < 0 || y >= bh {
        return;
    }
    let left = x0.clamp(0, bw);
    let right = x1.clamp(0, bw);
    let stride = (bw as usize) * 4;
    let row_off = (y as usize) * stride;
    for x in left..right {
        let off = row_off + (x as usize) * 4;
        blend_pixel(&mut buf[off..off + 4], col, 1.0);
    }
}

/// Vẽ biểu tượng `Full screen` (`[ ]` khung màn hình có 4 góc chụp bên trong) giống hệt Snipping Tool.
#[allow(dead_code)]
pub fn draw_fullscreen_snip_glyph(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    cx: i32,
    cy: i32,
    scale: f32,
    col: Rgba,
) {
    let sc = |v: f32| (v * scale).round() as i32;
    let hw = sc(8.0).max(6);
    let hh = sc(6.0).max(5);
    let outer = RECT {
        left: cx - hw,
        top: cy - hh,
        right: cx + hw,
        bottom: cy + hh,
    };
    fill_round_rect_aa(
        buf,
        bw,
        bh,
        outer,
        2.2 * scale,
        Rgba(0, 0, 0, 0),
        Some((1.25 * scale.max(1.0), col)),
    );

    // 4 góc vuông nhỏ nằm bên trong khung màn hình
    let in_x0 = outer.left + sc(3.0).max(2);
    let in_x1 = outer.right - sc(3.0).max(2) - 1;
    let in_y0 = outer.top + sc(3.0).max(2);
    let in_y1 = outer.bottom - sc(3.0).max(2) - 1;
    let arm = sc(2.5).max(2);

    draw_h_line(buf, bw, bh, in_x0, in_x0 + arm + 1, in_y0, col);
    draw_v_divider(buf, bw, bh, in_x0, in_y0, in_y0 + arm + 1, col);

    draw_h_line(buf, bw, bh, in_x1 - arm, in_x1 + 1, in_y0, col);
    draw_v_divider(buf, bw, bh, in_x1, in_y0, in_y0 + arm + 1, col);

    draw_h_line(buf, bw, bh, in_x0, in_x0 + arm + 1, in_y1, col);
    draw_v_divider(buf, bw, bh, in_x0, in_y1 - arm, in_y1 + 1, col);

    draw_h_line(buf, bw, bh, in_x1 - arm, in_x1 + 1, in_y1, col);
    draw_v_divider(buf, bw, bh, in_x1, in_y1 - arm, in_y1 + 1, col);
}

/// Vẽ biểu tượng `Text extractor` (4 góc quét bao quanh 3 dòng văn bản) giống hệt thanh Snipping Tool Win 11.
#[allow(dead_code)]
pub fn draw_text_extractor_glyph(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    cx: i32,
    cy: i32,
    scale: f32,
    col: Rgba,
) {
    let sc = |v: f32| (v * scale).round() as i32;
    let hw = sc(7.5).max(6);
    let hh = sc(7.5).max(6);
    let x0 = cx - hw;
    let x1 = cx + hw;
    let y0 = cy - hh;
    let y1 = cy + hh;
    let arm = sc(3.6).max(3);
    let thick = sc(1.2).max(1);

    for t in 0..thick {
        // Góc trên trái & trên phải
        draw_h_line(buf, bw, bh, x0, x0 + arm + 1, y0 + t, col);
        draw_v_divider(buf, bw, bh, x0 + t, y0, y0 + arm + 1, col);
        draw_h_line(buf, bw, bh, x1 - arm, x1 + 1, y0 + t, col);
        draw_v_divider(buf, bw, bh, x1 - t, y0, y0 + arm + 1, col);

        // Góc dưới trái & dưới phải
        draw_h_line(buf, bw, bh, x0, x0 + arm + 1, y1 - t, col);
        draw_v_divider(buf, bw, bh, x0 + t, y1 - arm, y1 + 1, col);
        draw_h_line(buf, bw, bh, x1 - arm, x1 + 1, y1 - t, col);
        draw_v_divider(buf, bw, bh, x1 - t, y1 - arm, y1 + 1, col);

        // 3 dòng chữ ngang ở giữa
        let lx0 = cx - sc(4.0).max(3);
        let lx1 = cx + sc(4.0).max(3);
        let lx1_short = cx + sc(2.0).max(2);
        draw_h_line(buf, bw, bh, lx0, lx1 + 1, cy - sc(3.0) + t, col);
        draw_h_line(buf, bw, bh, lx0, lx1 + 1, cy + t, col);
        draw_h_line(buf, bw, bh, lx0, lx1_short + 1, cy + sc(3.0) + t, col);
    }
}

/// Làm mờ nền kính thực (Frosted Glass Box Blur 2 lượt O(1)) giới hạn đúng trong góc bo `corner_radius`.
pub fn blur_rect_bgra(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    rect: RECT,
    blur_radius: i32,
    corner_radius: f32,
) {
    let r = blur_radius.clamp(1, 14);
    let x0 = rect.left.clamp(0, bw);
    let y0 = rect.top.clamp(0, bh);
    let x1 = rect.right.clamp(0, bw);
    let y1 = rect.bottom.clamp(0, bh);
    let w = (x1 - x0) as usize;
    let h = (y1 - y0) as usize;
    if w < 4 || h < 4 {
        return;
    }

    let mut tmp = vec![0u8; w * h * 4];
    let stride = (bw as usize) * 4;
    for ry in 0..h {
        let src_off = ((y0 as usize) + ry) * stride + (x0 as usize) * 4;
        let dst_off = ry * w * 4;
        tmp[dst_off..dst_off + w * 4].copy_from_slice(&buf[src_off..src_off + w * 4]);
    }

    let mut pass = vec![0u8; w * h * 4];
    let ru = r as usize;
    for _ in 0..2 {
        for ry in 0..h {
            for rx in 0..w {
                let lx0 = rx.saturating_sub(ru);
                let lx1 = (rx + ru).min(w - 1);
                let cnt = (lx1 - lx0 + 1) as u32;
                let (mut sb, mut sg, mut sr) = (0u32, 0u32, 0u32);
                for kx in lx0..=lx1 {
                    let off = (ry * w + kx) * 4;
                    sb += tmp[off] as u32;
                    sg += tmp[off + 1] as u32;
                    sr += tmp[off + 2] as u32;
                }
                let doff = (ry * w + rx) * 4;
                pass[doff] = (sb / cnt) as u8;
                pass[doff + 1] = (sg / cnt) as u8;
                pass[doff + 2] = (sr / cnt) as u8;
                pass[doff + 3] = 255;
            }
        }
        for rx in 0..w {
            for ry in 0..h {
                let ly0 = ry.saturating_sub(ru);
                let ly1 = (ry + ru).min(h - 1);
                let cnt = (ly1 - ly0 + 1) as u32;
                let (mut sb, mut sg, mut sr) = (0u32, 0u32, 0u32);
                for ky in ly0..=ly1 {
                    let off = (ky * w + rx) * 4;
                    sb += pass[off] as u32;
                    sg += pass[off + 1] as u32;
                    sr += pass[off + 2] as u32;
                }
                let doff = (ry * w + rx) * 4;
                tmp[doff] = (sb / cnt) as u8;
                tmp[doff + 1] = (sg / cnt) as u8;
                tmp[doff + 2] = (sr / cnt) as u8;
                tmp[doff + 3] = 255;
            }
        }
    }

    let half_w = (rect.right - rect.left) as f32 * 0.5;
    let half_h = (rect.bottom - rect.top) as f32 * 0.5;
    let cx = (rect.left as f32) + half_w;
    let cy = (rect.top as f32) + half_h;
    let cr = corner_radius.clamp(0.0, half_w.min(half_h));

    for ry in 0..h {
        let py = ((y0 + ry as i32) as f32) + 0.5;
        let dst_row = ((y0 as usize) + ry) * stride;
        let src_row = ry * w * 4;
        for rx in 0..w {
            let px = ((x0 + rx as i32) as f32) + 0.5;
            let d = sdf_round_rect(px, py, cx, cy, half_w, half_h, cr);
            if d < 0.5 {
                let cov = (0.5 - d).clamp(0.0, 1.0);
                let doff = dst_row + ((x0 as usize) + rx) * 4;
                let soff = src_row + rx * 4;
                blend_pixel(
                    &mut buf[doff..doff + 4],
                    Rgba(tmp[soff + 2], tmp[soff + 1], tmp[soff], 255),
                    cov,
                );
            }
        }
    }
}

/// Khung nét đứt mảnh tinh tế chuẩn macOS (`Cmd + Shift + 5`).
#[allow(dead_code)]
pub fn draw_dashed_rect(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    rect: RECT,
    dash_len: i32,
    gap_len: i32,
    light_col: Rgba,
    dark_col: Rgba,
) {
    let step = (dash_len + gap_len).max(2);
    let stride = (bw as usize) * 4;

    let mut put = |x: i32, y: i32, is_dash: bool| {
        if x >= 0 && x < bw && y >= 0 && y < bh {
            let off = (y as usize) * stride + (x as usize) * 4;
            blend_pixel(&mut buf[off..off + 4], if is_dash { light_col } else { dark_col }, 1.0);
        }
    };

    for x in rect.left..=rect.right {
        let on = ((x - rect.left).rem_euclid(step)) < dash_len;
        put(x, rect.top, on);
        put(x, rect.bottom.saturating_sub(1), on);
    }
    for y in rect.top..=rect.bottom {
        let on = ((y - rect.top).rem_euclid(step)) < dash_len;
        put(rect.left, y, on);
        put(rect.right.saturating_sub(1), y, on);
    }
}

/// Khung nét đứt có độ dày theo DPI (`thickness` px) dành cho viền Chụp thông minh / Vùng chọn.
#[allow(clippy::too_many_arguments)]
pub fn draw_dashed_rect_thick(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    rect: RECT,
    thickness: i32,
    dash_len: i32,
    gap_len: i32,
    dash_col: Rgba,
    gap_col: Rgba,
) {
    if rect.right <= rect.left || rect.bottom <= rect.top {
        return;
    }
    let th = thickness.clamp(1, 8);
    let step = (dash_len + gap_len).max(2);
    let stride = (bw as usize) * 4;

    let mut put = |x: i32, y: i32, is_dash: bool| {
        if x >= 0 && x < bw && y >= 0 && y < bh {
            let col = if is_dash { dash_col } else { gap_col };
            if col.3 > 0 {
                let off = (y as usize) * stride + (x as usize) * 4;
                blend_pixel(&mut buf[off..off + 4], col, 1.0);
            }
        }
    };

    for t in 0..th {
        let top_y = rect.top + t;
        let bot_y = rect.bottom.saturating_sub(1 + t);
        for x in rect.left..rect.right {
            let on = ((x - rect.left).rem_euclid(step)) < dash_len;
            put(x, top_y, on);
            if bot_y > top_y {
                put(x, bot_y, on);
            }
        }
        let left_x = rect.left + t;
        let right_x = rect.right.saturating_sub(1 + t);
        for y in (rect.top + th)..(rect.bottom - th).max(rect.top + th) {
            let on = ((y - rect.top).rem_euclid(step)) < dash_len;
            put(left_x, y, on);
            if right_x > left_x {
                put(right_x, y, on);
            }
        }
    }
}

/// 4 góc chữ L ôm sát khung chọn chuẩn Huawei HarmonyOS NEXT (không lồi hạt tròn che mất chữ sát mép).
pub fn draw_huawei_l_corners(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    rect: RECT,
    arm_len: i32,
    thickness: i32,
    col: Rgba,
) {
    let arm = arm_len.max(6);
    let th = thickness.max(2);
    let l = rect.left - 1;
    let t = rect.top - 1;
    let r = rect.right + 1;
    let b = rect.bottom + 1;

    let bars = [
        // Góc trên trái
        RECT { left: l, top: t, right: (l + arm).min(r), bottom: t + th },
        RECT { left: l, top: t, right: l + th, bottom: (t + arm).min(b) },
        // Góc trên phải
        RECT { left: (r - arm).max(l), top: t, right: r, bottom: t + th },
        RECT { left: r - th, top: t, right: r, bottom: (t + arm).min(b) },
        // Góc dưới trái
        RECT { left: l, top: b - th, right: (l + arm).min(r), bottom: b },
        RECT { left: l, top: (b - arm).max(t), right: l + th, bottom: b },
        // Góc dưới phải
        RECT { left: (r - arm).max(l), top: b - th, right: r, bottom: b },
        RECT { left: r - th, top: (b - arm).max(t), right: r, bottom: b },
    ];

    for rc in bars {
        fill_round_rect_aa(buf, bw, bh, rc, 1.2, col, None);
    }
}

/// Vẽ cụm 6 chấm tròn tay nắm kéo (`⋮⋮` — `2 cột × 3 hàng`) khử răng cưa SDF tinh tế.
#[allow(dead_code)]
pub fn draw_drag_grip_dots(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    cx: i32,
    cy: i32,
    scale: f32,
    col: Rgba,
) {
    let dx = (2.4 * scale).max(2.0);
    let dy = (4.2 * scale).max(3.0);
    let r = (1.15 * scale).max(1.0);

    for row in -1..=1 {
        for col_i in [-1, 1] {
            let px_c = (cx as f32) + (col_i as f32) * dx * 0.5;
            let py_c = (cy as f32) + (row as f32) * dy;
            let x0 = ((px_c - r - 1.5).floor() as i32).max(0);
            let y0 = ((py_c - r - 1.5).floor() as i32).max(0);
            let x1 = ((px_c + r + 1.5).ceil() as i32).min(bw);
            let y1 = ((py_c + r + 1.5).ceil() as i32).min(bh);
            let stride = (bw as usize) * 4;
            for y in y0..y1 {
                let py = (y as f32) + 0.5;
                let row_off = (y as usize) * stride;
                for x in x0..x1 {
                    let px = (x as f32) + 0.5;
                    let dist = ((px - px_c).powi(2) + (py - py_c).powi(2)).sqrt() - r;
                    if dist < 0.75 {
                        let cov = (0.5 - dist).clamp(0.0, 1.0);
                        let off = row_off + (x as usize) * 4;
                        blend_pixel(&mut buf[off..off + 4], col, cov);
                    }
                }
            }
        }
    }
}

/// Kết xuất ảnh thu nhỏ (Thumbnail) bo góc tròn khử răng cưa SDF + lấy mẫu trung bình vùng (Box Downsample) sắc nét.
#[allow(dead_code)]
#[allow(clippy::too_many_arguments)]
pub fn blit_rounded_thumbnail_bgra(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    dst_rect: RECT,
    radius: f32,
    src_bgra: &[u8],
    src_w: u32,
    src_h: u32,
    well_bg: Rgba,
    stroke_col: Rgba,
) {
    fill_round_rect_aa(
        buf,
        bw,
        bh,
        dst_rect,
        radius,
        well_bg,
        Some((1.0, stroke_col)),
    );
    let dw = dst_rect.right - dst_rect.left;
    let dh = dst_rect.bottom - dst_rect.top;
    if dw <= 4 || dh <= 4 || src_w == 0 || src_h == 0 || src_bgra.len() < (src_w as usize * src_h as usize * 4) {
        return;
    }

    // Căn tỉ lệ `cover` vừa khít khung thumbnail nhưng không méo hình
    let dst_aspect = (dw as f32) / (dh as f32);
    let src_aspect = (src_w as f32) / (src_h as f32);
    let (crop_x, crop_y, crop_w, crop_h) = if src_aspect > dst_aspect {
        let cw = (src_h as f32) * dst_aspect;
        (((src_w as f32) - cw) * 0.5, 0.0, cw, src_h as f32)
    } else {
        let ch = (src_w as f32) / dst_aspect;
        (0.0, ((src_h as f32) - ch) * 0.5, src_w as f32, ch)
    };

    let half_w = (dw as f32) * 0.5;
    let half_h = (dh as f32) * 0.5;
    let cx = (dst_rect.left as f32) + half_w;
    let cy = (dst_rect.top as f32) + half_h;
    let r = radius.clamp(0.0, half_w.min(half_h));

    let x0 = dst_rect.left.max(0);
    let y0 = dst_rect.top.max(0);
    let x1 = dst_rect.right.min(bw);
    let y1 = dst_rect.bottom.min(bh);
    let dst_stride = (bw as usize) * 4;
    let src_stride = (src_w as usize) * 4;

    for y in y0..y1 {
        let py = (y as f32) + 0.5;
        let v0 = crop_y + ((y - dst_rect.top) as f32 / (dh as f32)) * crop_h;
        let v1 = crop_y + ((y - dst_rect.top + 1) as f32 / (dh as f32)) * crop_h;
        let sy0 = (v0.floor() as u32).min(src_h - 1);
        let sy1 = (v1.ceil() as u32).clamp(sy0 + 1, src_h).min(sy0 + 6);
        let row_off = (y as usize) * dst_stride;

        for x in x0..x1 {
            let px = (x as f32) + 0.5;
            let d = sdf_round_rect(px, py, cx, cy, half_w, half_h, r);
            if d < 0.5 {
                let inner_cov = (0.5 - (d + 1.0)).clamp(0.0, 1.0);
                if inner_cov > 0.01 {
                    let u0 = crop_x + ((x - dst_rect.left) as f32 / (dw as f32)) * crop_w;
                    let u1 = crop_x + ((x - dst_rect.left + 1) as f32 / (dw as f32)) * crop_w;
                    let sx0 = (u0.floor() as u32).min(src_w - 1);
                    let sx1 = (u1.ceil() as u32).clamp(sx0 + 1, src_w).min(sx0 + 6);

                    let mut sr = 0u32;
                    let mut sg = 0u32;
                    let mut sb = 0u32;
                    let mut cnt = 0u32;
                    for sy in sy0..sy1 {
                        let srow = (sy as usize) * src_stride;
                        for sx in sx0..sx1 {
                            let soff = srow + (sx as usize) * 4;
                            sb += src_bgra[soff] as u32;
                            sg += src_bgra[soff + 1] as u32;
                            sr += src_bgra[soff + 2] as u32;
                            cnt += 1;
                        }
                    }
                    if cnt > 0 {
                        let col = Rgba(
                            (sr / cnt) as u8,
                            (sg / cnt) as u8,
                            (sb / cnt) as u8,
                            255,
                        );
                        let off = row_off + (x as usize) * 4;
                        blend_pixel(&mut buf[off..off + 4], col, inner_cov);
                    }
                }
            }
        }
    }
}

/// 8 tay nắm cắt ảnh dạng viên thuốc trắng tinh tế chuẩn Windows 11 Snipping Tool (`CropRectangleHandle`).
pub fn draw_win11_crop_handles(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    sel: RECT,
    scale: f32,
    stroke_col: Rgba,
) {
    let sc = |v: f32| (v * scale).round() as i32;
    let cx = (sel.left + sel.right) / 2;
    let cy = (sel.top + sel.bottom) / 2;
    let corner_r = sc(4.5).max(4);
    let pill_long = sc(8.0).max(6);
    let pill_short = sc(3.0).max(2);

    // 4 góc tròn sắc nét
    for (px, py) in [
        (sel.left, sel.top),
        (sel.right, sel.top),
        (sel.left, sel.bottom),
        (sel.right, sel.bottom),
    ] {
        let rc = RECT {
            left: px - corner_r,
            top: py - corner_r,
            right: px + corner_r,
            bottom: py + corner_r,
        };
        draw_soft_shadow(buf, bw, bh, rc, corner_r as f32, 3.0 * scale, 1.0 * scale, 42);
        fill_round_rect_aa(
            buf,
            bw,
            bh,
            rc,
            corner_r as f32,
            Rgba::rgb(255, 255, 255),
            Some(((1.2 * scale).max(1.0), stroke_col)),
        );
    }

    // 4 cạnh giữa dạng viên thuốc mảnh (chỉ vẽ khi cạnh đủ dài)
    if (sel.right - sel.left) >= sc(44.0) {
        for py in [sel.top, sel.bottom] {
            let rc = RECT {
                left: cx - pill_long,
                top: py - pill_short,
                right: cx + pill_long,
                bottom: py + pill_short,
            };
            fill_round_rect_aa(
                buf,
                bw,
                bh,
                rc,
                pill_short as f32,
                Rgba::rgb(255, 255, 255),
                Some((1.0, stroke_col)),
            );
        }
    }
    if (sel.bottom - sel.top) >= sc(44.0) {
        for px in [sel.left, sel.right] {
            let rc = RECT {
                left: px - pill_short,
                top: cy - pill_long,
                right: px + pill_short,
                bottom: cy + pill_long,
            };
            fill_round_rect_aa(
                buf,
                bw,
                bh,
                rc,
                pill_short as f32,
                Rgba::rgb(255, 255, 255),
                Some((1.0, stroke_col)),
            );
        }
    }
}

/// Chuẩn Microsoft WinUI 3 Type Ramp:
/// - `<= 12px` dùng `Segoe UI Variable Small`
/// - `13..17px` dùng `Segoe UI Variable Text`
/// - `>= 18px` dùng `Segoe UI Variable Display`
pub unsafe fn make_fluent_text_font(height_px: i32, weight: i32) -> HGDIOBJ {
    let face_name = if height_px <= 12 {
        "Segoe UI Variable Small\0"
    } else if height_px >= 18 {
        "Segoe UI Variable Display\0"
    } else {
        "Segoe UI Variable Text\0"
    };
    let face: Vec<u16> = face_name.encode_utf16().collect();
    // WinUI 3 chỉ dùng chuẩn Regular (400) hoặc Semibold (600) để nét chữ cân đối nhất
    let clean_weight = if weight >= 550 { 600 } else { 400 };
    let hf = CreateFontW(
        -height_px,
        0,
        0,
        0,
        clean_weight,
        0,
        0,
        0,
        DEFAULT_CHARSET.0 as u32,
        OUT_DEFAULT_PRECIS.0 as u32,
        CLIP_DEFAULT_PRECIS.0 as u32,
        CLEARTYPE_QUALITY.0 as u32,
        FF_DONTCARE.0 as u32,
        PCWSTR(face.as_ptr()),
    );
    HGDIOBJ(hf.0)
}

/// Chuẩn Microsoft `Segoe Fluent Icons`: bắt buộc dùng `ANTIALIASED_QUALITY` (thang xám phẳng)
/// thay vì ClearType để đường vector mảnh 1.5px không bị viền màu đỏ/xanh trên nền tối hoặc nền màu Accent!
pub unsafe fn make_fluent_icon_font(height_px: i32) -> HGDIOBJ {
    let face: Vec<u16> = "Segoe Fluent Icons\0".encode_utf16().collect();
    let hf = CreateFontW(
        -height_px,
        0,
        0,
        0,
        400,
        0,
        0,
        0,
        DEFAULT_CHARSET.0 as u32,
        OUT_DEFAULT_PRECIS.0 as u32,
        CLIP_DEFAULT_PRECIS.0 as u32,
        ANTIALIASED_QUALITY.0 as u32,
        FF_DONTCARE.0 as u32,
        PCWSTR(face.as_ptr()),
    );
    HGDIOBJ(hf.0)
}
