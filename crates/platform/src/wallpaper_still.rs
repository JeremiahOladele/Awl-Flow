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
/// `frame` turned and flipped by its EXIF orientation, as Windows shows it,
/// with its displayed size.
unsafe fn oriented(
    factory: &IWICImagingFactory,
    frame: &IWICBitmapFrameDecode,
) -> Result<(IWICBitmapSource, [u32; 2])> {
    unsafe {
        let orientation = frame
            .GetMetadataQueryReader()
            .ok()
            .and_then(|reader| {
                ["/app1/ifd/{ushort=274}", "/ifd/{ushort=274}"]
                    .into_iter()
                    .find_map(|name| {
                        let name: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
                        let mut value =
                            windows::Win32::System::Com::StructuredStorage::PROPVARIANT::default();
                        reader
                            .GetMetadataByName(PCWSTR(name.as_ptr()), &mut value)
                            .ok()?;
                        u16::try_from(&value).ok()
                    })
            })
            .unwrap_or(1);
        let (turns, flip) = awl_core::wallpaper_blur::exif_transform(orientation);
        let mut source: IWICBitmapSource = frame.cast()?;
        if turns != 0 || flip {
            // Decode once into memory: a rotator reading straight from the
            // decoder decodes the image again for every strip (12 s+).
            source = factory
                .CreateBitmapFromSource(&source, WICBitmapCacheOnLoad)?
                .cast()?;
        }
        let rotation = [
            WICBitmapTransformRotate0,
            WICBitmapTransformRotate90,
            WICBitmapTransformRotate180,
            WICBitmapTransformRotate270,
        ][turns as usize];
        // Rotate, then flip, as two steps: the order is part of the mapping.
        for step in [
            (turns != 0).then_some(rotation),
            flip.then_some(WICBitmapTransformFlipHorizontal),
        ]
        .into_iter()
        .flatten()
        {
            let rotator = factory.CreateBitmapFlipRotator()?;
            rotator.Initialize(&source, step)?;
            source = rotator.cast()?;
        }
        let (mut w, mut h) = (0, 0);
        source.GetSize(&mut w, &mut h)?;
        Ok((source, [w, h]))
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
        let (frame, [w, h]) = oriented(&factory, &frame)?;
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
        let (source, [iw, ih]) = oriented(&factory, &decoder.GetFrame(0)?)?;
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
    /// Native, read-only: times the wallpaper service and a full still frame;
    /// prints only milliseconds.
    #[test]
    #[ignore = "native read-only timing of the Windows wallpaper service"]
    fn wallpaper_service_timing() {
        let _apartment = crate::Apartment::new().unwrap();
        let bounds = crate::monitors().unwrap()[0].bounds;
        let mut times = Vec::new();
        for _ in 0..10 {
            let t = std::time::Instant::now();
            let still = super::current(bounds).unwrap();
            let service = t.elapsed().as_secs_f64() * 1000.;
            let t = std::time::Instant::now();
            let _ = super::frame(&still);
            times.push((service, t.elapsed().as_secs_f64() * 1000.));
        }
        println!("service_ms,frame_ms={times:.1?}");
    }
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
    /// A generated 64×32 JPEG, left half red and right half blue, tagged with
    /// EXIF `orientation` (written to target/; no personal images).
    fn tagged_jpeg(name: &str, orientation: u16) -> std::path::PathBuf {
        tagged_jpeg_sized(name, orientation, 64, 32)
    }
    fn tagged_jpeg_sized(name: &str, orientation: u16, w: u32, h: u32) -> std::path::PathBuf {
        use super::*;
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .join(name);
        let wide: Vec<u16> = path
            .as_os_str()
            .to_string_lossy()
            .encode_utf16()
            .chain(Some(0))
            .collect();
        let mut pixels = Vec::new();
        for _ in 0..h {
            for x in 0..w {
                pixels.extend(if x < w / 2 { [0, 0, 255] } else { [255, 0, 0] });
            }
        }
        unsafe {
            let factory: IWICImagingFactory =
                CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).unwrap();
            let stream = factory.CreateStream().unwrap();
            stream
                .InitializeFromFilename(
                    PCWSTR(wide.as_ptr()),
                    windows::Win32::Foundation::GENERIC_WRITE.0,
                )
                .unwrap();
            let encoder = factory
                .CreateEncoder(&GUID_ContainerFormatJpeg, std::ptr::null())
                .unwrap();
            encoder
                .Initialize(&stream, WICBitmapEncoderNoCache)
                .unwrap();
            let mut frame = None;
            encoder
                .CreateNewFrame(&mut frame, std::ptr::null_mut())
                .unwrap();
            let frame = frame.unwrap();
            frame.Initialize(None).unwrap();
            frame.SetSize(w, h).unwrap();
            let mut format = GUID_WICPixelFormat24bppBGR;
            frame.SetPixelFormat(&mut format).unwrap();
            let writer = frame.GetMetadataQueryWriter().unwrap();
            let value =
                windows::Win32::System::Com::StructuredStorage::PROPVARIANT::from(orientation);
            writer
                .SetMetadataByName(w!("/app1/ifd/{ushort=274}"), &value)
                .unwrap();
            frame.WritePixels(h, w * 3, &pixels).unwrap();
            frame.Commit().unwrap();
            encoder.Commit().unwrap();
        }
        path
    }
    /// Native, generated image only: EXIF orientation 8 (rotate 270° clockwise)
    /// moves the stored right half (blue) to the top, as Windows shows it.
    #[test]
    #[ignore = "native WIC: writes a generated JPEG to target/"]
    fn exif_orientation_is_applied_like_windows() {
        use super::*;
        let _apartment = crate::Apartment::new().unwrap();
        let path = tagged_jpeg("exif-orientation-8.jpg", 8);
        let monitor = Rect {
            x: 0,
            y: 0,
            width: 40,
            height: 80,
        };
        let still = Still {
            path: Some(path.clone()),
            monitor,
            desktop: monitor,
            position: Position::Stretch,
            background: [0., 0., 0., 1.],
        };
        let frame = super::frame(&still).unwrap();
        let at = |x: usize, y: usize| {
            let i = (y * 40 + x) * 4;
            [frame[i], frame[i + 1], frame[i + 2]]
        };
        let (top, bottom) = (at(20, 10), at(20, 70));
        println!("top={top:?} bottom={bottom:?}");
        assert!(top[0] > 150 && top[2] < 100, "top should be blue: {top:?}");
        assert!(
            bottom[2] > 150 && bottom[0] < 100,
            "bottom should be red: {bottom:?}"
        );
        let decoded = super::decode(&path).unwrap();
        assert_eq!(decoded.original, [32, 64]);
        assert_eq!(decoded.size, [32, 64]);
        let i = (5 * 32 + 16) * 4;
        assert!(decoded.pixels[i] > 150, "decoded top should be blue");
    }
    /// Native, generated 3000×2000 JPEGs: rotating must not make the frame
    /// much slower than the unrotated copy (2026-12-02 regression).
    #[test]
    #[ignore = "native WIC timing on generated JPEGs written to target/"]
    fn rotated_frame_is_not_much_slower_than_unrotated() {
        use super::*;
        let _apartment = crate::Apartment::new().unwrap();
        let monitor = Rect {
            x: 0,
            y: 0,
            width: 1600,
            height: 900,
        };
        let time = |orientation: u16| {
            let path = tagged_jpeg_sized(
                &format!("exif-timing-{orientation}.jpg"),
                orientation,
                3000,
                2000,
            );
            let still = Still {
                path: Some(path),
                monitor,
                desktop: monitor,
                position: Position::Fill,
                background: [0., 0., 0., 1.],
            };
            let t = std::time::Instant::now();
            super::frame(&still).unwrap();
            t.elapsed().as_secs_f64() * 1000.
        };
        let (plain, rotated) = (time(1), time(8));
        println!("plain_ms={plain:.1} rotated_ms={rotated:.1}");
        assert!(
            rotated <= 2. * plain + 200.,
            "plain={plain:.1} rotated={rotated:.1}"
        );
    }
}
