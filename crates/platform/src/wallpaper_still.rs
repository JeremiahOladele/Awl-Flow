//! Documented, read-only Windows still-wallpaper acquisition. No registry/capture.
use awl_core::{
    Rect,
    wallpaper_blur::{Image, Position, Still, bounded},
};
use windows::{
    Win32::{Foundation::E_FAIL, Graphics::Imaging::*, System::Com::*, UI::Shell::*},
    core::*,
};
pub fn current(monitor: Rect) -> Result<Still> {
    unsafe {
        let desktop: IDesktopWallpaper =
            CoCreateInstance(&DesktopWallpaper, None, CLSCTX_LOCAL_SERVER)?;
        let position = match desktop.GetPosition()?.0 {
            0 => Position::Center,
            1 => Position::Tile,
            2 => Position::Stretch,
            3 => Position::Fit,
            4 => Position::Fill,
            5 => Position::Span,
            _ => return Err(Error::new(E_FAIL, "unsupported wallpaper position")),
        };
        let color = desktop.GetBackgroundColor()?.0;
        let mut result = Still {
            path: None,
            monitor,
            desktop: monitor,
            position,
            background: [
                (color & 255) as f32 / 255.,
                ((color >> 8) & 255) as f32 / 255.,
                ((color >> 16) & 255) as f32 / 255.,
                1.,
            ],
        };
        let mut extent: Option<Rect> = None;
        let mut found = false;
        for i in 0..desktop.GetMonitorDevicePathCount()? {
            let id = desktop.GetMonitorDevicePathAt(i)?;
            let rect = desktop.GetMonitorRECT(PCWSTR(id.0));
            let matches = rect.as_ref().is_ok_and(|r| {
                r.left == monitor.x
                    && r.top == monitor.y
                    && r.right == monitor.right()
                    && r.bottom == monitor.bottom()
            });
            let path = if matches {
                found = true;
                Some(desktop.GetWallpaper(PCWSTR(id.0)))
            } else {
                None
            };
            CoTaskMemFree(Some(id.0.cast()));
            let r = rect?;
            let rr = Rect {
                x: r.left,
                y: r.top,
                width: r.right - r.left,
                height: r.bottom - r.top,
            };
            extent = Some(extent.map_or(rr, |a| {
                let x = a.x.min(rr.x);
                let y = a.y.min(rr.y);
                Rect {
                    x,
                    y,
                    width: a.right().max(rr.right()) - x,
                    height: a.bottom().max(rr.bottom()) - y,
                }
            }));
            if let Some(path) = path {
                let p = path?;
                if p.0.is_null() {
                    continue;
                }
                let text = p.to_string();
                CoTaskMemFree(Some(p.0.cast()));
                let text = text?;
                if !text.is_empty() {
                    result.path = Some(text.into());
                }
            }
        }
        if !found {
            return Err(Error::new(E_FAIL, "wallpaper monitor not found"));
        }
        result.desktop = extent.unwrap_or(monitor);
        Ok(result)
    }
}
pub fn decode(path: &std::path::Path) -> Result<Image> {
    if std::fs::metadata(path)
        .map_err(|e| Error::new(E_FAIL, e.to_string()))?
        .len()
        > 64 * 1024 * 1024
    {
        return Err(Error::new(E_FAIL, "wallpaper file exceeds decode limit"));
    }
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let path: Vec<u16> = path
            .as_os_str()
            .to_string_lossy()
            .encode_utf16()
            .chain(Some(0))
            .collect();
        let decoder = factory.CreateDecoderFromFilename(
            PCWSTR(path.as_ptr()),
            None,
            windows::Win32::Foundation::GENERIC_READ,
            WICDecodeMetadataCacheOnLoad,
        )?;
        if decoder.GetFrameCount()? != 1 {
            return Err(Error::new(
                E_FAIL,
                "animated/multiframe wallpaper unsupported",
            ));
        }
        let frame = decoder.GetFrame(0)?;
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h)?;
        if w == 0 || h == 0 || w > 100000 || h > 100000 {
            return Err(Error::new(E_FAIL, "odd wallpaper dimensions"));
        }
        let size = bounded(w, h);
        let scaler = factory.CreateBitmapScaler()?;
        scaler.Initialize(&frame, size[0], size[1], WICBitmapInterpolationModeFant)?;
        let converter = factory.CreateFormatConverter()?;
        converter.Initialize(
            &scaler,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.,
            WICBitmapPaletteTypeCustom,
        )?;
        let mut pixels = vec![0; (size[0] * size[1] * 4) as usize];
        converter.CopyPixels(std::ptr::null(), size[0] * 4, &mut pixels)?;
        if pixels.chunks_exact(4).any(|p| p[3] != 255) {
            return Err(Error::new(
                E_FAIL,
                "transparent wallpaper falls back to tint",
            ));
        }
        Ok(Image {
            pixels,
            size,
            original: [w, h],
        })
    }
}

