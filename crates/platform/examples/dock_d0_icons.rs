//! D0-only native icon extraction probe. It is not linked into Awl.
use awl_platform::Apartment;
use std::{fs, time::Instant};
use windows::{
    Win32::{
        Foundation::SIZE,
        Graphics::Gdi::{
            BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits,
            ReleaseDC,
        },
        UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_ICONONLY},
    },
    core::PCWSTR,
};

struct Item {
    name: &'static str,
    id: &'static str,
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn one(item: &Item, px: i32) -> Result<(u128, Vec<u8>), String> {
    unsafe {
        let p = wide(item.id);
        let f: IShellItemImageFactory =
            SHCreateItemFromParsingName(PCWSTR(p.as_ptr()), None).map_err(|e| format!("{e:?}"))?;
        let t = Instant::now();
        let hb = f
            .GetImage(SIZE { cx: px, cy: px }, SIIGBF_ICONONLY)
            .map_err(|e| format!("{e:?}"))?;
        let elapsed = t.elapsed().as_micros();
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: px,
                biHeight: -px,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0 as u32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = vec![0u8; (px * px * 4) as usize];
        let dc = GetDC(None);
        let got = GetDIBits(
            dc,
            hb,
            0,
            px as u32,
            Some(bits.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        );
        let _ = ReleaseDC(None, dc);
        let _ = DeleteObject(hb.into());
        if got != px {
            return Err("GetDIBits did not return requested rows".into());
        }
        Ok((elapsed, bits))
    }
}
fn main() -> Result<(), String> {
    let _apartment = Apartment::new().map_err(|e| format!("{e:?}"))?;
    let items = [
        Item {
            name: "explorer",
            id: "C:\\Windows\\explorer.exe",
        },
        Item {
            name: "notepad-classic",
            id: "C:\\Windows\\System32\\notepad.exe",
        },
        Item {
            name: "notepad-package",
            id: "shell:AppsFolder\\Microsoft.WindowsNotepad_8wekyb3d8bbwe!App",
        },
        Item {
            name: "terminal-package",
            id: "shell:AppsFolder\\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App",
        },
        Item {
            name: "calculator-package",
            id: "shell:AppsFolder\\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
        },
    ];
    let sizes = [32, 40, 48, 64];
    let mut rows = Vec::new();
    let mut sheet = Vec::new();
    for item in &items {
        for &px in &sizes {
            let mut us = Vec::new();
            let mut last = Vec::new();
            for _ in 0..50 {
                let (u, b) = one(item, px)?;
                us.push(u);
                last = b;
            }
            us.sort();
            let alpha = last
                .chunks_exact(4)
                .filter(|p| p[3] != 0 && p[3] != 255)
                .count();
            rows.push(format!(
                "{},{},{},{},{}",
                item.name, px, us[24], us[49], alpha
            ));
            if px == 64 {
                sheet.extend(last);
            }
        }
    }
    fs::create_dir_all("docs/evidence/dock-d0").map_err(|e| e.to_string())?;
    fs::write(
        "docs/evidence/dock-d0/icon-results.csv",
        format!(
            "item,px,median_us,max_us,partial_alpha_pixels\n{}\n",
            rows.join("\n")
        ),
    )
    .map_err(|e| e.to_string())?;
    for (suffix, background) in [("", None), ("-dark", Some(32)), ("-light", Some(240))] {
        let mut pixels = Vec::with_capacity(sheet.len());
        for y in 0..64 {
            for icon in sheet.chunks_exact(64 * 64 * 4) {
                for pixel in icon[y * 256..(y + 1) * 256].chunks_exact(4) {
                    let alpha = u32::from(pixel[3]);
                    for &value in &pixel[..3] {
                        let value = u32::from(value);
                        let result = match background {
                            Some(bg) => (value + (bg * (255 - alpha) + 127) / 255).min(255),
                            None if alpha == 0 => 0,
                            None => ((value * 255 + alpha / 2) / alpha).min(255),
                        };
                        pixels.push(result as u8);
                    }
                    pixels.push(if background.is_some() { 255 } else { pixel[3] });
                }
            }
        }
        save_png(
            &format!("docs/evidence/dock-d0/public-icons{suffix}.png"),
            &pixels,
        )
        .map_err(|e| format!("{e:?}"))?;
    }
    Ok(())
}

fn save_png(path: &str, pixels: &[u8]) -> windows::core::Result<()> {
    use windows::Win32::{
        Graphics::Imaging::*,
        System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
    };
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = factory.CreateStream()?;
        let path = wide(path);
        stream.InitializeFromFilename(PCWSTR(path.as_ptr()), 0x4000_0000)?;
        let encoder = factory.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        encoder.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let frame = frame.expect("WIC PNG frame");
        frame.Initialize(None)?;
        frame.SetSize(320, 64)?;
        let mut format = GUID_WICPixelFormat32bppBGRA;
        frame.SetPixelFormat(&mut format)?;
        assert_eq!(format, GUID_WICPixelFormat32bppBGRA);
        frame.WritePixels(64, 320 * 4, pixels)?;
        frame.Commit()?;
        encoder.Commit()
    }
}
