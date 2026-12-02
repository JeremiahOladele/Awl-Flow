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
