use std::fs::{self, File};
use std::io::BufWriter;
use std::mem::size_of;
use std::path::{Path, PathBuf};
use std::ptr::copy_nonoverlapping;

use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Storage::{IStorageFile, StorageFile};
use windows::System::{Launcher, LauncherOptions};
use windows::Win32::Foundation::{HANDLE, HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{BITMAPINFOHEADER, BI_RGB};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;

use crate::config::{SaveNameFormat, WindowCornerBg};

const SNIPPING_TOOL_PFN: &str = "Microsoft.ScreenSketch_8wekyb3d8bbwe";
const WIN_PHOTOS_VIDEO_EDITOR_PFN: &str = "Microsoft.Windows.Photos_8wekyb3d8bbwe";
const WIN_MEDIA_PLAYER_PFN: &str = "Microsoft.ZuneVideo_8wekyb3d8bbwe";
const CLIPCHAMP_PFN: &str = "Clipchamp.Clipchamp_yxz26nhyzhsrt";
const CF_DIB_FORMAT: u32 = 8;
const CF_UNICODETEXT_FORMAT: u32 = 13;
const CF_HDROP_FORMAT: u32 = 15;
const ASFW_ANY_PID: u32 = u32::MAX;

#[repr(C)]
struct Win32DropFiles {
    p_files: u32,
    pt_x: i32,
    pt_y: i32,
    f_nc: i32,
    f_wide: i32,
}

pub fn detect_snipping_tool_installed() -> bool {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let pkg_dir = PathBuf::from(&local)
            .join("Packages")
            .join(SNIPPING_TOOL_PFN);
        if pkg_dir.exists() {
            return true;
        }
        let alias = PathBuf::from(&local)
            .join("Microsoft")
            .join("WindowsApps")
            .join("SnippingTool.exe");
        if alias.exists() {
            return true;
        }
    }
    Path::new(r"C:\Windows\System32\SnippingTool.exe").exists()
}

