//! CPU geometry shared by rendering and the native input region. All units are pixels here.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Left,
    Bottom,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub fn right(self) -> i32 {
        self.x + self.width
    }
    pub fn bottom(self) -> i32 {
        self.y + self.height
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug)]
pub struct FrameGeometry {
    pub outer: Rect,
    pub inner: Rect,
    pub radius: i32,
    /// Same integer-pixel polygon goes to Direct2D and GDI region construction.
    pub hole: Vec<Point>,
    /// Disjoint bands covering the frame, including the curved corner patches.
    pub strips: [Rect; 4],
}

impl FrameGeometry {
    pub fn new(
        outer: Rect,
        dpi: u32,
        edge: Edge,
        thickness: f32,
        bar: f32,
        radius: f32,
    ) -> Result<Self, &'static str> {
        if outer.width < 16 || outer.height < 16 || dpi == 0 {
            return Err("invalid monitor extent/DPI");
        }
        let px = |dip: f32| (dip * dpi as f32 / 96.0).round() as i32;
        let thin = px(thickness).max(1);
        let thick = px(bar).max(thin);
        let mut insets = [thin; 4]; // left, top, right, bottom
        insets[match edge {
            Edge::Left => 0,
            Edge::Top => 1,
            Edge::Right => 2,
            Edge::Bottom => 3,
        }] = thick;
        let inner = Rect {
            x: outer.x + insets[0],
            y: outer.y + insets[1],
            width: outer.width - insets[0] - insets[2],
            height: outer.height - insets[1] - insets[3],
        };
        if inner.width < 4 || inner.height < 4 {
            return Err("frame insets consume the monitor opening");
        }
        let radius = px(radius).clamp(0, inner.width.min(inner.height) / 2);
        // <= 0.25 pixel chord error before integer rounding. At least 8 samples per arc.
        let segments = ((radius as f64).sqrt() * 2.0).ceil().max(8.0) as usize;
        let mut hole = Vec::with_capacity(4 * (segments + 1));
        for (cx, cy, angle) in [
            (inner.right() - radius, inner.y + radius, -90.0_f64),
            (inner.right() - radius, inner.bottom() - radius, 0.0),
            (inner.x + radius, inner.bottom() - radius, 90.0),
            (inner.x + radius, inner.y + radius, 180.0),
        ] {
            for i in 0..=segments {
                let radians = (angle + i as f64 * 90.0 / segments as f64).to_radians();
                let point = Point {
                    x: cx + (radius as f64 * radians.cos()).round() as i32,
                    y: cy + (radius as f64 * radians.sin()).round() as i32,
                };
                if hole.last() != Some(&point) {
                    hole.push(point);
                }
            }
        }
        let top_end = inner.y + radius;
        let bottom_begin = inner.bottom() - radius;
        let strips = [
            Rect {
                x: outer.x,
                y: outer.y,
                width: outer.width,
                height: top_end - outer.y,
            },
            Rect {
                x: outer.x,
                y: bottom_begin,
                width: outer.width,
                height: outer.bottom() - bottom_begin,
            },
            Rect {
                x: outer.x,
                y: top_end,
                width: insets[0],
                height: bottom_begin - top_end,
            },
            Rect {
                x: inner.right(),
                y: top_end,
                width: insets[2],
                height: bottom_begin - top_end,
            },
        ];
        Ok(Self {
            outer,
            inner,
            radius,
            hole,
            strips,
        })
    }

    pub fn buffer_bytes(&self) -> u64 {
        self.strips
            .iter()
            .map(|r| r.width as u64 * r.height as u64 * 4 * 2)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_dpi_changes_pixel_thickness_without_changing_dips() {
        for (dpi, expected) in [(96, 32), (144, 48), (192, 64)] {
            let f = FrameGeometry::new(
                Rect {
                    x: 0,
                    y: 0,
                    width: 3840,
                    height: 2160,
                },
                dpi,
                Edge::Top,
                8.0,
                32.0,
                24.0,
            )
            .unwrap();
            assert_eq!(f.inner.y, expected);
            assert_eq!(f.inner.x, (8 * dpi / 96) as i32);
            assert!(f.hole.iter().all(|p| p.x >= f.inner.x
                && p.x <= f.inner.right()
                && p.y >= f.inner.y
                && p.y <= f.inner.bottom()));
        }
    }

    #[test]
    fn all_edges_and_offset_bounds_use_small_disjoint_strips() {
        let outer = Rect {
            x: 10,
            y: 0,
            width: 1910,
            height: 1040,
        };
        for edge in [Edge::Top, Edge::Left, Edge::Bottom, Edge::Right] {
            let f = FrameGeometry::new(outer, 144, edge, 8.0, 32.0, 24.0).unwrap();
            assert!(f.buffer_bytes() < (outer.width as u64 * outer.height as u64 * 8) / 4);
            for (i, a) in f.strips.iter().enumerate() {
                assert!(
                    a.x >= outer.x
                        && a.y >= outer.y
                        && a.right() <= outer.right()
                        && a.bottom() <= outer.bottom()
                );
                for b in &f.strips[i + 1..] {
                    assert!(
                        a.right() <= b.x
                            || b.right() <= a.x
                            || a.bottom() <= b.y
                            || b.bottom() <= a.y
                    );
                }
            }
        }
    }

    #[test]
    fn invalid_insets_fail_instead_of_covering_the_desktop() {
        assert!(
            FrameGeometry::new(
                Rect {
                    x: 0,
                    y: 0,
                    width: 32,
                    height: 32
                },
                192,
                Edge::Top,
                20.0,
                40.0,
                24.0
            )
            .is_err()
        );
    }
}
