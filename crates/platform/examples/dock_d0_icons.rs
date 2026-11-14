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
    core::{Interface, PCWSTR},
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
    // Public icon contact sheet: 5 64x64 cells, binary PPM generated from BGRA.
    let mut ppm = format!("P6\n{} {}\n255\n", 64 * items.len(), 64).into_bytes();
    for p in sheet.chunks_exact(4) {
        ppm.extend([p[2], p[1], p[0]]);
    }
    fs::write("docs/evidence/dock-d0/public-icons.ppm", ppm).map_err(|e| e.to_string())?;
    Ok(())
}
