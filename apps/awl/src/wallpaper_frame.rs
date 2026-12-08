//! A wallpaper frame prepared ahead of a switch (AWL_131.md): the replayed
//! picture of the current Wallpaper Engine wallpaper, saved with the path
//! it shows and the monitor bounds, so a switch can cover the desktop at
//! once instead of replaying the old wallpaper first. Local to this PC.
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 8] = b"AWLFRM01";

/// `%LOCALAPPDATA%\Awl-Flow\cache\wallpaper-frame-<monitor>.bin`.
pub fn path(monitor: usize) -> Option<PathBuf> {
    Some(
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join(awl_core::product::DATA_DIR)
            .join("cache")
            .join(format!("wallpaper-frame-{monitor}.bin")),
    )
}
fn key(selection: &Path) -> String {
    selection
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .replace('/', "\\")
        .to_lowercase()
}
/// Save `pixels` (BGRA, `bounds` size) for `selection` at `file`, replacing
/// any earlier frame. Written to a temporary name first, then renamed.
pub fn write(
    file: &Path,
    selection: &Path,
    bounds: awl_core::Rect,
    pixels: &[u8],
) -> std::io::Result<()> {
    if pixels.len() != bounds.width.max(0) as usize * bounds.height.max(0) as usize * 4 {
        return Err(std::io::Error::other(
            "frame size does not match the monitor",
        ));
    }
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let key = key(selection);
    let temp = file.with_extension("tmp");
    {
        let mut out = std::io::BufWriter::new(std::fs::File::create(&temp)?);
        out.write_all(MAGIC)?;
        for v in [bounds.x, bounds.y, bounds.width, bounds.height] {
            out.write_all(&v.to_le_bytes())?;
        }
        out.write_all(&(key.len() as u32).to_le_bytes())?;
        out.write_all(key.as_bytes())?;
        out.write_all(pixels)?;
        out.flush()?;
    }
    std::fs::rename(&temp, file)
}
/// The saved frame, only if it was made for `selection` on a monitor with
/// exactly `bounds` and is complete.
pub fn read(file: &Path, selection: &Path, bounds: awl_core::Rect) -> Option<Vec<u8>> {
    let mut f = std::fs::File::open(file).ok()?;
    let mut magic = [0u8; 8];
    f.read_exact(&mut magic).ok()?;
    if &magic != MAGIC {
        return None;
    }
    let mut word = [0u8; 4];
    let mut next = |f: &mut std::fs::File| -> Option<[u8; 4]> {
        f.read_exact(&mut word).ok()?;
        Some(word)
    };
    let mut saved = [0i32; 4];
    for v in &mut saved {
        *v = i32::from_le_bytes(next(&mut f)?);
    }
    if saved != [bounds.x, bounds.y, bounds.width, bounds.height]
        || bounds.width <= 0
        || bounds.height <= 0
    {
        return None;
    }
    let len = u32::from_le_bytes(next(&mut f)?) as usize;
    if len > 4096 {
        return None;
    }
    let mut name = vec![0u8; len];
    f.read_exact(&mut name).ok()?;
    if name != key(selection).as_bytes() {
        return None;
    }
    let size = bounds.width as usize * bounds.height as usize * 4;
    let mut pixels = Vec::with_capacity(size);
    f.take(size as u64 + 1).read_to_end(&mut pixels).ok()?;
    (pixels.len() == size).then_some(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// AWL_131.md A3: a saved frame reads back; anything else is refused.
    #[test]
    fn a3_prepared_frame_round_trip_and_refusals() {
        let dir = std::env::temp_dir().join(format!("awl-a3-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join("cache").join("wallpaper-frame-0.bin");
        let b = awl_core::Rect {
            x: -1920,
            y: 0,
            width: 64,
            height: 36,
        };
        let pixels: Vec<u8> = (0..64 * 36 * 4).map(|i| (i % 251) as u8).collect();
        let sel = Path::new(r"C:\Steam\workshop\431960\123\scene.pkg");
        write(&file, sel, b, &pixels).unwrap();
        assert_eq!(read(&file, sel, b).as_deref(), Some(&pixels[..]));
        // The same path spelled differently still matches.
        assert!(
            read(
                &file,
                Path::new(r"\\?\c:/steam/workshop/431960/123/SCENE.pkg"),
                b
            )
            .is_some()
        );
        assert!(
            read(
                &file,
                Path::new(r"C:\Steam\workshop\431960\999\scene.pkg"),
                b
            )
            .is_none(),
            "other wallpaper"
        );
        assert!(
            read(&file, sel, awl_core::Rect { x: 0, ..b }).is_none(),
            "other monitor place"
        );
        assert!(
            read(&file, sel, awl_core::Rect { width: 65, ..b }).is_none(),
            "other size"
        );
        assert!(
            write(&file, sel, b, &pixels[..100]).is_err(),
            "wrong pixel count"
        );
        assert_eq!(
            read(&file, sel, b).as_deref(),
            Some(&pixels[..]),
            "a refused write keeps the old frame"
        );
        let bytes = std::fs::read(&file).unwrap();
        std::fs::write(&file, &bytes[..bytes.len() - 1]).unwrap();
        assert!(read(&file, sel, b).is_none(), "truncated");
        let mut longer = bytes.clone();
        longer.push(0);
        std::fs::write(&file, &longer).unwrap();
        assert!(read(&file, sel, b).is_none(), "trailing bytes");
        let mut bad = bytes.clone();
        bad[0] = b'X';
        std::fs::write(&file, &bad).unwrap();
        assert!(read(&file, sel, b).is_none(), "wrong header");
        assert!(read(&dir.join("missing.bin"), sel, b).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
