//! One monitor-local distance field; bounded contours feed both D2D and Win32 regions.
pub mod app_categories;
pub mod appearance;
pub mod auto_hide;
pub mod browse;
pub mod calculator;
pub mod capture;
pub mod dashboard;
pub mod desktop_lyrics;
pub mod island;
pub mod music_library;
pub mod media_tab;
pub mod drag;
pub mod hold;
pub mod home_dock;
pub mod notification_list;
pub mod panel_pages;
pub mod performance;
pub mod product;
pub mod runner;
pub mod snake;
pub mod status_window;
pub mod system_panel;
pub mod system_status;
pub mod tools;
pub mod ui_motion;
pub mod usage;
use std::collections::{HashMap, HashSet};

/// Diagnostic-only nested timings. Disabled unless the caller explicitly enables them.
#[derive(Default, Clone, Copy, Debug)]
pub struct ContourProfile {
    pub field_ns: u128,
    pub extraction_ns: u128,
    pub polygon_ns: u128,
    pub calls: u64,
}
thread_local! {static PROFILE:std::cell::RefCell<Option<ContourProfile>>=const {std::cell::RefCell::new(None)};}
static REFERENCE_EXTRACTOR: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
/// Tests only: select the unmodified contour extractor for exact comparison.
#[doc(hidden)]
pub fn use_reference_extractor(on: bool) {
    REFERENCE_EXTRACTOR.store(on, std::sync::atomic::Ordering::SeqCst);
}
pub fn profile_start() {
    PROFILE.with(|p| *p.borrow_mut() = Some(ContourProfile::default()));
}
pub fn profile_finish() -> ContourProfile {
    PROFILE.with(|p| p.borrow_mut().take().unwrap_or_default())
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Right,
    Bottom,
    Left,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
    /// Optional clockwise top/right/bottom/left widths; None preserves uniform geometry.
    pub edge_thickness: Option<[f64; 4]>,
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
            edge_thickness: None,
            inner_corner_radius: 28.,
            end_fillet: 20.,
            border_box_corner_radius: 14.,
            gaps: Vec::new(),
            legacy_bar: None,
        }
    }
}
/// Attached section in monitor-local DIPs; order is configuration order.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub id: String,
    pub edge: Edge,
    pub from: f64,
    pub to: f64,
    pub depth: f64,
    pub corner_radius: f64,
    pub label: String,
}
impl Section {
    pub fn bounds(&self, width: f64, height: f64, outward: f64) -> [f64; 4] {
        let r = match self.edge {
            Edge::Top => [self.from, -outward, self.to, self.depth],
            Edge::Right => [width - self.depth, self.from, width + outward, self.to],
            Edge::Bottom => [self.from, height - self.depth, self.to, height + outward],
            Edge::Left => [-outward, self.from, self.depth, self.to],
        };
        [
            (r[0] + r[2]) / 2.,
            (r[1] + r[3]) / 2.,
            (r[2] - r[0]) / 2.,
            (r[3] - r[1]) / 2.,
        ]
    }
    pub fn push_target(&self, width: f64, height: f64, windows: &[WindowBite], margin: f64) -> f64 {
        windows.iter().fold(self.depth, |target, w| {
            let (a, b, clearance) = match self.edge {
                Edge::Top => (w.x0, w.x1, w.y0 - margin),
                Edge::Bottom => (w.x0, w.x1, height - w.y1 - margin),
                Edge::Right => (w.y0, w.y1, width - w.x1 - margin),
                Edge::Left => (w.y0, w.y1, w.x0 - margin),
            };
            if b + margin < self.from || a - margin > self.to {
                target
            } else {
                target.min(clearance.max(0.))
            }
        })
    }
}
/// Extra active depth a section may take beyond its nominal depth, as a
/// fraction of it, so spring motion can overshoot (SPRING_MOTION.md option B).
pub const OVERSHOOT_ROOM: f64 = 0.10;
/// Transition-only integration. Caller stops requesting frames at exact target.
pub fn ease_depth(current: f64, target: f64, dt: f64, factor: f64) -> f64 {
    if (target - current).abs() <= 0.3 {
        return target;
    }
    current + (target - current) * (1. - (1. - factor).powf(60. * dt.max(0.)))
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowBite {
    pub creation_id: u64,
    pub piece_index: u32,
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct WindowSpec {
    pub margin: f64,
    pub smoothing: f64,
    pub corner_radius: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ShaderSection {
    pub bounds: [f32; 4],
    pub radius: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShaderGuard {
    pub edge: u32,
    pub start: f32,
    pub end: f32,
    pub taper: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ShaderLabel {
    pub detail: bool,
    pub dock_horizontal: Option<bool>,
    pub text: String,
    pub font_size_physical: f32,
    pub bounds_physical: [f32; 4],
    pub section_bounds: [f32; 4],
    pub section_radius: f32,
}
/// Immutable, bounded shader input copied from the production CPU field.
/// Coordinates are monitor-local DIPs except `outer` and label physical bounds.
#[derive(Clone, Debug, PartialEq)]
pub struct ShaderField {
    pub outer: Rect,
    pub dpi: u32,
    pub width: f32,
    pub height: f32,
    pub boxes: Vec<[f32; 4]>,
    pub windows: Vec<[f32; 4]>,
    pub sections: Vec<ShaderSection>,
    pub opaque: Vec<[f32; 4]>,
    pub guards: Vec<ShaderGuard>,
    pub legacy: Option<[f32; 4]>,
    pub border_radius: f32,
    pub inner_blend: f32,
    pub window_radius: f32,
    pub window_smoothing: f32,
    pub section_merge: f32,
    pub fillet_cap: f32,
    pub covered: bool,
    pub labels: Vec<ShaderLabel>,
}
impl Default for WindowSpec {
    fn default() -> Self {
        Self {
            margin: 14.,
            smoothing: 12.,
            corner_radius: 18.,
        }
    }
}
#[derive(Debug, Clone)]
pub struct BorderField {
    pub width: f64,
    pub height: f64,
    spec: BorderSpec,
    intervals: Vec<(f64, f64)>,
    boxes: Vec<[f64; 4]>,
    legacy_box: Option<[f64; 4]>,
    sections: Vec<Section>,
    section_merge: f64,
    section_nominal: Vec<f64>,
    /// Deepest active depth per section: nominal plus `OVERSHOOT_ROOM`,
    /// within the inward bound. Surface strips are sized from it.
    section_reach: Vec<f64>,
    sample_sections: Vec<([f64; 4], f64)>,
    sample_extent: [f64; 2],
    free_sections: Vec<Option<[f64; 4]>>,
    windows: Vec<[f64; 4]>,
    window_spec: WindowSpec,
    covered: bool,
    opaque: Vec<WindowBite>,
    straight_edge_guard: bool,
    guard_spans: [Vec<FilletGuardSpan>; 4],
}
#[derive(Debug, Clone)]
struct FilletGuardSpan {
    start: f64,
    end: f64,
    taper: f64,
}
impl FilletGuardSpan {
    fn weight(&self, u: f64) -> f64 {
        if u <= self.start || u >= self.end {
            return 0.;
        }
        let ease = |t: f64| {
            let t = t.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        ease((u - self.start) / self.taper) * ease((self.end - u) / self.taper)
    }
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
    let ax = qx.max(0.);
    let ay = qy.max(0.);
    // hypot(0,v) is exactly |v|. Keep the original hypot for rounded corners.
    let length = if ax == 0. {
        if ay == 0. { 0. } else { ay }
    } else if ay == 0. {
        ax
    } else {
        ax.hypot(ay)
    };
    length + qx.max(qy).min(0.) - r
}
fn union_box(a: f64, x: f64, y: f64, b: [f64; 4], r: f64, k: f64) -> f64 {
    let qx = (x - b[0]).abs() - b[2] + r;
    let qy = (y - b[1]).abs() - b[3] + r;
    // This lower bound uses the same rounded-box operations. hypot is >= max;
    // if even the bound is outside smooth-min support, its weight is exactly0.
    let lower = qx.max(qy) - r;
    if lower > a && (k <= 0. || lower - a >= k) {
        return a;
    }
    smooth_min(a, rounded_box(x, y, b, r), k)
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
        let widths = spec.edge_thickness.unwrap_or([spec.thickness; 4]);
        if widths
            .iter()
            .any(|t| !t.is_finite() || *t < 1. || *t > 256.)
            || widths[1] + widths[3] >= width
            || widths[0] + widths[2] >= height
        {
            return Err("invalid per-edge thickness/opening");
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
        if spec.border_box_corner_radius
            > (widths.iter().copied().fold(spec.thickness, f64::min) + 60.) / 2.
        {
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
                    let t = widths[e];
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
            sections: Vec::new(),
            section_merge: 40.,
            section_nominal: Vec::new(),
            section_reach: Vec::new(),
            sample_sections: Vec::new(),
            sample_extent: [width, height],
            free_sections: Vec::new(),
            windows: Vec::new(),
            window_spec: WindowSpec::default(),
            covered: false,
            opaque: Vec::new(),
            straight_edge_guard: false,
            guard_spans: std::array::from_fn(|_| Vec::new()),
        })
    }
    pub fn with_sections(
        mut self,
        sections: Vec<Section>,
        merge: f64,
    ) -> Result<Self, &'static str> {
        if sections.len() > 32 || !merge.is_finite() || !(0. ..=512.).contains(&merge) {
            return Err("invalid section count/merge");
        }
        let mut ids = HashSet::new();
        let mut reach = Vec::with_capacity(sections.len());
        for section in &sections {
            let length = match section.edge {
                Edge::Top | Edge::Bottom => self.width,
                _ => self.height,
            };
            let inward = match section.edge {
                Edge::Top | Edge::Bottom => self.height,
                _ => self.width,
            };
            if section.id.is_empty()
                || section.id.len() > 64
                || !ids.insert(section.id.clone())
                || section.label.len() > 4096
                || [
                    section.from,
                    section.to,
                    section.depth,
                    section.corner_radius,
                ]
                .iter()
                .any(|v| !v.is_finite())
                || section.from < 0.
                || section.to > length
                || section.to - section.from < 2.
                || section.depth < 0.
                || section.depth > 512.
                || section.depth >= inward - self.spec.thickness
                || !(0. ..=512.).contains(&section.corner_radius)
            {
                return Err("invalid section bounds/id/label");
            }
            // Room for spring overshoot (SPRING_MOTION.md option B), kept
            // strictly inside the same inward bound as the nominal depth.
            let limit = (inward - self.spec.thickness - 0.5).max(section.depth);
            reach.push((section.depth * (1. + OVERSHOOT_ROOM)).min(limit));
        }
        self.section_nominal = sections.iter().map(|s| s.depth).collect();
        self.section_reach = reach;
        self.free_sections = vec![None; sections.len()];
        self.sections = sections;
        self.section_merge = merge;
        self.prepare_sample_sections();
        Ok(self)
    }
    /// Position and size in monitor-local DIPs. Moving a section replaces
    /// its attached operand while preserving its label and union order.
    pub fn with_free_section(
        mut self,
        index: usize,
        center: [f64; 2],
        size: [f64; 2],
    ) -> Result<Self, &'static str> {
        if index >= self.sections.len()
            || !center[0].is_finite()
            || !(-self.width..=2. * self.width).contains(&center[0])
            || !center[1].is_finite()
            || !(-self.height..=2. * self.height).contains(&center[1])
            || !size[0].is_finite()
            || !(2. ..=self.width).contains(&size[0])
            || !size[1].is_finite()
            || !(2. ..=self.height).contains(&size[1])
        {
            return Err("invalid free section position or size");
        }
        self.free_sections[index] = Some([center[0], center[1], size[0] / 2., size[1] / 2.]);
        self.prepare_sample_sections();
        Ok(self)
    }

    fn prepare_sample_sections(&mut self) {
        self.sample_sections = self
            .sections
            .iter()
            .enumerate()
            .map(|(i, s)| (self.section_bounds(i, 40.), s.corner_radius))
            .collect();
        self.sample_extent = [self.width, self.height];
    }
    fn section_bounds(&self, index: usize, outward: f64) -> [f64; 4] {
        let mut bounds = self.free_sections[index]
            .unwrap_or_else(|| self.sections[index].bounds(self.width, self.height, outward));
        if self.sections[index].id == quick_controls::ID && self.free_sections[index].is_none() {
            // A zero-depth shape still contributes to the smooth union. Retract
            // this runtime right-edge section beyond its blend support at rest.
            // Slim growth, not the drawer reservation, retracts the blend support.
            let progress = (self.sections[index].depth
                / self.section_nominal[index]
                    .min(quick_controls::WIDTH as f64)
                    .max(1.))
            .min(1.);
            bounds[0] +=
                (self.section_merge + self.sections[index].corner_radius + 1.) * (1. - progress);
        }
        if self.sections[index].id == quick_controls::DRAWER_ID
            && self.free_sections[index].is_none()
        {
            // The closed drawer also retracts beyond its blend support.
            let progress =
                (self.sections[index].depth / self.section_nominal[index].max(1.)).min(1.);
            bounds[0] +=
                (self.section_merge + self.sections[index].corner_radius + 1.) * (1. - progress);
        }
        if (self.sections[index].id == performance::ID
            || self.sections[index].id == capture::SECTION_ID
            || self.sections[index].id == island::ID)
            && self.free_sections[index].is_none()
        {
            // The closed topdash and the closed capture section retract
            // above the screen beyond their blend support (no bump at rest;
            // AWL_CAPTURE_ATTACHED.md A1). Fully open: unchanged.
            let progress =
                (self.sections[index].depth / self.section_nominal[index].max(1.)).min(1.);
            bounds[1] -=
                (self.section_merge + self.sections[index].corner_radius + 1.) * (1. - progress);
        }
        // The closed status window (AWL_133.md) retracts below the screen
        // like search, so there is no bump at rest.
        if (self.sections[index].id == app_search::ID
            || self.sections[index].id == status_window::ID)
            && self.free_sections[index].is_none()
        {
            // The status window is fully open at its depth without the
            // recording card too (1.6.1: its top was drawn cut off).
            let progress = if self.sections[index].id == status_window::ID {
                let open = self.section_nominal[index].min(status_window::content(false));
                (self.sections[index].depth / open.max(1.)).min(1.)
            } else {
                self.sections[index].depth / self.section_nominal[index].max(1.)
            };
            bounds[1] +=
                (self.section_merge + self.sections[index].corner_radius + 1.) * (1. - progress);
        }
        bounds
    }
    pub fn detail_text_bounds(&self, index: usize) -> [f64; 4] {
        let b = self.section_bounds(index, 0.);
        let left = if self.free_sections[index].is_some() {
            b[0] - b[2] + 10.
        } else {
            self.spec.edge_thickness.unwrap_or([self.spec.thickness; 4])[3] + 10.
        };
        [
            left,
            b[1] - b[3],
            (b[0] + b[2] - 10.).max(left),
            b[1] + b[3],
        ]
    }

    pub fn with_section_depths(mut self, depths: &[f64]) -> Result<Self, &'static str> {
        if depths.len() != self.sections.len()
            || depths
                .iter()
                .zip(&self.section_nominal)
                .any(|(d, n)| !d.is_finite() || *d < 0. || *d > n * (1. + OVERSHOOT_ROOM))
        {
            return Err("invalid active section depths");
        }
        for ((s, d), reach) in self
            .sections
            .iter_mut()
            .zip(depths)
            .zip(&self.section_reach)
        {
            s.depth = d.min(*reach);
        }
        self.prepare_sample_sections();
        Ok(self)
    }
    pub fn with_windows(
        mut self,
        mut windows: Vec<WindowBite>,
        spec: WindowSpec,
    ) -> Result<Self, &'static str> {
        if windows.len() > 256 {
            return Err("window influence budget exceeded");
        }
        if [spec.margin, spec.smoothing, spec.corner_radius]
            .iter()
            .any(|v| !v.is_finite() || !(0. ..=512.).contains(v))
        {
            return Err("invalid window field parameters");
        }
        windows.sort_by_key(|w| (w.creation_id, w.piece_index));
        for (i, w) in windows.iter().enumerate() {
            if [w.x0, w.y0, w.x1, w.y1]
                .iter()
                .any(|v| !v.is_finite() || v.abs() > 1e7)
                || w.x1 <= w.x0
                || w.y1 <= w.y0
            {
                return Err("invalid window rectangle");
            }
            if i > 0
                && (windows[i - 1].creation_id, windows[i - 1].piece_index)
                    == (w.creation_id, w.piece_index)
            {
                return Err("duplicate window lifecycle order");
            }
        }
        self.covered = windows
            .iter()
            .any(|w| w.x0 <= 0. && w.y0 <= 0. && w.x1 >= self.width && w.y1 >= self.height);
        self.windows = windows
            .iter()
            .map(|w| {
                [
                    (w.x0 + w.x1) / 2.,
                    (w.y0 + w.y1) / 2.,
                    (w.x1 - w.x0) / 2. + spec.margin,
                    (w.y1 - w.y0) / 2. + spec.margin,
                ]
            })
            .collect();
        self.window_spec = spec;
        if self.straight_edge_guard {
            self.rebuild_guard_spans();
        }
        Ok(self)
    }
    /// Owner-approved B2 deviation: taper screen-fillet strength only over
    /// straight raw-window spans. Original rounded corner zones remain intact.
    pub fn with_straight_edge_guard(mut self) -> Self {
        self.straight_edge_guard = true;
        self.rebuild_guard_spans();
        self
    }
    /// Span allocation plus its four Vec headers; not total process memory.
    pub fn straight_edge_guard_storage_bytes(&self) -> usize {
        std::mem::size_of_val(&self.guard_spans)
            + self
                .guard_spans
                .iter()
                .map(|v| v.capacity() * std::mem::size_of::<FilletGuardSpan>())
                .sum::<usize>()
    }
    fn rebuild_guard_spans(&mut self) {
        self.guard_spans = std::array::from_fn(|_| Vec::new());
        let cap = self.fillet_cap();
        if cap == 0. {
            return;
        }
        for b in &self.windows {
            let hx = b[2] - self.window_spec.margin;
            let hy = b[3] - self.window_spec.margin;
            let r = self.window_spec.corner_radius.min(hx).min(hy);
            let x0 = b[0] - hx;
            let x1 = b[0] + hx;
            let y0 = b[1] - hy;
            let y1 = b[1] + hy;
            for (edge, covers, a, z) in [
                (0, y0 <= 0. && y1 >= 0., x0, x1),
                (1, x0 <= self.width && x1 >= self.width, y0, y1),
                (2, y0 <= self.height && y1 >= self.height, x0, x1),
                (3, x0 <= 0. && x1 >= 0., y0, y1),
            ] {
                let start = a + r;
                let end = z - r;
                if covers && end > start {
                    self.guard_spans[edge].push(FilletGuardSpan {
                        start,
                        end,
                        taper: cap.min((end - start) / 2.),
                    });
                }
            }
        }
    }
    pub fn without_rects(mut self, rects: Vec<WindowBite>) -> Result<Self, &'static str> {
        if rects.len() > 256
            || rects.iter().any(|w| {
                [w.x0, w.y0, w.x1, w.y1]
                    .iter()
                    .any(|v| !v.is_finite() || v.abs() > 1e7)
                    || w.x1 <= w.x0
                    || w.y1 <= w.y0
            })
        {
            return Err("invalid opaque rectangle budget/bounds");
        }
        self.opaque = rects;
        Ok(self)
    }
    pub fn intervals(&self) -> &[(f64, f64)] {
        &self.intervals
    }
    pub fn fillet_cap(&self) -> f64 {
        let min_width = self
            .spec
            .edge_thickness
            .unwrap_or([self.spec.thickness; 4])
            .into_iter()
            .fold(f64::INFINITY, f64::min);
        self.spec.end_fillet.min(min_width - 1.).max(0.)
    }
    /// Fixed allocation extents for composition, independent of clipping
    /// against the edge strips. The original contour geometry stays intact.
    pub fn motion_frame(
        &self,
        outer: Rect,
        dpi: u32,
        attached_strips: &[Rect],
    ) -> Result<FrameGeometry, &'static str> {
        self.surface_frame(
            FrameGeometry {
                outer,
                strips: attached_strips.iter().take(4).copied().collect(),
                polygons: Vec::new(),
                labels: Vec::new(),
                contour_micros: 0,
                vertex_count: 0,
            },
            dpi,
        )
    }

    pub fn surface_frame(
        &self,
        mut frame: FrameGeometry,
        dpi: u32,
    ) -> Result<FrameGeometry, &'static str> {
        let scale = f64::from(dpi) / 96.;
        let padding = self.section_merge + 3.;
        frame.strips.truncate(4);
        for &[cx, cy, hx, hy] in self.free_sections.iter().flatten() {
            frame.strips.push(Rect {
                x: frame.outer.x + ((cx - hx - padding) * scale).floor() as i32,
                y: frame.outer.y + ((cy - hy - padding) * scale).floor() as i32,
                width: ((2. * hx + 2. * padding) * scale).ceil() as i32 + 1,
                height: ((2. * hy + 2. * padding) * scale).ceil() as i32 + 1,
            });
        }
        if frame.buffer_bytes() > 64 * 1024 * 1024 {
            return Err("chain buffer budget exceeded");
        }
        Ok(frame)
    }

    pub fn section_at(&self, x: f64, y: f64, fringe: f64) -> Option<(usize, drag::FreeSection)> {
        if self.sample(x, y) > fringe {
            return None;
        }
        self.sections
            .iter()
            .enumerate()
            .rev()
            .find_map(|(index, section)| {
                let bounds = self.section_bounds(index, 0.);
                (rounded_box(x, y, bounds, section.corner_radius) <= fringe).then_some((
                    index,
                    drag::FreeSection {
                        center: [bounds[0], bounds[1]],
                        size: [bounds[2] * 2., bounds[3] * 2.],
                    },
                ))
            })
    }

    pub fn dock_contains(&self, x: f64, y: f64) -> bool {
        self.sample(x, y) < 0.
            && self.sections.iter().enumerate().any(|(index, section)| {
                section.id == "dock"
                    && section.label.is_empty()
                    && rounded_box(x, y, self.section_bounds(index, 0.), section.corner_radius) < 0.
            })
    }

    pub fn shader_snapshot(&self, outer: Rect, dpi: u32) -> Result<ShaderField, &'static str> {
        if dpi == 0 {
            return Err("invalid shader DPI");
        }
        let scale = dpi as f64 / 96.;
        if (self.width * scale - outer.width as f64).abs() > 0.01
            || (self.height * scale - outer.height as f64).abs() > 0.01
        {
            return Err("shader field extent differs from monitor");
        }
        let f4 = |v: [f64; 4]| v.map(|x| x as f32);
        let sections = self
            .sections
            .iter()
            .enumerate()
            .map(|(index, section)| ShaderSection {
                bounds: f4(self.section_bounds(index, 40.)),
                radius: section.corner_radius as f32,
            })
            .collect::<Vec<_>>();
        let mut guards = Vec::new();
        for (edge, spans) in self.guard_spans.iter().enumerate() {
            for span in spans {
                guards.push(ShaderGuard {
                    edge: edge as u32,
                    start: span.start as f32,
                    end: span.end as f32,
                    taper: span.taper as f32,
                });
            }
        }
        let labels = self
            .sections
            .iter()
            .enumerate()
            .map(|(index, section)| {
                let b = self.section_bounds(index, 0.);
                let dock_horizontal = (section.id == "dock" && section.label.is_empty())
                    .then_some(matches!(section.edge, Edge::Top | Edge::Bottom));
                let mut bounds = [
                    (b[0] - b[2]) * scale,
                    (b[1] - b[3]) * scale,
                    (b[0] + b[2]) * scale,
                    (b[1] + b[3]) * scale,
                ];
                if dock_horizontal.is_some() {
                    bounds = [
                        bounds[0].floor().max(0.),
                        bounds[1].floor().max(0.),
                        bounds[2].ceil().min(outer.width as f64),
                        bounds[3].ceil().min(outer.height as f64),
                    ];
                }
                if section.id == "__awl_hover" {
                    bounds = self.detail_text_bounds(index).map(|v| v * scale);
                }
                ShaderLabel {
                    detail: section.id == "__awl_hover",
                    dock_horizontal,
                    text: section.label.clone(),
                    font_size_physical: if section.id == "__awl_hover" {
                        14.
                    } else {
                        18.
                    } * scale as f32,
                    bounds_physical: [
                        (outer.x as f64 + bounds[0]) as f32,
                        (outer.y as f64 + bounds[1]) as f32,
                        (outer.x as f64 + bounds[2]) as f32,
                        (outer.y as f64 + bounds[3]) as f32,
                    ],
                    section_bounds: f4(self.section_bounds(index, 40.)),
                    section_radius: section.corner_radius as f32,
                }
            })
            .collect();
        Ok(ShaderField {
            outer,
            dpi,
            width: self.width as f32,
            height: self.height as f32,
            boxes: self.boxes.iter().copied().map(f4).collect(),
            windows: self.windows.iter().copied().map(f4).collect(),
            sections,
            opaque: self
                .opaque
                .iter()
                .map(|w| [w.x0 as f32, w.y0 as f32, w.x1 as f32, w.y1 as f32])
                .collect(),
            guards,
            legacy: self.legacy_box.map(f4),
            border_radius: self.spec.border_box_corner_radius as f32,
            inner_blend: self.spec.inner_corner_radius as f32,
            window_radius: self.window_spec.corner_radius as f32,
            window_smoothing: self.window_spec.smoothing as f32,
            section_merge: self.section_merge as f32,
            fillet_cap: self.fillet_cap() as f32,
            covered: self.covered,
            labels,
        })
    }
    /// Raw reference field (not monitor clipping). Distant reference window has no effect.
    pub fn sample(&self, x: f64, y: f64) -> f64 {
        if self.covered
            || self
                .opaque
                .iter()
                .any(|w| x >= w.x0 && x <= w.x1 && y >= w.y0 && y <= w.y1)
        {
            return 1e9;
        }
        self.sample_smooth(x, y)
    }
    /// The field without opaque overrides; `sample` is exactly this outside them.
    fn sample_smooth(&self, x: f64, y: f64) -> f64 {
        let mut db = 1e9;
        for &b in &self.boxes {
            db = smooth_min(
                db,
                rounded_box(x, y, b, self.spec.border_box_corner_radius),
                self.spec.inner_corner_radius,
            )
        }
        for &w in &self.windows {
            db = -smooth_min(
                -db,
                rounded_box(x, y, w, self.window_spec.corner_radius),
                self.window_spec.smoothing,
            );
        }
        let screen = x.min(y).min(self.width - x).min(self.height - y);
        let mut union = self
            .legacy_box
            .map(|b| smooth_min(db, rounded_box(x, y, b, 20.), 40.))
            .unwrap_or(db);
        if self.sample_extent == [self.width, self.height] {
            for &(bounds, radius) in &self.sample_sections {
                union = union_box(union, x, y, bounds, radius, self.section_merge);
            }
        } else {
            // Width/height are public; preserve direct-mutation API semantics.
            for (index, section) in self.sections.iter().enumerate() {
                union = union_box(
                    union,
                    x,
                    y,
                    self.section_bounds(index, 40.),
                    section.corner_radius,
                    self.section_merge,
                );
            }
        }
        let cap = self.fillet_cap();
        let mut weights = [0f64; 4];
        if self.straight_edge_guard {
            for (edge, spans) in self.guard_spans.iter().enumerate() {
                let u = if edge % 2 == 0 { x } else { y };
                for span in spans {
                    weights[edge] = weights[edge].max(span.weight(u));
                }
            }
        }
        let fillet = if weights.iter().all(|w| *w == 0.) {
            // Bit-identical original math in protected corners/unaffected areas.
            smooth_min(db, screen, cap)
        } else {
            [y, self.width - x, self.height - y, x]
                .into_iter()
                .zip(weights)
                .map(|(distance, weight)| smooth_min(db, distance, cap * (1. - weight)))
                .fold(f64::INFINITY, f64::min)
        };
        fillet.min(union)
    }
    fn lipschitz_bound(&self) -> Option<f64> {
        // Opaque rectangular overrides are discontinuous: never use distance skips there.
        if !self.opaque.is_empty() {
            return None;
        }
        Some(self.smooth_lipschitz_bound())
    }
    /// Bound for `sample_smooth`, valid with or without opaque overrides.
    fn smooth_lipschitz_bound(&self) -> f64 {
        let slope = self
            .guard_spans
            .iter()
            .flatten()
            .map(|s| 3. / s.taper)
            .fold(0f64, f64::max);
        // Constant-k smooth min/max has convex-combination gradients. Variable k has
        // |df/dk| <= 1/4; each C1 guard product has derivative <= 3/taper.
        1. + self.fillet_cap() * slope / 4.
    }
    fn band_depths(&self) -> [f64; 4] {
        let mut depths = self
            .spec
            .edge_thickness
            .unwrap_or([self.spec.thickness; 4])
            .map(|t| {
                t + self.spec.inner_corner_radius / 4. + self.spec.border_box_corner_radius + 3.
            });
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
        for (section, nominal) in self.sections.iter().zip(&self.section_reach) {
            let i = match section.edge {
                Edge::Top => 0,
                Edge::Right => 1,
                Edge::Bottom => 2,
                Edge::Left => 3,
            };
            depths[i] =
                depths[i].max(*nominal + section.corner_radius + self.section_merge / 4. + 3.);
        }
        depths
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SectionLabel {
    pub detail: bool,
    pub dock_horizontal: Option<bool>,
    pub text: String,
    pub font_size: f32,
    pub bounds: [f64; 4],
    pub clip: Vec<Vec<Point>>,
}
#[derive(Debug)]
pub struct FrameGeometry {
    pub outer: Rect,
    pub strips: Vec<Rect>,
    /// Closed boundary loops in physical pixels, including strip clips/holes.
    pub polygons: Vec<Vec<Point>>,
    pub contour_micros: u128,
    pub vertex_count: usize,
    pub labels: Vec<SectionLabel>,
}
#[derive(Default)]
pub struct ContourCache {
    entries: HashMap<Rect, (Vec<u64>, Vec<Vec<Point>>)>,
    extent: Option<(Rect, u32)>,
    labels: HashMap<usize, (Vec<u64>, SectionLabel)>,
    pub rebuilt_tiles: usize,
}
fn contour_tiles(strips: &[Rect]) -> Vec<Rect> {
    let mut result = Vec::new();
    for b in strips {
        for y in (b.y..b.bottom()).step_by(128) {
            for x in (b.x..b.right()).step_by(128) {
                result.push(Rect {
                    x,
                    y,
                    width: (b.right() - x).min(128),
                    height: (b.bottom() - y).min(128),
                });
            }
        }
    }
    result
}
impl FrameGeometry {
    pub fn from_field(outer: Rect, dpi: u32, field: &BorderField) -> Result<Self, &'static str> {
        Self::from_field_cached(outer, dpi, field, &mut ContourCache::default())
    }
    pub fn from_field_cached(
        outer: Rect,
        dpi: u32,
        field: &BorderField,
        cache: &mut ContourCache,
    ) -> Result<Self, &'static str> {
        Self::prepare_cached(outer, dpi, field, cache, true)
    }
    /// Native input uses the same exact polygons, without unused CPU text masks.
    /// GPU text still comes from the ordinary shader snapshot; CPU rendering
    /// continues to request the complete frame through from_field_cached.
    pub fn input_from_field_cached(
        outer: Rect,
        dpi: u32,
        field: &BorderField,
        cache: &mut ContourCache,
    ) -> Result<Self, &'static str> {
        Self::prepare_cached(outer, dpi, field, cache, false)
    }
    fn prepare_cached(
        outer: Rect,
        dpi: u32,
        field: &BorderField,
        cache: &mut ContourCache,
        include_labels: bool,
    ) -> Result<Self, &'static str> {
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
        let partitioned = d[0] + d[2] >= outer.height || d[1] + d[3] >= outer.width;
        let mut strips = if partitioned {
            // Same four surfaces and budgets. Partitioning avoids clipping the
            // field when nominal section reserves leave no central opening.
            (0..4)
                .map(|i| {
                    let top = outer.height * i / 4;
                    let bottom = outer.height * (i + 1) / 4;
                    Rect {
                        x: outer.x,
                        y: outer.y + top,
                        width: outer.width,
                        height: bottom - top,
                    }
                })
                .collect::<Vec<_>>()
        } else {
            vec![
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
            ]
        };
        // Cover free operands in the opening without drawing overlapping
        // chains. Bounds include conservative support of the ordered blends.
        let padding = field.section_merge + 3.;
        let opening = if partitioned {
            [outer.x, outer.y, outer.x, outer.y]
        } else {
            [
                outer.x + d[3],
                outer.y + d[0],
                outer.right() - d[1],
                outer.bottom() - d[2],
            ]
        };
        for &[cx, cy, hx, hy] in field.free_sections.iter().flatten() {
            let mut pending = vec![[
                (outer.x + ((cx - hx - padding) * scale).floor() as i32).max(opening[0]),
                (outer.y + ((cy - hy - padding) * scale).floor() as i32).max(opening[1]),
                (outer.x + ((cx + hx + padding) * scale).ceil() as i32).min(opening[2]),
                (outer.y + ((cy + hy + padding) * scale).ceil() as i32).min(opening[3]),
            ]];
            for existing in strips.iter().skip(4) {
                let mut uncovered = Vec::new();
                for [l, t, r, b] in pending {
                    let x0 = l.max(existing.x);
                    let y0 = t.max(existing.y);
                    let x1 = r.min(existing.right());
                    let y1 = b.min(existing.bottom());
                    if x0 < x1 && y0 < y1 {
                        uncovered.extend([
                            [l, t, r, y0],
                            [l, y1, r, b],
                            [l, y0, x0, y1],
                            [x1, y0, r, y1],
                        ]);
                    } else {
                        uncovered.push([l, t, r, b]);
                    }
                }
                pending = uncovered
                    .into_iter()
                    .filter(|[l, t, r, b]| l < r && t < b)
                    .collect();
            }
            strips.extend(pending.into_iter().filter_map(|[l, t, r, b]| {
                (l < r && t < b).then_some(Rect {
                    x: l,
                    y: t,
                    width: r - l,
                    height: b - t,
                })
            }));
        }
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
        cache.rebuilt_tiles = 0;
        if cache.extent != Some((outer, dpi)) {
            cache.entries.clear();
            cache.labels.clear();
            cache.extent = Some((outer, dpi));
        }
        for band in &strips {
            if (band.width as u64 + 2) * (band.height as u64 + 2) > 4_000_000 {
                return Err("contour band cell budget exceeded");
            }
        }
        let tiles = contour_tiles(&strips);
        let active: HashSet<_> = tiles.iter().copied().collect();
        cache.entries.retain(|r, _| active.contains(r));
        let mut jobs = Vec::new();
        let mut render_tiles = Vec::new();
        for &band in &tiles {
            let rect = [
                (band.x - outer.x) as f64 / scale,
                (band.y - outer.y) as f64 / scale,
                (band.right() - outer.x) as f64 / scale,
                (band.bottom() - outer.y) as f64 / scale,
            ];
            let intersects = |l: f64, t: f64, r: f64, b: f64| {
                r >= rect[0] && b >= rect[1] && l <= rect[2] && t <= rect[3]
            };
            let fully_opaque = field
                .opaque
                .iter()
                .any(|w| w.x0 <= rect[0] && w.y0 <= rect[1] && w.x1 >= rect[2] && w.y1 >= rect[3]);
            let fully_bitten = field.sections.is_empty()
                && field.legacy_box.is_none()
                && field.windows.iter().any(|w| {
                    [
                        (rect[0], rect[1]),
                        (rect[2], rect[1]),
                        (rect[2], rect[3]),
                        (rect[0], rect[3]),
                    ]
                    .iter()
                    .all(|&(x, y)| {
                        rounded_box(x, y, *w, field.window_spec.corner_radius)
                            <= -field.fillet_cap() - 1.
                    })
                });
            if field.covered || fully_opaque || fully_bitten {
                continue;
            }
            let mut key = vec![
                u64::from(field.straight_edge_guard),
                field.spec.thickness.to_bits(),
                field.spec.inner_corner_radius.to_bits(),
                field.spec.end_fillet.to_bits(),
                field.spec.border_box_corner_radius.to_bits(),
                field.window_spec.margin.to_bits(),
                field.window_spec.smoothing.to_bits(),
                field.window_spec.corner_radius.to_bits(),
            ];

            key.extend(
                field
                    .spec
                    .edge_thickness
                    .unwrap_or([field.spec.thickness; 4])
                    .map(f64::to_bits),
            );
            for b in &field.boxes {
                key.extend(b.iter().map(|v| v.to_bits()));
            }
            if let Some(b) = field.legacy_box {
                key.extend(b.iter().map(|v| v.to_bits()));
            }
            key.push(field.section_merge.to_bits());
            // A later polynomial blend can propagate an earlier operand's influence.
            // N*k is deliberately conservative, including transitive overlap chains.
            let section_padding =
                field.sections.len() as f64 * field.section_merge + field.fillet_cap() + 3.;
            for (index, section) in field.sections.iter().enumerate() {
                let b = field.section_bounds(index, 40.);
                if intersects(
                    b[0] - b[2] - section_padding,
                    b[1] - b[3] - section_padding,
                    b[0] + b[2] + section_padding,
                    b[1] + b[3] + section_padding,
                ) {
                    key.extend(b.map(f64::to_bits));
                    key.push(section.corner_radius.to_bits());
                }
            }
            key.push(u64::MAX);
            let padding = field.window_spec.corner_radius
                + field.window_spec.smoothing
                + field.fillet_cap()
                + 3.;
            for w in &field.windows {
                if intersects(
                    w[0] - w[2] - padding,
                    w[1] - w[3] - padding,
                    w[0] + w[2] + padding,
                    w[1] + w[3] + padding,
                ) {
                    key.extend(w.iter().map(|v| v.to_bits()));
                }
            }
            key.push(u64::MAX - 1);
            for w in &field.opaque {
                if intersects(w.x0, w.y0, w.x1, w.y1) {
                    key.extend([
                        w.x0.to_bits(),
                        w.y0.to_bits(),
                        w.x1.to_bits(),
                        w.y1.to_bits(),
                    ]);
                }
            }
            render_tiles.push(band);
            if cache.entries.get(&band).is_none_or(|(old, _)| *old != key) {
                jobs.push((band, key));
            }
        }
        cache.rebuilt_tiles = jobs.len();
        let smooth_bound = field.smooth_lipschitz_bound();
        let reference = REFERENCE_EXTRACTOR.load(std::sync::atomic::Ordering::SeqCst);
        let extract = |band: Rect| -> Result<Vec<Vec<Point>>, &'static str> {
            let sample = |x: f64, y: f64| {
                let raw = field.sample((x - outer.x as f64) / scale, (y - outer.y as f64) / scale)
                    * scale;
                let outside = (-x + band.x as f64)
                    .max(-y + band.y as f64)
                    .max(x - band.right() as f64)
                    .max(y - band.bottom() as f64);
                (raw.max(outside), raw < 0. && outside <= 0.)
            };
            // Uniform sign of `sample` over every grid point in node [x0,y0,x1,y1],
            // or None when it cannot be proven. Mirrors `sample` term by term.
            let classify = |r: [f64; 4]| -> Option<bool> {
                let (bx0, by0) = (band.x as f64, band.y as f64);
                let (bx1, by1) = (band.right() as f64, band.bottom() as f64);
                if r[2] < bx0 || r[0] > bx1 || r[3] < by0 || r[1] > by1 {
                    return Some(false); // outside > 0 at every point
                }
                if r[0] < bx0 || r[2] > bx1 || r[1] < by0 || r[3] > by1 {
                    return None; // straddles the band edge
                }
                let q = [
                    (r[0] - outer.x as f64) / scale,
                    (r[1] - outer.y as f64) / scale,
                    (r[2] - outer.x as f64) / scale,
                    (r[3] - outer.y as f64) / scale,
                ];
                let mut touches = false;
                for w in &field.opaque {
                    if q[0] >= w.x0 && q[2] <= w.x1 && q[1] >= w.y0 && q[3] <= w.y1 {
                        return Some(false); // 1e9 at every point
                    }
                    touches |= q[2] >= w.x0 && q[0] <= w.x1 && q[3] >= w.y0 && q[1] <= w.y1;
                }
                if touches {
                    return None;
                }
                let (cx, cy) = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
                let d = field
                    .sample_smooth((cx - outer.x as f64) / scale, (cy - outer.y as f64) / scale)
                    * scale;
                let radius = (r[2] - cx).hypot(r[3] - cy);
                (d.is_finite() && d.abs() > smooth_bound * radius).then_some(d < 0.)
            };
            let loops = if reference {
                contours(band, field.lipschitz_bound(), sample)?
            } else {
                contours_adaptive(band, classify, sample)?
            };
            let loops = loops
                .into_iter()
                .map(|mut p| {
                    for point in &mut p {
                        point.x = point.x.clamp(band.x as f64, band.right() as f64);
                        point.y = point.y.clamp(band.y as f64, band.bottom() as f64);
                    }
                    p
                })
                .collect();
            Ok(loops)
        };
        let workers = std::thread::available_parallelism()
            .map(|v| v.get())
            .unwrap_or(1)
            .min(4)
            .min(jobs.len().max(1));
        let results = if workers > 1 && !PROFILE.with(|p| p.borrow().is_some()) {
            // Scoped bounded pool: threads terminate after work; no idle workers/polling.
            std::thread::scope(|scope| {
                let mut handles = Vec::new();
                let extract = &extract;
                for chunk in jobs.chunks(jobs.len().div_ceil(workers)) {
                    handles.push(scope.spawn(move || {
                        chunk
                            .iter()
                            .map(|(band, key)| Ok((*band, key.clone(), extract(*band)?)))
                            .collect::<Result<Vec<_>, &'static str>>()
                    }));
                }
                let mut all = Vec::new();
                for handle in handles {
                    all.extend(handle.join().map_err(|_| "contour worker panicked")??);
                }
                Ok::<_, &'static str>(all)
            })?
        } else {
            jobs.iter()
                .map(|(band, key)| Ok((*band, key.clone(), extract(*band)?)))
                .collect::<Result<Vec<_>, &'static str>>()?
        };
        for (band, key, loops) in results {
            cache.entries.insert(band, (key, loops));
        }
        for band in render_tiles {
            for p in &cache.entries[&band].1 {
                vertex_count += p.len();
                if vertex_count > 262144 {
                    return Err("contour vertex budget exceeded");
                }
                polygons.push(p.clone());
            }
        }
        let mut labels = Vec::new();
        cache.labels.retain(|i, _| *i < field.sections.len());
        for (index, section) in field.sections.iter().enumerate().take(if include_labels {
            field.sections.len()
        } else {
            0
        }) {
            let b = field.section_bounds(index, 0.);
            let x0 = ((b[0] - b[2]) * scale).floor().max(0.) as i32;
            let y0 = ((b[1] - b[3]) * scale).floor().max(0.) as i32;
            let x1 = ((b[0] + b[2]) * scale).ceil().min(outer.width as f64) as i32;
            let y1 = ((b[1] + b[3]) * scale).ceil().min(outer.height as f64) as i32;
            if x1 <= x0 || y1 <= y0 {
                continue;
            }
            let rect = Rect {
                x: x0,
                y: y0,
                width: x1 - x0,
                height: y1 - y0,
            };
            // Runtime reveal offsets can leave an attached panel partly outside
            // the monitor. Its cropped label extent must be a closed clipping
            // domain too, exactly as for a detached section at a monitor edge.
            let clip_to_rect = field.free_sections[index].is_some()
                || b[0] - b[2] < 0.
                || b[1] - b[3] < 0.
                || b[0] + b[2] > field.width
                || b[1] + b[3] > field.height;
            let mut label_key = vec![u64::from(field.covered), section.corner_radius.to_bits()];
            label_key.push(u64::from(section.id == "__awl_hover"));
            label_key.extend(b.map(f64::to_bits));
            label_key.push(if section.id == "dock" {
                section.edge as u64 + 1
            } else {
                0
            });
            label_key.extend(section.label.bytes().map(u64::from));
            label_key.push(u64::MAX);
            // Inside its own section the smooth union is <= that operand, so
            // ordinary bites/other sections cannot alter this intersection.
            // Only full-cover and opaque overrides can remove its label ink.
            for w in &field.opaque {
                label_key.extend([w.x0, w.y0, w.x1, w.y1].map(f64::to_bits));
            }
            if let Some((key, label)) = cache.labels.get(&index)
                && *key == label_key
            {
                labels.push(label.clone());
                continue;
            }
            // The right-edge quick-controls/drawer section never carries text;
            // its content is drawn under the frame mask. Skip its unused text
            // clip (owner-approved 2026-12-01) but keep the entry for ordering.
            let skip_clip = (section.id == quick_controls::ID
                || section.id == quick_controls::DRAWER_ID)
                && section.label.is_empty();
            let mut clip = if skip_clip {
                Vec::new()
            } else {
                contours(rect, field.lipschitz_bound(), |x, y| {
                    let outside = (rect.x as f64 - x)
                        .max(rect.y as f64 - y)
                        .max(x - rect.right() as f64)
                        .max(y - rect.bottom() as f64);
                    let x = x / scale;
                    let y = y / scale;
                    let d = field
                        .sample(x, y)
                        .max(rounded_box(x, y, b, section.corner_radius))
                        * scale;
                    if clip_to_rect {
                        (d.max(outside), d < 0. && outside <= 0.)
                    } else {
                        (d, d < 0.)
                    }
                })?
            };
            for poly in &mut clip {
                for point in poly {
                    if clip_to_rect {
                        point.x = point.x.clamp(x0 as f64, x1 as f64);
                        point.y = point.y.clamp(y0 as f64, y1 as f64);
                    }
                    point.x += outer.x as f64;
                    point.y += outer.y as f64;
                }
            }
            let label = SectionLabel {
                detail: section.id == "__awl_hover",
                dock_horizontal: (section.id == "dock" && section.label.is_empty())
                    .then_some(matches!(section.edge, Edge::Top | Edge::Bottom)),
                text: section.label.clone(),
                font_size: if section.id == "__awl_hover" {
                    14.
                } else {
                    18.
                } * scale as f32,
                bounds: if section.id == "__awl_hover" {
                    let r = field.detail_text_bounds(index);
                    [
                        r[0] * scale + outer.x as f64,
                        r[1] * scale + outer.y as f64,
                        r[2] * scale + outer.x as f64,
                        r[3] * scale + outer.y as f64,
                    ]
                } else {
                    [
                        (x0 + outer.x) as f64,
                        (y0 + outer.y) as f64,
                        (x1 + outer.x) as f64,
                        (y1 + outer.y) as f64,
                    ]
                },
                clip,
            };
            cache.labels.insert(index, (label_key, label.clone()));
            labels.push(label);
        }
        Ok(Self {
            outer,
            strips,
            polygons,
            contour_micros: start.elapsed().as_micros(),
            vertex_count,
            labels,
        })
    }
    pub fn contour_tiles(&self) -> Vec<Rect> {
        contour_tiles(&self.strips)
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
/// Join marching-square segments into closed loops (shared by both extractors).
fn stitch(
    adjacency: HashMap<Key, Vec<Key>>,
    points: HashMap<Key, Point>,
) -> Result<Vec<Vec<Point>>, &'static str> {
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
/// Same output as `contours` on the same 0.5 px grid: only sample-sign
/// discovery differs. Nodes proven uniform by `classify` are filled with that
/// sign; all others subdivide to single real-field samples. Cell marching,
/// real-field bisection, saddle tests and loop stitching are shared.
fn contours_adaptive(
    b: Rect,
    classify: impl Fn([f64; 4]) -> Option<bool>,
    f: impl Fn(f64, f64) -> (f64, bool),
) -> Result<Vec<Vec<Point>>, &'static str> {
    const STEP: f64 = 0.5;
    let nx = (b.width as f64 / STEP).ceil() as usize + 4;
    let ny = (b.height as f64 / STEP).ceil() as usize + 4;
    if nx.checked_mul(ny).is_none_or(|n| n > 4_000_000) {
        return Err("contour sample budget exceeded");
    }
    let ox = b.x as f64 - 1.;
    let oy = b.y as f64 - 1.;
    let profiling = PROFILE.with(|p| p.borrow().is_some());
    let whole = std::time::Instant::now();
    let calls = std::cell::Cell::new(0u64);
    let f = |x: f64, y: f64| {
        if profiling {
            calls.set(calls.get() + 1);
        }
        f(x, y)
    };
    let width = nx + 1;
    // Indices 0, 1 and nx-1, nx (likewise rows) lie strictly outside the band,
    // so `outside > 0` and their sign is false: they are filled, not sampled.
    // Every point in [2, nx-2] x [2, ny-2] has outside <= 0.
    let mut signs = vec![false; width * (ny + 1)];
    // Explicit stack of inclusive index ranges [i0, i1] x [j0, j1].
    let mut stack = vec![(2usize, nx - 2, 2usize, ny - 2)];
    while let Some((i0, i1, j0, j1)) = stack.pop() {
        if (i1 - i0 + 1) * (j1 - j0 + 1) <= 4 {
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let v = f(ox + i as f64 * STEP, oy + j as f64 * STEP);
                    if !v.0.is_finite() {
                        return Err("nonfinite field");
                    }
                    signs[j * width + i] = v.1;
                }
            }
            continue;
        }
        let node = [
            ox + i0 as f64 * STEP,
            oy + j0 as f64 * STEP,
            ox + i1 as f64 * STEP,
            oy + j1 as f64 * STEP,
        ];
        if profiling {
            calls.set(calls.get() + 1);
        }
        if let Some(sign) = classify(node) {
            for j in j0..=j1 {
                signs[j * width + i0..=j * width + i1].fill(sign);
            }
            continue;
        }
        let im = (i0 + i1) / 2;
        let jm = (j0 + j1) / 2;
        let xs: &[(usize, usize)] = if i1 > i0 {
            &[(i0, im), (im + 1, i1)]
        } else {
            &[(i0, i1)]
        };
        let ys: &[(usize, usize)] = if j1 > j0 {
            &[(j0, jm), (jm + 1, j1)]
        } else {
            &[(j0, j1)]
        };
        for &(a, c) in xs {
            for &(d, e) in ys {
                stack.push((a, c, d, e));
            }
        }
    }
    let mut adjacency: HashMap<Key, Vec<Key>> = HashMap::new();
    let mut points: HashMap<Key, Point> = HashMap::new();
    let mut segments = HashSet::new();
    let mut shared: HashMap<(usize, bool), Point> = HashMap::new();
    for j in 0..ny {
        for i in 0..nx {
            let x = ox + i as f64 * STEP;
            let y = oy + j as f64 * STEP;
            let vs = [
                signs[j * width + i],
                signs[j * width + i + 1],
                signs[(j + 1) * width + i + 1],
                signs[(j + 1) * width + i],
            ];
            if vs.iter().all(|v| *v == vs[0]) {
                continue;
            }
            let ps = [
                Point { x, y },
                Point { x: x + STEP, y },
                Point {
                    x: x + STEP,
                    y: y + STEP,
                },
                Point { x, y: y + STEP },
            ];
            let mut hits = Vec::new();
            // Edge ids shared with neighbouring cells: (row-major point, vertical).
            let edges = [
                (j * width + i, false),
                (j * width + i + 1, true),
                ((j + 1) * width + i, false),
                (j * width + i, true),
            ];
            for e in 0..4 {
                let n = (e + 1) % 4;
                if vs[e] == vs[n] {
                    continue;
                }
                // The neighbour bisected this edge from the other end; the
                // bracket {a, c} evolves identically, so the midpoint is equal.
                if let Some(hit) = shared.get(&edges[e]) {
                    hits.push(*hit);
                    continue;
                }
                let mut a = ps[e];
                let mut c = ps[n];
                let sign = vs[e];
                // Bisection of the actual field, not a linear-distance approximation.
                for _ in 0..8 {
                    let m = Point {
                        x: (a.x + c.x) / 2.,
                        y: (a.y + c.y) / 2.,
                    };
                    if f(m.x, m.y).1 == sign { a = m } else { c = m }
                }
                let hit = Point {
                    x: (a.x + c.x) / 2.,
                    y: (a.y + c.y) / 2.,
                };
                shared.insert(edges[e], hit);
                hits.push(hit);
            }
            let pairs: Vec<(usize, usize)> = match hits.len() {
                0 => Vec::new(),
                2 => vec![(0, 1)],
                4 => {
                    let center = f(x + STEP / 2., y + STEP / 2.).1;
                    if center == vs[0] {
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
    }
    let output = stitch(adjacency, points)?;
    if profiling {
        let total = whole.elapsed().as_nanos();
        PROFILE.with(|p| {
            if let Some(p) = p.borrow_mut().as_mut() {
                p.extraction_ns += total;
                p.calls += calls.get();
            }
        });
    }
    Ok(output)
}
fn contours(
    b: Rect,
    lipschitz: Option<f64>,
    f: impl Fn(f64, f64) -> (f64, bool),
) -> Result<Vec<Vec<Point>>, &'static str> {
    let profiling = PROFILE.with(|p| p.borrow().is_some());
    let whole = std::time::Instant::now();
    let field_time = std::cell::Cell::new(0u128);
    let calls = std::cell::Cell::new(0u64);
    let f = |x, y| {
        if !profiling {
            return f(x, y);
        }
        let start = std::time::Instant::now();
        let result = f(x, y);
        field_time.set(field_time.get() + start.elapsed().as_nanos());
        calls.set(calls.get() + 1);
        result
    };
    const STEP: f64 = 0.5;
    let nx = (b.width as f64 / STEP).ceil() as usize + 4;
    let ny = (b.height as f64 / STEP).ceil() as usize + 4;
    if nx.checked_mul(ny).is_none_or(|n| n > 4_000_000) {
        return Err("contour sample budget exceeded");
    }
    let ox = b.x as f64 - 1.;
    let oy = b.y as f64 - 1.;
    let sample_row = |y: f64| {
        let mut values = Vec::with_capacity(nx + 1);
        for start in (0..=nx).step_by(32) {
            let end = (start + 31).min(nx);
            let center = f(ox + (start + end) as f64 * STEP / 2., y);
            let radius = (end - start) as f64 * STEP / 2.;
            if lipschitz.is_some_and(|l| center.0.abs() > l * radius) {
                // Entire bounded row tile has the same sign. Real field bisection
                // still locates every crossing; no interpolated-distance contour.
                values.extend(std::iter::repeat_n(center, end - start + 1));
            } else {
                values.extend((start..=end).map(|i| f(ox + i as f64 * STEP, y)));
            }
        }
        values
    };
    let mut prev = sample_row(oy);
    let mut adjacency: HashMap<Key, Vec<Key>> = HashMap::new();
    let mut points: HashMap<Key, Point> = HashMap::new();
    let mut segments = HashSet::new();
    for j in 0..ny {
        let next = sample_row(oy + j as f64 * STEP + STEP);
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
            if vs.iter().all(|v| v.1 == vs[0].1) {
                continue;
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
                for _ in 0..8 {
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
    let assembly = std::time::Instant::now();
    let output = stitch(adjacency, points)?;
    if profiling {
        let polygon_ns = assembly.elapsed().as_nanos();
        let total = whole.elapsed().as_nanos();
        PROFILE.with(|p| {
            if let Some(p) = p.borrow_mut().as_mut() {
                p.field_ns += field_time.get();
                p.polygon_ns += polygon_ns;
                p.extraction_ns += total.saturating_sub(field_time.get() + polygon_ns);
                p.calls += calls.get();
            }
        });
    }
    Ok(output)
}

pub mod background;

pub mod theme;

pub mod app_search;
pub mod text_edit;
pub mod extensions;
pub mod festive;
pub mod playlists;
pub mod schedule;
pub mod core_extension;
pub mod frost_snapshot;
pub mod game_maker;
pub mod terminal;
pub mod quick_controls;
pub mod refresh;
pub mod wallpaper_blur;
pub mod wallpaper_picker;
pub mod wallpaper_reveal;

#[cfg(test)]
mod animation_math_tests {
    use super::*;
    #[test]
    fn exact_shortcuts_match_original_expressions_bit_for_bit() {
        let mut seed = 0x41574c_u64;
        for i in 0..20000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let x = (seed >> 32) as u32 as f64 / u32::MAX as f64 * 4000. - 2000.;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let y = (seed >> 32) as u32 as f64 / u32::MAX as f64 * 4000. - 2000.;
            let b = [
                127.25,
                -18.5,
                40. + (i % 400) as f64,
                80. + (i % 200) as f64,
            ];
            let r = (i % 64) as f64;
            let k = (i % 513) as f64;
            let a = (i % 600) as f64 - 100.;
            let qx = (x - b[0]).abs() - b[2] + r;
            let qy = (y - b[1]).abs() - b[3] + r;
            let original = qx.max(0.).hypot(qy.max(0.)) + qx.max(qy).min(0.) - r;
            assert_eq!(rounded_box(x, y, b, r).to_bits(), original.to_bits());
            assert_eq!(
                union_box(a, x, y, b, r, k).to_bits(),
                smooth_min(a, original, k).to_bits()
            );
        }
        for z in [0., -0., 1., -1.] {
            let b = [0., 0., 0., 0.];
            assert_eq!(
                union_box(z, 0., 0., b, 0., 0.).to_bits(),
                smooth_min(z, rounded_box(0., 0., b, 0.), 0.).to_bits()
            );
        }
    }
}

#[cfg(test)]
mod prepared_section_tests {
    use super::*;
    #[test]
    fn prepared_sections_match_dynamic_bounds_after_every_mutator() {
        let sections = vec![
            app_search::section(640., 480.),
            quick_controls::Panel::section(640., 480.),
        ];
        let nominal = sections.iter().map(|s| s.depth).collect::<Vec<_>>();
        let base = BorderField::new(640., 480., BorderSpec::default())
            .unwrap()
            .with_sections(sections, 40.)
            .unwrap();
        for p in [0., 0.2, 0.5, 1.] {
            for free in [false, true] {
                let mut f = base
                    .clone()
                    .with_section_depths(&nominal.iter().map(|d| d * p).collect::<Vec<_>>())
                    .unwrap();
                if free {
                    f = f.with_free_section(0, [320., 240.], [200., 100.]).unwrap();
                }
                let mut dynamic = f.clone();
                dynamic.sample_extent = [-1., -1.];
                for y in (0..480).step_by(7) {
                    for x in (0..640).step_by(11) {
                        assert_eq!(
                            f.sample(x as f64 + 0.25, y as f64 + 0.5).to_bits(),
                            dynamic.sample(x as f64 + 0.25, y as f64 + 0.5).to_bits()
                        );
                    }
                }
            }
        }
    }
}
