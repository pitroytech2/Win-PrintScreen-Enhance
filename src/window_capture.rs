//! Per-window source. Never substitute a desktop crop for an unavailable window.
use crate::capture_target::WindowKey;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use windows::{
    core::{factory, Error, Interface, Result},
    Foundation::TypedEventHandler,
    Graphics::{
        Capture::{Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession},
        DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat},
        SizeInt32,
    },
    Win32::{
        Foundation::{E_FAIL, HMODULE},
        Graphics::{
            Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP},
            Direct3D11::*,
            Dxgi::IDXGIDevice,
        },
        System::WinRT::{
            Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess},
            Graphics::Capture::IGraphicsCaptureItemInterop,
        },
        UI::WindowsAndMessaging::{IsIconic, IsWindowVisible},
    },
};

const FORMAT: DirectXPixelFormat = DirectXPixelFormat::B8G8R8A8UIntNormalized;

pub(crate) struct WindowCapture {
    key: WindowKey,
    closed: Arc<AtomicBool>,
    item: GraphicsCaptureItem,
    cursor: bool,
    session: GraphicsCaptureSession,
    pool: Direct3D11CaptureFramePool,
    bridge: IDirect3DDevice,
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    staging: Option<ID3D11Texture2D>,
    size: SizeInt32,
}

#[derive(PartialEq, Debug)]
pub(crate) enum Availability {
    Live,
    Hidden,
    Ended,
}

impl WindowCapture {
    pub(crate) fn start(key: WindowKey, cursor: bool) -> Result<Self> {
        if !key.valid() || !GraphicsCaptureSession::IsSupported()? {
            return Err(E_FAIL.into());
        }
        let interop = factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        let item: GraphicsCaptureItem = unsafe { interop.CreateForWindow(key.hwnd())? };
        let closed = Arc::new(AtomicBool::new(false));
        let signal = closed.clone();
        item.Closed(&TypedEventHandler::new(move |_, _| {
            signal.store(true, Ordering::Release);
            Ok(())
        }))?;
        if !key.valid() {
            return Err(E_FAIL.into());
        }
        let mut device = None;
        let mut context = None;
        for driver in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] {
            let result = unsafe {
                D3D11CreateDevice(
                    None,
                    driver,
                    HMODULE::default(),
                    D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                    None,
                    D3D11_SDK_VERSION,
                    Some(&mut device),
                    None,
                    Some(&mut context),
                )
            };
            if result.is_ok() {
                break;
            }
            if driver == D3D_DRIVER_TYPE_WARP {
                result?;
            }
        }
        let device = device.ok_or(E_FAIL)?;
        let context = context.ok_or(E_FAIL)?;
        let dxgi: IDXGIDevice = device.cast()?;
        let bridge: IDirect3DDevice =
            unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dxgi)?.cast()? };
        let size = item.Size()?;
        let (pool, session) = Self::open(&bridge, &item, size, cursor)?;
        Ok(Self {
            key,
            closed,
            item,
            cursor,
            session,
            pool,
            bridge,
            device,
            context,
            staging: None,
            size,
        })
    }

    pub(crate) fn state(&self) -> Availability {
        if self.closed.load(Ordering::Acquire) || !self.key.valid() {
            return Availability::Ended;
        }
        let hwnd = self.key.hwnd();
        if unsafe { IsIconic(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() } {
            Availability::Hidden
        } else {
            Availability::Live
        }
    }

    fn open(
        bridge: &IDirect3DDevice,
        item: &GraphicsCaptureItem,
        size: SizeInt32,
        cursor: bool,
    ) -> Result<(Direct3D11CaptureFramePool, GraphicsCaptureSession)> {
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(bridge, FORMAT, 2, size)?;
        let session = pool.CreateCaptureSession(item)?;
        // Older systems always include the cursor. Don't silently include it if disabled.
        if !cursor {
            session.SetIsCursorCaptureEnabled(false)?;
        }
        session.StartCapture()?;
        Ok((pool, session))
    }

    pub(crate) fn reset(&mut self) -> Result<()> {
        self.staging = None;
        // Recreate alone can leave a static window without another frame.
        // Start a fresh pool bound to the same item, never reopen by HWND.
        let (pool, session) = Self::open(&self.bridge, &self.item, self.size, self.cursor)?;
        let _ = self.session.Close();
        let _ = self.pool.Close();
        self.session = session;
        self.pool = pool;
        Ok(())
    }

    // A static window may not deliver a new frame every tick. In that case the caller
    // reuses only the last frame from this session, never any pixels from the desktop.
    pub(crate) fn read(&mut self, dst: &mut [u8], width: usize, height: usize) -> Result<bool> {
        debug_assert_eq!(dst.len(), width * height * 4);
        let frame = match self.pool.TryGetNextFrame() {
            Ok(frame) => frame,
            Err(e) if e.code() == Error::empty().code() => return Ok(false),
            Err(e) => return Err(e),
        };
        let size = frame.ContentSize()?;
        if size.Width <= 0 || size.Height <= 0 {
            return Ok(false);
        }
        if size != self.size {
            frame.Close()?;
            self.size = size;
            self.reset()?;
            return Ok(false);
        }
        let access: IDirect3DDxgiInterfaceAccess = frame.Surface()?.cast()?;
        unsafe {
            let texture: ID3D11Texture2D = access.GetInterface()?;
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            texture.GetDesc(&mut desc);
            if desc.Width != size.Width as u32 || desc.Height != size.Height as u32 {
                return Err(E_FAIL.into());
            }
            if self.staging.is_none() {
                desc.Usage = D3D11_USAGE_STAGING;
                desc.BindFlags = 0;
                desc.MiscFlags = 0;
                desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
                self.device
                    .CreateTexture2D(&desc, None, Some(&mut self.staging))?;
            }
            let staging = self.staging.as_ref().ok_or(E_FAIL)?;
            self.context.CopyResource(staging, &texture);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.context
                .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            let pitch = mapped.RowPitch as usize;
            let bytes =
                std::slice::from_raw_parts(mapped.pData.cast::<u8>(), pitch * desc.Height as usize);
            fit(
                bytes,
                pitch,
                desc.Width as usize,
                desc.Height as usize,
                dst,
                width,
                height,
            );
            self.context.Unmap(staging, 0);
        }
        frame.Close()?;
        Ok(true)
    }
}

