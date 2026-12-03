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
/// EXIF orientation (tag 274) as the transform Windows applies before showing
/// the image: clockwise quarter turns, then a horizontal flip. 1 and unknown
/// values mean no change (2026-12-02).
pub fn exif_transform(orientation: u16) -> (u32, bool) {
    match orientation {
        2 => (0, true),
        3 => (2, false),
        4 => (2, true),
        5 => (1, true),
        6 => (1, false),
        7 => (3, true),
        8 => (3, false),
        _ => (0, false),
    }
}
#[cfg(test)]
mod exif_tests {
    use super::exif_transform;
    /// Where stored pixel (x, y) of a w×h image lands after the transform.
    fn apply(o: u16, w: i32, h: i32, x: i32, y: i32) -> (i32, i32) {
        let (turns, flip) = exif_transform(o);
        let (mut x, mut y, mut w, mut h) = (x, y, w, h);
        for _ in 0..turns {
            (x, y) = (h - 1 - y, x);
            (w, h) = (h, w);
        }
        let _ = h;
        if flip {
            x = w - 1 - x;
        }
        (x, y)
    }
    #[test]
    fn exif_orientations_match_the_tiff_definitions() {
        let (w, h) = (4, 3);
        for (x, y) in [(0, 0), (3, 0), (1, 2), (3, 2)] {
            assert_eq!(apply(1, w, h, x, y), (x, y));
            assert_eq!(apply(2, w, h, x, y), (w - 1 - x, y));
            assert_eq!(apply(3, w, h, x, y), (w - 1 - x, h - 1 - y));
            assert_eq!(apply(4, w, h, x, y), (x, h - 1 - y));
            assert_eq!(apply(5, w, h, x, y), (y, x));
            assert_eq!(apply(6, w, h, x, y), (h - 1 - y, x));
            assert_eq!(apply(7, w, h, x, y), (h - 1 - y, w - 1 - x));
            assert_eq!(apply(8, w, h, x, y), (y, w - 1 - x));
        }
    }
}
pub fn tile_origin(still: &Still, image: [u32; 2]) -> [i32; 2] {
    [
        -(still.monitor.x - still.desktop.x).rem_euclid(image[0] as i32),
        -(still.monitor.y - still.desktop.y).rem_euclid(image[1] as i32),
    ]
}
/// Frosted sections (owner, 2026-12-02): fill for a surface drawn over an
/// already-frosted surface `under` (straight colour shown at `under_tint`), so the
/// result shows `tint` of `colour` and `1 - tint` of the blurred backdrop.
/// Returns straight rgba. Opaque `colour` when there is no frost to keep
/// (`tint >= 1`, `under_tint >= 1`) or the request would be more frosted than
/// its parent (`tint <= under_tint`).
pub fn section_fill(colour: [f32; 3], tint: f32, under: [f32; 3], under_tint: f32) -> [f32; 4] {
    if !(tint < 1. && under_tint < 1. && tint > under_tint) {
        return [colour[0], colour[1], colour[2], 1.];
    }
    let alpha = 1. - (1. - tint) / (1. - under_tint);
    let keep = (1. - alpha) * under_tint;
    let c = |i: usize| ((tint * colour[i] - keep * under[i]) / alpha).clamp(0., 1.);
    [c(0), c(1), c(2), alpha]
}
/// Tint of a section nested `depth` levels inside the outermost section:
/// each level keeps half of its parent's frost.
pub fn nested_tint(tint: f32, depth: u32) -> f32 {
    (0..depth).fold(tint, |t, _| t + (1. - t) * 0.5)
}
/// The part of an image drawn at `dest` (monitor pixels, from `destination`)
/// that lands on a `monitor`-sized frame: the source rectangle in image
/// pixels and the destination rectangle in monitor pixels, both [x, y, w, h].
/// None when nothing is visible. Used to render a full-resolution still
/// wallpaper frame for the switch overlay (WALLPAPER_SWITCHING.md).
pub fn visible(dest: [f32; 4], monitor: [u32; 2], image: [u32; 2]) -> Option<([u32; 4], [u32; 4])> {
    let (dw, dh) = (dest[2] - dest[0], dest[3] - dest[1]);
    if !(dw > 0. && dh > 0.) || image[0] == 0 || image[1] == 0 {
        return None;
    }
    let x0 = dest[0].round().max(0.);
    let y0 = dest[1].round().max(0.);
    let x1 = dest[2].round().min(monitor[0] as f32);
    let y1 = dest[3].round().min(monitor[1] as f32);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let (sx, sy) = (image[0] as f32 / dw, image[1] as f32 / dh);
    let s0 = (((x0 - dest[0]) * sx).floor().max(0.) as u32).min(image[0] - 1);
    let t0 = (((y0 - dest[1]) * sy).floor().max(0.) as u32).min(image[1] - 1);
    let s1 = (((x1 - dest[0]) * sx).ceil() as u32).clamp(s0 + 1, image[0]);
    let t1 = (((y1 - dest[1]) * sy).ceil() as u32).clamp(t0 + 1, image[1]);
    Some((
        [s0, t0, s1 - s0, t1 - t0],
        [x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32],
    ))
}
/// Premultiplied BGRA `pixel` over an opaque `background`.
fn over(pixel: &[u8], background: [u8; 4]) -> [u8; 4] {
    let a = pixel[3] as u32;
    let mut out = [0, 0, 0, 255];
    for c in 0..3 {
        out[c] = (pixel[c] as u32 + (background[c] as u32 * (255 - a) + 127) / 255).min(255) as u8;
    }
    out
}
/// A `width`×`height` frame of `background` (BGRA) with `image` (premultiplied
/// BGRA, `size`) drawn at `at` = [x, y] (`size` pixels, already scaled).
pub fn paint(
    width: u32,
    height: u32,
    background: [u8; 4],
    image: &[u8],
    size: [u32; 2],
    at: [u32; 2],
) -> Vec<u8> {
    let mut out = background.repeat((width * height) as usize);
    for y in 0..size[1].min(height.saturating_sub(at[1])) {
        for x in 0..size[0].min(width.saturating_sub(at[0])) {
            let s = ((y * size[0] + x) * 4) as usize;
            let d = (((at[1] + y) * width + at[0] + x) * 4) as usize;
            out[d..d + 4].copy_from_slice(&over(&image[s..s + 4], background));
        }
    }
    out
}
/// A frame tiled with `image` (original size) starting at `origin`.
pub fn paint_tiled(
    width: u32,
    height: u32,
    background: [u8; 4],
    image: &[u8],
    size: [u32; 2],
    origin: [i32; 2],
) -> Vec<u8> {
    let mut out = vec![0; (width * height * 4) as usize];
    for y in 0..height {
        let ty = (y as i32 - origin[1]).rem_euclid(size[1] as i32) as u32;
        for x in 0..width {
            let tx = (x as i32 - origin[0]).rem_euclid(size[0] as i32) as u32;
            let s = ((ty * size[0] + tx) * 4) as usize;
            let d = ((y * width + x) * 4) as usize;
            out[d..d + 4].copy_from_slice(&over(&image[s..s + 4], background));
        }
    }
    out
}
#[cfg(test)]
mod still_frame_tests {
    use super::*;
    fn still(position: Position) -> Still {
        Still {
            path: None,
            monitor: Rect {
                x: 100,
                y: 0,
                width: 400,
                height: 200,
            },
            desktop: Rect {
                x: 0,
                y: 0,
                width: 800,
                height: 200,
            },
            position,
            background: [0., 0., 1., 1.],
        }
    }
    #[test]
    fn visible_part_matches_every_position() {
        let m = [400, 200];
        // Fill: a 200x200 image covers 400x400, cropped to the middle half.
        let s = still(Position::Fill);
        let (src, dst) = visible(destination(&s, [200, 200]), m, [200, 200]).unwrap();
        assert_eq!(dst, [0, 0, 400, 200]);
        assert_eq!(src, [0, 50, 200, 100]);
        // Fit: a 200x200 image becomes 200x200 centred, background beside it.
        let (src, dst) = visible(
            destination(&still(Position::Fit), [200, 200]),
            m,
            [200, 200],
        )
        .unwrap();
        assert_eq!((src, dst), ([0, 0, 200, 200], [100, 0, 200, 200]));
        // Stretch: the whole image onto the whole monitor.
        let (src, dst) = visible(
            destination(&still(Position::Stretch), [50, 20]),
            m,
            [50, 20],
        )
        .unwrap();
        assert_eq!((src, dst), ([0, 0, 50, 20], [0, 0, 400, 200]));
        // Center: a larger image is cropped, a smaller one is centred.
        let (src, dst) = visible(
            destination(&still(Position::Center), [800, 400]),
            m,
            [800, 400],
        )
        .unwrap();
        assert_eq!((src, dst), ([200, 100, 400, 200], [0, 0, 400, 200]));
        let (src, dst) = visible(
            destination(&still(Position::Center), [100, 50]),
            m,
            [100, 50],
        )
        .unwrap();
        assert_eq!((src, dst), ([0, 0, 100, 50], [150, 75, 100, 50]));
        // Span: the desktop is 800 wide; this monitor shows x 100..500 of it.
        let (src, dst) = visible(
            destination(&still(Position::Span), [800, 200]),
            m,
            [800, 200],
        )
        .unwrap();
        assert_eq!((src, dst), ([100, 0, 400, 200], [0, 0, 400, 200]));
        assert_eq!(visible([500., 0., 600., 10.], m, [10, 10]), None);
        assert_eq!(visible([0., 0., 0., 10.], m, [10, 10]), None);
    }
    #[test]
    fn frames_paint_background_image_and_tiles() {
        let red = [0u8, 0, 255, 255];
        let blue = [255u8, 0, 0, 255];
        let frame = paint(6, 4, blue, &red.repeat(4), [2, 2], [2, 1]);
        for y in 0..4 {
            for x in 0..6 {
                let p = &frame[(y * 6 + x) * 4..][..4];
                let inside = (2..4).contains(&x) && (1..3).contains(&y);
                assert_eq!(p, if inside { red } else { blue }, "{x} {y}");
            }
        }
        // A half-transparent premultiplied pixel composites over the background.
        let half = [0u8, 0, 128, 128];
        let frame = paint(1, 1, blue, &half, [1, 1], [0, 0]);
        assert_eq!(frame, vec![127, 0, 128, 255]);
        // Tiles repeat from the origin, including negative origins.
        let tile = [red, blue, blue, red].concat();
        let frame = paint_tiled(4, 2, [0, 0, 0, 255], &tile, [2, 2], [-1, 0]);
        let at = |x: usize, y: usize| frame[(y * 4 + x) * 4..][..4].to_vec();
        assert_eq!(at(0, 0), blue.to_vec());
        assert_eq!(at(1, 0), red.to_vec());
        assert_eq!(at(0, 1), red.to_vec());
        assert_eq!(at(3, 0), red.to_vec());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn section_fill_composites_to_the_requested_frost() {
        let over = |fill: [f32; 4], under: [f32; 3], under_tint: f32, b: f32| {
            (0..3)
                .map(|i| {
                    let base = under_tint * under[i] + (1. - under_tint) * b;
                    fill[3] * fill[i] + (1. - fill[3]) * base
                })
                .collect::<Vec<_>>()
        };
        let border = [0.03137; 3];
        for (colour, tint, under, under_tint) in [
            ([0.14; 3], 0.8, border, 0.6),
            ([0.105, 0.11, 0.12], 0.8, border, 0.6),
            ([0.33; 3], nested_tint(0.8, 1), [0.14; 3], 0.8),
            (
                [0.36; 3],
                nested_tint(0.8, 2),
                [0.30; 3],
                nested_tint(0.8, 1),
            ),
            ([0.10; 3], 0.75, border, 0.45),
        ] {
            let fill = section_fill(colour, tint, under, under_tint);
            assert!(fill[3] > 0. && fill[3] < 1.);
            for b in [0., 0.25, 0.5, 0.9, 1.] {
                let got = over(fill, under, under_tint, b);
                for i in 0..3 {
                    let want = tint * colour[i] + (1. - tint) * b;
                    assert!((got[i] - want).abs() < 1e-4, "{colour:?} {tint} {b}");
                }
            }
        }
        // No frost to keep: the plain opaque colour.
        assert_eq!(
            section_fill([0.14; 3], 1., border, 0.6),
            [0.14, 0.14, 0.14, 1.]
        );
        assert_eq!(
            section_fill([0.14; 3], 0.8, border, 1.),
            [0.14, 0.14, 0.14, 1.]
        );
        assert_eq!(
            section_fill([0.14; 3], 0.5, border, 0.6),
            [0.14, 0.14, 0.14, 1.]
        );
        assert_eq!(nested_tint(0.8, 0), 0.8);
        assert!((nested_tint(0.8, 1) - 0.9).abs() < 1e-6);
    }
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
