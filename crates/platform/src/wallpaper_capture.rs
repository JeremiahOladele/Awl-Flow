//! Bounded, one-frame GPU capture of a validated wallpaper window. No monitor capture.
use awl_core::Rect;
use std::time::{Duration, Instant};
use windows::{
    Graphics::{
        Capture::*,
        DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat},
    },
    Win32::{
        Foundation::*,
        Graphics::{
            Direct3D::*,
            Direct3D11::*,
            Dxgi::{Common::*, IDXGIDevice},
        },
        System::WinRT::{Direct3D11::*, Graphics::Capture::IGraphicsCaptureItemInterop},
        UI::WindowsAndMessaging::*,
    },
    core::*,
};

struct Session {
    session: GraphicsCaptureSession,
    pool: Direct3D11CaptureFramePool,
}
impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

fn pure_wallpaper_host(root: HWND) -> bool {
    unsafe extern "system" fn check(hwnd: HWND, data: LPARAM) -> BOOL {
        if unsafe { IsWindowVisible(hwnd) }.as_bool() && !super::wallpaper::wallpaper_process(hwnd)
        {
            unsafe {
                *(data.0 as *mut bool) = false;
            }
            return BOOL(0);
        }
        BOOL(1)
    }
    let mut safe = true;
    unsafe {
        let _ = EnumChildWindows(
            Some(root),
            Some(check),
            LPARAM(&mut safe as *mut _ as isize),
        );
    }
    safe
}
pub(super) fn capture(source: HWND, bounds: Rect) -> Result<Vec<u8>> {
    let direct = capture_window(source, bounds);
    if direct.is_ok() {
        return direct;
    }
    let root = super::wallpaper::desktop_host(source).unwrap_or(source);
    if root != source && pure_wallpaper_host(root) {
        return capture_window(root, bounds).map_err(|e| {
            Error::new(
                e.code(),
                format!(
                    "GPU desktop-host capture: {e}; render-window capture: {}",
                    direct.unwrap_err()
                ),
            )
        });
    }
    direct
}
pub(super) fn capture_window(hwnd: HWND, bounds: Rect) -> Result<Vec<u8>> {
    unsafe {
        if !GraphicsCaptureSession::IsSupported().map_err(|e| {
            Error::new(
                e.code(),
                format!("GraphicsCaptureSession::IsSupported: {e}"),
            )
        })? {
            return Err(Error::new(
                E_NOTIMPL,
                "Windows Graphics Capture unavailable",
            ));
        }
        let factory: IGraphicsCaptureItemInterop =
            factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()
                .map_err(|e| Error::new(e.code(), format!("GraphicsCaptureItem factory: {e}")))?;
        let item: GraphicsCaptureItem = factory
            .CreateForWindow(hwnd)
            .map_err(|e| Error::new(e.code(), format!("CreateForWindow: {e}")))?;
        let size = item.Size()?;
        if size.Width <= 0
            || size.Height <= 0
            || size.Width as u64 * size.Height as u64 > 16_777_216
        {
            return Err(Error::new(
                E_BOUNDS,
                "GPU wallpaper source exceeds capture budget",
            ));
        }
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
        )?;
        let device = device.ok_or_else(|| Error::new(E_FAIL, "GPU capture device absent"))?;
        let context = context.ok_or_else(|| Error::new(E_FAIL, "GPU capture context absent"))?;
        let dxgi: IDXGIDevice = device.cast()?;
        let winrt: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&dxgi)?.cast()?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
            &winrt,
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            1,
            size,
        )?;
        let session = match pool.CreateCaptureSession(&item) {
            Ok(s) => s,
            Err(e) => {
                let _ = pool.Close();
                return Err(e);
            }
        };
        let session = Session { session, pool };
        let _ = session.session.SetIsCursorCaptureEnabled(false);
        let _ = session.session.SetIsBorderRequired(false);
        session.session.StartCapture()?;
        let deadline = Instant::now();
        loop {
            if let Ok(frame) = session.pool.TryGetNextFrame() {
                let result = (|| {
                    let actual = frame.ContentSize()?;
                    let texture: ID3D11Texture2D = frame
                        .Surface()?
                        .cast::<IDirect3DDxgiInterfaceAccess>()?
                        .GetInterface()?;
                    let mut window = RECT::default();
                    GetWindowRect(hwnd, &mut window)?;
                    let x = bounds.x - window.left;
                    let y = bounds.y - window.top;
                    if x < 0
                        || y < 0
                        || x + bounds.width > actual.Width
                        || y + bounds.height > actual.Height
                    {
                        return Err(Error::new(
                            E_BOUNDS,
                            "GPU wallpaper frame does not cover the monitor",
                        ));
                    }
                    read_pixels(
                        &device,
                        &context,
                        &texture,
                        [
                            x as u32,
                            y as u32,
                            bounds.width as u32,
                            bounds.height as u32,
                        ],
                    )
                })();
                let _ = frame.Close();
                return result;
            }
            if deadline.elapsed() > Duration::from_millis(1200) {
                return Err(Error::new(
                    E_FAIL,
                    "GPU wallpaper frame timed out after 1200 ms",
                ));
            }
            std::thread::sleep(Duration::from_millis(8));
        }
    }
}
unsafe fn read_pixels(
    device: &ID3D11Device,
    context: &ID3D11DeviceContext,
    source: &ID3D11Texture2D,
    region: [u32; 4],
) -> Result<Vec<u8>> {
    unsafe {
        let [x, y, width, height] = region;
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        source.GetDesc(&mut desc);
        if desc.Format != DXGI_FORMAT_B8G8R8A8_UNORM
            || x + width > desc.Width
            || y + height > desc.Height
        {
            return Err(Error::new(E_BOUNDS, "Unsupported GPU capture texture"));
        }
        desc.Width = width;
        desc.Height = height;
        desc.MipLevels = 1;
        desc.ArraySize = 1;
        desc.Usage = D3D11_USAGE_STAGING;
        desc.BindFlags = 0;
        desc.MiscFlags = 0;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        let mut staging = None;
        device.CreateTexture2D(&desc, None, Some(&mut staging))?;
        let staging =
            staging.ok_or_else(|| Error::new(E_FAIL, "Capture staging texture absent"))?;
        let area = D3D11_BOX {
            left: x,
            top: y,
            front: 0,
            right: x + width,
            bottom: y + height,
            back: 1,
        };
        context.CopySubresourceRegion(&staging, 0, 0, 0, 0, source, 0, Some(&area));
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
        let mut pixels = vec![0; width as usize * height as usize * 4];
        for row in 0..height as usize {
            let source = std::slice::from_raw_parts(
                (mapped.pData as *const u8).add(row * mapped.RowPitch as usize),
                width as usize * 4,
            );
            pixels[row * width as usize * 4..(row + 1) * width as usize * 4]
                .copy_from_slice(source);
        }
        context.Unmap(&staging, 0);
        for pixel in pixels.chunks_exact_mut(4) {
            pixel[3] = 255;
        }
        Ok(pixels)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Gdi::*;
    #[test]
    #[ignore = "native GPU capture of an own synthetic window only; no wallpaper/desktop pixels saved"]
    fn native_gpu_window_capture_fills_full_frame() {
        let _apartment = crate::Apartment::new().unwrap();
        unsafe {
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("STATIC"),
                w!("Awl synthetic GPU capture fixture"),
                WS_POPUP,
                80,
                80,
                320,
                240,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            let dc = GetDC(Some(hwnd));
            let brush = CreateSolidBrush(COLORREF(0x00a07850));
            let area = RECT {
                left: 0,
                top: 0,
                right: 320,
                bottom: 240,
            };
            FillRect(dc, &area, brush);
            let _ = DeleteObject(brush.into());
            ReleaseDC(Some(hwnd), dc);
            let result = capture_window(
                hwnd,
                Rect {
                    x: 80,
                    y: 80,
                    width: 320,
                    height: 240,
                },
            );
            let _ = DestroyWindow(hwnd);
            let pixels = result.unwrap();
            assert_eq!(pixels.len(), 320 * 240 * 4);
            for (x, y) in [(20, 20), (160, 120), (300, 220)] {
                let p = &pixels[(y * 320 + x) * 4..(y * 320 + x) * 4 + 4];
                for (actual, expected) in p.iter().zip([160u8, 120, 80, 255]) {
                    assert!(
                        (*actual as i16 - expected as i16).abs() <= 2,
                        "pixel x={x} y={y}: {p:?}"
                    );
                }
            }
        }
    }
    #[test]
    #[ignore = "native D3D11 synthetic texture crop/stride readback; no window capture"]
    fn native_gpu_readback_crops_and_removes_row_padding() {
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
            let device = device.unwrap();
            let context = context.unwrap();
            let mut input = vec![0u8; 70 * 50 * 4];
            for y in 0..50 {
                for x in 0..70 {
                    let p = (y * 70 + x) * 4;
                    input[p..p + 4].copy_from_slice(&[x as u8, y as u8, 90, 255]);
                }
            }
            let desc = D3D11_TEXTURE2D_DESC {
                Width: 70,
                Height: 50,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_DEFAULT,
                ..Default::default()
            };
            let initial = D3D11_SUBRESOURCE_DATA {
                pSysMem: input.as_ptr().cast(),
                SysMemPitch: 280,
                SysMemSlicePitch: 0,
            };
            let mut texture = None;
            device
                .CreateTexture2D(&desc, Some(&initial), Some(&mut texture))
                .unwrap();
            let result = read_pixels(&device, &context, &texture.unwrap(), [7, 9, 25, 15]).unwrap();
            assert_eq!(result.len(), 25 * 15 * 4);
            for y in 0..15 {
                for x in 0..25 {
                    let offset = (y * 25 + x) * 4;
                    assert_eq!(
                        &result[offset..offset + 4],
                        &[(x + 7) as u8, (y + 9) as u8, 90, 255]
                    );
                }
            }
        }
    }
}
