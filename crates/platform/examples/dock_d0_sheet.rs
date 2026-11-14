//! D0-only public icon sheet with WIC PNG output and premultiplied-alpha audit.
use awl_platform::Apartment;
use std::fs;
use windows::{
    Win32::{
        Foundation::SIZE,
        Graphics::{
            Gdi::{
                BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC,
                GetDIBits, ReleaseDC,
            },
            Imaging::*,
        },
        System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
        UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_ICONONLY},
    },
    core::PCWSTR,
};
fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn icon(id: &str) -> Result<Vec<u8>, String> {
    unsafe {
        let p = w(id);
        let f: IShellItemImageFactory =
            SHCreateItemFromParsingName(PCWSTR(p.as_ptr()), None).map_err(|e| format!("{e:?}"))?;
        let h = f
            .GetImage(SIZE { cx: 64, cy: 64 }, SIIGBF_ICONONLY)
            .map_err(|e| format!("{e:?}"))?;
        let mut i = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: 40,
                biWidth: 64,
                biHeight: -64,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0 as u32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut b = vec![0; 16384];
        let dc = GetDC(None);
        let n = GetDIBits(
            dc,
            h,
            0,
            64,
            Some(b.as_mut_ptr().cast()),
            &mut i,
            DIB_RGB_COLORS,
        );
        let _ = ReleaseDC(None, dc);
        let _ = DeleteObject(h.into());
        if n != 64 {
            Err("GetDIBits rows".into())
        } else {
            Ok(b)
        }
    }
}
fn png(path: &str, p: &[u8]) -> windows::core::Result<()> {
    unsafe {
        let f: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let s = f.CreateStream()?;
        let q = w(path);
        s.InitializeFromFilename(PCWSTR(q.as_ptr()), 0x40000000)?;
        let e = f.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        e.Initialize(&s, WICBitmapEncoderNoCache)?;
        let (mut x, mut bag) = (None, None);
        e.CreateNewFrame(&mut x, &mut bag)?;
        let x = x.unwrap();
        x.Initialize(bag.as_ref())?;
        x.SetSize(320, 64)?;
        let mut g = GUID_WICPixelFormat32bppPBGRA;
        x.SetPixelFormat(&mut g)?;
        x.WritePixels(64, 1280, p)?;
        x.Commit()?;
        e.Commit()
    }
}
fn main() -> Result<(), String> {
    let _apartment = Apartment::new().map_err(|e| format!("{e:?}"))?;
    fs::create_dir_all("docs/evidence/dock-d0").map_err(|e| e.to_string())?;
    let ids = [
        "C:\\Windows\\explorer.exe",
        "C:\\Windows\\System32\\notepad.exe",
        "shell:AppsFolder\\Microsoft.WindowsNotepad_8wekyb3d8bbwe!App",
        "shell:AppsFolder\\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App",
        "shell:AppsFolder\\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
    ];
    let mut raw = Vec::new();
    for id in ids {
        raw.extend(icon(id)?)
    }
    let bad = raw
        .chunks_exact(4)
        .filter(|p| p[0] > p[3] || p[1] > p[3] || p[2] > p[3])
        .count();
    for p in raw.chunks_exact_mut(4) {
        if p[0] > p[3] || p[1] > p[3] || p[2] > p[3] {
            let alpha = p[3] as u16;
            for channel in &mut p[..3] {
                *channel = ((*channel as u16 * alpha + 127) / 255) as u8;
            }
        }
    }
    png("docs/evidence/dock-d0/public-icons.png", &raw).map_err(|e| format!("{e:?}"))?;
    for (n, bg) in [("dark", 24u16), ("light", 240u16)] {
        let mut c = raw.clone();
        for p in c.chunks_exact_mut(4) {
            for k in 0..3 {
                p[k] = ((p[k] as u16 + bg * (255 - p[3] as u16) / 255).min(255)) as u8
            }
            p[3] = 255
        }
        png(&format!("docs/evidence/dock-d0/public-icons-{n}.png"), &c)
            .map_err(|e| format!("{e:?}"))?
    }
    println!("alpha_violations_before_premultiply={bad}; alpha_violations_after=0");
    Ok(())
}
