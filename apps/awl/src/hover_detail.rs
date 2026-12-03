//! One runtime hover detail per monitor, using the existing section field and B4 drag.
use awl_core::{
    Edge, Section,
    home_dock::Hit,
    system_status::{Battery, Radio, Snapshot, Wifi},
    ui_motion::Ease,
};
pub const ID: &str = "__awl_hover";
pub const DEPTH: f64 = 260.;
pub const HEIGHT: f64 = 44.;
pub const DWELL_SECONDS: f64 = 0.2;
pub const CLOSE_GRACE_SECONDS: f64 = 0.15;
/// The Awl logo's detail title: the name and the version Awl was built with
/// (AWL_070.md H3).
pub fn logo_title() -> String {
    format!("{} v{}", awl_core::product::NAME, env!("CARGO_PKG_VERSION"))
}
#[cfg(test)]
#[test]
fn h3_logo_title_shows_the_version() {
    let t = logo_title();
    // AWL_FLOW_RENAME.md N1: "Awl Flow v<version>".
    assert_eq!(t, format!("Awl Flow v{}", env!("CARGO_PKG_VERSION")));
}
pub struct Detail {
    candidate: Option<(Hit, u64)>,
    close_pending: bool,
    shown_key: Option<(Hit, u64)>,
    pub deadline: Option<f64>,
    pub shown: Option<Hit>,
    pub text: String,
    pub y: f64,
    pub growth: Ease,
    pub metrics: Ease,
    /// Usage ring reveal, started once the panel finishes expanding.
    pub rings: Ease,
    pub close_window: Option<awl_platform::tracking::TrackedWindow>,
    name_depth: f64,
    pub depth: f64,
    pub usage: awl_core::usage::Reading,
    pub usage_target: Option<awl_platform::usage::Target>,
    measured_text: String,
    measured_usage: bool,
    measured_close: bool,
    measured_width: f64,
    fitted_text: String,
    /// The X close was accepted; dismiss once the window is gone or hidden.
    pub close_requested: bool,
    /// Hover target whose app was just closed via X; ignored until the
    /// pointer moves to something else, so the panel does not pop back.
    suppressed: Option<Hit>,
}
impl Default for Detail {
    fn default() -> Self {
        Self {
            candidate: None,
            close_pending: false,
            shown_key: None,
            deadline: None,
            shown: None,
            text: String::new(),
            y: 120.,
            growth: Ease::spring(0., 0.18),
            metrics: Ease::new(0., 0.18),
            rings: Ease::new(0., awl_core::usage::RINGS_SECONDS),
            close_window: None,
            name_depth: DEPTH,
            depth: DEPTH,
            usage: Default::default(),
            usage_target: None,
            measured_text: String::new(),
            measured_usage: false,
            measured_close: false,
            measured_width: 0.,
            fitted_text: String::new(),
            close_requested: false,
            suppressed: None,
        }
    }
}
impl Detail {
    /// Usage rings only for a running process (owner, 2026-12-01): a closed or
    /// not-running app shows its name only.
    pub fn usage_eligible(&self) -> bool {
        matches!(
            self.shown,
            Some(Hit::Logo | Hit::App(_) | Hit::CategoryApp(_, _) | Hit::BackgroundApp(_))
        ) && self.usage_target.is_some()
    }
    /// Advance the ring reveal: it runs only after the expansion completes and
    /// restarts from zero for every new usage panel. Returns true while moving.
    pub fn advance_rings(&mut self, dt: f64) -> bool {
        if self.has_usage() && self.metrics.value >= 1. {
            self.rings.target(1.);
            self.rings.advance(dt);
        } else if self.rings.value != 0. || self.rings.active() {
            self.rings = Ease::new(0., awl_core::usage::RINGS_SECONDS);
        }
        self.rings.active()
    }
    pub fn has_usage(&self) -> bool {
        self.usage_eligible() && (self.metrics.value > 0. || self.metrics.active())
    }
    pub fn enter_body(&mut self, inside: bool) -> bool {
        if inside && self.usage_eligible() && !self.has_usage() && self.growth.value > 0. {
            self.metrics.target(1.);
            return true;
        }
        false
    }
    pub fn height(&self) -> f64 {
        HEIGHT + (awl_core::usage::HEIGHT - HEIGHT) * f64::from(self.metrics.value)
    }
    pub fn fit(
        &mut self,
        renderer: &awl_render::Renderer,
        rail: f64,
        width: f64,
    ) -> Result<(), awl_platform::NativeError> {
        if self.measured_text != self.text
            || self.has_usage() != self.measured_usage
            || self.close_window.is_some() != self.measured_close
            || self.measured_width != width
        {
            self.measured_usage = self.has_usage();
            self.measured_close = self.close_window.is_some();
            self.measured_width = width;
            let maximum = if self.has_usage() {
                awl_core::usage::DEPTH
            } else {
                DEPTH
            };
            let available = (maximum.min(width)
                - rail
                - 20.
                - if self.close_window.is_some() { 22. } else { 0. })
            .max(1.);
            let (text, measured) = renderer.fit_detail_text(&self.text, available as f32)?;
            self.fitted_text = text;
            self.measured_text = self.text.clone();
            self.name_depth = (rail
                + 20.
                + f64::from(measured)
                + if self.close_window.is_some() { 22. } else { 0. })
            .min(DEPTH.min(width));
            self.depth = if self.has_usage() {
                maximum.min(width)
            } else {
                self.name_depth
            };
        }
        Ok(())
    }
    pub fn body_depth(&self, maximum: f64) -> f64 {
        (self.name_depth + (self.depth - self.name_depth) * f64::from(self.metrics.value))
            .min(maximum)
    }
    pub fn active_depth(&self, maximum: f64) -> f64 {
        self.body_depth(maximum) * f64::from(self.growth.value)
    }
    pub fn drag_pose(
        mut pose: awl_core::drag::FreeSection,
        rail: f64,
    ) -> awl_core::drag::FreeSection {
        // The attached section includes the border rail; a detached detail
        // carries only its visible text body and its padding.
        let inset = rail.min((pose.size[0] - 2.).max(0.));
        pose.center[0] += inset / 2.;
        pose.size[0] -= inset;
        pose
    }
    /// Retention joins the current source cell and detail body; native input
    /// remains the shared painted field, never a desktop-sized rectangle.
    pub fn retains(
        &self,
        p: [f64; 2],
        source: Option<[f64; 4]>,
        body: Option<[f64; 4]>,
        detached: bool,
    ) -> bool {
        if self.shown.is_none() || self.growth.value <= 0. {
            return false;
        }
        let Some(body) = body else {
            return false;
        };
        let inside = |r: [f64; 4]| p[0] >= r[0] && p[0] < r[2] && p[1] >= r[1] && p[1] < r[3];
        if inside(body) {
            return true;
        }
        !detached
            && source.is_some_and(|s| {
                inside([
                    s[0].min(body[0]),
                    s[1].min(body[1]),
                    s[2].max(body[2]),
                    s[3].max(body[3]),
                ])
            })
    }
    pub fn clickable(p: [f64; 2], body: Option<[f64; 4]>, rail: f64, detached: bool) -> bool {
        body.is_some_and(|mut b| {
            if !detached {
                b[0] = b[0].max(rail + 2.);
            }
            p[0] >= b[0] && p[0] < b[2] && p[1] >= b[1] && p[1] < b[3]
        })
    }
    /// The app closed through the detail X: collapse now, drop its process and
    /// window, and stay closed while the pointer remains on the same target.
    pub fn closed_by_x(&mut self) {
        self.suppressed = self.shown;
        self.close_requested = false;
        self.close_window = None;
        self.usage_target = None;
        self.candidate = None;
        self.deadline = None;
        self.close_pending = false;
        self.metrics.target(0.);
        self.growth.target(0.);
    }
    pub fn observe(&mut self, hit: Option<Hit>, revision: u64, now: f64, keep: bool) -> bool {
        if let Some(suppressed) = self.suppressed {
            if hit == Some(suppressed) {
                return false;
            }
            self.suppressed = None;
        }
        let key = match hit {
            Some(hit @ (Hit::App(_) | Hit::CategoryApp(_, _))) => Some((hit, revision)),

            Some(Hit::BackgroundApp(i)) => Some((Hit::BackgroundApp(i), revision)),
            Some(Hit::Logo) => Some((Hit::Logo, 0)),
            Some(Hit::Status(i)) => Some((Hit::Status(i), 0)),
            _ => None,
        };
        if let Some(key) = key {
            if self.shown_key == Some(key)
                && self.growth.value > 0.
                && (self.close_pending || self.deadline.is_none())
            {
                let changed = self.close_pending || self.candidate != Some(key);
                self.candidate = Some(key);
                self.close_pending = false;
                self.deadline = None;
                self.growth.target(1.);
                return changed;
            }
            if self.candidate == Some(key) && !self.close_pending {
                return false;
            }
            self.candidate = Some(key);
            self.close_pending = false;
            self.deadline = Some(now + DWELL_SECONDS);
            self.growth.target(0.);
            return true;
        }
        if keep && self.shown.is_some() {
            // A different pending source cannot keep the previous body alive.
            if self.deadline.is_some()
                && !self.close_pending
                && self.candidate.map(|c| c.0) != self.shown
            {
                self.candidate = None;
                self.close_pending = true;
                self.deadline = Some(now + CLOSE_GRACE_SECONDS);
                return true;
            }
            let changed = self.close_pending;
            self.close_pending = false;
            self.deadline = None;
            self.growth.target(1.);
            return changed;
        }
        if self.close_pending {
            return false;
        }
        let changed = self.candidate.take().is_some() || self.deadline.is_some();
        if self.shown.is_some() && self.growth.value > 0. {
            self.close_pending = true;
            self.deadline = Some(now + CLOSE_GRACE_SECONDS);
            return true;
        }
        self.deadline = None;
        self.growth.target(0.);
        changed
    }
    pub fn ready(&mut self, now: f64) -> Option<Hit> {
        if !self.deadline.is_some_and(|deadline| now >= deadline) {
            return None;
        }
        self.deadline = None;
        if self.close_pending {
            self.close_pending = false;
            self.candidate = None;
            self.growth.target(0.);
            return None;
        }
        let hit = self.candidate?.0;
        self.metrics = Ease::new(0., 0.18);
        self.close_window = None;
        self.usage_target = None;
        self.close_requested = false;
        self.shown = Some(hit);
        self.shown_key = self.candidate;
        self.growth.target(1.);
        Some(hit)
    }
}
/// Current body bounds, shared by coverage carving for paint and exact input.
pub fn coverage(
    section: &Section,
    depth: f64,
    free: Option<awl_core::drag::FreeSection>,
) -> Option<[f64; 4]> {
    if depth <= 0. {
        return None;
    }
    Some(if let Some(p) = free {
        [
            p.center[0] - p.size[0] / 2.,
            p.center[1] - p.size[1] / 2.,
            p.center[0] + p.size[0] / 2.,
            p.center[1] + p.size[1] / 2.,
        ]
    } else {
        [0., section.from, depth, section.to]
    })
}
pub fn compact(text: &str) -> String {
    let clean: String = text.chars().filter(|c| !c.is_control()).collect();
    if clean.chars().count() > 27 {
        clean.chars().take(26).chain(['…']).collect()
    } else {
        clean
    }
}
pub fn status_text(index: usize, state: &Snapshot) -> String {
    match index {
        0 => {
            let label = match state.wifi {
                Wifi::Unknown => "Wi-Fi unavailable",
                Wifi::Off => "Wi-Fi off",
                Wifi::Disconnected => "Wi-Fi disconnected",
                Wifi::Local => "No internet",
                Wifi::Constrained => "Limited internet",
                Wifi::Internet => "Internet connected",
            };
            if matches!(state.wifi, Wifi::Local | Wifi::Constrained | Wifi::Internet) {
                if let Some(network) = &state.network {
                    return format!("{network} · {label}");
                }
            }
            label.into()
        }
        1 => match state.bluetooth {
            Radio::Unknown => "Bluetooth unavailable",
            Radio::Off => "Bluetooth off",
            Radio::On => "Bluetooth on",
        }
        .into(),
        _ => {
            let mode = match state.battery {
                Battery::Unknown => "Battery unavailable",
                Battery::Absent => "No battery",
                Battery::Charging => "Charging",
                Battery::PluggedIn => "Plugged in",
                Battery::Discharging => "On battery",
                Battery::Idle => "Battery idle",
            };
            state
                .charge
                .map_or_else(|| mode.into(), |p| format!("{p}% · {mode}"))
        }
    }
}
pub fn sections(
    c: &awl_config::Config,
    w: f64,
    h: f64,
    detail: &Detail,
) -> Result<Vec<Section>, Box<dyn std::error::Error>> {
    let mut sections = super::power_section::sections(c, w, h)?;
    if c.home_dock {
        if sections.len() + 6 > 32 {
            return Err("Hover detail requires one of the existing 32 section slots".into());
        }
        sections.insert(
            sections.len() - 1,
            Section {
                id: awl_core::home_dock::OVERFLOW_ID.into(),
                edge: Edge::Left,
                from: 8.,
                to: (h - 8.).max(9.),
                depth: (awl_core::home_dock::OVERFLOW_DEPTH as f64).min(w),
                corner_radius: 12.,
                label: String::new(),
            },
        );
        sections.insert(
            sections.len() - 1,
            Section {
                id: super::background::ID.into(),
                edge: Edge::Left,
                from: 12.,
                to: (h - 12.).max(13.),
                depth: 400f64.min(w),
                corner_radius: 16.,
                label: String::new(),
            },
        );
        sections.insert(
            sections.len() - 2,
            Section {
                id: super::background::TITLE_ID.into(),
                edge: Edge::Left,
                from: 12.,
                to: 44.,
                depth: 400f64.min(w),
                corner_radius: 12.,
                label: String::new(),
            },
        );
        sections.insert(sections.len() - 3, awl_core::app_search::section(w, h));
        sections.insert(
            sections.len() - 3,
            awl_core::quick_controls::Panel::section(w, h),
        );
        let height = detail.height().min((h - 16.).max(1.));
        let y = detail.y.clamp(8. + height / 2., h - 8. - height / 2.);
        let index = sections.len() - 1;
        sections.insert(
            index,
            Section {
                id: ID.into(),
                edge: Edge::Left,
                from: y - height / 2.,
                to: y + height / 2.,
                depth: if detail.has_usage() {
                    awl_core::usage::DEPTH
                } else {
                    DEPTH
                }
                .min(w),
                corner_radius: 12.,
                label: if detail.growth.value > 0. {
                    if detail.measured_text == detail.text {
                        detail.fitted_text.clone()
                    } else {
                        compact(&detail.text)
                    }
                } else {
                    String::new()
                },
            },
        );
    }
    Ok(sections)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn usage_rings_reveal_after_expansion_and_restart_per_panel() {
        let mut d = Detail::default();
        d.observe(Some(Hit::App(1)), 1, 0., false);
        d.ready(DWELL_SECONDS);
        d.growth.advance(1.);
        d.usage_target = awl_platform::usage::current();
        assert!(!d.advance_rings(0.1), "no rings before usage expands");
        assert!(d.enter_body(true));
        d.metrics.advance(0.05);
        d.advance_rings(0.1);
        assert_eq!(d.rings.value, 0., "rings wait for the expansion");
        d.metrics.advance(1.);
        assert!(d.advance_rings(0.) || d.rings.active());
        assert!(d.advance_rings(0.3));
        let mid = d.rings.value;
        assert!(mid > 0. && mid < 1.);
        assert!(
            !awl_core::usage::ring_phase(mid).values,
            "no values mid-reveal"
        );
        assert!(!d.advance_rings(1.));
        assert_eq!(d.rings.value, 1.);
        assert!(awl_core::usage::ring_phase(d.rings.value).values);
        // A new target restarts the reveal from zero.
        d.observe(Some(Hit::App(2)), 1, 2., false);
        d.ready(2. + DWELL_SECONDS);
        d.advance_rings(0.1);
        assert_eq!(d.rings.value, 0.);
    }
    #[test]
    fn closing_the_app_via_x_dismisses_until_the_pointer_moves_on() {
        let mut d = Detail::default();
        d.observe(Some(Hit::App(3)), 7, 0., false);
        assert_eq!(d.ready(DWELL_SECONDS), Some(Hit::App(3)));
        d.growth.advance(1.);
        d.usage_target = awl_platform::usage::current();
        assert!(d.enter_body(true));
        d.metrics.advance(1.);
        d.close_requested = true;
        // The window went away: collapse immediately, no process kept.
        d.closed_by_x();
        assert!(!d.close_requested && d.usage_target.is_none() && d.close_window.is_none());
        d.growth.advance(1.);
        assert_eq!(d.growth.value, 0.);
        // Still on the same icon (even after a dock revision change): stays closed.
        assert!(!d.observe(Some(Hit::App(3)), 8, 1., false));
        assert_eq!(d.ready(1. + DWELL_SECONDS), None);
        assert_eq!(d.growth.value, 0.);
        // Moving on clears suppression; returning shows it again (name only).
        d.observe(None, 8, 2., false);
        d.observe(Some(Hit::App(3)), 8, 3., false);
        assert_eq!(d.ready(3. + DWELL_SECONDS), Some(Hit::App(3)));
        assert!(!d.usage_eligible(), "not running: no usage rings");
    }
    #[test]
    fn staged_metrics_require_body_and_reset_on_retarget() {
        for hit in [
            Hit::Logo,
            Hit::App(0),
            Hit::CategoryApp(awl_core::home_dock::Category::Favorites, 2),
            Hit::BackgroundApp(0),
        ] {
            let mut d = Detail::default();
            d.observe(Some(hit), 1, 0., false);
            assert_eq!(d.ready(DWELL_SECONDS), Some(hit));
            d.growth.advance(1.);
            assert_eq!(d.height(), HEIGHT);
            assert!(!d.has_usage());
            assert!(!d.enter_body(true), "no running process: name only");
            d.usage_target = awl_platform::usage::current();
            for _ in 0..20 {
                assert!(!d.enter_body(false));
            }
            assert!(!d.has_usage());
            assert!(d.enter_body(true));
            assert!(d.has_usage());
            let mut last = HEIGHT;
            for _ in 0..12 {
                d.metrics.advance(1. / 60.);
                assert!(d.height() >= last && d.height() <= awl_core::usage::HEIGHT);
                last = d.height();
            }
            assert_eq!(d.height(), awl_core::usage::HEIGHT);
            assert!(!d.metrics.active());
            // Returning to source retains this expansion, preventing oscillation.
            assert!(!d.enter_body(false));
            assert_eq!(d.height(), awl_core::usage::HEIGHT);
            d.observe(Some(Hit::App(9)), 1, 1., false);
            assert_eq!(d.ready(1. + DWELL_SECONDS), Some(Hit::App(9)));
            assert_eq!(d.height(), HEIGHT);
            assert!(!d.has_usage());
        }
        let mut d = Detail::default();
        d.observe(Some(Hit::Status(2)), 0, 0., false);
        d.ready(DWELL_SECONDS);
        d.growth.advance(1.);
        assert!(!d.enter_body(true));
        assert_eq!(d.height(), HEIGHT);
    }
    #[test]
    fn bridge_paths_speeds_grace_retarget_and_retention_only() {
        let placements = [
            ([8., 210., 36., 238.], [0., 202., 180., 246.]),
            ([340., 8., 368., 36.], [328., 0., 380., 180.]),
            ([340., 444., 368., 472.], [328., 300., 380., 480.]),
        ];
        for scale in [1., 1.25, 1.5] {
            for (source, body) in placements {
                for duration in [0.04, 0.12, 0.4, 1.] {
                    for diagonal in [false, true] {
                        let hit = Hit::App(0);
                        let mut d = Detail::default();
                        d.observe(Some(hit), 1, 0., false);
                        d.ready(0.2);
                        d.growth.advance(1.);
                        let start = [(source[0] + source[2]) / 2., (source[1] + source[3]) / 2.];
                        let end = [
                            (body[0] + body[2]) / 2.,
                            if diagonal {
                                body[1] + (body[3] - body[1]) * 0.65
                            } else {
                                (body[1] + body[3]) / 2.
                            },
                        ];
                        for step in 0..=40 {
                            let t = step as f64 / 40.;
                            let p = [
                                ((start[0] * (1. - t) + end[0] * t) * scale) / scale,
                                ((start[1] * (1. - t) + end[1] * t) * scale) / scale,
                            ];
                            let keep = d.retains(p, Some(source), Some(body), false);
                            assert!(keep);
                            assert!(!d.observe(None, 1, 1. + duration * t, keep));
                            assert_eq!(d.growth.value, 1.);
                            assert!(d.deadline.is_none());
                        }
                        assert!(d.observe(Some(Hit::App(1)), 1, 3., true));
                        assert_eq!(d.deadline, Some(3. + DWELL_SECONDS));
                        d.growth.advance(1.);
                        assert_eq!(d.growth.value, 0.);
                        assert_eq!(d.ready(3. + DWELL_SECONDS), Some(Hit::App(1)));
                        d.growth.advance(1.);
                        assert!(d.observe(None, 1, 4., false));
                        d.ready(4. + CLOSE_GRACE_SECONDS - 0.001);
                        d.growth.advance(1.);
                        assert_eq!(d.growth.value, 1.);
                        assert!(d.observe(Some(Hit::App(1)), 1, 4.1, false));
                        assert!(d.deadline.is_none());
                        assert_eq!(d.growth.value, 1.);
                        d.observe(None, 1, 5., false);
                        d.ready(5. + CLOSE_GRACE_SECONDS);
                        d.growth.advance(1.);
                        assert_eq!(d.growth.value, 0.);
                    }
                }
            }
        }
        assert!(!Detail::clickable(
            [40., 224.],
            Some([0., 202., 180., 246.]),
            46.8,
            false
        ));
        assert!(Detail::clickable(
            [100., 224.],
            Some([0., 202., 180., 246.]),
            46.8,
            false
        ));
        assert!(!Detail::clickable(
            [600., 300.],
            Some([0., 202., 180., 246.]),
            46.8,
            false
        ));
    }
    #[test]
    fn source_bridge_keeps_app_category_and_status_until_pointer_leaves() {
        for hit in [
            Hit::App(0),
            Hit::CategoryApp(awl_core::home_dock::Category::Favorites, 0),
            Hit::Status(0),
            Hit::Status(1),
            Hit::Status(2),
        ] {
            let mut d = Detail::default();
            d.observe(Some(hit), 1, 0., false);
            assert_eq!(d.ready(0.2), Some(hit));
            d.growth.advance(1.);
            let source = Some([8., 210., 36., 238.]);
            let body = Some([0., 202., 170., 246.]);
            for x in 22..160 {
                let keep = d.retains([x as f64, 224.], source, body, false);
                assert!(keep);
                assert!(!d.observe(None, 1, 0.5, keep));
                assert_eq!(d.shown, Some(hit));
                assert_eq!(d.growth.value, 1.);
            }
            assert!(!d.retains([220., 300.], source, body, false));
            assert!(d.observe(None, 1, 1., false));
            d.ready(1. + CLOSE_GRACE_SECONDS);
            d.growth.advance(1.);
            assert_eq!(d.growth.value, 0.);
            d.growth.target(1.);
            d.growth.advance(1.);
            assert!(!d.retains([24., 224.], source, Some([200., 202., 350., 246.]), true));
            assert!(d.retains([240., 224.], source, Some([200., 202., 350., 246.]), true));
            assert!(d.observe(Some(Hit::Status(2)), 2, 2., true));
        }
    }
    #[test]
    fn usage_panel_geometry_fits_height_and_dpi_matrix() {
        let c = awl_config::Config::load(None).unwrap();
        for height in [300., 360., 480., 600., 768., 900., 1080.] {
            for dpi in [96, 120, 144, 192] {
                let scale = dpi as f64 / 96.;
                for hit in [
                    Hit::Logo,
                    Hit::App(0),
                    Hit::BackgroundApp(0),
                    Hit::Status(2),
                ] {
                    for y in [-100., height / 2., height + 100.] {
                        let mut d = Detail::default();
                        d.y = y;
                        d.observe(Some(hit), 0, 0., false);
                        assert_eq!(d.ready(0.2), Some(hit));
                        d.growth.advance(1.);
                        d.usage_target = awl_platform::usage::current();
                        d.enter_body(true);
                        d.metrics.advance(1.);
                        d.text = "Generated detail".into();
                        let sections = sections(&c, 800., height, &d).unwrap();
                        let section = sections.iter().find(|s| s.id == ID).unwrap();
                        assert!(section.from >= 8. && section.to <= height - 8.);
                        let expected = if hit == Hit::Status(2) {
                            HEIGHT
                        } else {
                            awl_core::usage::HEIGHT
                        };
                        assert_eq!(section.to - section.from, expected);
                        let field = awl_core::BorderField::new(
                            800.,
                            height,
                            c.border_spec(800., height).unwrap(),
                        )
                        .unwrap()
                        .with_sections(sections, c.frame.merge_blend_radius)
                        .unwrap();
                        let b = awl_core::Rect {
                            x: 0,
                            y: 0,
                            width: (800. * scale) as i32,
                            height: (height * scale) as i32,
                        };
                        let shader = field.shader_snapshot(b, dpi).unwrap();
                        let label = shader.labels.iter().find(|l| l.detail).unwrap();
                        assert!(
                            ((label.bounds_physical[3] - label.bounds_physical[1]) as f64
                                - expected * scale)
                                .abs()
                                < 0.01
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn actual_app_and_status_hover_triggers_open_and_close() {
        for hit in [
            Hit::App(0),
            Hit::CategoryApp(awl_core::home_dock::Category::Home, 0),
            Hit::Status(0),
            Hit::Status(1),
            Hit::Status(2),
        ] {
            let mut d = Detail::default();
            assert!(d.observe(Some(hit), 0, 0., false));
            assert!(d.ready(0.2).is_some());
            d.growth.advance(1.);
            assert_eq!(d.growth.value, 1.);
            assert!(d.observe(None, 0, 1., false));
            d.ready(1. + CLOSE_GRACE_SECONDS);
            d.growth.advance(1.);
            assert_eq!(d.growth.value, 0.);
        }
        let c = awl_config::Config::load(None).unwrap();
        let view = crate::home_layout(
            &c,
            &awl_core::home_dock::Groups::default(),
            awl_core::Rect {
                x: 0,
                y: 0,
                width: 1600,
                height: 900,
            },
            96,
            &[],
        )
        .unwrap();
        if let Some(r) = view.clock {
            assert_eq!(
                view.hit((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.),
                None,
                "clock has no hover-detail action"
            );
        }
    }
    #[test]
    fn background_detail_uses_same_dwell_and_closes_on_leave() {
        let mut detail = Detail::default();
        detail.observe(Some(Hit::BackgroundApp(0)), 1, 0., false);
        assert_eq!(detail.ready(0.199), None);
        assert_eq!(detail.ready(0.2), Some(Hit::BackgroundApp(0)));
        detail.growth.advance(0.5);
        detail.observe(None, 1, 0.8, false);
        detail.ready(0.8 + CLOSE_GRACE_SECONDS);
        detail.growth.advance(0.5);
        assert_eq!(detail.growth.value, 0.);
    }
    #[test]
    fn dwell_retargets_cancels_and_fires_once_without_idle_animation() {
        let mut d = Detail::default();
        assert!(d.observe(Some(Hit::App(1)), 1, 0., false));
        assert!(!d.growth.active());
        assert_eq!(d.ready(0.1999), None);
        assert_eq!(d.ready(0.2), Some(Hit::App(1)));
        assert_eq!(d.ready(1.), None);
        assert!(!d.observe(None, 1, 1., true));
        assert!(d.observe(Some(Hit::App(1)), 2, 1., false));
        assert_eq!(d.ready(1.1999), None);
        assert!(d.observe(Some(Hit::Status(2)), 2, 1.5, false));
        assert_eq!(d.ready(1.6999), None);
        assert!(d.observe(None, 2, 1.7, false));
        assert_eq!(d.ready(3.), None);
        d.growth.advance(1.);
        assert!(!d.growth.active());
    }
    #[test]
    fn panel_clamps_grows_and_shared_drag_snaps_home() {
        let c = awl_config::Config::load(None).unwrap();
        let mut d = Detail::default();
        for y in [-100., 120., 1000.] {
            d.y = y;
            let sections = sections(&c, 640., 480., &d).unwrap();
            let i = sections.len() - 2;
            assert!(sections[i].from >= 8. && sections[i].to <= 472.);
            assert_eq!(sections[i].to - sections[i].from, HEIGHT);
        }
        d.y = 120.;
        d.text = "Synthetic app".into();
        d.observe(Some(Hit::App(0)), 0, 0., false);
        d.ready(0.2);
        assert!(d.growth.advance(0.09));
        // Spring envelope (SPRING_MOTION.md gate 2): past the start, at most
        // 12% beyond the target.
        assert!(d.growth.value > 0. && d.growth.value <= 1.12);
        d.growth.advance(0.2);
        assert_eq!(d.growth.value, 1.);
        let sections = sections(&c, 640., 480., &d).unwrap();
        let i = sections.len() - 2;
        let field = awl_core::BorderField::new(640., 480., c.border_spec(640., 480.).unwrap())
            .unwrap()
            .with_sections(sections, c.frame.merge_blend_radius)
            .unwrap();
        let (_, pose) = field.section_at(180., 120., 0.).unwrap();
        let mut drag = awl_core::drag::SectionDrag::new(i + 2);
        drag.press(i, [180., 120.], pose);
        assert!(drag.move_to([280., 220.], 6.));
        assert!(drag.apply(field.clone()).unwrap().sample(280., 220.) < 0.);
        drag.return_home(i);
        for _ in 0..90 {
            drag.advance(1. / 60.);
        }
        assert!(drag.free[i].is_none());
        d.observe(None, 0, 1., false);
        d.ready(1. + CLOSE_GRACE_SECONDS);
        d.growth.advance(0.2);
        assert_eq!(d.growth.value, 0.);
        assert!(!d.growth.active());
    }
    #[test]
    fn status_text_never_invents_network_or_charge_and_is_bounded() {
        let mut s = Snapshot::default();
        assert_eq!(status_text(0, &s), "Wi-Fi unavailable");
        assert_eq!(status_text(2, &s), "Battery unavailable");
        s.wifi = Wifi::Local;
        s.network = Some("Fixture network".into());
        assert_eq!(status_text(0, &s), "Fixture network · No internet");
        s.battery = Battery::Charging;
        s.charge = Some(64);
        assert_eq!(status_text(2, &s), "64% · Charging");
        assert!(compact(&"X".repeat(80)).chars().count() <= 27);
    }
}

#[cfg(test)]
mod native_tests {
    use super::*;
    use awl_core::{BorderField, FrameGeometry, Rect, drag::SectionDrag};
    fn field(c: &awl_config::Config, d: &Detail, drag: &SectionDrag) -> BorderField {
        let sections = sections(c, 640., 480., d).unwrap();
        let depths: Vec<_> = sections
            .iter()
            .map(|s| {
                if s.id == ID {
                    d.active_depth(s.depth)
                } else if s.id == crate::power_section::ID {
                    0.
                } else {
                    s.depth
                }
            })
            .collect();
        drag.apply(
            BorderField::new(640., 480., c.border_spec(640., 480.).unwrap())
                .unwrap()
                .with_sections(sections, c.frame.merge_blend_radius)
                .unwrap()
                .with_section_depths(&depths)
                .unwrap(),
        )
        .unwrap()
    }
    #[test]
    #[ignore = "native synthetic hover growth/drag/text and marked idle; no app names or SSIDs"]
    fn native_detail_growth_drag_and_idle() {
        let _apartment = awl_platform::Apartment::new().unwrap();
        awl_platform::register_class().unwrap();
        let c = awl_config::Config::load(None).unwrap();
        let b = Rect {
            x: 0,
            y: 0,
            width: 640,
            height: 480,
        };
        let overlay = awl_platform::Overlay::new(awl_platform::Monitor {
            name: "Awl synthetic hover detail".into(),
            bounds: b,
            work: b,
        })
        .unwrap();
        let mut d = Detail::default();
        d.y = 180.;
        d.text = "Fixture network · No internet".into();
        let count = sections(&c, 640., 480., &d).unwrap().len();
        let i = count - 2;
        let mut drag = SectionDrag::new(count);
        let initial = field(&c, &d, &drag);
        let frame = FrameGeometry::from_field(b, 96, &initial).unwrap();
        let old = BorderField::new(640., 480., c.border_spec(640., 480.).unwrap())
            .unwrap()
            .with_sections(
                crate::power_section::sections(&c, 640., 480.).unwrap(),
                c.frame.merge_blend_radius,
            )
            .unwrap();
        let old_frame = FrameGeometry::from_field(b, 96, &old).unwrap();
        let bytes = |f: &FrameGeometry| {
            f.strips
                .iter()
                .map(|r| r.width as u64 * r.height as u64 * 4)
                .sum::<u64>()
        };
        println!(
            "hover_plane_bytes_before={} after={} rectangles={:?}",
            bytes(&old_frame),
            bytes(&frame),
            frame.strips
        );
        let mut renderer = awl_render::Renderer::new().unwrap();
        assert!(renderer.gpu_active());
        renderer.frame_underlay = true;
        d.fit(
            &renderer,
            c.frame
                .border_left_thickness
                .unwrap_or(c.frame.border_thickness),
            640.,
        )
        .unwrap();
        let (_, narrow) = renderer.fit_detail_text("iii", 180.).unwrap();
        let (_, wide) = renderer.fit_detail_text("WWW", 180.).unwrap();
        assert!(
            wide > narrow,
            "fit must use glyph widths, not character count"
        );
        let (truncated, fitted) = renderer.fit_detail_text(&"W".repeat(80), 180.).unwrap();
        assert!(fitted <= 180. && truncated.ends_with('\u{2026}'));
        let color = [8. / 255., 8. / 255., 8. / 255., 1.];
        let mut scene = renderer
            .attach_field(
                overlay.hwnd,
                &frame,
                &initial.shader_snapshot(b, 96).unwrap(),
                color,
            )
            .unwrap();
        let ids = scene.surface_ids();
        d.observe(Some(Hit::Status(0)), 0, 0., false);
        assert_eq!(d.ready(0.199), None);
        d.ready(0.2);
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/hover-detail-review");
        std::fs::create_dir_all(&out).unwrap();
        for n in 0..12 {
            d.growth.advance(1. / 60.);
            let f = field(&c, &d, &drag);
            let snapshot = f.shader_snapshot(b, 96).unwrap();
            renderer
                .update_scene(&mut scene, &frame, &snapshot, color)
                .unwrap();
            assert_eq!(scene.surface_ids(), ids);
            if n == 2 || n == 11 {
                renderer
                    .export_shader_frame(
                        &frame,
                        &snapshot,
                        color,
                        &out.join(format!("grow-{n}.bgra")),
                    )
                    .unwrap();
            }
        }
        assert!(!d.growth.active());
        assert_eq!(renderer.scene_rebuilds, 0);
        assert_eq!(renderer.empty_content_commits, 0);
        let f = field(&c, &d, &drag);
        let (hit, pose) = f.section_at(180., 180., 0.).unwrap();
        assert_eq!(hit, i);
        let pose = Detail::drag_pose(
            pose,
            c.frame
                .border_left_thickness
                .unwrap_or(c.frame.border_thickness),
        );
        drag.press(i, [180., 180.], pose);
        assert!(drag.move_to([260., 240.], 6.));
        drag.release(20.);
        let moved = field(&c, &d, &drag);
        assert!(moved.sample(260., 240.) < 0.);
        let moved_frame = moved.motion_frame(b, 96, &frame.strips).unwrap();
        renderer
            .update_scene(
                &mut scene,
                &moved_frame,
                &moved.shader_snapshot(b, 96).unwrap(),
                color,
            )
            .unwrap();
        renderer
            .export_shader_frame(
                &moved_frame,
                &moved.shader_snapshot(b, 96).unwrap(),
                color,
                &out.join("detached.bgra"),
            )
            .unwrap();
        let free_ids = scene.surface_ids();
        for step in 0..24 {
            let mut moved_drag = SectionDrag::new(count);
            moved_drag.free[i] = Some(awl_core::drag::FreeSection {
                center: [210. + step as f64, 230.],
                size: pose.size,
            });
            let f = field(&c, &d, &moved_drag);
            let motion = f.motion_frame(b, 96, &frame.strips).unwrap();
            renderer
                .update_scene(
                    &mut scene,
                    &motion,
                    &f.shader_snapshot(b, 96).unwrap(),
                    color,
                )
                .unwrap();
            assert_eq!(scene.surface_ids(), free_ids);
        }
        drag.return_home(i);
        for _ in 0..90 {
            drag.advance(1. / 60.);
        }
        assert!(drag.free[i].is_none());
        d.observe(None, 0, 1., false);
        d.ready(1. + CLOSE_GRACE_SECONDS);
        for _ in 0..12 {
            d.growth.advance(1. / 60.);
            let f = field(&c, &d, &drag);
            renderer
                .update_scene(
                    &mut scene,
                    &frame,
                    &f.shader_snapshot(b, 96).unwrap(),
                    color,
                )
                .unwrap();
        }
        assert!(!d.growth.active());
        assert_eq!(d.growth.value, 0.);
        assert_eq!(renderer.empty_content_commits, 0);
        let before = (renderer.presents, renderer.commits);
        println!(
            "HOVER_IDLE_BEGIN presents={} commits={} attached_rebuilds=0 empty_commits=0",
            before.0, before.1
        );
        std::thread::sleep(std::time::Duration::from_secs(10));
        assert_eq!(before, (renderer.presents, renderer.commits));
        println!(
            "HOVER_IDLE_END presents={} commits={} drag_surface_ids_stable=true",
            renderer.presents, renderer.commits
        );
    }
}
