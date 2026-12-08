//! Geometry shared by right-edge input, field and drawing.
use crate::{Edge, Section, ui_motion::Ease};
pub const ID: &str = "__awl_quick_controls";
/// Strip width (AWL_120 D3, owner 2026-12-07: 74 → 60, the border wraps the
/// tracks tighter; tracks stay 26 wide with 17 DIP either side).
pub const WIDTH: f32 = 60.;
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
    /// Percentage label under each track while attached to the drawer, and
    /// its opacity (eases in over the drawer's first `LABEL_EASE` DIP).
    pub labels: [[f32; 4]; 2],
    pub label_alpha: f32,
}
/// Volume knob icon (QUICK_BROWSE_AND_SLIDER_ICONS.md): sound waves for a
/// level, 0 = muted (cross), 1..=3 waves; None when the level is unknown.
pub fn volume_waves(value: Option<u8>) -> Option<u8> {
    value.map(|v| match v {
        0 => 0,
        1..=33 => 1,
        34..=66 => 2,
        _ => 3,
    })
}
/// Full sun-ray length on the brightness knob, DIP.
pub const SUN_RAY: f32 = 3.;
/// Brightness knob ray length for a level: 0 at 0%, `SUN_RAY` at 100%.
pub fn sun_ray(value: u8) -> f32 {
    SUN_RAY * value.min(100) as f32 / 100.
}
/// Height reserved under each track for its percentage when attached.
pub const LABEL_H: f32 = 16.;
/// Drawer depth (DIP) over which the labels make room and fade in.
pub const LABEL_EASE: f32 = 40.;
pub struct Panel {
    /// Current drawer depth in DIP: the strip rides on the drawer's left edge
    /// and stays open while the drawer is visible (slice 3). 0 = no drawer.
    pub offset: f32,
    pub growth: Ease,
    pub values: [Option<u8>; 2],
    pub held: Option<usize>,
    opened: bool,
    emphasis: [Ease; 2],
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            offset: 0.,
            growth: Ease::spring(0., 0.16),
            values: [None, None],
            held: None,
            opened: false,
            emphasis: [Ease::new(0., 0.12); 2],
        }
    }
}
/// The drawer's own full-height right-edge section (slice 3).
pub const DRAWER_ID: &str = "__awl_system_drawer";
pub fn drawer_section(w: f64, h: f64) -> Section {
    let top = crate::system_panel::DRAWER_MARGIN;
    Section {
        id: DRAWER_ID.into(),
        edge: Edge::Right,
        from: top,
        to: (h - top).max(top + 2.),
        depth: crate::system_panel::drawer_width(w),
        corner_radius: 18.,
        label: String::new(),
    }
}
/// The app's slim volume/brightness section. It keeps its slim span and rides
/// on the drawer's left edge, so its nominal depth reserves drawer + strip
/// (<= 512 DIP: the drawer is capped at 438). The right strip is therefore
/// sized once and a pull never resizes it. `_drawer` is kept for callers.
pub fn reserved_section(w: f64, h: f64, _drawer: f64) -> Section {
    let slim = Panel::section(w, h);
    Section {
        depth: (crate::system_panel::drawer_width(w) + slim.depth).max(slim.depth),
        ..slim
    }
}
/// Slim-strip depth: the drawer's current depth plus the strip's own growth.
pub fn depth(growth: f32, drawer: f64, w: f64) -> f64 {
    drawer_depth(drawer, w) + WIDTH as f64 * f64::from(growth)
}
/// Drawer section depth at openness `drawer`.
pub fn drawer_depth(drawer: f64, w: f64) -> f64 {
    crate::system_panel::drawer_width(w) * drawer.clamp(0., 1. + crate::OVERSHOOT_ROOM)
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
                && x >= w - self.offset - WIDTH - 12.
                && x < w + 1.
                && (y - h / 2.).abs() <= 168f32.min(h / 2.);
            self.opened = trigger || keep || self.offset > 0.;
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
        let x = w - self.offset - WIDTH * self.growth.value + WIDTH / 2.;
        // Alone, the slim strip keeps its full tracks; attached to the drawer,
        // each track gives up LABEL_H for its percentage (owner, 2026-12-02).
        let attached = (self.offset / LABEL_EASE).clamp(0., 1.);
        let label = LABEL_H * attached;
        let lane = (height - 44. - 2. * label) / 2.;
        let track_top = |i: usize| top + 14. + i as f32 * (lane + 16. + label);
        let tracks = std::array::from_fn(|i| {
            [
                (x - 13.) * scale,
                track_top(i) * scale,
                (x + 13.) * scale,
                (track_top(i) + lane) * scale,
            ]
        });
        let labels = std::array::from_fn(|i| {
            let y = track_top(i) + lane;
            [
                (x - 22.) * scale,
                (y + 1.) * scale,
                (x + 22.) * scale,
                (y + 1. + LABEL_H) * scale,
            ]
        });
        Some(View {
            bounds: [
                (w - self.offset - WIDTH * self.growth.value) * scale,
                top * scale,
                (w - self.offset) * scale,
                (top + height) * scale,
            ],
            tracks,
            values: self.values,
            held: self.held,
            scale,
            emphasis: self.emphasis.map(|v| v.value),
            labels,
            label_alpha: attached,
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
    /// QUICK_BROWSE_AND_SLIDER_ICONS.md gates 3 and 4.
    #[test]
    fn knob_icons_follow_the_level() {
        for (v, waves) in [(0, 0), (1, 1), (33, 1), (34, 2), (66, 2), (67, 3), (100, 3)] {
            assert_eq!(volume_waves(Some(v)), Some(waves), "{v}");
        }
        assert_eq!(volume_waves(None), None);
        assert_eq!(sun_ray(0), 0.);
        assert_eq!(sun_ray(100), SUN_RAY);
        for v in 1..=100u8 {
            assert!(sun_ray(v) > sun_ray(v - 1), "{v}");
        }
    }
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
    fn attached_strip_labels_each_track_and_alone_is_unchanged() {
        let mut p = Panel::default();
        p.values = [Some(55), Some(70)];
        p.growth.value = 1.;
        let alone = p.view(1600., 900., 1.).unwrap();
        assert_eq!(alone.label_alpha, 0.);
        // Alone: the original full-length tracks.
        let height = 320f32;
        let top = (900. - height) / 2.;
        let lane = (height - 44.) / 2.;
        assert_eq!(alone.tracks[0][1], top + 14.);
        assert_eq!(alone.tracks[0][3], top + 14. + lane);
        assert_eq!(alone.tracks[1][3], top + 14. + 2. * lane + 16.);
        for scale in [1., 1.5, 2.] {
            p.offset = 438.;
            let v = p.view(1600., 900., scale).unwrap();
            assert_eq!(v.label_alpha, 1.);
            for lane in 0..2 {
                let (t, l) = (v.tracks[lane], v.labels[lane]);
                // Under its track, centred, inside the strip.
                assert!(l[1] >= t[3] && l[3] - l[1] >= 14. * scale);
                assert!(((l[0] + l[2]) - (t[0] + t[2])).abs() < 1e-3);
                assert!(l[0] >= v.bounds[0] && l[2] <= v.bounds[2]);
                assert!(l[3] <= v.bounds[3]);
                // The knob still reaches both ends and maps values the same way.
                assert_eq!(v.value_at(lane, -1e5), 100);
                assert_eq!(v.value_at(lane, 1e5), 0);
            }
            assert!(
                v.labels[0][3] <= v.tracks[1][1],
                "label clear of the next track"
            );
        }
        // The room eases in with the drawer instead of jumping.
        p.offset = LABEL_EASE / 2.;
        assert_eq!(p.view(1600., 900., 1.).unwrap().label_alpha, 0.5);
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
    /// AWL_120 D3 (owner chose 60 over the frozen 54): the strip hugs its
    /// 26-wide tracks.
    #[test]
    fn d3_strip_wraps_the_tracks_tightly() {
        assert_eq!(WIDTH, 60.);
        let mut p = Panel::default();
        p.values = [Some(40), Some(60)];
        p.growth.value = 1.;
        for scale in [1., 1.25, 1.5, 2.] {
            for offset in [0., 438.] {
                p.offset = offset;
                let v = p.view(1600., 900., scale).unwrap();
                for t in v.tracks {
                    assert!((t[2] - t[0] - 26. * scale).abs() < 1e-3, "track width kept");
                    assert!(t[0] >= v.bounds[0] && t[2] <= v.bounds[2]);
                    assert!(t[0] - v.bounds[0] <= 17. * scale + 1e-3);
                    assert!(v.bounds[2] - t[2] <= 17. * scale + 1e-3);
                }
            }
        }
    }
}
