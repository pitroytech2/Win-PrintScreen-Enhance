use std::fs::{self, File};
use std::io::BufWriter;
use std::mem::size_of;
use std::path::{Path, PathBuf};
use std::ptr::copy_nonoverlapping;

use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Storage::{IStorageFile, StorageFile};
use windows::System::{Launcher, LauncherOptions};
use windows::Win32::Foundation::{HANDLE, HWND, POINT};
use windows::Win32::Graphics::Gdi::{BITMAPINFOHEADER, BI_RGB};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;

use crate::config::WindowCornerBg;

const SNIPPING_TOOL_PFN: &str = "Microsoft.ScreenSketch_8wekyb3d8bbwe";
const CF_DIB_FORMAT: u32 = 8;
const CF_UNICODETEXT_FORMAT: u32 = 13;
const ASFW_ANY_PID: u32 = u32::MAX;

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

pub fn next_permanent_png_path(save_dir: &str) -> Result<PathBuf, String> {
    let dir = if save_dir.trim().is_empty() {
        crate::config::default_captures_dir()
    } else {
        PathBuf::from(save_dir.trim())
    };
    fs::create_dir_all(&dir).map_err(|e| format!("Create save dir error: {}", e))?;
    Ok(dir.join(generate_timestamp_filename()))
}

/// Ghi tệp PNG RGBA độ phân giải gốc 100% không suy hao (bảo toàn trọn vẹn kênh Alpha trong suốt!).
pub fn write_bgra_png_atomic(
    full_path: &Path,
    width: u32,
    height: u32,
    bgra_top_down: &[u8],
) -> Result<(), String> {
    let png_bytes = encode_rgba_png_bytes(width, height, bgra_top_down)?;
    let tmp_path = full_path.with_extension("png.tmp");
    {
        let file = File::create(&tmp_path).map_err(|e| format!("Create temp PNG error: {}", e))?;
        let mut w = BufWriter::new(file);
        std::io::Write::write_all(&mut w, &png_bytes)
            .map_err(|e| format!("Write temp PNG error: {}", e))?;
    }
    fs::rename(&tmp_path, full_path).map_err(|e| format!("Rename PNG error: {}", e))?;
    Ok(())
}

pub fn launch_in_snipping_tool(png_path: &Path) -> Result<(), String> {
    let abs = fs::canonicalize(png_path).unwrap_or_else(|_| png_path.to_path_buf());
    let clean_str = abs
        .to_string_lossy()
        .strip_prefix(r"\\?\")
        .unwrap_or(&abs.to_string_lossy())
        .to_string();

    unsafe {
        let _ = AllowSetForegroundWindow(ASFW_ANY_PID);
    }

    let h_path = HSTRING::from(clean_str);
    let file: StorageFile = StorageFile::GetFileFromPathAsync(&h_path)
        .map_err(|e| format!("GetFileFromPathAsync error: {}", e))?
        .get()
        .map_err(|e| format!("StorageFile get error: {}", e))?;

    let opts = LauncherOptions::new().map_err(|e| format!("LauncherOptions error: {}", e))?;
    opts.SetTargetApplicationPackageFamilyName(&HSTRING::from(SNIPPING_TOOL_PFN))
        .map_err(|e| format!("SetTargetApplicationPackageFamilyName error: {}", e))?;

    let istorage: IStorageFile = file
        .cast()
        .map_err(|e| format!("Cast IStorageFile error: {}", e))?;
    let launched = Launcher::LaunchFileWithOptionsAsync(&istorage, &opts)
        .map_err(|e| format!("LaunchFileWithOptionsAsync error: {}", e))?
        .get()
        .map_err(|e| format!("Snipping Tool launch wait error: {}", e))?;

    if !launched {
        return Err("Windows declined launching Microsoft.ScreenSketch.".to_string());
    }
    Ok(())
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

fn generate_timestamp_filename() -> String {
    let mut st = Win32SystemTime::default();
    unsafe {
        GetLocalTime(&mut st);
    }
    format!(
        "Screenshot_{:04}-{:02}-{:02}_{:02}{:02}{:02}_{:03}.png",
        st.year, st.month, st.day, st.hour, st.minute, st.second, st.milliseconds
    )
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
}
