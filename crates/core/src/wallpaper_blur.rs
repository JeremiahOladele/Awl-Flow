//! Bounded still-wallpaper geometry, in physical virtual-desktop pixels.
use crate::Rect;
pub const MAX_SIDE: u32 = 512;
pub const MAX_BYTES: u64 = 1024 * 1024;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    Center,
    Tile,
    Stretch,
    Fit,
    Fill,
    Span,
}
#[derive(Clone, Debug)]
pub struct Still {
    pub path: Option<std::path::PathBuf>,
    pub monitor: Rect,
    pub desktop: Rect,
    pub position: Position,
    pub background: [f32; 4],
}
#[derive(Clone)]
pub struct Image {
    pub pixels: Vec<u8>,
    pub size: [u32; 2],
    pub original: [u32; 2],
}
pub fn bounded(w: u32, h: u32) -> [u32; 2] {
    let s = (MAX_SIDE as f64 / w.max(h).max(1) as f64).min(1.);
    [
        (w as f64 * s).round().max(1.) as u32,
        (h as f64 * s).round().max(1.) as u32,
    ]
}
/// Image destination on this monitor before the bounded target scale.
pub fn destination(still: &Still, image: [u32; 2]) -> [f32; 4] {
    let m = still.monitor;
    let area = if still.position == Position::Span {
        still.desktop
    } else {
        m
    };
    let [iw, ih] = image.map(|v| v as f32);
    let (w, h) = (area.width as f32, area.height as f32);
    let (dw, dh) = match still.position {
        Position::Stretch => (w, h),
        Position::Center | Position::Tile => (iw, ih),
        Position::Fit => {
            let s = (w / iw).min(h / ih);
            (iw * s, ih * s)
        }
        Position::Fill | Position::Span => {
            let s = (w / iw).max(h / ih);
            (iw * s, ih * s)
        }
    };
    let x = area.x as f32 - m.x as f32 + (w - dw) / 2.;
    let y = area.y as f32 - m.y as f32 + (h - dh) / 2.;
    [x, y, x + dw, y + dh]
}
pub fn tile_origin(still: &Still, image: [u32; 2]) -> [i32; 2] {
    [
        -(still.monitor.x - still.desktop.x).rem_euclid(image[0] as i32),
        -(still.monitor.y - still.desktop.y).rem_euclid(image[1] as i32),
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_and_virtual_placement() {
        for (w, h) in [(1920, 1080), (3840, 2160), (800, 10000), (1, 1)] {
            let [a, b] = bounded(w, h);
            assert!(u64::from(a) * u64::from(b) * 4 <= MAX_BYTES);
        }
        let mut s = Still {
            path: None,
            monitor: Rect {
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
            },
            desktop: Rect {
                x: -1920,
                y: 0,
                width: 3840,
                height: 1080,
            },
            position: Position::Fit,
            background: [0., 0., 0., 1.],
        };
        assert_eq!(destination(&s, [1000, 1000]), [420., 0., 1500., 1080.]);
        s.position = Position::Fill;
        assert_eq!(destination(&s, [1000, 1000]), [0., -420., 1920., 1500.]);
        s.position = Position::Stretch;
        assert_eq!(destination(&s, [1000, 1000]), [0., 0., 1920., 1080.]);
        s.position = Position::Span;
        assert_eq!(destination(&s, [3840, 1080]), [-1920., 0., 1920., 1080.]);
        s.position = Position::Center;
        assert_eq!(destination(&s, [1000, 1000]), [460., 40., 1460., 1040.]);
        s.position = Position::Tile;
        assert_eq!(tile_origin(&s, [100, 100]), [-20, 0]);
        s.monitor.x = -1920;
        assert_eq!(tile_origin(&s, [100, 100]), [0, 0]);
    }
}
