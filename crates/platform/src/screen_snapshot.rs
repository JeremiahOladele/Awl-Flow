//! One-shot, in-memory monitor snapshot for the frosted border (owner,
//! 2026-12-02). Downscaled straight to the bounded blur size; never saved,
//! logged or exported. Awl's overlays are excluded from capture in this mode,
//! so the snapshot shows what is behind the border.
use awl_core::{
    Rect,
    wallpaper_blur::{Image, bounded},
};
use windows::{
    Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*},
    core::*,
};

/// Mark an overlay excluded from (or included in) screen capture. Excluded
/// windows are also absent from the user's screenshots and recordings.
pub fn exclude_from_capture(hwnd: HWND, exclude: bool) -> Result<()> {
    unsafe {
        SetWindowDisplayAffinity(
            hwnd,
            if exclude {
                WDA_EXCLUDEFROMCAPTURE
            } else {
                WDA_NONE
            },
        )
    }
}

/// Capture `bounds` (physical virtual-screen pixels) once, scaled to the
/// bounded blur size. Pixels are opaque premultiplied BGRA.
pub fn capture(bounds: Rect) -> Result<Image> {
    if bounds.width <= 0 || bounds.height <= 0 {
        return Err(Error::new(E_INVALIDARG, "empty snapshot bounds"));
    }
    let size = bounded(bounds.width as u32, bounds.height as u32);
    let (w, h) = (size[0] as i32, size[1] as i32);
    struct Screen(HDC);
    impl Drop for Screen {
        fn drop(&mut self) {
            unsafe {
                ReleaseDC(None, self.0);
            }
        }
    }
    struct Memory(HDC, HBITMAP, HGDIOBJ);
    impl Drop for Memory {
        fn drop(&mut self) {
            unsafe {
                SelectObject(self.0, self.2);
                let _ = DeleteObject(self.1.into());
                let _ = DeleteDC(self.0);
            }
        }
    }
    unsafe {
        let screen = GetDC(None);
        if screen.is_invalid() {
            return Err(Error::new(E_FAIL, "screen DC unavailable"));
        }
        let screen = Screen(screen);
        let memory = CreateCompatibleDC(Some(screen.0));
        if memory.is_invalid() {
            return Err(Error::new(E_FAIL, "memory DC unavailable"));
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let dib = match CreateDIBSection(Some(memory), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
            Ok(v) => v,
            Err(e) => {
                let _ = DeleteDC(memory);
                return Err(e);
            }
        };
        let old = SelectObject(memory, dib.into());
        let memory = Memory(memory, dib, old);
        SetStretchBltMode(memory.0, HALFTONE);
        let _ = SetBrushOrgEx(memory.0, 0, 0, None);
        StretchBlt(
            memory.0,
            0,
            0,
            w,
            h,
            Some(screen.0),
            bounds.x,
            bounds.y,
            bounds.width,
            bounds.height,
            SRCCOPY | CAPTUREBLT,
        )
        .ok()?;
        let _ = GdiFlush();
        let mut pixels =
            std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize).to_vec();
        for p in pixels.chunks_exact_mut(4) {
            p[3] = 255;
        }
        Ok(Image {
            pixels,
            size,
            original: [bounds.width as u32, bounds.height as u32],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        unsafe { DefWindowProcW(h, m, w, l) }
    }
    fn window(colour: u32, rect: Rect) -> HWND {
        unsafe {
            let instance = GetModuleHandleW(None).unwrap();
            let name = format!("AwlSnapshotTest{colour:06x}\0");
            let class: Vec<u16> = name.encode_utf16().collect();
            let wc = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: instance.into(),
                lpszClassName: PCWSTR(class.as_ptr()),
                hbrBackground: CreateSolidBrush(COLORREF(colour)),
                ..Default::default()
            };
            RegisterClassW(&wc);
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                PCWSTR(class.as_ptr()),
                w!("Awl snapshot test"),
                WS_POPUP | WS_VISIBLE,
                rect.x,
                rect.y,
                rect.width,
                rect.height,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .unwrap()
        }
    }
    fn pump(ms: u64) {
        let end = std::time::Instant::now() + std::time::Duration::from_millis(ms);
        let mut m = MSG::default();
        while std::time::Instant::now() < end {
            unsafe {
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
    /// Share of pixels close to `bgr` (blue, green, red).
    fn share(image: &Image, bgr: [u8; 3]) -> f64 {
        let near = image
            .pixels
            .chunks_exact(4)
            .filter(|p| (0..3).all(|i| p[i].abs_diff(bgr[i]) < 24))
            .count();
        near as f64 / (image.size[0] * image.size[1]) as f64
    }
    /// A test window whose pixels come from a D3D11 flip-model swap chain
    /// (how browsers, Electron apps and games draw), cleared to `rgba`.
    fn flip_window(
        rect: Rect,
        rgba: [f32; 4],
    ) -> (HWND, windows::Win32::Graphics::Dxgi::IDXGISwapChain1) {
        use windows::Win32::Graphics::{
            Direct3D::D3D_DRIVER_TYPE_HARDWARE,
            Direct3D11::*,
            Dxgi::{Common::*, *},
        };
        let hwnd = window(0x0000FF00, rect);
        unsafe {
            let mut device = None;
            let mut context = None;
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )
            .unwrap();
            let (device, context): (ID3D11Device, ID3D11DeviceContext) =
                (device.unwrap(), context.unwrap());
            let factory: IDXGIFactory2 = CreateDXGIFactory1().unwrap();
            let chain = factory
                .CreateSwapChainForHwnd(
                    &device,
                    hwnd,
                    &DXGI_SWAP_CHAIN_DESC1 {
                        Width: rect.width as u32,
                        Height: rect.height as u32,
                        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        SampleDesc: DXGI_SAMPLE_DESC {
                            Count: 1,
                            Quality: 0,
                        },
                        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                        BufferCount: 2,
                        SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                        ..Default::default()
                    },
                    None,
                    None,
                )
                .unwrap();
            let buffer: ID3D11Texture2D = chain.GetBuffer(0).unwrap();
            let mut view = None;
            device
                .CreateRenderTargetView(&buffer, None, Some(&mut view))
                .unwrap();
            context.ClearRenderTargetView(&view.unwrap(), &rgba);
            chain.Present(0, DXGI_PRESENT(0)).ok().unwrap();
            (hwnd, chain)
        }
    }
    #[test]
    #[ignore = "native diagnosis: GPU-drawn test window only; boolean/share output, never saved"]
    fn flip_model_window_in_snapshot_diagnosis() {
        let _ = unsafe {
            windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
                windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
            )
        };
        let rect = Rect {
            x: 160,
            y: 160,
            width: 200,
            height: 140,
        };
        let (hwnd, _chain) = flip_window(rect, [1., 0., 1., 1.]);
        pump(500);
        let gdi = capture(rect).unwrap();
        println!(
            "FLIP_DIAG gdi magenta={:.3} green={:.3} black={:.3}",
            share(&gdi, [255, 0, 255]),
            share(&gdi, [0, 255, 0]),
            share(&gdi, [0, 0, 0])
        );
        // Awl's case: a full-monitor, topmost, excluded overlay above it.
        let monitor = unsafe {
            let m =
                windows::Win32::Graphics::Gdi::MonitorFromWindow(hwnd, MONITOR_DEFAULTTOPRIMARY);
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let _ = GetMonitorInfoW(m, &mut info);
            info.rcMonitor
        };
        let overlay = window(
            0x00000000,
            Rect {
                x: monitor.left,
                y: monitor.top,
                width: monitor.right - monitor.left,
                height: monitor.bottom - monitor.top,
            },
        );
        unsafe {
            // Fully transparent to the eye; still a full-monitor topmost window.
            let style = GetWindowLongW(overlay, GWL_EXSTYLE);
            SetWindowLongW(
                overlay,
                GWL_EXSTYLE,
                style | WS_EX_LAYERED.0 as i32 | WS_EX_TRANSPARENT.0 as i32,
            );
            SetLayeredWindowAttributes(overlay, COLORREF(0), 1, LWA_ALPHA).unwrap();
        }
        exclude_from_capture(overlay, true).unwrap();
        pump(500);
        let under = capture(rect).unwrap();
        println!(
            "FLIP_DIAG under_full_excluded_overlay magenta={:.3} green={:.3} black={:.3}",
            share(&under, [255, 0, 255]),
            share(&under, [0, 255, 0]),
            share(&under, [0, 0, 0])
        );
        unsafe {
            let _ = DestroyWindow(overlay);
            let _ = DestroyWindow(hwnd);
        }
    }
    #[test]
    #[ignore = "native: dedicated test windows only; snapshot covers only their rectangle, never saved"]
    fn excluded_window_is_absent_from_the_snapshot() {
        let _ = unsafe {
            windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
                windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
            )
        };
        let rect = Rect {
            x: 120,
            y: 140,
            width: 180,
            height: 120,
        };
        // Magenta below, green on top (COLORREF is 0x00BBGGRR).
        let below = window(0x00FF00FF, rect);
        let above = window(0x0000FF00, rect);
        pump(400);
        let plain = capture(rect).unwrap();
        assert_eq!(plain.original, [180, 120]);
        let (green, magenta) = ([0, 255, 0], [255, 0, 255]);
        println!(
            "included green={:.3} magenta={:.3}",
            share(&plain, green),
            share(&plain, magenta)
        );
        assert!(share(&plain, green) > 0.9, "the top window is captured");
        exclude_from_capture(above, true).unwrap();
        pump(400);
        let excluded = capture(rect).unwrap();
        println!(
            "excluded green={:.3} magenta={:.3}",
            share(&excluded, green),
            share(&excluded, magenta)
        );
        assert!(share(&excluded, green) < 0.01, "excluded window absent");
        assert!(share(&excluded, magenta) > 0.9, "what is behind it shows");
        exclude_from_capture(above, false).unwrap();
        pump(400);
        assert!(
            share(&capture(rect).unwrap(), green) > 0.9,
            "included again"
        );
        unsafe {
            let _ = DestroyWindow(above);
            let _ = DestroyWindow(below);
        }
    }
}