impl Drop for WindowCapture {
    fn drop(&mut self) {
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

// D3D rows are top-down with GPU padding. MF's existing RGB32 input is bottom-up.
fn fit(src: &[u8], pitch: usize, sw: usize, sh: usize, dst: &mut [u8], w: usize, h: usize) {
    // H.264 rounds odd input sizes down to even. Crop at most one edge pixel
    // in that case, avoiding an unnecessary full-frame resample of text.
    let (sw, sh) = if sw >= w && sh >= h && sw - w <= 1 && sh - h <= 1 {
        (w, h)
    } else {
        (sw, sh)
    };
    let (dw, dh) = if sw * h > sh * w {
        (w, (sh * w / sw).max(1))
    } else {
        ((sw * h / sh).max(1), h)
    };
    let x0 = (w - dw) / 2;
    let y0 = (h - dh) / 2;
    if dw != w || dh != h {
        dst.fill(0);
    }
    for y in 0..dh {
        let sy = y * sh / dh * pitch;
        let start = ((h - 1 - y0 - y) * w + x0) * 4;
        let row = &mut dst[start..start + dw * 4];
        if dw == sw {
            row.copy_from_slice(&src[sy..sy + sw * 4]);
        } else {
            for (x, pixel) in row.chunks_exact_mut(4).enumerate() {
                let idx = sy + x * sw / dw * 4;
                pixel.copy_from_slice(&src[idx..idx + 4]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letterbox_and_pitch_preserve_orientation() {
        // Two 2-pixel rows with four padding bytes at the end of each.
        let src: Vec<u8> = (0..24).collect();
        let mut dst = vec![99; 4 * 2 * 4];
        fit(&src, 12, 2, 2, &mut dst, 4, 2);
        assert_eq!(&dst[4..12], &src[12..20]);
        assert_eq!(&dst[20..28], &src[..8]);
        assert_eq!(&dst[..4], &[0; 4]);
        assert_eq!(&dst[28..], &[0; 4]);
        fit(&src, 12, 2, 1, &mut dst, 2, 4);
        assert_eq!(&dst[16..24], &src[..8]);
        assert_eq!(&dst[..16], &[0; 16]);
    }

    #[test]
    fn resize_fits_even_extreme_aspect_ratios() {
        let mut dst = vec![0; 8 * 8 * 4];
        fit(&[255; 4], 4, 1, 1, &mut dst, 8, 8);
        assert!(dst.iter().all(|v| *v == 255));
        fit(&[255; 400], 400, 100, 1, &mut dst, 8, 8);
        assert_eq!(dst.iter().filter(|v| **v == 255).count(), 32);
    }
}

/// One native frame. Keep COM and session teardown off the overlay STA.
/// A timeout, size mismatch or dead target must never pull in desktop pixels.
pub(crate) fn snapshot(key: WindowKey, cursor: bool, width: i32, height: i32) -> Option<Vec<u8>> {
    use std::time::{Duration, Instant};
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
    if !(2..=16384).contains(&width)
        || !(2..=16384).contains(&height)
        || width * height > 40_000_000
    {
        return None;
    }
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    let deadline = Instant::now() + Duration::from_millis(800);
    std::thread::Builder::new()
        .name("Window photo".into())
        .spawn(move || unsafe {
            if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
                return;
            }
            let _ = (|| {
                let mut source = WindowCapture::start(key, cursor).ok()?;
                let (w, h) = (width as usize, height as usize);
                let mut bytes = vec![0; w * h * 4];
                while Instant::now() < deadline && source.state() == Availability::Live {
                    if source.size.Width != width || source.size.Height != height {
                        return None;
                    }
                    if source.read(&mut bytes, w, h).ok()? && key.valid() {
                        // Recorder frames are bottom up, the editor uses top down.
                        for y in 0..h / 2 {
                            let (top, bottom) = bytes.split_at_mut((h - 1 - y) * w * 4);
                            top[y * w * 4..][..w * 4].swap_with_slice(&mut bottom[..w * 4]);
                        }
                        // Release the UI before the driver tears down the session.
                        return tx.send(bytes).ok();
                    }
                    std::thread::sleep(Duration::from_millis(4));
                }
                None
            })();
            CoUninitialize();
        })
        .ok()?;
    rx.recv_timeout(Duration::from_millis(950)).ok()
}

#[cfg(test)]
#[test]
#[ignore = "briefly shows a generated popup and captures only that window"]
fn window_follow_fixture() {
    use crate::capture_target::{SelectionTarget, VideoRequest};
    use std::{
        num::NonZeroIsize,
        time::{Duration, Instant},
    };
    use windows::Win32::{Foundation::HWND, System::Com::*, UI::WindowsAndMessaging::*};

    struct Popup(HWND);
    impl Drop for Popup {
        fn drop(&mut self) {
            unsafe {
                let _ = DestroyWindow(self.0);
            }
        }
    }
    fn wait_frame(source: &mut WindowCapture, width: i32, height: i32, pixels: &mut [u8]) {
        let start = Instant::now();
        loop {
            unsafe {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, HWND::default(), 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&msg);
                }
            }
            if source.read(pixels, 320, 180).unwrap()
                && source.size.Width == width
                && source.size.Height == height
            {
                let center = &pixels[(90 * 320 + 160) * 4..][..3];
                eprintln!("frame {width}x{height} {center:?}");
                if center.iter().all(|&v| v > 220) {
                    return;
                }
            }
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "no frame at {width}x{height}, got {:?}",
                source.size
            );
            std::thread::sleep(Duration::from_millis(8));
        }
    }

    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap();
        use windows::Win32::UI::HiDpi::*;
        let old_dpi = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let popup = |style| {
            Popup(
                CreateWindowExW(
                    WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                    windows::core::w!("STATIC"),
                    windows::core::w!("WPE fixture"),
                    WS_POPUP | WS_VISIBLE | WINDOW_STYLE(style),
                    60,
                    60,
                    320,
                    180,
                    HWND::default(),
                    None,
                    None,
                    None,
                )
                .unwrap(),
            )
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let ui = std::thread::spawn(move || {
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let framed = popup(6 | WS_CAPTION.0 | WS_THICKFRAME.0);
            tx.send((framed.0).0 as isize).unwrap();
            let white = popup(6); // SS_WHITERECT
            tx.send((white.0).0 as isize).unwrap();
            let mut msg = MSG::default();
            while IsWindow(white.0).as_bool() && GetMessageW(&mut msg, HWND::default(), 0, 0).0 > 0
            {
                DispatchMessageW(&msg);
            }
            // Already destroyed via WM_CLOSE.
            std::mem::forget(white);
        });
        let framed = HWND(rx.recv().unwrap() as *mut _);
        let hwnd = HWND(rx.recv().unwrap() as *mut _);
        let framed_key =
            WindowKey::from_snapshot(framed.0 as isize, WindowKey::owner(framed)).unwrap();
        let frame_rect = crate::window_snap::get_accurate_window_rect(framed);
        let fw = frame_rect.right - frame_rect.left;
        let fh = frame_rect.bottom - frame_rect.top;
        let framed_result = snapshot(framed_key, false, fw, fh);
        assert!(framed_result.is_some());
        eprintln!("PHOTO frame {fw}x{fh}, native={}", framed_result.is_some());
        let owner = WindowKey::owner(hwnd);
        let req = VideoRequest::new(
            Default::default(),
            NonZeroIsize::new(hwnd.0 as isize),
            owner,
        );
        let SelectionTarget::Window(key) = req.target else {
            panic!()
        };
        // The left half is outside the virtual desktop. A screen crop cannot pass.
        let x = GetSystemMetrics(SM_XVIRTUALSCREEN) - 160;
        SetWindowPos(hwnd, HWND_TOP, x, 80, 320, 180, SWP_NOACTIVATE).unwrap();
        let now = Instant::now();
        let photo = snapshot(key, false, 320, 180).expect("offscreen frame");
        assert_eq!(photo.len(), 320 * 180 * 4);
        for col in [16, 300] {
            assert!(photo[(90 * 320 + col) * 4..][..3].iter().all(|&v| v > 220));
        }
        eprintln!("PHOTO offscreen 320x180 {:?}", now.elapsed());
        crate::capture_overlay::check_native_photo(hwnd, owner);
        let mut source = WindowCapture::start(key, false).unwrap();
        let mut pixels = vec![0; 320 * 180 * 4];
        wait_frame(&mut source, 320, 180, &mut pixels);
        SetWindowPos(hwnd, HWND_TOP, 420, 220, 320, 180, SWP_NOACTIVATE).unwrap();
        let black = popup(4); // SS_BLACKRECT covers the moved window
        SetWindowPos(black.0, HWND_TOP, 420, 220, 420, 260, SWP_NOACTIVATE).unwrap();
        SetWindowPos(
            hwnd,
            HWND::default(),
            420,
            220,
            400,
            200,
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .unwrap();
        wait_frame(&mut source, 400, 200, &mut pixels);
        assert_eq!(&pixels[..4], &[0; 4]);
        let covered = snapshot(key, false, 400, 200).expect("occluded frame");
        assert_eq!(&covered[(100 * 400 + 200) * 4..][..3], &[255; 3]);
        drop(black);
        let _ = ShowWindow(hwnd, SW_SHOWMINNOACTIVE);
        assert_eq!(source.state(), Availability::Hidden);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        assert_eq!(source.state(), Availability::Live);
        source.reset().unwrap();
        wait_frame(&mut source, 400, 200, &mut pixels);
        drop(source);
        crate::screen_recorder::video_checks::verify_window_worker(key);
        ui.join().unwrap();
        assert!(!key.valid());
        let _ = SetThreadDpiAwarenessContext(old_dpi);
        CoUninitialize();
    }
}
