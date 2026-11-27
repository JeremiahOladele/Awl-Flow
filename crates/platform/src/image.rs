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
