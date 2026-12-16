//! Converter › Images (AWL_130.md): decode any image Windows can read (WIC:
//! PNG, JPEG, BMP, GIF, TIFF, ICO, and WebP/HEIC where the codec is
//! installed) and write it as PNG, JPEG, BMP or TIFF. JPEG and BMP have no
//! transparency, so pixels are laid over white. The source is only read;
//! the output file must not exist yet (never overwritten). Runs on a
//! worker thread; COM is initialised here for the call.
use awl_core::tools::ImageFormat;
use std::path::Path;
use windows::{
    Win32::{Foundation::*, Graphics::Imaging::*, System::Com::*},
    core::*,
};

/// Decoded pixels: straight (not premultiplied) BGRA.
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}
/// Images larger than this many pixels are refused (about 1 GB of BGRA).
pub const MAX_PIXELS: u64 = 256 * 1024 * 1024;

/// COM for this thread for the duration of a call.
struct Com(bool);
impl Com {
    fn new() -> Self {
        Self(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}
impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}
fn factory() -> Result<IWICImagingFactory> {
    unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
}
fn fail(message: impl Into<String>) -> Error {
    Error::new(E_FAIL, message.into())
}
fn load_with(factory: &IWICImagingFactory, path: &Path) -> Result<Pixels> {
    let bytes = std::fs::read(path).map_err(|e| fail(e.to_string()))?;
    unsafe {
        let stream = factory.CreateStream()?;
        stream.InitializeFromMemory(&bytes)?;
        let decoder = factory.CreateDecoderFromStream(
            &stream,
            std::ptr::null(),
            WICDecodeMetadataCacheOnLoad,
        )?;
        let frame = decoder.GetFrame(0)?;
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h)?;
        if w == 0 || h == 0 {
            return Err(fail("empty image"));
        }
        if u64::from(w) * u64::from(h) > MAX_PIXELS {
            return Err(fail("image too large"));
        }
        let converter = factory.CreateFormatConverter()?;
        converter.Initialize(
            &frame,
            &GUID_WICPixelFormat32bppBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.,
            WICBitmapPaletteTypeCustom,
        )?;
        let mut bgra = vec![0; (w as usize) * (h as usize) * 4];
        converter.CopyPixels(std::ptr::null(), w * 4, &mut bgra)?;
        Ok(Pixels {
            width: w,
            height: h,
            bgra,
        })
    }
}
/// Decode the first frame of `path` (tests check outputs with this).
pub fn load(path: &Path) -> std::result::Result<Pixels, String> {
    let _com = Com::new();
    let factory = factory().map_err(|e| e.message())?;
    load_with(&factory, path).map_err(|e| e.message())
}
/// Lay straight BGRA over white and drop alpha: BGR rows.
pub fn flatten(bgra: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bgra.len() / 4 * 3);
    for p in bgra.chunks_exact(4) {
        let a = u32::from(p[3]);
        for c in &p[..3] {
            out.push(((u32::from(*c) * a + 255 * (255 - a) + 127) / 255) as u8);
        }
    }
    out
}
fn container(format: ImageFormat) -> GUID {
    match format {
        ImageFormat::Png => GUID_ContainerFormatPng,
        ImageFormat::Jpeg => GUID_ContainerFormatJpeg,
        ImageFormat::Bmp => GUID_ContainerFormatBmp,
        ImageFormat::Tiff => GUID_ContainerFormatTiff,
    }
}
fn encode(
    factory: &IWICImagingFactory,
    image: &Pixels,
    dst: &Path,
    format: ImageFormat,
) -> Result<()> {
    let (pixels, source_format, stride) = if format.alpha() {
        (
            image.bgra.clone(),
            GUID_WICPixelFormat32bppBGRA,
            image.width * 4,
        )
    } else {
        (
            flatten(&image.bgra),
            GUID_WICPixelFormat24bppBGR,
            image.width * 3,
        )
    };
    let wide: Vec<u16> = {
        use std::os::windows::ffi::OsStrExt;
        dst.as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    };
    unsafe {
        let bitmap = factory.CreateBitmapFromMemory(
            image.width,
            image.height,
            &source_format,
            stride,
            &pixels,
        )?;
        let stream = factory.CreateStream()?;
        stream.InitializeFromFilename(PCWSTR(wide.as_ptr()), GENERIC_WRITE.0)?;
        let encoder = factory.CreateEncoder(&container(format), std::ptr::null())?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        encoder.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let frame = frame.ok_or_else(|| fail("no frame"))?;
        frame.Initialize(None)?;
        frame.SetSize(image.width, image.height)?;
        let mut negotiated = source_format;
        frame.SetPixelFormat(&mut negotiated)?;
        if negotiated == source_format {
            frame.WriteSource(&bitmap, std::ptr::null())?;
        } else {
            let converter = factory.CreateFormatConverter()?;
            converter.Initialize(
                &bitmap,
                &negotiated,
                WICBitmapDitherTypeNone,
                None,
                0.,
                WICBitmapPaletteTypeMedianCut,
            )?;
            frame.WriteSource(&converter, std::ptr::null())?;
        }
        frame.Commit()?;
        encoder.Commit()?;
        stream.Commit(STGC_DEFAULT)?;
    }
    Ok(())
}
/// Convert `src` to `format` at `dst`, which must not exist (it is created
/// here; on failure it is removed). Returns the image size and the output's
/// bytes.
pub fn convert(
    src: &Path,
    dst: &Path,
    format: ImageFormat,
) -> std::result::Result<(u32, u32, u64), String> {
    // Reserve the name: never overwrite.
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dst)
        .map_err(|e| format!("Can't write {}: {e}", dst.display()))?;
    let result = (|| {
        let _com = Com::new();
        let factory = factory().map_err(|e| e.message())?;
        let image = load_with(&factory, src).map_err(|e| {
            if e.code() == WINCODEC_ERR_COMPONENTNOTFOUND {
                "Windows can't read this image type (for WebP or HEIC, install the extension from the Microsoft Store)".to_string()
            } else {
                format!("Couldn't read the image: {}", e.message())
            }
        })?;
        encode(&factory, &image, dst, format)
            .map_err(|e| format!("Couldn't write the image: {}", e.message()))?;
        let bytes = std::fs::metadata(dst).map(|m| m.len()).unwrap_or(0);
        Ok((image.width, image.height, bytes))
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(dst);
    }
    result
}

