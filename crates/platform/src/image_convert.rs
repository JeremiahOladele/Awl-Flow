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

#[cfg(test)]
mod tests {
    use super::*;
    use awl_core::tools::{IMAGE_FORMATS, unique_path};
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
