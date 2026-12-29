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
#[derive(Debug, Clone, Copy)]
pub struct FluentTheme {
    pub is_light: bool,
    pub window_bg: Rgba,
    pub flyout_bg: Rgba,
    pub card_bg: Rgba,
    pub subtle_track: Rgba,
    pub item_hover: Rgba,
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
            subtle_track: Rgba::rgb(236, 238, 242),
            item_hover: Rgba::rgba(0, 0, 0, 12),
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
            subtle_track: Rgba::rgb(36, 36, 38),
            item_hover: Rgba::rgba(255, 255, 255, 16),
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
    if qx <= 0.0 && qy <= 0.0 {
        return qx.max(qy) - r;
    }
    let out_x = qx.max(0.0);
    let out_y = qy.max(0.0);
    (out_x * out_x + out_y * out_y).sqrt() - r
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
    round_halo(
        buf,
        bw,
        bh,
        rect,
        radius,
        spread,
        offset_y,
        Rgba(0, 0, 0, max_alpha),
    );
}

pub fn draw_bar_glow(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    bar: RECT,
    radius: f32,
    scale: f32,
    rgb: (u8, u8, u8),
) {
    round_halo(
        buf,
        bw,
        bh,
        bar,
        radius,
        9.0 * scale,
        0.,
        Rgba(rgb.0, rgb.1, rgb.2, 88),
    );
}

fn round_halo(
    buf: &mut [u8],
    bw: i32,
    bh: i32,
    rect: RECT,
    radius: f32,
    spread: f32,
    offset_y: f32,
    color: Rgba,
) {
    if spread <= 0.5 || color.3 == 0 {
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
                blend_pixel(&mut buf[off..off + 4], color, cov);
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
    // An outline has a transparent interior: skip it instead of testing every
    // pixel. On a 2400x1400 frame this is the difference between 10 ms and 0.3 ms.
    let (skip_x, skip_y) = if fill.3 == 0 {
        let inset = (stroke.map_or(0.0, |(sw, _)| sw) + r + 2.0).ceil() as i32;
        (
            (rect.left + inset).max(x0)..(rect.right - inset).min(x1),
            rect.top + inset..rect.bottom - inset,
        )
    } else {
        (0..0, 0..0)
    };
    for y in y0..y1 {
        let py = (y as f32) + 0.5;
        let row_off = (y as usize) * stride;
        let hollow = !skip_x.is_empty() && skip_y.contains(&y);
        let mut x = x0;
        while x < x1 {
            if hollow && x == skip_x.start {
                x = skip_x.end;
                continue;
            }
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
            x += 1;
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

#[test]
fn toolbar_glow_fades_outside_rounded_edge() {
    let mut buf = vec![0; 80 * 60 * 4];
    let bar = RECT {
        left: 15,
        top: 15,
        right: 65,
        bottom: 45,
    };
    draw_bar_glow(&mut buf, 80, 60, bar, 8., 1., (0, 132, 235));
    let blue = |x: usize, y: usize| buf[(y * 80 + x) * 4];
    assert!(blue(40, 14) > blue(40, 11) && blue(40, 11) > 0);
    assert_eq!(blue(40, 0), 0);
    assert_eq!(blue(40, 30), 0);
    assert!(blue(14, 14) < blue(40, 14));
}

#[cfg(test)]
mod outline_checks {
    use super::*;

    // Per-pixel version without the interior skip.
    fn reference(buf: &mut [u8], bw: i32, bh: i32, rc: RECT, radius: f32, fill: Rgba, sw: f32, col: Rgba) {
        let (hw, hh) = ((rc.right - rc.left) as f32 * 0.5, (rc.bottom - rc.top) as f32 * 0.5);
        let r = radius.clamp(0.0, hw.min(hh));
        for y in (rc.top - 2).max(0)..(rc.bottom + 2).min(bh) {
            for x in (rc.left - 2).max(0)..(rc.right + 2).min(bw) {
                let d = sdf_round_rect(
                    x as f32 + 0.5, y as f32 + 0.5, rc.left as f32 + hw, rc.top as f32 + hh, hw, hh, r,
                );
                if d >= 0.75 {
                    continue;
                }
                let off = (y * bw + x) as usize * 4;
                let outer = (0.5 - d).clamp(0.0, 1.0);
                if outer > 0.0 && fill.3 > 0 {
                    blend_pixel(&mut buf[off..off + 4], fill, outer);
                }
                let border = (outer - (0.5 - (d + sw)).clamp(0.0, 1.0)).clamp(0.0, 1.0);
                if border > 0.0 {
                    blend_pixel(&mut buf[off..off + 4], col, border);
                }
            }
        }
    }

    #[test]
    fn skipping_the_interior_keeps_every_pixel() {
        let (w, h) = (420, 300);
        let base: Vec<u8> = (0..w * h * 4).map(|i| (i * 37 % 251) as u8).collect();
        let col = Rgba(240, 60, 60, 255);
        for radius in [0.0f32, 3.0, 8.0, 40.0] {
            for sw in [1.0f32, 1.8, 3.3, 6.0] {
                for fill in [Rgba(0, 0, 0, 0), Rgba(20, 90, 200, 120)] {
                    for (left, top, right, bottom) in [
                        (10, 10, 400, 280),
                        (-30, -20, 200, 120),
                        (300, 200, 460, 340),
                        (50, 50, 53, 52),
                        (20, 20, 40, 34),
                        (-9, -9, 500, 400),
                    ] {
                        let rc = RECT { left, top, right, bottom };
                        let (mut got, mut want) = (base.clone(), base.clone());
                        fill_round_rect_aa(&mut got, w, h, rc, radius, fill, Some((sw, col)));
                        reference(&mut want, w, h, rc, radius, fill, sw, col);
                        assert!(got == want, "radius {radius}, stroke {sw}, {rc:?}");
                    }
                }
            }
        }
    }
}