/// AWL_157: one JPEG of `image` at `quality` (0..1), resized to `w`×`h`.
fn encode_jpeg(factory: &IWICImagingFactory, image: &Pixels, dst: &Path, quality: f32, w: u32, h: u32) -> Result<()> {
    let pixels = flatten(&image.bgra);
    let wide: Vec<u16> = {
        use std::os::windows::ffi::OsStrExt;
        dst.as_os_str().encode_wide().chain(std::iter::once(0)).collect()
    };
    unsafe {
        let bitmap = factory.CreateBitmapFromMemory(
            image.width,
            image.height,
            &GUID_WICPixelFormat24bppBGR,
            image.width * 3,
            &pixels,
        )?;
        let source: IWICBitmapSource = if (w, h) == (image.width, image.height) {
            bitmap.cast()?
        } else {
            let scaler = factory.CreateBitmapScaler()?;
            scaler.Initialize(&bitmap, w, h, WICBitmapInterpolationModeFant)?;
            scaler.cast()?
        };
        let _ = std::fs::remove_file(dst);
        let stream = factory.CreateStream()?;
        stream.InitializeFromFilename(PCWSTR(wide.as_ptr()), GENERIC_WRITE.0)?;
        let encoder = factory.CreateEncoder(&GUID_ContainerFormatJpeg, std::ptr::null())?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        let mut bag = None;
        encoder.CreateNewFrame(&mut frame, &mut bag)?;
        let frame = frame.ok_or_else(|| fail("no frame"))?;
        if let Some(bag) = &bag {
            let mut name: Vec<u16> = "ImageQuality".encode_utf16().chain(std::iter::once(0)).collect();
            let prop = windows::Win32::System::Com::StructuredStorage::PROPBAG2 {
                pstrName: PWSTR(name.as_mut_ptr()),
                ..Default::default()
            };
            let value = windows::Win32::System::Variant::VARIANT::from(quality.clamp(0., 1.));
            bag.Write(1, &prop, &value)?;
        }
        frame.Initialize(bag.as_ref())?;
        frame.SetSize(w, h)?;
        let mut format = GUID_WICPixelFormat24bppBGR;
        frame.SetPixelFormat(&mut format)?;
        frame.WriteSource(&source, std::ptr::null())?;
        frame.Commit()?;
        encoder.Commit()?;
        stream.Commit(STGC_DEFAULT)?;
    }
    Ok(())
}
/// AWL_157: write `src` as a JPEG at `dst` (which must not exist) no larger
/// than `target` bytes: the best quality that fits, shrinking the picture
/// when even low quality is too big. Ok((width, height, bytes, fits)):
/// `fits` false means the smallest it got is still above the target.
pub fn compress_to(src: &Path, dst: &Path, target: u64) -> std::result::Result<(u32, u32, u64, bool), String> {
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dst)
        .map_err(|e| format!("Can't write {}: {e}", dst.display()))?;
    let result = (|| {
        let _com = Com::new();
        let factory = factory().map_err(|e| e.message())?;
        let image = load_with(&factory, src).map_err(|e| format!("Couldn't read the image: {}", e.message()))?;
        let size = |q: f32, w: u32, h: u32| -> std::result::Result<u64, String> {
            encode_jpeg(&factory, &image, dst, q, w, h).map_err(|e| format!("Couldn't write the image: {}", e.message()))?;
            std::fs::metadata(dst).map(|m| m.len()).map_err(|e| e.to_string())
        };
        let mut best: Option<(f32, u32, u32)> = None;
        for scale in [1., 0.8, 0.64, 0.5, 0.4, 0.3, 0.2, 0.12, 0.06] {
            let w = ((image.width as f32 * scale).round() as u32).max(1);
            let h = ((image.height as f32 * scale).round() as u32).max(1);
            if size(0.92, w, h)? <= target {
                best = Some((0.92, w, h));
                break;
            }
            if size(0.3, w, h)? > target {
                continue;
            }
            // 0.3 fits, 0.92 doesn't: the best quality between.
            let (mut lo, mut hi) = (0.3f32, 0.92f32);
            for _ in 0..6 {
                let mid = (lo + hi) / 2.;
                if size(mid, w, h)? <= target {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            best = Some((lo, w, h));
            break;
        }
        let (q, w, h, fits) = match best {
            Some((q, w, h)) => (q, w, h, true),
            None => (0.3, ((image.width as f32 * 0.06).round() as u32).max(1), ((image.height as f32 * 0.06).round() as u32).max(1), false),
        };
        let bytes = size(q, w, h)?;
        Ok((w, h, bytes, fits && bytes <= target))
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(dst);
    }
    result
}

/// AWL_159: the EXIF orientation (1..8) of a JPEG/TIFF/HEIC frame, 1 when
/// there is none.
fn orientation(frame: &IWICBitmapFrameDecode) -> u16 {
    unsafe {
        let Ok(query) = frame.GetMetadataQueryReader() else {
            return 1;
        };
        for name in ["/app1/ifd/{ushort=274}", "/ifd/{ushort=274}"] {
            let mut value = windows::Win32::System::Com::StructuredStorage::PROPVARIANT::default();
            let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
            if query.GetMetadataByName(PCWSTR(wide.as_ptr()), &mut value).is_ok() {
                if let Ok(o) = u16::try_from(&value) {
                    if (1..=8).contains(&o) {
                        return o;
                    }
                }
            }
        }
        1
    }
}
/// The WIC turn for an EXIF orientation.
fn transform(orientation: u16) -> WICBitmapTransformOptions {
    match orientation {
        2 => WICBitmapTransformFlipHorizontal,
        3 => WICBitmapTransformRotate180,
        4 => WICBitmapTransformFlipVertical,
        5 => WICBitmapTransformOptions(WICBitmapTransformRotate90.0 | WICBitmapTransformFlipHorizontal.0),
        6 => WICBitmapTransformRotate90,
        7 => WICBitmapTransformOptions(WICBitmapTransformRotate270.0 | WICBitmapTransformFlipHorizontal.0),
        8 => WICBitmapTransformRotate270,
        _ => WICBitmapTransformRotate0,
    }
}
/// Decode `path` upright (its EXIF orientation applied), as straight BGRA.
fn load_upright(factory: &IWICImagingFactory, path: &Path) -> Result<Pixels> {
    let bytes = std::fs::read(path).map_err(|e| fail(e.to_string()))?;
    unsafe {
        let stream = factory.CreateStream()?;
        stream.InitializeFromMemory(&bytes)?;
        let decoder =
            factory.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnLoad)?;
        let frame = decoder.GetFrame(0)?;
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h)?;
        if w == 0 || h == 0 {
            return Err(fail("empty image"));
        }
        if u64::from(w) * u64::from(h) > MAX_PIXELS {
            return Err(fail("image too large"));
        }
        let converter = factory.CreateFormatConverter()?;
        converter.Initialize(
            &frame,
            &GUID_WICPixelFormat32bppBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.,
            WICBitmapPaletteTypeCustom,
        )?;
        let turn = transform(orientation(&frame));
        let source: IWICBitmapSource = if turn == WICBitmapTransformRotate0 {
            converter.cast()?
        } else {
            let rotator = factory.CreateBitmapFlipRotator()?;
            rotator.Initialize(&converter, turn)?;
            rotator.cast()?
        };
        source.GetSize(&mut w, &mut h)?;
        let mut bgra = vec![0; (w as usize) * (h as usize) * 4];
        source.CopyPixels(std::ptr::null(), w * 4, &mut bgra)?;
        Ok(Pixels { width: w, height: h, bgra })
    }
}
/// `image` resized to `w`×`h` (Fant filter).
fn resized(factory: &IWICImagingFactory, image: &Pixels, w: u32, h: u32) -> Result<Pixels> {
    if (w, h) == (image.width, image.height) {
        return Ok(Pixels { width: w, height: h, bgra: image.bgra.clone() });
    }
    unsafe {
        let bitmap = factory.CreateBitmapFromMemory(
            image.width,
            image.height,
            &GUID_WICPixelFormat32bppBGRA,
            image.width * 4,
            &image.bgra,
        )?;
        let scaler = factory.CreateBitmapScaler()?;
        scaler.Initialize(&bitmap, w, h, WICBitmapInterpolationModeFant)?;
        let mut bgra = vec![0; (w as usize) * (h as usize) * 4];
        scaler.CopyPixels(std::ptr::null(), w * 4, &mut bgra)?;
        Ok(Pixels { width: w, height: h, bgra })
    }
}
/// The size `w`×`h` takes with its longest side at most `side`.
pub fn fit(w: u32, h: u32, side: Option<u32>) -> (u32, u32) {
    let Some(side) = side else { return (w, h) };
    let long = w.max(h);
    if long <= side {
        return (w, h);
    }
    let k = side as f64 / long as f64;
    (((w as f64 * k).round() as u32).max(1), ((h as f64 * k).round() as u32).max(1))
}
/// AWL_159: write `src` smaller: a JPEG at `quality` (0..1), or a PNG
/// when the picture has see-through pixels, its longest side at most
/// `side`. `dst_for` names the output from its extension ("jpg" or
/// "png"); that file must not exist and is removed on failure. Returns
/// the output, its size in pixels and its bytes.
pub fn compress_image(
    src: &Path,
    quality: f32,
    side: Option<u32>,
    dst_for: impl FnOnce(&str) -> std::path::PathBuf,
) -> std::result::Result<(std::path::PathBuf, u32, u32, u64), String> {
    let _com = Com::new();
    let factory = factory().map_err(|e| e.message())?;
    let image = load_upright(&factory, src).map_err(|e| {
        if e.code() == WINCODEC_ERR_COMPONENTNOTFOUND {
            "Windows can't read this image type (for WebP or HEIC, install the extension from the Microsoft Store)".to_string()
        } else {
            format!("Couldn't read the image: {}", e.message())
        }
    })?;
    let see_through = image.bgra.chunks_exact(4).any(|p| p[3] < 255);
    let dst = dst_for(if see_through { "png" } else { "jpg" });
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&dst)
        .map_err(|e| format!("Can't write {}: {e}", dst.display()))?;
    let (w, h) = fit(image.width, image.height, side);
    let result = (|| {
        if see_through {
            let small = resized(&factory, &image, w, h)?;
            let _ = std::fs::remove_file(&dst);
            encode(&factory, &small, &dst, ImageFormat::Png)
        } else {
            encode_jpeg(&factory, &image, &dst, quality, w, h)
        }
    })()
    .map_err(|e| format!("Couldn't write the image: {}", e.message()));
    match result.and_then(|_| std::fs::metadata(&dst).map(|m| m.len()).map_err(|e| e.to_string())) {
        Ok(bytes) => Ok((dst, w, h, bytes)),
        Err(e) => {
            let _ = std::fs::remove_file(&dst);
            Err(e)
        }
    }
}

