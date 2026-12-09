//! WIC decoding for bundled artwork and bounded wallpaper color samples.
use windows::{
    Win32::{Graphics::Imaging::*, System::Com::*},
    core::*,
};
pub fn decode(bytes: &[u8], width: u32, height: u32) -> Result<Vec<u8>> {
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = factory.CreateStream()?;
        stream.InitializeFromMemory(bytes)?;
        let decoder = factory.CreateDecoderFromStream(
            &stream,
            std::ptr::null(),
            WICDecodeMetadataCacheOnLoad,
        )?;
        let frame = decoder.GetFrame(0)?;
        let scaler = factory.CreateBitmapScaler()?;
        scaler.Initialize(&frame, width, height, WICBitmapInterpolationModeFant)?;
        let converter = factory.CreateFormatConverter()?;
        converter.Initialize(
            &scaler,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.,
            WICBitmapPaletteTypeCustom,
        )?;
        let mut pixels = vec![0; (width * height * 4) as usize];
        converter.CopyPixels(std::ptr::null(), width * 4, &mut pixels)?;
        Ok(pixels)
    }
}
/// Decode `path` cropped to fill `width`×`height` (centre crop, no stretch).
/// Premultiplied BGRA. Used for wallpaper picker thumbnails.
pub fn cover(path: &std::path::Path, width: u32, height: u32) -> Result<Vec<u8>> {
    let bytes = std::fs::read(path)
        .map_err(|e| Error::new(windows::Win32::Foundation::E_FAIL, e.to_string()))?;
    cover_bytes(&bytes, width, height)
}
/// AWL_147: decode `bytes` so it fits within `max`×`max` (aspect kept,
/// never enlarged). Premultiplied BGRA and its size.
pub fn fit_bytes(bytes: &[u8], max: u32) -> Result<(Vec<u8>, u32, u32)> {
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = factory.CreateStream()?;
        stream.InitializeFromMemory(bytes)?;
        let decoder = factory.CreateDecoderFromStream(
            &stream,
            std::ptr::null(),
            WICDecodeMetadataCacheOnLoad,
        )?;
        let frame = decoder.GetFrame(0)?;
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h)?;
        if w == 0 || h == 0 {
            return Err(Error::new(windows::Win32::Foundation::E_FAIL, "empty image"));
        }
        let k = (max as f64 / w.max(h) as f64).min(1.);
        let (tw, th) = (((w as f64 * k).round() as u32).max(1), ((h as f64 * k).round() as u32).max(1));
        let scaler = factory.CreateBitmapScaler()?;
        scaler.Initialize(&frame, tw, th, WICBitmapInterpolationModeFant)?;
        let converter = factory.CreateFormatConverter()?;
        converter.Initialize(
            &scaler,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.,
            WICBitmapPaletteTypeCustom,
        )?;
        let mut pixels = vec![0; (tw * th * 4) as usize];
        converter.CopyPixels(std::ptr::null(), tw * 4, &mut pixels)?;
        Ok((pixels, tw, th))
    }
}
/// Decode `bytes` cropped to fill `width`×`height` (centre crop).
pub fn cover_bytes(bytes: &[u8], width: u32, height: u32) -> Result<Vec<u8>> {
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = factory.CreateStream()?;
        stream.InitializeFromMemory(bytes)?;
        let decoder = factory.CreateDecoderFromStream(
            &stream,
            std::ptr::null(),
            WICDecodeMetadataCacheOnLoad,
        )?;
        let frame = decoder.GetFrame(0)?;
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h)?;
        if w == 0 || h == 0 {
            return Err(Error::new(
                windows::Win32::Foundation::E_FAIL,
                "empty image",
            ));
        }
        // Largest centred source rectangle with the target aspect ratio.
        let target = width as f64 / height as f64;
        let (cw, ch) = if w as f64 / h as f64 > target {
            (((h as f64 * target).round() as u32).clamp(1, w), h)
        } else {
            (w, ((w as f64 / target).round() as u32).clamp(1, h))
        };
        let clipper = factory.CreateBitmapClipper()?;
        clipper.Initialize(
            &frame,
            &WICRect {
                X: ((w - cw) / 2) as i32,
                Y: ((h - ch) / 2) as i32,
                Width: cw as i32,
                Height: ch as i32,
            },
        )?;
        let scaler = factory.CreateBitmapScaler()?;
        scaler.Initialize(&clipper, width, height, WICBitmapInterpolationModeFant)?;
        let converter = factory.CreateFormatConverter()?;
        converter.Initialize(
            &scaler,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.,
            WICBitmapPaletteTypeCustom,
        )?;
        let mut pixels = vec![0; (width * height * 4) as usize];
        converter.CopyPixels(std::ptr::null(), width * 4, &mut pixels)?;
        Ok(pixels)
    }
}
pub fn file(path: &std::path::Path, width: u32, height: u32) -> Result<Vec<u8>> {
    let bytes = std::fs::read(path)
        .map_err(|e| Error::new(windows::Win32::Foundation::E_FAIL, e.to_string()))?;
    decode(&bytes, width, height)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore]
    fn native_bundled_logo_decodes_premultiplied() {
        let _apartment = crate::Apartment::new().unwrap();
        let pixels = decode(include_bytes!("../../../assets/awl-mark.png"), 48, 48).unwrap();
        assert_eq!(pixels.len(), 48 * 48 * 4);
        assert!(pixels.chunks_exact(4).any(|p| p[3] > 0));
        assert!(
            pixels
                .chunks_exact(4)
                .all(|p| p[..3].iter().all(|v| *v <= p[3]))
        );
        println!("bundled_awl_mark=true wic_premultiplied=true");
    }
}
