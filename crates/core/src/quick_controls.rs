//! Geometry shared by right-edge input, field and drawing.
use crate::{Edge, Section, ui_motion::Ease};
pub const ID: &str = "__awl_quick_controls";
pub const WIDTH: f32 = 74.;
/// Shared visible section and physical edge activation span.
pub fn half_height(h: f64) -> f64 {
    160f64.min((h / 2. - 8.).max(1.))
}
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub bounds: [f32; 4],
    pub tracks: [[f32; 4]; 2],
    pub values: [Option<u8>; 2],
    pub held: Option<usize>,
    pub scale: f32,
    pub emphasis: [f32; 2],
}
pub struct Panel {
    pub growth: Ease,
    pub values: [Option<u8>; 2],
    pub held: Option<usize>,
    opened: bool,
    emphasis: [Ease; 2],
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            growth: Ease::new(0., 0.16),
            values: [None, None],
            held: None,
            opened: false,
            emphasis: [Ease::new(0., 0.12); 2],
        }
    }
}
/// The app's right-edge section. At rest it is the slim span; as the drawer
/// opens it widens to the drawer's full height. Nominal depth reserves the
/// full drawer (owner-approved permanent reservation, 2026-12-01), so a pull
/// never resizes the right strip. Actual depth comes from [`depth`].
pub fn reserved_section(w: f64, h: f64, drawer: f64) -> Section {
    let slim = Panel::section(w, h);
    // Reach full height early so drawer content is never clipped by the span.
    let t = (drawer * 3.).clamp(0., 1.);
    let t = t * t * (3. - 2. * t);
    let top = crate::system_panel::DRAWER_MARGIN;
    let bottom = (h - top).max(top + 1.);
    Section {
        from: slim.from + (top - slim.from) * t,
        to: slim.to + (bottom - slim.to) * t,
        depth: crate::system_panel::drawer_width(w).max(slim.depth),
        ..slim
    }
}
/// Actual depth of the reserved section for slim growth and drawer openness.
pub fn depth(growth: f32, drawer: f64, w: f64) -> f64 {
    (WIDTH as f64 * f64::from(growth))
        .max(crate::system_panel::drawer_width(w) * drawer.clamp(0., 1.))
}
impl Panel {
    pub fn section(w: f64, h: f64) -> Section {
        let half = half_height(h);
        Section {
            id: ID.into(),
            edge: Edge::Right,
            from: h / 2. - half,
            to: h / 2. + half,
            depth: (WIDTH as f64).min(w),
            corner_radius: 18.,
            label: String::new(),
        }
    }
    pub fn observe(&mut self, x: f32, y: f32, w: f32, h: f32, exact_edge: bool) -> bool {
        let old = self.growth.active();
        let before = self.growth.value;
        if self.held.is_none() {
            let trigger = exact_edge && (y - h / 2.).abs() <= half_height(h as f64) as f32;
            let keep = (self.growth.value > 0. || self.opened)
                && x >= w - WIDTH - 12.
                && x < w + 1.
                && (y - h / 2.).abs() <= 168f32.min(h / 2.);
            self.opened = trigger || keep;
            self.growth.target(if self.opened { 1. } else { 0. });
        }
        let view = self.view(w, h, 1.);
        for lane in 0..2 {
            let hover = view.as_ref().is_some_and(|v| {
                let c = v.thumb(lane);
                self.values[lane].is_some() && (x - c[0]).hypot(y - c[1]) <= 16.
            });
            self.emphasis[lane].target(if self.held == Some(lane) {
                1.
            } else if hover {
                0.5
            } else {
                0.
            });
        }
        (!old && self.growth.active())
            || before != self.growth.value
            || self.emphasis.iter().any(Ease::active)
    }
    pub fn advance(&mut self, dt: f64) -> bool {
        self.growth.advance(dt);
        for lane in 0..2 {
            if self.held == Some(lane) {
                self.emphasis[lane].target(1.);
            }
            self.emphasis[lane].advance(dt);
        }
        self.growth.active() || self.emphasis.iter().any(Ease::active)
    }
    pub fn view(&self, w: f32, h: f32, scale: f32) -> Option<View> {
        if self.growth.value <= 0. {
            return None;
        }
        let height = 320f32.min(h - 16.);
        let top = (h - height) / 2.;
        let x = w - WIDTH * self.growth.value + WIDTH / 2.;
        let lane = (height - 44.) / 2.;
        let tracks = std::array::from_fn(|i| {
            [
                (x - 13.) * scale,
                (top + 14. + i as f32 * (lane + 16.)) * scale,
                (x + 13.) * scale,
                (top + 14. + i as f32 * (lane + 16.) + lane) * scale,
            ]
        });
        Some(View {
            bounds: [
                (w - WIDTH * self.growth.value) * scale,
                top * scale,
                w * scale,
                (top + height) * scale,
            ],
            tracks,
            values: self.values,
            held: self.held,
            scale,
            emphasis: self.emphasis.map(|v| v.value),
        })
    }
}
impl View {
    pub fn hit(&self, x: f32, y: f32) -> Option<usize> {
        self.tracks.iter().position(|r| {
            x >= r[0] - 5. * self.scale
                && x <= r[2] + 5. * self.scale
                && y >= r[1] - 4. * self.scale
                && y <= r[3] + 4. * self.scale
        })
    }
    pub fn value_at(&self, lane: usize, y: f32) -> u8 {
        let r = self.tracks[lane];
        let pad = 13. * self.scale;
        ((1. - (y - r[1] - pad) / (r[3] - r[1] - 2. * pad).max(1.)).clamp(0., 1.) * 100.).round()
            as u8
    }
    pub fn thumb(&self, lane: usize) -> [f32; 2] {
        let r = self.tracks[lane];
        let pad = 13. * self.scale;
        [
            (r[0] + r[2]) / 2.,
            r[3] - pad - (r[3] - r[1] - 2. * pad) * self.values[lane].unwrap_or(0) as f32 / 100.,
        ]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closed_panel_has_no_border_bulge_and_full_span_triggers() {
        use crate::{BorderField, BorderSpec};
        let base = BorderField::new(
            800.,
            600.,
            BorderSpec {
                thickness: 12.,
                edge_thickness: None,
                inner_corner_radius: 20.,
                end_fillet: 20.,
                border_box_corner_radius: 0.,
                gaps: vec![],
                legacy_bar: None,
            },
        )
        .unwrap();
        let closed = base
            .clone()
            .with_sections(vec![Panel::section(800., 600.)], 40.)
            .unwrap()
            .with_section_depths(&[0.])
            .unwrap();
        for y in 100..500 {
            for x in 760..800 {
                assert_eq!(
                    base.sample(x as f64, y as f64),
                    closed.sample(x as f64, y as f64)
                );
            }
        }
        for y in [140., 160., 300., 440., 460.] {
            let mut p = Panel::default();
            assert!(p.observe(799., y, 800., 600., true));
        }
        for y in [139., 461.] {
            assert!(!Panel::default().observe(799., y, 800., 600., true));
        }
    }
    #[test]
    fn knob_hover_drag_and_leave_settle() {
        let mut p = Panel::default();
        p.values = [Some(75), Some(60)];
        p.observe(799., 300., 800., 600., true);
        p.advance(1.);
        let c = p.view(800., 600., 1.).unwrap().thumb(0);
        assert!(p.observe(c[0], c[1], 800., 600., false));
        assert!(p.advance(0.06));
        let mid = p.view(800., 600., 1.).unwrap().emphasis[0];
        assert!(mid > 0. && mid < 0.5);
        p.advance(1.);
        assert_eq!(p.view(800., 600., 1.).unwrap().emphasis[0], 0.5);
        p.held = Some(0);
        p.advance(1.);
        assert_eq!(p.view(800., 600., 1.).unwrap().emphasis[0], 1.);
        p.held = None;
        p.observe(750., 300., 800., 600., false);
        assert!(!p.advance(1.));
        assert_eq!(p.view(800., 600., 1.).unwrap().emphasis[0], 0.);
    }
    #[test]
    fn activation_requires_center_edge_and_drag_values_clamp() {
        let mut p = Panel::default();
        assert!(!p.observe(799., 100., 800., 600., true));
        assert!(!p.observe(790., 300., 800., 600., false));
        assert!(p.observe(799., 300., 800., 600., true));
        p.growth.advance(1.);
        for scale in [1., 1.25, 1.5, 2.] {
            let v = p.view(800., 600., scale).unwrap();
            assert_eq!(v.value_at(0, -1000.), 100);
            assert_eq!(v.value_at(0, 9999.), 0);
            let r = v.tracks[0];
            assert_eq!(v.hit((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.), Some(0));
        }
        p.held = Some(0);
        p.observe(0., 0., 800., 600., false);
        p.growth.advance(1.);
        assert_eq!(p.growth.value, 1.);
        p.held = None;
        p.observe(0., 0., 800., 600., false);
        p.growth.advance(1.);
        assert_eq!(p.growth.value, 0.);
    }
}
