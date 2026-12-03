//! Shared wallpaper/UI reveal geometry. Pixel coordinates; no desktop access.
/// The old wallpaper is darkened by this fraction while a switch runs
/// (WALLPAPER_SWITCHING.md, 2026-12-02).
pub const DIM: f32 = 0.25;
/// Seconds for the darkening to fade in once the cover appears.
pub const DIM_SECONDS: f32 = 0.15;
/// How long the shape takes to cover the screen (owner: faster, 2026-12-02;
/// was 900 ms).
pub const DURATION_MS: u32 = 600;
/// Darkening `seconds` after the cover appeared: 0 → DIM, smoothly.
pub fn dim(seconds: f32) -> f32 {
    let t = (seconds / DIM_SECONDS).clamp(0., 1.);
    if t.is_nan() {
        return 0.;
    }
    DIM * t * t * (3. - 2. * t)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub sides: u32,
    pub rotation: f32,
}
impl Shape {
    pub fn from_seed(seed: u64) -> Self {
        let mixed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        Self {
            // Owner, 2026-12-02: triangle, square or pentagon.
            sides: 3 + ((mixed >> 32) % 3) as u32,
            rotation: (mixed as u32 as f32 / u32::MAX as f32) * std::f32::consts::TAU,
        }
    }
    pub fn valid(self) -> bool {
        (3..=6).contains(&self.sides) && self.rotation.is_finite()
    }
    pub fn frame(self, width: f32, height: f32, progress: f32) -> Mask {
        let p = progress.clamp(0., 1.);
        let eased = p * p * (3. - 2. * p);
        let radius = width.hypot(height) * 0.5 / (std::f32::consts::PI / self.sides as f32).cos()
            * 1.04
            * eased;
        let mut vertices = [[0.; 2]; 6];
        for i in 0..self.sides as usize {
            let angle = self.rotation + std::f32::consts::TAU * i as f32 / self.sides as f32;
            vertices[i] = [angle.cos() * radius, angle.sin() * radius];
        }
        let mut planes = [[0.; 3]; 6];
        for i in 0..self.sides as usize {
            let a = vertices[i];
            let b = vertices[(i + 1) % self.sides as usize];
            let edge = [b[0] - a[0], b[1] - a[1]];
            let length = edge[0].hypot(edge[1]).max(1e-12);
            let n = [edge[1] / length, -edge[0] / length];
            planes[i] = [n[0], n[1], -(n[0] * a[0] + n[1] * a[1])];
        }
        Mask {
            shape: self,
            vertices,
            planes,
            center: [width / 2., height / 2.],
            radius,
            progress: p,
            feather: width.min(height) * 0.012,
        }
    }
}
pub struct Mask {
    shape: Shape,
    vertices: [[f32; 2]; 6],
    planes: [[f32; 3]; 6],
    center: [f32; 2],
    radius: f32,
    progress: f32,
    feather: f32,
}
impl Mask {
    /// Conservative row spans: outside `outer` is old; inside `inner` is new.
    /// Only the remaining narrow edge needs the full rounded-polygon distance.
    pub fn row_spans(
        &self,
        y: f32,
        width: usize,
    ) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
        let span = |offset: f32| -> Option<(f32, f32)> {
            let mut low = f32::NEG_INFINITY;
            let mut high = f32::INFINITY;
            for n in &self.planes[..self.shape.sides as usize] {
                let rhs = offset - n[1] * (y - self.center[1]) - n[2];
                if n[0].abs() < 1e-7 {
                    if rhs < 0. {
                        return None;
                    }
                } else if n[0] > 0. {
                    high = high.min(rhs / n[0] + self.center[0]);
                } else {
                    low = low.max(rhs / n[0] + self.center[0]);
                }
            }
            (low <= high).then_some((low, high))
        };
        let rounding = self.radius * 0.12;
        let half = self.feather.max(1.) * 0.5;
        let clamp = |x: f32| x.clamp(0., width as f32) as usize;
        let outer = span(rounding + half)
            .map(|(a, b)| clamp((a - 0.5).floor() - 1.)..clamp((b - 0.5).ceil() + 2.))
            .unwrap_or(0..0);
        let inner = span((rounding - half).min(0.))
            .map(|(a, b)| clamp((a - 0.5).ceil() + 1.)..clamp((b - 0.5).floor()))
            .unwrap_or(outer.start..outer.start);
        let inner = inner.start.max(outer.start).min(outer.end)
            ..inner
                .end
                .min(outer.end)
                .max(inner.start.max(outer.start).min(outer.end));
        (outer, inner)
    }
    pub fn coverage(&self, x: f32, y: f32) -> f32 {
        if self.progress <= 0. {
            return 0.;
        }
        if self.progress >= 1. {
            return 1.;
        }
        let p = [x - self.center[0], y - self.center[1]];
        let rounding = self.radius * 0.12;
        let feather = self.feather.max(1.);
        let mut plane_distance = f32::NEG_INFINITY;
        for plane in &self.planes[..self.shape.sides as usize] {
            let distance = plane[0] * p[0] + plane[1] * p[1] + plane[2];
            if distance > rounding + feather * 0.5 {
                return 0.;
            }
            plane_distance = plane_distance.max(distance);
        }
        if plane_distance <= 0. {
            let t = (0.5 - (plane_distance - rounding) / feather).clamp(0., 1.);
            return t * t * (3. - 2. * t);
        }
        let mut inside = true;
        let mut nearest = f32::MAX;
        for i in 0..self.shape.sides as usize {
            let a = self.vertices[i];
            let b = self.vertices[(i + 1) % self.shape.sides as usize];
            let e = [b[0] - a[0], b[1] - a[1]];
            let v = [p[0] - a[0], p[1] - a[1]];
            if e[0] * v[1] - e[1] * v[0] < 0. {
                inside = false;
            }
            let t = ((v[0] * e[0] + v[1] * e[1]) / (e[0] * e[0] + e[1] * e[1]).max(1e-12))
                .clamp(0., 1.);
            nearest = nearest.min((v[0] - e[0] * t).powi(2) + (v[1] - e[1] * t).powi(2));
        }
        let distance = nearest.sqrt() * if inside { -1. } else { 1. } - self.radius * 0.12;
        let t = (0.5 - distance / self.feather.max(1.)).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }
    /// Smooth rounded convex contour at an opacity threshold, for D2D clips.
    pub fn contour(&self, amount: f32) -> Vec<[f32; 2]> {
        let rounding = (self.radius * 0.12 + (0.5 - amount) * self.feather).max(0.);
        let mut points = Vec::new();
        for i in 0..self.shape.sides as usize {
            let a = self.vertices[i];
            let angle =
                self.shape.rotation + std::f32::consts::TAU * i as f32 / self.shape.sides as f32;
            for step in 0..=8 {
                let normal = angle - std::f32::consts::PI / self.shape.sides as f32
                    + 2. * std::f32::consts::PI / self.shape.sides as f32 * step as f32 / 8.;
                points.push([
                    self.center[0] + a[0] + normal.cos() * rounding,
                    self.center[1] + a[1] + normal.sin() * rounding,
                ]);
            }
        }
        points
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn reveal_runs_for_600_ms() {
        assert_eq!(super::DURATION_MS, 600);
    }
    use super::*;
    #[test]
    fn all_shapes_grow_monotonically_and_cover_every_corner() {
        for sides in 3..=5 {
            for rotation in [0., 0.7, 2.] {
                let shape = Shape { sides, rotation };
                for (w, h) in [(640., 480.), (1920., 1080.), (3840., 2160.)] {
                    for (x, y) in [(0., 0.), (w, 0.), (0., h), (w, h), (w / 2., h / 2.)] {
                        assert_eq!(shape.frame(w, h, 0.).coverage(x, y), 0.);
                        assert_eq!(shape.frame(w, h, 1.).coverage(x, y), 1.);
                        let mut last = 0.;
                        for step in 1..100 {
                            let value = shape.frame(w, h, step as f32 / 100.).coverage(x, y);
                            assert!(value + 1e-5 >= last);
                            last = value;
                        }
                        assert_eq!(shape.frame(w, h, 0.99).coverage(x, y), 1.);
                    }
                }
            }
        }
    }
    #[test]
    fn seeds_produce_valid_varied_shapes() {
        let shapes: Vec<_> = (0..16).map(Shape::from_seed).collect();
        assert!(shapes.iter().all(|s| s.valid()));
        assert!(shapes.windows(2).any(|s| s[0].sides != s[1].sides));
    }
    #[test]
    fn seeds_give_only_triangles_squares_and_pentagons() {
        let mut seen = [false; 7];
        for seed in 0..512u64 {
            let sides = Shape::from_seed(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15)).sides;
            assert!((3..=5).contains(&sides), "{sides}");
            seen[sides as usize] = true;
        }
        assert!(seen[3] && seen[4] && seen[5]);
    }
    #[test]
    fn dim_fades_in_to_the_overlay_strength() {
        assert_eq!(dim(0.), 0.);
        assert_eq!(dim(-1.), 0.);
        assert_eq!(dim(DIM_SECONDS), DIM);
        assert_eq!(dim(10.), DIM);
        let mut last = 0.;
        for i in 0..=30 {
            let d = dim(i as f32 * DIM_SECONDS / 30.);
            assert!(d >= last && d <= DIM);
            last = d;
        }
    }
}
