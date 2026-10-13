//! One monitor-local distance field; bounded contours feed both D2D and Win32 regions.
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Right,
    Bottom,
    Left,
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
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gap {
    pub center_pct: f64,
    pub width_pct: f64,
}
#[derive(Clone, Debug)]
pub struct BorderSpec {
    pub thickness: f64,
    pub inner_corner_radius: f64,
    pub end_fillet: f64,
    pub border_box_corner_radius: f64,
    pub gaps: Vec<Gap>,
    /// Schema1's bar is a geometric edge extension only, not a placeholder UI section.
    pub legacy_bar: Option<(Edge, f64)>,
}
impl Default for BorderSpec {
    fn default() -> Self {
        Self {
            thickness: 26.,
            inner_corner_radius: 28.,
            end_fillet: 20.,
            border_box_corner_radius: 14.,
            gaps: Vec::new(),
            legacy_bar: None,
        }
    }
}
#[derive(Debug)]
pub struct BorderField {
    pub width: f64,
    pub height: f64,
    spec: BorderSpec,
    intervals: Vec<(f64, f64)>,
    boxes: Vec<[f64; 4]>,
    legacy_box: Option<[f64; 4]>,
}
pub fn smooth_min(a: f64, b: f64, k: f64) -> f64 {
    if k <= 0. {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.) / k;
    a.min(b) - h * h * k / 4.
}
fn rounded_box(x: f64, y: f64, b: [f64; 4], r: f64) -> f64 {
    let qx = (x - b[0]).abs() - b[2] + r;
    let qy = (y - b[1]).abs() - b[3] + r;
    qx.max(0.).hypot(qy.max(0.)) + qx.max(qy).min(0.) - r
}
impl BorderField {
    pub fn new(width: f64, height: f64, spec: BorderSpec) -> Result<Self, &'static str> {
        if !width.is_finite()
            || !height.is_finite()
            || !(16. ..=32768.).contains(&width)
            || !(16. ..=32768.).contains(&height)
        {
            return Err("invalid monitor DIP extent");
        }
        if !spec.thickness.is_finite()
            || !(1. ..=256.).contains(&spec.thickness)
            || (spec.thickness <= 1. && spec.legacy_bar.is_none())
            || spec.thickness * 2. >= width.min(height)
        {
            return Err("invalid border thickness/opening");
        }
        for v in [
            spec.inner_corner_radius,
            spec.end_fillet,
            spec.border_box_corner_radius,
        ] {
            if !v.is_finite() || !(0. ..=512.).contains(&v) {
                return Err("invalid radius/fillet");
            }
        }
        if spec.border_box_corner_radius > (spec.thickness + 60.) / 2. {
            return Err("border box radius exceeds nominal depth half-extent");
        }
        if spec.gaps.len() > 64 {
            return Err("too many gaps");
        }
        let p = 2. * (width + height);
        let mut cuts = Vec::new();
        for g in &spec.gaps {
            if !g.center_pct.is_finite()
                || !g.width_pct.is_finite()
                || !(0. ..=100.).contains(&g.center_pct)
                || !(0. ..=100.).contains(&g.width_pct)
            {
                return Err("invalid gap percentage");
            }
            if g.width_pct == 0. {
                continue;
            }
            if g.width_pct == 100. {
                cuts.clear();
                cuts.push((0., p));
                break;
            }
            let c = (g.center_pct % 100.) * p / 100.;
            let a = c - g.width_pct * p / 200.;
            let b = c + g.width_pct * p / 200.;
            if a < 0. {
                cuts.push((a + p, p));
                cuts.push((0., b))
            } else if b > p {
                cuts.push((a, p));
                cuts.push((0., b - p))
            } else {
                cuts.push((a, b))
            }
        }
        // Validate later gaps even after a full-perimeter cut.
        for g in &spec.gaps {
            if !g.center_pct.is_finite()
                || !g.width_pct.is_finite()
                || !(0. ..=100.).contains(&g.center_pct)
                || !(0. ..=100.).contains(&g.width_pct)
            {
                return Err("invalid gap percentage");
            }
        }
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut intervals = Vec::new();
        let mut cursor = 0.;
        for (a, b) in cuts {
            if a > cursor {
                intervals.push((cursor, a))
            }
            cursor = cursor.max(b);
        }
        if cursor < p {
            intervals.push((cursor, p))
        }
        let ends = [0., width, width + height, 2. * width + height, p];
        let mut boxes = Vec::new();
        // Same canonical piece order as original pieces: interval, wrap-copy, edge.
        for &(lo, hi) in &intervals {
            for shift in [-p, 0., p] {
                for e in 0..4 {
                    let a = (lo + shift).max(ends[e]);
                    let b = (hi + shift).min(ends[e + 1]);
                    if b <= a {
                        continue;
                    }
                    let to_u = |q: f64| match e {
                        0 => q,
                        1 => q - width,
                        2 => width - (q - width - height),
                        _ => height - (q - 2. * width - height),
                    };
                    let u0 = to_u(a);
                    let u1 = to_u(b);
                    let (l, h) = (u0.min(u1), u0.max(u1));
                    let t = spec.thickness;
                    let rect = match e {
                        0 => [l, -60., h, t],
                        1 => [width - t, l, width + 60., h],
                        2 => [l, height - t, h, height + 60.],
                        _ => [-60., l, t, h],
                    };
                    boxes.push([
                        (rect[0] + rect[2]) / 2.,
                        (rect[1] + rect[3]) / 2.,
                        (rect[2] - rect[0]) / 2.,
                        (rect[3] - rect[1]) / 2.,
                    ]);
                }
            }
        }
        let mut legacy_box = None;
        if let Some((edge, depth)) = spec.legacy_bar {
            let inward = match edge {
                Edge::Top | Edge::Bottom => height,
                _ => width,
            };
            if !depth.is_finite() || depth < spec.thickness || depth >= inward - spec.thickness {
                return Err("invalid legacy bar depth");
            }
            let rect = match edge {
                Edge::Top => [0., -40., width, depth],
                Edge::Right => [width - depth, 0., width + 40., height],
                Edge::Bottom => [0., height - depth, width, height + 40.],
                Edge::Left => [-40., 0., depth, height],
            };
            // Approved migration: static attached section field, no B3 content/drag state.
            legacy_box = Some([
                (rect[0] + rect[2]) / 2.,
                (rect[1] + rect[3]) / 2.,
                (rect[2] - rect[0]) / 2.,
                (rect[3] - rect[1]) / 2.,
            ]);
        }
        Ok(Self {
            width,
            height,
            spec,
            intervals,
            boxes,
            legacy_box,
        })
    }
    pub fn intervals(&self) -> &[(f64, f64)] {
        &self.intervals
    }
    pub fn fillet_cap(&self) -> f64 {
        self.spec.end_fillet.min(self.spec.thickness - 1.).max(0.)
    }
    /// Raw reference field (not monitor clipping). Distant reference window has no effect.
    pub fn sample(&self, x: f64, y: f64) -> f64 {
        let mut db = 1e9;
        for &b in &self.boxes {
            db = smooth_min(
                db,
                rounded_box(x, y, b, self.spec.border_box_corner_radius),
                self.spec.inner_corner_radius,
            )
        }
        let screen = x.min(y).min(self.width - x).min(self.height - y);
        let union = self
            .legacy_box
            .map(|b| smooth_min(db, rounded_box(x, y, b, 20.), 40.))
            .unwrap_or(db);
        smooth_min(db, screen, self.fillet_cap()).min(union)
    }
    fn band_depths(&self) -> [f64; 4] {
        let base = self.spec.thickness
            + self.spec.inner_corner_radius / 4.
            + self.spec.border_box_corner_radius
            + 3.;
        let mut depths = [base; 4]; // clockwise: top,right,bottom,left
        if let Some((edge, depth)) = self.spec.legacy_bar {
            let index = match edge {
                Edge::Top => 0,
                Edge::Right => 1,
                Edge::Bottom => 2,
                Edge::Left => 3,
            };
            depths[index] =
                depths[index].max(depth + self.spec.inner_corner_radius / 4. + 20. + 40. / 4. + 3.);
        }
        depths
    }
}
#[derive(Debug)]
pub struct FrameGeometry {
    pub outer: Rect,
    pub strips: Vec<Rect>,
    /// Closed boundary loops in physical pixels, including strip clips/holes.
    pub polygons: Vec<Vec<Point>>,
    pub contour_micros: u128,
    pub vertex_count: usize,
}
impl FrameGeometry {
    pub fn from_field(outer: Rect, dpi: u32, field: &BorderField) -> Result<Self, &'static str> {
        if outer.x.checked_add(outer.width).is_none() || outer.y.checked_add(outer.height).is_none()
        {
            return Err("physical rectangle overflow");
        }
        if dpi == 0
            || outer.width < 16
            || outer.height < 16
            || outer.width > 32768
            || outer.height > 32768
        {
            return Err("invalid physical extent/DPI");
        }
        let scale = dpi as f64 / 96.;
        if (field.width * scale - outer.width as f64).abs() > 0.01
            || (field.height * scale - outer.height as f64).abs() > 0.01
        {
            return Err("field extent differs from physical monitor");
        }
        let d = field.band_depths().map(|v| (v * scale).ceil() as i32);
        if d[0] + d[2] >= outer.height || d[1] + d[3] >= outer.width {
            return Err("bounded border bands consume opening");
        }
        let strips = vec![
            Rect {
                x: outer.x,
                y: outer.y,
                width: outer.width,
                height: d[0],
            },
            Rect {
                x: outer.x,
                y: outer.bottom() - d[2],
                width: outer.width,
                height: d[2],
            },
            Rect {
                x: outer.x,
                y: outer.y + d[0],
                width: d[3],
                height: outer.height - d[0] - d[2],
            },
            Rect {
                x: outer.right() - d[1],
                y: outer.y + d[0],
                width: d[1],
                height: outer.height - d[0] - d[2],
            },
        ];
        let bytes: u64 = strips
            .iter()
            .map(|r| r.width as u64 * r.height as u64 * 8)
            .sum();
        if bytes > 64 * 1024 * 1024 {
            return Err("chain buffer budget exceeded");
        }
        let start = std::time::Instant::now();
        let mut polygons = Vec::new();
        let mut vertex_count = 0;
        for band in &strips {
            let loops = contours(*band, |x, y| {
                let raw = field.sample((x - outer.x as f64) / scale, (y - outer.y as f64) / scale)
                    * scale;
                let outside = (-x + band.x as f64)
                    .max(-y + band.y as f64)
                    .max(x - band.right() as f64)
                    .max(y - band.bottom() as f64);
                (raw.max(outside), raw < 0. && outside <= 0.)
            })?;
            for mut p in loops {
                // Clip numerical bisection overshoot back to the exact bounded surface.
                for point in &mut p {
                    point.x = point.x.clamp(band.x as f64, band.right() as f64);
                    point.y = point.y.clamp(band.y as f64, band.bottom() as f64);
                }
                vertex_count += p.len();
                if vertex_count > 262144 {
                    return Err("contour vertex budget exceeded");
                }
                polygons.push(p)
            }
        }
        Ok(Self {
            outer,
            strips,
            polygons,
            contour_micros: start.elapsed().as_micros(),
            vertex_count,
        })
    }
    pub fn buffer_bytes(&self) -> u64 {
        self.strips
            .iter()
            .map(|r| r.width as u64 * r.height as u64 * 8)
            .sum()
    }
    pub fn contains(&self, x: f64, y: f64) -> bool {
        let mut inside = false;
        for poly in &self.polygons {
            let mut j = poly.len() - 1;
            for i in 0..poly.len() {
                let (a, b) = (poly[i], poly[j]);
                if (a.y > y) != (b.y > y) && x < (b.x - a.x) * (y - a.y) / (b.y - a.y) + a.x {
                    inside = !inside
                }
                j = i;
            }
        }
        inside
    }
}
type Key = (i64, i64);
fn key(p: Point) -> Key {
    ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64)
}
fn contours(b: Rect, f: impl Fn(f64, f64) -> (f64, bool)) -> Result<Vec<Vec<Point>>, &'static str> {
    const STEP: f64 = 1.;
    let nx = b.width as usize + 2;
    let ny = b.height as usize + 2;
    if nx.checked_mul(ny).is_none_or(|n| n > 4_000_000) {
        return Err("contour sample budget exceeded");
    }
    let ox = b.x as f64 - 1.;
    let oy = b.y as f64 - 1.;
    let mut prev: Vec<(f64, bool)> = (0..=nx).map(|i| f(ox + i as f64 * STEP, oy)).collect();
    let mut adjacency: HashMap<Key, Vec<Key>> = HashMap::new();
    let mut points: HashMap<Key, Point> = HashMap::new();
    let mut segments = HashSet::new();
    for j in 0..ny {
        let next: Vec<(f64, bool)> = (0..=nx)
            .map(|i| f(ox + i as f64 * STEP, oy + j as f64 * STEP + STEP))
            .collect();
        for i in 0..nx {
            let x = ox + i as f64 * STEP;
            let y = oy + j as f64 * STEP;
            let ps = [
                Point { x, y },
                Point { x: x + STEP, y },
                Point {
                    x: x + STEP,
                    y: y + STEP,
                },
                Point { x, y: y + STEP },
            ];
            let vs = [prev[i], prev[i + 1], next[i + 1], next[i]];
            if vs.iter().any(|v| !v.0.is_finite()) {
                return Err("nonfinite field");
            }
            let mut hits = Vec::new();
            for e in 0..4 {
                let n = (e + 1) % 4;
                if vs[e].1 == vs[n].1 {
                    continue;
                }
                let mut a = ps[e];
                let mut c = ps[n];
                let sign = vs[e].1;
                // Bisection of the actual field, not a linear-distance approximation.
                for _ in 0..18 {
                    let m = Point {
                        x: (a.x + c.x) / 2.,
                        y: (a.y + c.y) / 2.,
                    };
                    if f(m.x, m.y).1 == sign { a = m } else { c = m }
                }
                hits.push(Point {
                    x: (a.x + c.x) / 2.,
                    y: (a.y + c.y) / 2.,
                });
            }
            let pairs: Vec<(usize, usize)> = match hits.len() {
                0 => Vec::new(),
                2 => vec![(0, 1)],
                4 => {
                    let center = f(x + STEP / 2., y + STEP / 2.).1;
                    if center == vs[0].1 {
                        vec![(0, 1), (2, 3)]
                    } else {
                        vec![(0, 3), (1, 2)]
                    }
                }
                _ => return Err("invalid marching-square topology"),
            };
            for (a, c) in pairs {
                let (pa, pc) = (hits[a], hits[c]);
                let (ka, kc) = (key(pa), key(pc));
                if ka == kc {
                    continue;
                }
                let pair = if ka < kc { (ka, kc) } else { (kc, ka) };
                if !segments.insert(pair) {
                    continue;
                }
                points.insert(ka, pa);
                points.insert(kc, pc);
                if points.len() > 262144 {
                    return Err("contour vertex budget exceeded during extraction");
                }
                adjacency.entry(ka).or_default().push(kc);
                adjacency.entry(kc).or_default().push(ka);
            }
        }
        prev = next;
    }
    if adjacency.values().any(|v| v.len() != 2) {
        return Err("unclosed/branching contour");
    }
    let mut visited = HashSet::new();
    let mut output = Vec::new();
    let mut starts: Vec<Key> = adjacency.keys().copied().collect();
    starts.sort();
    for start in starts {
        if visited.contains(&start) {
            continue;
        }
        let mut ring = Vec::new();
        let mut current = start;
        let mut previous = None;
        loop {
            if !visited.insert(current) {
                if current == start {
                    break;
                } else {
                    return Err("self-touching contour");
                }
            }
            ring.push(points[&current]);
            let edges = &adjacency[&current];
            let next = if Some(edges[0]) != previous {
                edges[0]
            } else {
                edges[1]
            };
            previous = Some(current);
            current = next;
            if ring.len() > 262144 {
                return Err("contour loop budget exceeded");
            }
        }
        if ring.len() >= 3 {
            output.push(ring)
        }
    }
    Ok(output)
}