/// A full-resolution monitor frame of the Windows still wallpaper described by
/// `still` (its fit mode and background colour), opaque premultiplied BGRA.
/// No path means a solid-colour desktop. Read-only; used for the switch
/// overlay (WALLPAPER_SWITCHING.md, 2026-12-02).
pub fn frame(still: &Still) -> Result<Vec<u8>> {
    use awl_core::wallpaper_blur::{destination, paint, paint_tiled, tile_origin, visible};
    let (w, h) = (still.monitor.width as u32, still.monitor.height as u32);
    if w == 0 || h == 0 || w as u64 * h as u64 > 16_777_216 {
        return Err(Error::new(E_FAIL, "monitor exceeds the frame budget"));
    }
    let c = still
        .background
        .map(|v| (v.clamp(0., 1.) * 255.).round() as u8);
    let background = [c[2], c[1], c[0], 255];
    let Some(path) = &still.path else {
        return Ok(background.repeat((w * h) as usize));
    };
    if std::fs::metadata(path)
        .map_err(|e| Error::new(E_FAIL, e.to_string()))?
        .len()
        > 256 * 1024 * 1024
    {
        return Err(Error::new(E_FAIL, "wallpaper file exceeds decode limit"));
    }
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let wide: Vec<u16> = path
            .as_os_str()
            .to_string_lossy()
            .encode_utf16()
            .chain(Some(0))
            .collect();
        let decoder = factory.CreateDecoderFromFilename(
            PCWSTR(wide.as_ptr()),
            None,
            windows::Win32::Foundation::GENERIC_READ,
            WICDecodeMetadataCacheOnLoad,
        )?;
        let source = decoder.GetFrame(0)?;
        let (mut iw, mut ih) = (0, 0);
        source.GetSize(&mut iw, &mut ih)?;
        if iw == 0 || ih == 0 || iw > 100000 || ih > 100000 {
            return Err(Error::new(E_FAIL, "odd wallpaper dimensions"));
        }
        let read = |bitmap: &IWICBitmapSource, size: [u32; 2]| -> Result<Vec<u8>> {
            let converter = factory.CreateFormatConverter()?;
            converter.Initialize(
                bitmap,
                &GUID_WICPixelFormat32bppPBGRA,
                WICBitmapDitherTypeNone,
                None,
                0.,
                WICBitmapPaletteTypeCustom,
            )?;
            let mut pixels = vec![0; (size[0] * size[1] * 4) as usize];
            converter.CopyPixels(std::ptr::null(), size[0] * 4, &mut pixels)?;
            Ok(pixels)
        };
        if still.position == Position::Tile {
            if iw as u64 * ih as u64 > 16_777_216 {
                return Err(Error::new(E_FAIL, "tile exceeds the frame budget"));
            }
            let pixels = read(&source.cast()?, [iw, ih])?;
            return Ok(paint_tiled(
                w,
                h,
                background,
                &pixels,
                [iw, ih],
                tile_origin(still, [iw, ih]),
            ));
        }
        let Some((src, dst)) = visible(destination(still, [iw, ih]), [w, h], [iw, ih]) else {
            return Ok(background.repeat((w * h) as usize));
        };
        let clipper = factory.CreateBitmapClipper()?;
        clipper.Initialize(
            &source,
            &WICRect {
                X: src[0] as i32,
                Y: src[1] as i32,
                Width: src[2] as i32,
                Height: src[3] as i32,
            },
        )?;
        let scaler = factory.CreateBitmapScaler()?;
        scaler.Initialize(&clipper, dst[2], dst[3], WICBitmapInterpolationModeFant)?;
        let pixels = read(&scaler.cast()?, [dst[2], dst[3]])?;
        Ok(paint(
            w,
            h,
            background,
            &pixels,
            [dst[2], dst[3]],
            [dst[0], dst[1]],
        ))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "native read-only: reads the current wallpaper settings; prints no paths or pixels"]
    fn windows_wallpaper_service_is_readable() {
        let _apartment = crate::Apartment::new().unwrap();
        let bounds = crate::monitors().unwrap()[0].bounds;
        let still = super::current(bounds);
        assert!(
            still.is_ok(),
            "current: {:?}",
            still.err().map(|e| e.code())
        );
        assert!(
            crate::wallpaper::static_path(bounds, false).is_some(),
            "per-monitor wallpaper path unreadable"
        );
    }
}