/// Cắt vùng chọn từ bộ đệm BGRA top-down của màn hình đóng băng, chuẩn hóa `alpha = 255` cho mọi pixel gốc.
pub fn crop_bgra_region(
    full_bgra: &[u8],
    full_w: i32,
    full_h: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> Option<(u32, u32, Vec<u8>)> {
    let x0 = x.clamp(0, full_w);
    let y0 = y.clamp(0, full_h);
    let x1 = (x + w).clamp(0, full_w);
    let y1 = (y + h).clamp(0, full_h);
    let cw = x1 - x0;
    let ch = y1 - y0;
    if cw < 1 || ch < 1 {
        return None;
    }

    let mut out = vec![0u8; (cw as usize) * (ch as usize) * 4];
    let src_stride = (full_w as usize) * 4;
    let dst_stride = (cw as usize) * 4;

    for row in 0..(ch as usize) {
        let sy = (y0 as usize) + row;
        let src_off = sy * src_stride + (x0 as usize) * 4;
        let dst_off = row * dst_stride;
        let dst_row = &mut out[dst_off..dst_off + dst_stride];
        dst_row.copy_from_slice(&full_bgra[src_off..src_off + dst_stride]);
        for px in dst_row.chunks_exact_mut(4) {
            px[3] = 255;
        }
    }

    Some((cw as u32, ch as u32, out))
}

#[inline]
fn sdf_round_box(px: f32, py: f32, cx: f32, cy: f32, half_w: f32, half_h: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - (half_w - r);
    let qy = (py - cy).abs() - (half_h - r);
    let out_x = qx.max(0.0);
    let out_y = qy.max(0.0);
    (out_x * out_x + out_y * out_y).sqrt() + qx.max(qy).min(0.0) - r
}

/// Khử sạch 4 góc đen/nền sau cửa sổ bo góc của Windows 11 (`DWMWCP_ROUND` `8px * scale`, siêu lấy mẫu 4×4 MSAA)
/// và tùy chọn tái tạo đổ bóng mềm chuẩn DWM Elevation (`with_shadow`), sau đó xuất nền **Trong suốt** hoặc **Màu trắng**!
pub fn process_snapped_window_bgra(
    win_w: u32,
    win_h: u32,
    mut win_bgra: Vec<u8>,
    corner_radius_px: f32,
    dpi_scale: f32,
    corner_bg: WindowCornerBg,
    with_shadow: bool,
) -> (u32, u32, Vec<u8>) {
    let w = win_w as i32;
    let h = win_h as i32;
    if w < 8 || h < 8 {
        return (win_w, win_h, win_bgra);
    }

    let max_r = ((w.min(h) as f32) * 0.45).max(0.0);
    let r = corner_radius_px.clamp(0.0, max_r);

    // 1. Tách sạch 4 góc bo tròn bằng SDF 4×4 MSAA (thu lùi 0.4px để khử 100% viền nền tối phía sau cửa sổ)
    if r >= 1.0 {
        let inset = 0.40_f32;
        let cx = (w as f32) * 0.5;
        let cy = (h as f32) * 0.5;
        let hw = ((w as f32) * 0.5 - inset).max(1.0);
        let hh = ((h as f32) * 0.5 - inset).max(1.0);
        let r_eff = (r - inset).max(0.5);
        let corner_span = ((r.ceil() as i32) + 3).min(w / 2).min(h / 2);
        let stride = (w as usize) * 4;

        let corner_boxes = [
            (0, corner_span, 0, corner_span),
            (w - corner_span, w, 0, corner_span),
            (0, corner_span, h - corner_span, h),
            (w - corner_span, w, h - corner_span, h),
        ];

        for (x0, x1, y0, y1) in corner_boxes {
            for y in y0..y1 {
                for x in x0..x1 {
                    let mut inside_hits = 0u32;
                    for sy in 0..4 {
                        let py = (y as f32) + ((sy as f32) + 0.5) * 0.25;
                        for sx in 0..4 {
                            let px = (x as f32) + ((sx as f32) + 0.5) * 0.25;
                            if sdf_round_box(px, py, cx, cy, hw, hh, r_eff) <= 0.0 {
                                inside_hits += 1;
                            }
                        }
                    }
                    let off = (y as usize) * stride + (x as usize) * 4;
                    if inside_hits == 0 {
                        win_bgra[off] = 0;
                        win_bgra[off + 1] = 0;
                        win_bgra[off + 2] = 0;
                        win_bgra[off + 3] = 0;
                    } else if inside_hits < 16 {
                        let alpha = ((inside_hits * 255 + 8) / 16) as u8;
                        // Khử ám màu nền tối ở đúng 1px rìa cong bằng cách pha nhẹ viền trung tính DWM
                        let border_mix = 16 - inside_hits;
                        win_bgra[off] = ((win_bgra[off] as u32 * inside_hits + 136 * border_mix + 8) / 16) as u8;
                        win_bgra[off + 1] = ((win_bgra[off + 1] as u32 * inside_hits + 138 * border_mix + 8) / 16) as u8;
                        win_bgra[off + 2] = ((win_bgra[off + 2] as u32 * inside_hits + 142 * border_mix + 8) / 16) as u8;
                        win_bgra[off + 3] = alpha;
                    }
                }
            }
        }
    }

    // 2. Tái tạo đổ bóng cửa sổ chuẩn DWM Elevation tách nền sạch (không dính chữ/hình nền phía sau!)
    let (mut final_w, mut final_h, mut canvas) = if with_shadow {
        let s = dpi_scale.clamp(1.0, 3.0);
        let pad_x = (24.0 * s).round() as i32;
        let pad_top = (16.0 * s).round() as i32;
        let pad_bot = (32.0 * s).round() as i32;

        let out_w = w + pad_x * 2;
        let out_h = h + pad_top + pad_bot;
        let mut out = vec![0u8; (out_w as usize) * (out_h as usize) * 4];

        let wcx = (pad_x as f32) + (w as f32) * 0.5;
        let wcy = (pad_top as f32) + (h as f32) * 0.5;
        let whw = (w as f32) * 0.5;
        let whh = (h as f32) * 0.5;

        let spread_key = 22.0 * s;
        let off_y_key = 7.5 * s;
        let spread_amb = 5.5 * s;
        let off_y_amb = 1.5 * s;

        let out_stride = (out_w as usize) * 4;
        for y in 0..out_h {
            let py = (y as f32) + 0.5;
            let row_off = (y as usize) * out_stride;
            for x in 0..out_w {
                let px = (x as f32) + 0.5;
                let d_key = sdf_round_box(px, py, wcx, wcy + off_y_key, whw, whh, r);
                let d_amb = sdf_round_box(px, py, wcx, wcy + off_y_amb, whw, whh, r);

                let a_key = if d_key < spread_key {
                    let t = (1.0 - (d_key.max(0.0) / spread_key)).clamp(0.0, 1.0);
                    // Đường cong bậc 3 mượt tự nhiên không bị vệt ranh giới cứng
                    t * t * t * (58.0 / 255.0)
                } else {
                    0.0
                };

                let a_amb = if d_amb < spread_amb {
                    let t = (1.0 - (d_amb.max(0.0) / spread_amb)).clamp(0.0, 1.0);
                    t * t * (34.0 / 255.0)
                } else {
                    0.0
                };

                let a_sh = (a_key + a_amb * (1.0 - a_key)).clamp(0.0, 1.0);
                if a_sh > 0.002 {
                    let off = row_off + (x as usize) * 4;
                    out[off] = 0;
                    out[off + 1] = 0;
                    out[off + 2] = 0;
                    out[off + 3] = (a_sh * 255.0).round() as u8;
                }
            }
        }

        // Ghép cửa sổ bo góc (Straight-Alpha Porter-Duff `over`) lên trên lớp bóng đổ
        let win_stride = (w as usize) * 4;
        for wy in 0..h {
            let src_row = (wy as usize) * win_stride;
            let dst_row = ((pad_top + wy) as usize) * out_stride;
            for wx in 0..w {
                let s_off = src_row + (wx as usize) * 4;
                let d_off = dst_row + ((pad_x + wx) as usize) * 4;
                let sa = win_bgra[s_off + 3] as u32;
                if sa == 255 {
                    out[d_off..d_off + 4].copy_from_slice(&win_bgra[s_off..s_off + 4]);
                } else if sa > 0 {
                    let da = out[d_off + 3] as u32;
                    let inv_sa = 255 - sa;
                    // out_a = sa + da * (1 - sa)
                    let out_a_255 = sa * 255 + da * inv_sa;
                    if out_a_255 > 0 {
                        for c in 0..3 {
                            let sc_v = win_bgra[s_off + c] as u32;
                            let dc_v = out[d_off + c] as u32;
                            let num = sc_v * sa * 255 + dc_v * da * inv_sa;
                            out[d_off + c] = ((num + out_a_255 / 2) / out_a_255).min(255) as u8;
                        }
                        out[d_off + 3] = ((out_a_255 + 127) / 255).min(255) as u8;
                    }
                }
            }
        }

        (out_w as u32, out_h as u32, out)
    } else {
        (win_w, win_h, win_bgra)
    };

    // 3. Nếu người dùng chọn nền "Màu trắng" (`WindowCornerBg::White`), pha toàn bộ vùng bán trong suốt lên nền trắng `#FFFFFF`
    if corner_bg == WindowCornerBg::White {
        composite_bgra_over_white(&mut canvas);
    }

    let _ = (&mut final_w, &mut final_h);
    (final_w, final_h, canvas)
}

/// Thông số hình học của từng cửa sổ được chọn trong chế độ Đa cửa sổ (`Ctrl + Click`),
/// quy chiếu theo góc trên-trái của khung bao chung (`union_rect`).
#[derive(Debug, Clone, Copy)]
pub struct MultiWindowSliceSpec {
    pub rel_rect: RECT,
    pub corner_radius_px: f32,
}

/// Cắt ghép tổ hợp nhiều cửa sổ (`Ctrl + Click`):
/// - Giữ nguyên 100% lớp chồng thực tế trên màn hình bên trong hợp (`union`) các cửa sổ bo góc (`4×4 MSAA SDF`).
/// - Biến toàn bộ phần nền bên ngoài các cửa sổ được chọn thành **Trong suốt tuyệt đối (`alpha = 0`)** (hoặc nền trắng nếu yêu cầu),
///   kèm tùy chọn tái tạo bóng đổ DWM hợp nhất bao quanh đường viền ngoài cùng mà không đổ bóng đè giả lên cửa sổ được chọn!
pub fn process_multi_window_bgra(
    crop_w: u32,
    crop_h: u32,
    mut crop_bgra: Vec<u8>,
    windows: &[MultiWindowSliceSpec],
    dpi_scale: f32,
    corner_bg: WindowCornerBg,
    with_shadow: bool,
) -> (u32, u32, Vec<u8>) {
    let w = crop_w as i32;
    let h = crop_h as i32;
    if w < 2 || h < 2 || crop_bgra.len() < (w as usize) * (h as usize) * 4 || windows.is_empty() {
        return (crop_w, crop_h, crop_bgra);
    }

    #[derive(Clone, Copy)]
    struct PreWin {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        inner_x0: i32,
        inner_y0: i32,
        inner_x1: i32,
        inner_y1: i32,
        cx: f32,
        cy: f32,
        hw: f32,
        hh: f32,
        r: f32,
        r_eff: f32,
    }

    let mut pre: Vec<PreWin> = Vec::with_capacity(windows.len());
    for sp in windows {
        let x0 = sp.rel_rect.left;
        let y0 = sp.rel_rect.top;
        let x1 = sp.rel_rect.right;
        let y1 = sp.rel_rect.bottom;
        let ww = x1 - x0;
        let wh = y1 - y0;
        if ww < 2 || wh < 2 {
            continue;
        }
        let max_r = ((ww.min(wh) as f32) * 0.45).max(0.0);
        let r = sp.corner_radius_px.clamp(0.0, max_r);
        let inset = if r >= 1.0 { 0.40_f32 } else { 0.0_f32 };
        let cx = (x0 as f32) + (ww as f32) * 0.5;
        let cy = (y0 as f32) + (wh as f32) * 0.5;
        let hw = ((ww as f32) * 0.5 - inset).max(1.0);
        let hh = ((wh as f32) * 0.5 - inset).max(1.0);
        let r_eff = if r >= 1.0 { (r - inset).max(0.5) } else { 0.0 };
        let c_margin = if r >= 1.0 { (r.ceil() as i32) + 2 } else { 1 };
        pre.push(PreWin {
            x0,
            y0,
            x1,
            y1,
            inner_x0: x0 + c_margin,
            inner_y0: y0 + c_margin,
            inner_x1: x1 - c_margin,
            inner_y1: y1 - c_margin,
            cx,
            cy,
            hw,
            hh,
            r,
            r_eff,
        });
    }

    if pre.is_empty() {
        return (crop_w, crop_h, crop_bgra);
    }

    let stride = (w as usize) * 4;
    for y in 0..h {
        let row_off = (y as usize) * stride;
        for x in 0..w {
            // Nhánh siêu tốc 1: nằm gọn trong lõi đặc của ít nhất 1 cửa sổ -> giữ nguyên alpha = 255!
            if pre.iter().any(|pw| {
                x >= pw.inner_x0 && x < pw.inner_x1 && y >= pw.inner_y0 && y < pw.inner_y1
            }) {
                let off = row_off + (x as usize) * 4;
                crop_bgra[off + 3] = 255;
                continue;
            }

            // Nhánh siêu tốc 2: nằm hẳn bên ngoài khung bao mở rộng 1px của TẤT CẢ cửa sổ -> trong suốt 100%!
            if !pre
                .iter()
                .any(|pw| x >= pw.x0 - 1 && x <= pw.x1 && y >= pw.y0 - 1 && y <= pw.y1)
            {
                let off = row_off + (x as usize) * 4;
                crop_bgra[off] = 0;
                crop_bgra[off + 1] = 0;
                crop_bgra[off + 2] = 0;
                crop_bgra[off + 3] = 0;
                continue;
            }

            // Nhánh biên cong & mép cửa sổ: lấy mẫu siêu mịn 4×4 MSAA trên hợp (`union`) các hộp bo tròn SDF
            let mut inside_hits = 0u32;
            for sy in 0..4 {
                let py = (y as f32) + ((sy as f32) + 0.5) * 0.25;
                for sx in 0..4 {
                    let px = (x as f32) + ((sx as f32) + 0.5) * 0.25;
                    let hit_any = pre.iter().any(|pw| {
                        px >= (pw.x0 as f32) - 1.0
                            && px <= (pw.x1 as f32) + 1.0
                            && py >= (pw.y0 as f32) - 1.0
                            && py <= (pw.y1 as f32) + 1.0
                            && sdf_round_box(px, py, pw.cx, pw.cy, pw.hw, pw.hh, pw.r_eff) <= 0.0
                    });
                    if hit_any {
                        inside_hits += 1;
                    }
                }
            }

            let off = row_off + (x as usize) * 4;
            if inside_hits == 0 {
                crop_bgra[off] = 0;
                crop_bgra[off + 1] = 0;
                crop_bgra[off + 2] = 0;
                crop_bgra[off + 3] = 0;
            } else if inside_hits < 16 {
                let alpha = ((inside_hits * 255 + 8) / 16) as u8;
                let border_mix = 16 - inside_hits;
                crop_bgra[off] =
                    ((crop_bgra[off] as u32 * inside_hits + 136 * border_mix + 8) / 16) as u8;
                crop_bgra[off + 1] =
                    ((crop_bgra[off + 1] as u32 * inside_hits + 138 * border_mix + 8) / 16) as u8;
                crop_bgra[off + 2] =
                    ((crop_bgra[off + 2] as u32 * inside_hits + 142 * border_mix + 8) / 16) as u8;
                crop_bgra[off + 3] = alpha;
            } else {
                crop_bgra[off + 3] = 255;
            }
        }
    }

    let (final_w, final_h, mut canvas) = if with_shadow {
        let s = dpi_scale.clamp(1.0, 3.0);
        let pad_x = (24.0 * s).round() as i32;
        let pad_top = (16.0 * s).round() as i32;
        let pad_bot = (32.0 * s).round() as i32;

        let out_w = w + pad_x * 2;
        let out_h = h + pad_top + pad_bot;
        let mut out = vec![0u8; (out_w as usize) * (out_h as usize) * 4];

        let spread_key = 22.0 * s;
        let off_y_key = 7.5 * s;
        let spread_amb = 5.5 * s;
        let off_y_amb = 1.5 * s;
        let max_reach = (spread_key + off_y_key + 4.0).ceil() as i32;

        let out_stride = (out_w as usize) * 4;
        for y in 0..out_h {
            let rel_y = y - pad_top;
            let py = (rel_y as f32) + 0.5;
            let row_off = (y as usize) * out_stride;
            for x in 0..out_w {
                let rel_x = x - pad_x;
                // Nếu điểm này nằm trọn trong vùng đặc alpha=255 của cửa sổ thì khỏi tính bóng đổ bên dưới!
                if rel_x >= 0 && rel_x < w && rel_y >= 0 && rel_y < h {
                    let s_off = (rel_y as usize) * stride + (rel_x as usize) * 4;
                    if crop_bgra[s_off + 3] == 255 {
                        continue;
                    }
                }
                if !pre.iter().any(|pw| {
                    rel_x >= pw.x0 - max_reach
                        && rel_x <= pw.x1 + max_reach
                        && rel_y >= pw.y0 - max_reach
                        && rel_y <= pw.y1 + max_reach
                }) {
                    continue;
                }

                let px = (rel_x as f32) + 0.5;
                let mut d_key = f32::MAX;
                let mut d_amb = f32::MAX;
                for pw in &pre {
                    let whw = (pw.x1 - pw.x0) as f32 * 0.5;
                    let whh = (pw.y1 - pw.y0) as f32 * 0.5;
                    d_key = d_key.min(sdf_round_box(
                        px,
                        py,
                        pw.cx,
                        pw.cy + off_y_key,
                        whw,
                        whh,
                        pw.r,
                    ));
                    d_amb = d_amb.min(sdf_round_box(
                        px,
                        py,
                        pw.cx,
                        pw.cy + off_y_amb,
                        whw,
                        whh,
                        pw.r,
                    ));
                }

                let a_key = if d_key < spread_key {
                    let t = (1.0 - (d_key.max(0.0) / spread_key)).clamp(0.0, 1.0);
                    t * t * t * (58.0 / 255.0)
                } else {
                    0.0
                };
                let a_amb = if d_amb < spread_amb {
                    let t = (1.0 - (d_amb.max(0.0) / spread_amb)).clamp(0.0, 1.0);
                    t * t * (34.0 / 255.0)
                } else {
                    0.0
                };
                let a_sh = (a_key + a_amb * (1.0 - a_key)).clamp(0.0, 1.0);
                if a_sh > 0.002 {
                    let off = row_off + (x as usize) * 4;
                    out[off + 3] = (a_sh * 255.0).round() as u8;
                }
            }
        }

        for wy in 0..h {
            let src_row = (wy as usize) * stride;
            let dst_row = ((pad_top + wy) as usize) * out_stride;
            for wx in 0..w {
                let s_off = src_row + (wx as usize) * 4;
                let d_off = dst_row + ((pad_x + wx) as usize) * 4;
                let sa = crop_bgra[s_off + 3] as u32;
                if sa == 255 {
                    out[d_off..d_off + 4].copy_from_slice(&crop_bgra[s_off..s_off + 4]);
                } else if sa > 0 {
                    let da = out[d_off + 3] as u32;
                    let inv_sa = 255 - sa;
                    let out_a_255 = sa * 255 + da * inv_sa;
                    if out_a_255 > 0 {
                        for c in 0..3 {
                            let sc_v = crop_bgra[s_off + c] as u32;
                            let dc_v = out[d_off + c] as u32;
                            let num = sc_v * sa * 255 + dc_v * da * inv_sa;
                            out[d_off + c] = ((num + out_a_255 / 2) / out_a_255).min(255) as u8;
                        }
                        out[d_off + 3] = ((out_a_255 + 127) / 255).min(255) as u8;
                    }
                }
            }
        }

        (out_w as u32, out_h as u32, out)
    } else {
        (crop_w, crop_h, crop_bgra)
    };

    if corner_bg == WindowCornerBg::White {
        composite_bgra_over_white(&mut canvas);
    }

    (final_w, final_h, canvas)
}

pub fn composite_bgra_over_white(bgra: &mut [u8]) {
    for px in bgra.chunks_exact_mut(4) {
        let a = px[3] as u32;
        if a == 0 {
            px[0] = 255;
            px[1] = 255;
            px[2] = 255;
            px[3] = 255;
        } else if a < 255 {
            let inv = 255 - a;
            px[0] = ((px[0] as u32 * a + 255 * inv + 127) / 255) as u8;
            px[1] = ((px[1] as u32 * a + 255 * inv + 127) / 255) as u8;
            px[2] = ((px[2] as u32 * a + 255 * inv + 127) / 255) as u8;
            px[3] = 255;
        }
    }
}

/// Áp mặt nạ đa giác Freeform (tô nền trắng bên ngoài đa giác giống hành vi Freeform gốc của Windows 11 Snipping Tool).
pub fn apply_freeform_polygon_mask(
    crop_bgra: &mut [u8],
    crop_x: i32,
    crop_y: i32,
    crop_w: u32,
    crop_h: u32,
    polygon_local: &[POINT],
) {
    if polygon_local.len() < 3 {
        return;
    }
    let w = crop_w as i32;
    let h = crop_h as i32;
    for ry in 0..h {
        let py = (crop_y + ry) as f32 + 0.5;
        for rx in 0..w {
            let px = (crop_x + rx) as f32 + 0.5;
            if !point_in_polygon(px, py, polygon_local) {
                let off = ((ry as usize) * (w as usize) + (rx as usize)) * 4;
                if off + 3 < crop_bgra.len() {
                    crop_bgra[off] = 255;
                    crop_bgra[off + 1] = 255;
                    crop_bgra[off + 2] = 255;
                    crop_bgra[off + 3] = 255;
                }
            }
        }
    }
}

fn point_in_polygon(px: f32, py: f32, pts: &[POINT]) -> bool {
    let mut inside = false;
    let n = pts.len();
    let mut j = n - 1;
    for i in 0..n {
        let xi = pts[i].x as f32;
        let yi = pts[i].y as f32;
        let xj = pts[j].x as f32;
        let yj = pts[j].y as f32;
        if ((yi > py) != (yj > py)) && (px < (xj - xi) * (py - yi) / (yj - yi) + xi) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

pub fn copy_text_to_clipboard(owner: HWND, text: &str) -> Result<(), String> {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let byte_len = wide.len() * 2;
    unsafe {
        let hmem = GlobalAlloc(GMEM_MOVEABLE, byte_len)
            .map_err(|e| format!("GlobalAlloc text error: {}", e))?;
        let ptr = GlobalLock(hmem) as *mut u8;
        if ptr.is_null() {
            return Err("GlobalLock text null.".to_string());
        }
        copy_nonoverlapping(wide.as_ptr() as *const u8, ptr, byte_len);
        let _ = GlobalUnlock(hmem);

        OpenClipboard(owner).map_err(|e| format!("OpenClipboard error: {}", e))?;
        let _ = EmptyClipboard();
        let res = SetClipboardData(CF_UNICODETEXT_FORMAT, HANDLE(hmem.0));
        let _ = CloseClipboard();
        res.map_err(|e| format!("SetClipboardData text error: {}", e))?;
    }
    Ok(())
}

fn encode_rgba_png_bytes(width: u32, height: u32, bgra_top_down: &[u8]) -> Result<Vec<u8>, String> {
    let mut rgba = Vec::with_capacity((width as usize) * (height as usize) * 4);
    for px in bgra_top_down.chunks_exact(4) {
        rgba.push(px[2]); // R
        rgba.push(px[1]); // G
        rgba.push(px[0]); // B
        rgba.push(px[3]); // A (bảo toàn 100% kênh trong suốt!)
    }

    let mut png_buf: Vec<u8> = Vec::with_capacity((width as usize) * (height as usize));
    {
        let mut encoder = png::Encoder::new(&mut png_buf, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder
            .write_header()
            .map_err(|e| format!("PNG header error: {}", e))?;
        writer
            .write_image_data(&rgba)
            .map_err(|e| format!("PNG data error: {}", e))?;
        writer
            .finish()
            .map_err(|e| format!("PNG finish error: {}", e))?;
    }
    Ok(png_buf)
}

/// Chép ảnh BGRA vào Windows Clipboard:
/// - Nếu ảnh có kênh trong suốt (`alpha < 255`), ghi đồng thời định dạng `"PNG"` gốc (để Telegram, Discord,
///   Trình duyệt, Figma, Word, PowerPoint, Paint, Snipping Tool dán giữ nguyên 100% góc bo trong suốt & bóng đổ mềm)
///   VÀ bản `CF_DIB` pha trên nền trắng `#FFFFFF` để các phần mềm Win32 đời cũ không bao giờ dán ra viền đen!
pub fn copy_bgra_to_clipboard(
    owner: HWND,
    width: u32,
    height: u32,
    bgra_top_down: &[u8],
) -> Result<(), String> {
    let pixel_bytes = (width as usize) * (height as usize) * 4;
    if bgra_top_down.len() < pixel_bytes {
        return Err("Insufficient BGRA buffer size.".to_string());
    }

    let has_alpha = bgra_top_down[..pixel_bytes]
        .chunks_exact(4)
        .any(|px| px[3] < 255);
    let png_opt = if has_alpha {
        encode_rgba_png_bytes(width, height, &bgra_top_down[..pixel_bytes]).ok()
    } else {
        None
    };

    let header_size = size_of::<BITMAPINFOHEADER>();
    let total_size = header_size + pixel_bytes;

    unsafe {
        let hmem_dib = GlobalAlloc(GMEM_MOVEABLE, total_size)
            .map_err(|e| format!("GlobalAlloc DIB error: {}", e))?;
        let ptr = GlobalLock(hmem_dib) as *mut u8;
        if ptr.is_null() {
            return Err("GlobalLock DIB null.".to_string());
        }

        let bih = BITMAPINFOHEADER {
            biSize: header_size as u32,
            biWidth: width as i32,
            biHeight: height as i32,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            biSizeImage: pixel_bytes as u32,
            ..Default::default()
        };

        copy_nonoverlapping(&bih as *const BITMAPINFOHEADER as *const u8, ptr, header_size);

        let dst_pixels = ptr.add(header_size);
        let row_stride = (width as usize) * 4;
        for y in 0..(height as usize) {
            let src_row = &bgra_top_down[(height as usize - 1 - y) * row_stride
                ..(height as usize - y) * row_stride];
            let dst_row =
                std::slice::from_raw_parts_mut(dst_pixels.add(y * row_stride), row_stride);
            for (dst_px, src_px) in dst_row.chunks_exact_mut(4).zip(src_row.chunks_exact(4)) {
                let a = src_px[3] as u32;
                if a == 255 {
                    dst_px[0] = src_px[0];
                    dst_px[1] = src_px[1];
                    dst_px[2] = src_px[2];
                    dst_px[3] = 255;
                } else if a == 0 {
                    dst_px[0] = 255;
                    dst_px[1] = 255;
                    dst_px[2] = 255;
                    dst_px[3] = 255;
                } else {
                    let inv = 255 - a;
                    dst_px[0] = ((src_px[0] as u32 * a + 255 * inv + 127) / 255) as u8;
                    dst_px[1] = ((src_px[1] as u32 * a + 255 * inv + 127) / 255) as u8;
                    dst_px[2] = ((src_px[2] as u32 * a + 255 * inv + 127) / 255) as u8;
                    dst_px[3] = 255;
                }
            }
        }
        let _ = GlobalUnlock(hmem_dib);

        OpenClipboard(owner).map_err(|e| format!("OpenClipboard error: {}", e))?;
        let _ = EmptyClipboard();

        if let Some(png_bytes) = png_opt {
            let fmt_name: Vec<u16> = "PNG\0".encode_utf16().collect();
            let cf_png = RegisterClipboardFormatW(PCWSTR(fmt_name.as_ptr()));
            if cf_png != 0 {
                if let Ok(hmem_png) = GlobalAlloc(GMEM_MOVEABLE, png_bytes.len()) {
                    let p_png = GlobalLock(hmem_png) as *mut u8;
                    if !p_png.is_null() {
                        copy_nonoverlapping(png_bytes.as_ptr(), p_png, png_bytes.len());
                        let _ = GlobalUnlock(hmem_png);
                        let _ = SetClipboardData(cf_png, HANDLE(hmem_png.0));
                    }
                }
            }
        }

        let res = SetClipboardData(CF_DIB_FORMAT, HANDLE(hmem_dib.0));
        let _ = CloseClipboard();

        res.map_err(|e| format!("SetClipboardData DIB error: {}", e))?;
    }

    Ok(())
}

/// Đưa đường dẫn tệp (ví dụ `.mp4` vừa quay xong) lên Windows Clipboard dưới định dạng `CF_HDROP` (`DROPFILES`),
/// cho phép người dùng nhấn `Ctrl + V` dán thẳng tệp video vào Telegram, Discord, Zalo, Slack hoặc File Explorer!
pub fn copy_file_drop_to_clipboard(owner_hwnd: HWND, file_path: &Path) -> Result<(), String> {
    let abs = fs::canonicalize(file_path).unwrap_or_else(|_| file_path.to_path_buf());
    let raw = abs.to_string_lossy();
    let clean = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    let mut wide_list: Vec<u16> = clean.encode_utf16().collect();
    wide_list.push(0);
    wide_list.push(0);

    let hdr_bytes = size_of::<Win32DropFiles>();
    let str_bytes = wide_list.len() * 2;
    let total_bytes = hdr_bytes + str_bytes;

    unsafe {
        let mut opened = false;
        for _ in 0..8 {
            if OpenClipboard(owner_hwnd).is_ok() {
                opened = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(12));
        }
        if !opened {
            return Err("OpenClipboard busy for CF_HDROP.".to_string());
        }
        let _ = EmptyClipboard();

        let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, total_bytes) else {
            let _ = CloseClipboard();
            return Err("GlobalAlloc failed for CF_HDROP.".to_string());
        };
        let ptr = GlobalLock(hmem) as *mut u8;
        if ptr.is_null() {
            let _ = CloseClipboard();
            return Err("GlobalLock failed for CF_HDROP.".to_string());
        }

        let hdr = Win32DropFiles {
            p_files: hdr_bytes as u32,
            pt_x: 0,
            pt_y: 0,
            f_nc: 0,
            f_wide: 1,
        };
        copy_nonoverlapping(&hdr as *const Win32DropFiles as *const u8, ptr, hdr_bytes);
        copy_nonoverlapping(
            wide_list.as_ptr() as *const u8,
            ptr.add(hdr_bytes),
            str_bytes,
        );
        let _ = GlobalUnlock(hmem);

        let res = SetClipboardData(CF_HDROP_FORMAT, HANDLE(hmem.0));
        let _ = CloseClipboard();
        res.map_err(|e| format!("SetClipboardData CF_HDROP error: {}", e))?;
    }
    Ok(())
}

/// Cấp phát nguyên tử (`CREATE_NEW`) đường dẫn tệp video `.mp4` duy nhất theo `SaveNameFormat` đã chọn.
pub fn next_permanent_mp4_path(save_dir: &str, fmt: SaveNameFormat) -> Result<PathBuf, String> {
    let preferred = if save_dir.trim().is_empty() {
        crate::config::default_captures_dir()
    } else {
        PathBuf::from(save_dir.trim())
    };

    let dir = if fs::create_dir_all(&preferred).is_ok() {
        preferred
    } else {
        let fallback = crate::config::default_captures_dir();
        fs::create_dir_all(&fallback).map_err(|e| format!("Create save dir error: {}", e))?;
        fallback
    };

    let mut st = Win32SystemTime::default();
    unsafe {
        GetLocalTime(&mut st);
    }
    reserve_unique_media_in_dir(&dir, fmt, &st, "mp4", "Recording")
}

/// Cấp phát nguyên tử (`CREATE_NEW`) đường dẫn tệp PNG duy nhất theo `SaveNameFormat` đã chọn:
/// - Không bao giờ ghi đè ảnh cũ kể cả khi chụp liên thanh nhiều tấm trong cùng 1 giây/ngày!
/// - Nếu thư mục tùy chỉnh bị tháo ổ đĩa / mất quyền ghi, tự động dự phòng sang thư mục `Screenshots` chuẩn của Windows.
pub fn next_permanent_png_path(save_dir: &str, fmt: SaveNameFormat) -> Result<PathBuf, String> {
    let preferred = if save_dir.trim().is_empty() {
        crate::config::default_captures_dir()
    } else {
        PathBuf::from(save_dir.trim())
    };

    let dir = if fs::create_dir_all(&preferred).is_ok() {
        preferred
    } else {
        let fallback = crate::config::default_captures_dir();
        fs::create_dir_all(&fallback).map_err(|e| format!("Create save dir error: {}", e))?;
        fallback
    };

    let mut st = Win32SystemTime::default();
    unsafe {
        GetLocalTime(&mut st);
    }
    reserve_unique_media_in_dir(&dir, fmt, &st, "png", "Screenshot")
}

#[cfg(test)]
fn reserve_unique_png_in_dir(
    dir: &Path,
    fmt: SaveNameFormat,
    st: &Win32SystemTime,
) -> Result<PathBuf, String> {
    reserve_unique_media_in_dir(dir, fmt, st, "png", "Screenshot")
}

fn reserve_unique_media_in_dir(
    dir: &Path,
    fmt: SaveNameFormat,
    st: &Win32SystemTime,
    ext: &str,
    prefix_word: &str,
) -> Result<PathBuf, String> {
    use std::fs::OpenOptions;
    use std::io::ErrorKind;

    match fmt {
        SaveNameFormat::WinSequential => {
            let mut next_idx = scan_max_win_media_index(dir, prefix_word, ext)
                .saturating_add(1)
                .max(1);
            for _ in 0..10_000 {
                let candidate = dir.join(format!("{} ({}).{}", prefix_word, next_idx, ext));
                match OpenOptions::new().write(true).create_new(true).open(&candidate) {
                    Ok(_) => return Ok(candidate),
                    Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                        next_idx = next_idx.saturating_add(1);
                    }
                    Err(e) => return Err(format!("Reserve {} path error: {}", ext, e)),
                }
            }
            Err(format!("Too many sequential {} files in folder.", ext))
        }
        SaveNameFormat::DateOnlySeq
        | SaveNameFormat::DateTimeFull
        | SaveNameFormat::PrefixDateTime => {
            let stem = match fmt {
                SaveNameFormat::DateOnlySeq => {
                    format!("{:04}-{:02}-{:02}", st.year, st.month, st.day)
                }
                SaveNameFormat::DateTimeFull => format!(
                    "{:04}-{:02}-{:02}_{:02}-{:02}-{:02}",
                    st.year, st.month, st.day, st.hour, st.minute, st.second
                ),
                SaveNameFormat::PrefixDateTime => format!(
                    "{}_{:04}-{:02}-{:02}_{:02}-{:02}-{:02}",
                    prefix_word, st.year, st.month, st.day, st.hour, st.minute, st.second
                ),
                SaveNameFormat::WinSequential => unreachable!(),
            };

            let first = dir.join(format!("{}.{}", stem, ext));
            match OpenOptions::new().write(true).create_new(true).open(&first) {
                Ok(_) => return Ok(first),
                Err(e) if e.kind() != ErrorKind::AlreadyExists => {
                    return Err(format!("Reserve {} path error: {}", ext, e));
                }
                Err(_) => {}
            }

            for seq in 2..=10_000u32 {
                let candidate = dir.join(format!("{} ({}).{}", stem, seq, ext));
                match OpenOptions::new().write(true).create_new(true).open(&candidate) {
                    Ok(_) => return Ok(candidate),
                    Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                    Err(e) => return Err(format!("Reserve {} path error: {}", ext, e)),
                }
            }
            Err(format!("Too many duplicate {} files with same date stem.", ext))
        }
    }
}

fn scan_max_win_media_index(dir: &Path, prefix_word: &str, ext: &str) -> u32 {
    let mut max_idx = 0u32;
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let head = format!("{} (", prefix_word);
    let want_tail = format!(".{}", ext);
    for ent in entries.flatten() {
        let fname = ent.file_name();
        let s = fname.to_string_lossy();
        if let Some(rest) = s.strip_prefix(&head) {
            if let Some(end_paren) = rest.find(')') {
                let tail = &rest[end_paren + 1..];
                if tail.eq_ignore_ascii_case(&want_tail) {
                    if let Ok(n) = rest[..end_paren].trim().parse::<u32>() {
                        max_idx = max_idx.max(n);
                    }
                }
            }
        }
    }
    max_idx
}

/// Ghi tệp PNG RGBA độ phân giải gốc 100% không suy hao (bảo toàn trọn vẹn kênh Alpha trong suốt!),
/// chống lỗi khóa tệp tạm thời (`SharingViolation` / `os error 32`) từ Windows Defender / OneDrive / Explorer!
pub fn write_bgra_png_atomic(
    full_path: &Path,
    width: u32,
    height: u32,
    bgra_top_down: &[u8],
) -> Result<(), String> {
    if let Some(parent) = full_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let png_bytes = encode_rgba_png_bytes(width, height, bgra_top_down)?;

    let pid = std::process::id();
    let tmp_name = format!(
        "{}.{}.wpe.tmp",
        full_path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "shot.png".to_string()),
        pid
    );
    let tmp_path = full_path.with_file_name(tmp_name);

    if let Ok(file) = File::create(&tmp_path) {
        let mut w = BufWriter::new(file);
        if std::io::Write::write_all(&mut w, &png_bytes).is_ok()
            && std::io::Write::flush(&mut w).is_ok()
        {
            drop(w);
            for attempt in 0..3 {
                if fs::rename(&tmp_path, full_path).is_ok() {
                    return Ok(());
                }
                if attempt < 2 {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
            }
        }
        let _ = fs::remove_file(&tmp_path);
    }

    // Dự phòng ghi trực tiếp vào `full_path` (đặc biệt khi `full_path` đã được giữ chỗ `create_new` hoặc Defender đang quét `.tmp`)
    let file = File::create(full_path).map_err(|e| format!("Create PNG error: {}", e))?;
    let mut w = BufWriter::new(file);
    std::io::Write::write_all(&mut w, &png_bytes).map_err(|e| format!("Write PNG error: {}", e))?;
    std::io::Write::flush(&mut w).map_err(|e| format!("Flush PNG error: {}", e))?;
    Ok(())
}

fn is_uwp_package_installed(pfn: &str) -> bool {
    if pfn.trim().is_empty() {
        return false;
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        return PathBuf::from(local).join("Packages").join(pfn).exists();
    }
    false
}

/// Khối giữ sống tham chiếu WinRT `StorageFile` + `IStorageFile` trong ngăn xếp MTA của tiến trình gọi:
/// - `Launcher::LaunchFileWithOptionsAsync` trả về `Ok(true)` ngay khi `SnippingTool.exe` / `Photos.exe` vừa được kích hoạt (~50–100ms),
///   nhưng `SnippingTool.exe` cần thêm `1.5 – 6 giây` để khởi tạo cửa sổ WinUI 3 và tiến trình AppContainer
///   `SnippingToolSandbox.SandboxedBackgroundTask` (`backgroundTaskHost.exe`) gọi ngược DCOM đọc luồng `IStorageFile`!
/// - Nếu đối tượng `StorageFile` bị `Drop` hoặc tiến trình con gọi `CoUninitialize()` + thoát sớm ở `620ms`,
///   stub DCOM bị hủy khiến `Snipping Tool` treo vô hạn ở vòng xoay `"Just a moment, we're getting your image ready"`.
pub struct HeldLaunchedStorageFile {
    _file: StorageFile,
    _istorage: IStorageFile,
}

/// Thời gian giữ sống stub DCOM `IStorageFile` tối thiểu trong tiến trình nền `CREATE_NO_WINDOW` (0% CPU, không cửa sổ, không giữ Mutex đơn bản).
pub const STORAGE_FILE_BROKER_KEEPALIVE: std::time::Duration = std::time::Duration::from_secs(28);

/// Chờ tệp ảnh/video vừa ghi nguyên tử xuất hiện trên đĩa và có dung lượng `> 0` byte (tối đa `max_wait_ms`).
pub fn wait_until_nonempty_media_file(media_path: &Path, max_wait_ms: u64) -> bool {
    let step_ms = 20u64;
    let steps = (max_wait_ms / step_ms).max(1);
    for i in 0..=steps {
        if let Ok(meta) = fs::metadata(media_path) {
            if meta.is_file() && meta.len() > 0 {
                return true;
            }
        }
        if i < steps {
            std::thread::sleep(std::time::Duration::from_millis(step_ms));
        }
    }
    false
}

/// Mở tệp ảnh (`.png`) trong trình OCR/chỉnh sửa của Windows 11 Snipping Tool (`Microsoft.ScreenSketch`),
/// hoặc mở tệp video (`.mp4`) thẳng vào trình hậu kỳ & cắt `Trim` Video gốc của Windows 11 (`Microsoft.Windows.Photos`
/// `OneUpViewer_TrimMTC` / `Lightbox.VideoEditPage` kèm nút `Trim`, `Save frame`, `Edit in Clipchamp`,
/// dự phòng sang Windows Media Player / trình phát `.mp4` mặc định mà không bật hộp thoại Store hay cảnh báo URI).
/// Lưu ý kiến trúc Windows 11 (`Trap A46` & `Trap A55`):
/// 1. `SnippingTool.exe` chỉ đăng ký `FileTypeAssociation` & `ms-screensketch:edit` cho ảnh tĩnh (`OpenImageFromProtocolAsync`);
///    truyền `.mp4` vào `ScreenSketch` sẽ kẹt vĩnh viễn ở màn xoay `"getting your image ready"`.
/// 2. Người gọi BẮT BUỘC giữ giá trị trả về `HeldLaunchedStorageFile` kèm căn hộ `COINIT_MULTITHREADED` sống tối thiểu
///    `STORAGE_FILE_BROKER_KEEPALIVE` (`28s`) để `SnippingToolSandbox` đọc xong luồng ảnh qua DCOM!
pub fn launch_in_snipping_tool(media_path: &Path) -> Result<HeldLaunchedStorageFile, String> {
    if !wait_until_nonempty_media_file(media_path, 1200) {
        return Err(format!(
            "Media file missing or 0 bytes after timeout: {}",
            media_path.display()
        ));
    }

    let abs = fs::canonicalize(media_path).unwrap_or_else(|_| media_path.to_path_buf());
    let clean_str = abs
        .to_string_lossy()
        .strip_prefix(r"\\?\")
        .unwrap_or(&abs.to_string_lossy())
        .to_string();

    unsafe {
        let _ = AllowSetForegroundWindow(ASFW_ANY_PID);
    }

    let is_mp4 = media_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("mp4"))
        .unwrap_or(false);

    let h_path = HSTRING::from(clean_str);
    let file: StorageFile = StorageFile::GetFileFromPathAsync(&h_path)
        .map_err(|e| format!("GetFileFromPathAsync error: {}", e))?
        .get()
        .map_err(|e| format!("StorageFile get error: {}", e))?;

    let istorage: IStorageFile = file
        .cast()
        .map_err(|e| format!("Cast IStorageFile error: {}", e))?;

    if is_mp4 {
        for candidate_pfn in [
            WIN_PHOTOS_VIDEO_EDITOR_PFN,
            WIN_MEDIA_PLAYER_PFN,
            CLIPCHAMP_PFN,
        ] {
            if !is_uwp_package_installed(candidate_pfn) {
                continue;
            }
            if let Ok(opts) = LauncherOptions::new() {
                if opts
                    .SetTargetApplicationPackageFamilyName(&HSTRING::from(candidate_pfn))
                    .is_ok()
                {
                    if let Ok(op) = Launcher::LaunchFileWithOptionsAsync(&istorage, &opts) {
                        if let Ok(true) = op.get() {
                            return Ok(HeldLaunchedStorageFile {
                                _file: file,
                                _istorage: istorage,
                            });
                        }
                    }
                }
            }
        }
        let launched_default = Launcher::LaunchFileAsync(&istorage)
            .map_err(|e| format!("LaunchFileAsync fallback error: {}", e))?
            .get()
            .map_err(|e| format!("LaunchFileAsync wait error: {}", e))?;
        if launched_default {
            return Ok(HeldLaunchedStorageFile {
                _file: file,
                _istorage: istorage,
            });
        }
        return Err("Windows declined launching video post-editor.".to_string());
    }

    let opts = LauncherOptions::new().map_err(|e| format!("LauncherOptions error: {}", e))?;
    opts.SetTargetApplicationPackageFamilyName(&HSTRING::from(SNIPPING_TOOL_PFN))
        .map_err(|e| format!("SetTargetApplicationPackageFamilyName error: {}", e))?;

    let launched = Launcher::LaunchFileWithOptionsAsync(&istorage, &opts)
        .map_err(|e| format!("LaunchFileWithOptionsAsync error: {}", e))?
        .get()
        .map_err(|e| format!("Snipping Tool launch wait error: {}", e))?;

    if !launched {
        return Err("Windows declined launching Microsoft.ScreenSketch.".to_string());
    }
    Ok(HeldLaunchedStorageFile {
        _file: file,
        _istorage: istorage,
    })
}

#[repr(C)]
#[derive(Default)]
struct Win32SystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(lpSystemTime: *mut Win32SystemTime);
}

pub fn sample_local_date_strings() -> (String, String) {
    let mut st = Win32SystemTime::default();
    unsafe {
        GetLocalTime(&mut st);
    }
    let ymd = format!("{:04}-{:02}-{:02}", st.year, st.month, st.day);
    let ymd_hms = format!(
        "{:04}-{:02}-{:02}_{:02}-{:02}-{:02}",
        st.year, st.month, st.day, st.hour, st.minute, st.second
    );
    (ymd, ymd_hms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounded_corner_matting_clears_black_corners_and_builds_shadow() {
        let mut raw = vec![0u8; 200 * 140 * 4];
        for px in raw.chunks_exact_mut(4) {
            px[0] = 240;
            px[1] = 240;
            px[2] = 240;
            px[3] = 255;
        }
        // Giả lập góc trên-trái (0,0) bị dính nền đen (0,0,0,255) từ IDE phía sau
        raw[0] = 0;
        raw[1] = 0;
        raw[2] = 0;
        raw[3] = 255;

        let (w1, h1, transparent_no_sh) = process_snapped_window_bgra(
            200,
            140,
            raw.clone(),
            12.0,
            1.5,
            WindowCornerBg::Transparent,
            false,
        );
        assert_eq!((w1, h1), (200, 140));
        // Điểm (0,0) ngoài cung tròn bán kính 12px phải trở thành trong suốt hoàn toàn (alpha == 0)
        assert_eq!(transparent_no_sh[3], 0);
        // Tâm cửa sổ (100, 70) giữ nguyên 100% điểm ảnh gốc
        let center_off = (70 * 200 + 100) * 4;
        assert_eq!(transparent_no_sh[center_off + 3], 255);
        assert_eq!(transparent_no_sh[center_off], 240);

        let (w2, h2, white_with_sh) = process_snapped_window_bgra(
            200,
            140,
            raw,
            12.0,
            1.5,
            WindowCornerBg::White,
            true,
        );
        assert!(w2 > 200 && h2 > 140);
        // Rìa ngoài cùng (0,0) khi chọn nền Trắng phải là #FFFFFF trắng tinh và alpha = 255
        assert_eq!(&white_with_sh[0..4], &[255, 255, 255, 255]);
    }

    #[test]
    fn multi_window_sdf_union_keeps_selected_windows_and_makes_outside_transparent() {
        // Giả lập khung bao 300×200 chứa Cửa sổ A (góc trên-trái: 0..160, 0..120) và Cửa sổ B chồng góc dưới-phải (120..300, 80..200)
        let w = 300u32;
        let h = 200u32;
        let mut raw = vec![0u8; (w * h * 4) as usize];
        for px in raw.chunks_exact_mut(4) {
            px[0] = 210;
            px[1] = 150;
            px[2] = 90;
            px[3] = 255;
        }
        let specs = [
            MultiWindowSliceSpec {
                rel_rect: RECT {
                    left: 0,
                    top: 0,
                    right: 160,
                    bottom: 120,
                },
                corner_radius_px: 10.0,
            },
            MultiWindowSliceSpec {
                rel_rect: RECT {
                    left: 120,
                    top: 80,
                    right: 300,
                    bottom: 200,
                },
                corner_radius_px: 10.0,
            },
        ];

        let (ow, oh, out) = process_multi_window_bgra(
            w,
            h,
            raw,
            &specs,
            1.25,
            WindowCornerBg::Transparent,
            false,
        );
        assert_eq!((ow, oh), (300, 200));

        // 1. Góc dưới-trái (20, 170) và góc trên-phải (260, 20) nằm ngoài cả 2 cửa sổ -> phải trong suốt 100% (alpha = 0)!
        let off_bl = ((170 * 300 + 20) * 4) as usize;
        let off_tr = ((20 * 300 + 260) * 4) as usize;
        assert_eq!(out[off_bl + 3], 0);
        assert_eq!(out[off_tr + 3], 0);

        // 2. Tâm Cửa sổ A (60, 50), tâm Cửa sổ B (220, 150) và vùng giao nhau (140, 100) -> phải đặc 100% (alpha = 255)!
        let off_a = ((50 * 300 + 60) * 4) as usize;
        let off_b = ((150 * 300 + 220) * 4) as usize;
        let off_overlap = ((100 * 300 + 140) * 4) as usize;
        assert_eq!(out[off_a + 3], 255);
        assert_eq!(out[off_b + 3], 255);
        assert_eq!(out[off_overlap + 3], 255);
    }

    #[test]
    fn save_name_formats_handle_duplicates_and_sequences_atomically() {
        let tmp_dir = std::env::temp_dir().join(format!("wpe_test_fmt_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp_dir);
        fs::create_dir_all(&tmp_dir).unwrap();

        let st = Win32SystemTime {
            year: 2026,
            month: 12,
            day_of_week: 3,
            day: 2,
            hour: 1,
            minute: 15,
            second: 42,
            milliseconds: 123,
        };

        // 1. DateOnlySeq: 2026-12-02.png -> 2026-12-02 (2).png -> 2026-12-02 (3).png
        let p1 = reserve_unique_png_in_dir(&tmp_dir, SaveNameFormat::DateOnlySeq, &st).unwrap();
        let p2 = reserve_unique_png_in_dir(&tmp_dir, SaveNameFormat::DateOnlySeq, &st).unwrap();
        let p3 = reserve_unique_png_in_dir(&tmp_dir, SaveNameFormat::DateOnlySeq, &st).unwrap();
        assert_eq!(p1.file_name().unwrap().to_str().unwrap(), "2026-12-02.png");
        assert_eq!(
            p2.file_name().unwrap().to_str().unwrap(),
            "2026-12-02 (2).png"
        );
        assert_eq!(
            p3.file_name().unwrap().to_str().unwrap(),
            "2026-12-02 (3).png"
        );

        // Kiểm tra ghi đè tệp giữ chỗ bằng ảnh thật
        let tiny_bgra = vec![255u8; 4 * 4 * 4];
        write_bgra_png_atomic(&p1, 4, 4, &tiny_bgra).unwrap();
        assert!(fs::metadata(&p1).unwrap().len() > 40);

        // 2. DateTimeFull: 2026-12-02_01-15-42.png -> 2026-12-02_01-15-42 (2).png
        let dt1 = reserve_unique_png_in_dir(&tmp_dir, SaveNameFormat::DateTimeFull, &st).unwrap();
        let dt2 = reserve_unique_png_in_dir(&tmp_dir, SaveNameFormat::DateTimeFull, &st).unwrap();
        assert_eq!(
            dt1.file_name().unwrap().to_str().unwrap(),
            "2026-12-02_01-15-42.png"
        );
        assert_eq!(
            dt2.file_name().unwrap().to_str().unwrap(),
            "2026-12-02_01-15-42 (2).png"
        );

        // 3. WinSequential nối tiếp sau Screenshot (339).png -> Screenshot (340).png
        fs::write(tmp_dir.join("Screenshot (339).png"), b"dummy").unwrap();
        let ws = reserve_unique_png_in_dir(&tmp_dir, SaveNameFormat::WinSequential, &st).unwrap();
        assert_eq!(
            ws.file_name().unwrap().to_str().unwrap(),
            "Screenshot (340).png"
        );

        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn uwp_package_probe_rejects_empty_and_missing_packages_safely() {
        assert!(!is_uwp_package_installed(""));
        assert!(!is_uwp_package_installed("   "));
        assert!(!is_uwp_package_installed(
            "PitroyTech.NonExistentPackage_0000000000000"
        ));
    }

    #[test]
    fn wait_until_nonempty_media_file_rejects_zero_byte_placeholder_until_flushed() {
        let tmp_dir =
            std::env::temp_dir().join(format!("wpe_test_nonempty_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp_dir);
        fs::create_dir_all(&tmp_dir).unwrap();
        let placeholder = tmp_dir.join("zero.png");
        fs::write(&placeholder, b"").unwrap();

        // Tệp 0-byte giữ chỗ phải bị từ chối cho tới khi ảnh PNG thực sự được ghi xong
        assert!(!wait_until_nonempty_media_file(&placeholder, 40));

        let writer_p = placeholder.clone();
        let handle = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(45));
            fs::write(&writer_p, b"\x89PNG\r\n\x1a\n_payload").unwrap();
        });
        assert!(wait_until_nonempty_media_file(&placeholder, 500));
        handle.join().unwrap();
        assert!(STORAGE_FILE_BROKER_KEEPALIVE.as_secs() >= 25);

        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