/// Write `image` as a PNG at `path` (other crates' tests make their test
/// pictures with this).
pub fn write_png_for_tests(image: &Pixels, path: &Path) -> std::result::Result<(), String> {
    let _com = Com::new();
    let factory = factory().map_err(|e| e.message())?;
    encode(&factory, image, path, ImageFormat::Png).map_err(|e| e.message())
}
#[cfg(test)]
mod tests {
    use super::*;
    use awl_core::tools::{IMAGE_FORMATS, unique_path};
    /// AWL_157 T7: a generated noisy test picture (never a user file)
    /// compresses under its target; the source is untouched; an existing
    /// output is never overwritten; an impossible target says so.
    #[test]
    fn awl157_t7_compress_to_size() {
        let dir = std::env::temp_dir().join(format!("awl-157-t7-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (w, h) = (640u32, 480u32);
        let mut seed = 0x2545_F491_4F6C_DD1Du64;
        let mut bgra = vec![0u8; (w * h * 4) as usize];
        for (i, p) in bgra.chunks_exact_mut(4).enumerate() {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let x = (i as u32 % w) as u8;
            p[0] = x.wrapping_add((seed & 0x3f) as u8);
            p[1] = ((i as u32 / w) as u8).wrapping_add((seed >> 8 & 0x3f) as u8);
            p[2] = (seed >> 16) as u8;
            p[3] = 255;
        }
        let src = dir.join("noise.png");
        let png = dir.join("seed.bmp");
        {
            let _com = Com::new();
            let f = factory().unwrap();
            encode(&f, &Pixels { width: w, height: h, bgra: bgra.clone() }, &png, ImageFormat::Png).unwrap();
        }
        std::fs::rename(&png, &src).unwrap();
        let before = std::fs::read(&src).unwrap();
        for target in [200_000u64, 60_000, 20_000] {
            let dst = dir.join(format!("out-{target}.jpg"));
            let (ow, oh, bytes, fits) = compress_to(&src, &dst, target).unwrap();
            assert!(fits, "target {target}");
            assert!(bytes <= target && bytes == std::fs::metadata(&dst).unwrap().len());
            let back = load(&dst).unwrap();
            assert_eq!((back.width, back.height), (ow, oh));
            assert!(ow <= w && oh <= h && ow * h == oh * w || (ow * h).abs_diff(oh * w) < w + h);
        }
        // Never overwrites; an impossible target is reported, not hidden.
        let taken = dir.join("out-20000.jpg");
        assert!(compress_to(&src, &taken, 10_000).is_err());
        let tiny = dir.join("tiny.jpg");
        let (_, _, bytes, fits) = compress_to(&src, &tiny, 300).unwrap();
        assert!(!fits && bytes > 300);
        assert_eq!(std::fs::read(&src).unwrap(), before, "source untouched");
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// AWL_130 T7: a generated test PNG (never a user file) converts to
    /// every format; outputs decode at the same size; transparency becomes
    /// white in JPEG and BMP; the source is unchanged; names never clash.
    #[test]
    fn t7_image_conversion_round_trip() {
        let dir = std::env::temp_dir().join(format!("awl-t7-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (w, h) = (64u32, 48u32);
        let mut bgra = vec![0u8; (w * h * 4) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = ((y * w + x) * 4) as usize;
                bgra[i] = (x * 4) as u8;
                bgra[i + 1] = (y * 5) as u8;
                bgra[i + 2] = 200;
                bgra[i + 3] = 255;
            }
        }
        // A fully transparent 16×16 block at the top left (JPEG works in
        // 8×8/16×16 blocks, so one lone pixel would be blurred with its
        // neighbours); pixel (4, 4) is checked.
        for y in 0..16 {
            for x in 0..16 {
                bgra[((y * w + x) * 4 + 3) as usize] = 0;
            }
        }
        let probe = ((4 * w + 4) * 4) as usize;
        assert_eq!(
            flatten(&[10, 20, 30, 0, 10, 20, 30, 255]),
            vec![255, 255, 255, 10, 20, 30]
        );
        let src = dir.join("source.png");
        {
            let _com = Com::new();
            let f = factory().unwrap();
            encode(
                &f,
                &Pixels {
                    width: w,
                    height: h,
                    bgra: bgra.clone(),
                },
                &src,
                ImageFormat::Png,
            )
            .unwrap();
        }
        let before = std::fs::read(&src).unwrap();
        for format in IMAGE_FORMATS {
            let dst = unique_path(&dir, "source", format.extension(), |p| p.exists());
            let (cw, ch, bytes) = convert(&src, &dst, format).unwrap();
            assert_eq!((cw, ch), (w, h));
            assert!(bytes > 0);
            let out = load(&dst).unwrap();
            assert_eq!((out.width, out.height), (w, h), "{format:?}");
            if !format.alpha() {
                let p = &out.bgra[probe..probe + 4];
                assert!(p[..3].iter().all(|c| *c >= 245), "{format:?} {p:?}");
            } else {
                assert_eq!(out.bgra[probe + 3], 0, "{format:?} keeps transparency");
            }
            // A second conversion takes "(2)" and leaves the first alone.
            let first = std::fs::read(&dst).unwrap();
            let again = unique_path(&dir, "source", format.extension(), |p| p.exists());
            assert_ne!(again, dst);
            assert!(
                convert(&src, &dst, format).is_err(),
                "existing output is never overwritten"
            );
            assert_eq!(std::fs::read(&dst).unwrap(), first);
        }
        // PNG → PNG gives "source (2).png" since source.png exists.
        assert!(dir.join("source (2).png").exists());
        assert_eq!(std::fs::read(&src).unwrap(), before, "source unchanged");
        // A non-image fails cleanly and leaves no output.
        let junk = dir.join("junk.png");
        std::fs::write(&junk, b"not an image").unwrap();
        let out = dir.join("junk-out.jpg");
        assert!(convert(&junk, &out, ImageFormat::Jpeg).is_err());
        assert!(!out.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
