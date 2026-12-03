//! Deterministic, bounded wallpaper quantization and semantic UI colors.
pub const ROLES: [&str; 10] = [
    "main",
    "main_2",
    "accent",
    "accent_2",
    "secondary",
    "secondary_2",
    "surface",
    "surface_2",
    "detail",
    "detail_2",
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub colors: [[u8; 3]; 10],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub border: [f32; 4],
    pub hover: [f32; 4],
    pub text: [f32; 4],
    pub themed: bool,
}
impl Default for Theme {
    fn default() -> Self {
        Self {
            border: [0.03137, 0.03137, 0.03137, 1.],
            hover: [0.4, 0.4, 0.4, 1.],
            text: [0.9, 0.9, 0.9, 1.],
            themed: false,
        }
    }
}
fn luminance(rgb: [u8; 3]) -> f32 {
    let linear = rgb.map(|v| {
        let c = v as f32 / 255.;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    linear[0] * 0.2126 + linear[1] * 0.7152 + linear[2] * 0.0722
}
fn distance(a: [u8; 3], b: [u8; 3]) -> u32 {
    a.into_iter()
        .zip(b)
        .map(|(x, y)| {
            let d = x as i32 - y as i32;
            (d * d) as u32
        })
        .sum()
}
impl Palette {
    pub fn named(self) -> [(&'static str, [u8; 3]); 10] {
        let mut colors = self.colors;
        colors[2] = *colors
            .iter()
            .max_by_key(|c| {
                let high = *c.iter().max().unwrap() as i32;
                let low = *c.iter().min().unwrap() as i32;
                (high - low) * 2 + high
            })
            .unwrap();
        std::array::from_fn(|i| (ROLES[i], colors[i]))
    }
    pub fn extract(bgra: &[u8]) -> Option<Self> {
        let mut bins = vec![(0u32, [0u64; 3]); 32768];
        for p in bgra.chunks_exact(4).filter(|p| p[3] >= 128) {
            let rgb = [p[2], p[1], p[0]];
            let k = ((rgb[0] as usize >> 3) << 10)
                | ((rgb[1] as usize >> 3) << 5)
                | (rgb[2] as usize >> 3);
            bins[k].0 += 1;
            for (s, v) in bins[k].1.iter_mut().zip(rgb) {
                *s += v as u64
            }
        }
        let mut samples: Vec<_> = bins
            .into_iter()
            .filter(|b| b.0 > 0)
            .map(|(n, s)| (n, s.map(|v| (v / n as u64) as u8)))
            .collect();
        samples.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        let first = samples.first()?.1;
        let mut centers = [first; 10];
        for i in 1..10 {
            centers[i] = samples
                .iter()
                .max_by_key(|(n, rgb)| {
                    centers[..i]
                        .iter()
                        .map(|c| distance(*rgb, *c))
                        .min()
                        .unwrap() as u64
                        * (*n as u64).isqrt()
                })
                .unwrap()
                .1;
        }
        let mut populations = [0u64; 10];
        for _ in 0..8 {
            let mut sums = [[0u64; 3]; 10];
            populations = [0; 10];
            for (n, rgb) in &samples {
                let k = (0..10).min_by_key(|i| distance(*rgb, centers[*i])).unwrap();
                populations[k] += *n as u64;
                for (j, v) in rgb.iter().enumerate() {
                    sums[k][j] += *v as u64 * (*n as u64);
                }
            }
            for i in 0..10 {
                if populations[i] > 0 {
                    centers[i] = sums[i].map(|v| (v / populations[i]) as u8)
                }
            }
        }
        let mut order: Vec<_> = (0..10).collect();
        order.sort_by_key(|i| std::cmp::Reverse(populations[*i]));
        Some(Self {
            colors: std::array::from_fn(|i| centers[order[i]]),
        })
    }
    pub fn theme(self) -> Theme {
        let mut dark = self.colors;
        dark.sort_by(|a, b| luminance(*a).total_cmp(&luminance(*b)));
        let base = dark[0].map(|v| v as f32 / 255.);
        let border = [base[0], base[1], base[2], 1.];
        // Use a dark palette member for controls, lifting it only enough for
        // hover visibility. Bright skin/cloud accents must not color the frame.
        let control = dark[2].map(|v| v as f32 / 255.);
        let hover = [
            (control[0] * 0.92 + 0.08).max(base[0]),
            (control[1] * 0.92 + 0.08).max(base[1]),
            (control[2] * 0.92 + 0.08).max(base[2]),
            1.,
        ];
        Theme {
            border,
            hover,
            text: if luminance(dark[0]) > 0.3 {
                [0.06, 0.07, 0.08, 1.]
            } else {
                [0.94, 0.96, 0.97, 1.]
            },
            themed: true,
        }
    }
}
impl Theme {
    pub fn shade(self, v: f32) -> [f32; 4] {
        if !self.themed {
            return [v, v, v, 1.];
        };
        if v >= 0.8 {
            return self.text;
        };
        let t = (v * 1.4).clamp(0., 0.6);
        [
            self.border[0] * (1. - t) + self.hover[0] * t,
            self.border[1] * (1. - t) + self.hover[1] * t,
            self.border[2] * (1. - t) + self.hover[2] * t,
            1.,
        ]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bright_dominant_skin_and_sky_do_not_choose_the_frame_color() {
        for bright in [[225, 170, 170], [140, 220, 250]] {
            let p = Palette {
                colors: [
                    bright,
                    [12, 35, 30],
                    [20, 65, 50],
                    [40, 90, 80],
                    [60, 120, 100],
                    [180, 210, 200],
                    [255, 255, 255],
                    [100, 170, 180],
                    [90, 110, 120],
                    [5, 18, 16],
                ],
            };
            let theme = p.theme();
            assert_eq!(theme.border, [5. / 255., 18. / 255., 16. / 255., 1.]);
            for v in [0.075, 0.15, 0.22, 0.4] {
                let color = theme.shade(v);
                for (channel, base) in color[..3].iter().zip(&theme.border[..3]) {
                    assert!(channel >= base);
                }
            }
            assert!(theme.hover[..3].iter().all(|v| *v < 0.4));
        }
    }
    #[test]
    fn dominant_colors_are_repeatable_and_transparency_is_ignored() {
        let mut pixels = vec![20, 90, 180, 255].repeat(80);
        pixels.extend(vec![210, 70, 10, 255].repeat(20));
        pixels.extend(vec![255, 0, 255, 0].repeat(500));
        let p = Palette::extract(&pixels).unwrap();
        assert_eq!(p.colors[0], [180, 90, 20]);
        assert_eq!(p, Palette::extract(&pixels).unwrap());
        assert!(p.colors.contains(&[10, 70, 210]));
        assert_eq!(ROLES.len(), 10);
        let darkest = *p
            .colors
            .iter()
            .min_by(|a, b| luminance(**a).total_cmp(&luminance(**b)))
            .unwrap();
        assert_eq!(&p.theme().border[..3], &darkest.map(|v| v as f32 / 255.));
    }
    #[test]
    fn empty_and_single_color_are_safe() {
        assert!(Palette::extract(&[]).is_none());
        assert_eq!(
            Palette::extract(&[0, 0, 0, 255]).unwrap().colors,
            [[0, 0, 0]; 10]
        );
    }
}
/// Paint-only wallpaper transition. Duration is in seconds; no idle timer.
pub const WIPE_SECONDS: f64 = 0.9;
/// Fraction of the half-perimeter occupied by the soft transition front.
pub const WIPE_FEATHER: f32 = 0.18;

pub fn wipe_blend(distance: f32, progress: f32) -> f32 {
    if progress <= 0. {
        return 0.;
    }
    if progress >= 1. {
        return 1.;
    }
    let front = progress * (1. + WIPE_FEATHER) - WIPE_FEATHER / 2.;
    let t = ((front + WIPE_FEATHER / 2. - distance) / WIPE_FEATHER).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Clone, Copy, Debug)]
pub struct Transition {
    pub current: Theme,
    pub from: Theme,
    pub progress: f32,
    pending: Option<Theme>,
}
impl Default for Transition {
    fn default() -> Self {
        Self {
            current: Theme::default(),
            from: Theme::default(),
            progress: 1.,
            pending: None,
        }
    }
}
impl Transition {
    pub fn target(&mut self, theme: Theme) {
        if self.active() {
            self.pending = Some(theme);
            return;
        }
        if self.current == theme {
            return;
        }
        self.from = self.current;
        self.current = theme;
        self.progress = if self.from.themed { 0. } else { 1. };
    }
    pub fn active(&self) -> bool {
        self.progress < 1.
    }
    pub fn advance(&mut self, dt: f64) {
        self.progress = (self.progress + (dt.max(0.) / WIPE_SECONDS) as f32).min(1.);
        if !self.active() {
            if let Some(theme) = self.pending.take() {
                self.target(theme);
            }
        }
    }
}

/// Polygon swept by two fronts traveling from bottom-center to top-center.
/// Coordinates are normalized, so all DPIs and monitor aspect ratios agree.
pub fn wipe_polygon(width: f32, height: f32, progress: f32) -> Vec<[f32; 2]> {
    let distance = progress.clamp(0., 1.) * (width + height);
    let mut right = vec![[width / 2., height]];
    if distance < width / 2. {
        right.push([width / 2. + distance, height]);
    } else {
        right.push([width, height]);
        if distance < width / 2. + height {
            right.push([width, height - (distance - width / 2.)]);
        } else {
            right.push([width, 0.]);
            right.push([width - (distance - width / 2. - height), 0.]);
        }
    }
    let mut polygon = vec![[width / 2., height / 2.]];
    polygon.extend(right.iter().rev().copied());
    polygon.extend(right.iter().skip(1).map(|p| [width - p[0], p[1]]));
    polygon
}

#[cfg(test)]
mod transition_tests {
    use super::*;
    #[test]
    fn feather_blends_continuously_with_exact_endpoints() {
        for distance in [0., 0.25, 0.5, 0.75, 1.] {
            assert_eq!(wipe_blend(distance, 0.), 0.);
            assert_eq!(wipe_blend(distance, 1.), 1.);
            let mut previous = 0.;
            for step in 0..=1000 {
                let value = wipe_blend(distance, step as f32 / 1000.);
                assert!(value >= previous && value - previous < 0.011);
                previous = value;
            }
        }
        assert!((wipe_blend(0.5, 0.5) - 0.5).abs() < 1e-5);
    }
    #[test]
    fn finite_transition_queues_latest_and_settles() {
        let a = Theme {
            themed: true,
            ..Theme::default()
        };
        let b = Theme {
            border: [0.2; 4],
            ..a
        };
        let c = Theme {
            border: [0.3; 4],
            ..a
        };
        let mut t = Transition::default();
        t.target(a);
        assert!(!t.active());
        t.target(b);
        t.advance(0.3);
        let before = t.progress;
        t.target(c);
        assert_eq!(t.progress, before);
        assert_eq!(t.current, b);
        t.advance(1.);
        assert_eq!(t.from, b);
        assert_eq!(t.current, c);
        t.advance(1.);
        assert!(!t.active());
        assert_eq!(t.progress, 1.);
    }
    #[test]
    fn fronts_start_at_bottom_and_meet_at_top_symmetrically() {
        for (w, h) in [(640., 480.), (1920., 1080.), (3840., 2160.)] {
            let start = wipe_polygon(w, h, 0.);
            assert!(start.iter().skip(1).all(|p| *p == [w / 2., h]));
            let end = wipe_polygon(w, h, 1.);
            assert_eq!(end[1], [w / 2., 0.]);
            assert_eq!(*end.last().unwrap(), [w / 2., 0.]);
            let mid = wipe_polygon(w, h, 0.5);
            assert_eq!(mid[1][1], mid.last().unwrap()[1]);
            assert_eq!(mid[1][0] + mid.last().unwrap()[0], w);
        }
    }
}
