//! Finite, interruptible eased UI motion; callers stop scheduling at settle.
// Hover tuning: timing bounds settle, gain/cap control visible elongation.
pub const HOVER_LEAD_SECONDS: f64 = 0.08;
pub const HOVER_TRAIL_SECONDS: f64 = 0.18;
pub const HOVER_STRETCH_GAIN: f32 = 1.6;
pub const HOVER_STRETCH_CAP_DIP: f32 = 48.;
use std::sync::atomic::{AtomicU32, Ordering};

/// Owner settings (CONFIG_SLIDERS.md): animation speed multiplier and
/// springiness (0 = no overshoot, 1 = the full spring). Stored as f32 bits;
/// the defaults (1.0, 1.0) give exactly the motion of 0.2.0.
static SPEED: AtomicU32 = AtomicU32::new(0x3F80_0000);
static SPRINGINESS: AtomicU32 = AtomicU32::new(0x3F80_0000);
pub fn set_speed(speed: f32) {
    SPEED.store(speed.clamp(0.25, 4.).to_bits(), Ordering::Relaxed);
}
pub fn speed() -> f32 {
    f32::from_bits(SPEED.load(Ordering::Relaxed))
}
pub fn set_springiness(k: f32) {
    SPRINGINESS.store(k.clamp(0., 1.).to_bits(), Ordering::Relaxed);
}
pub fn springiness() -> f32 {
    f32::from_bits(SPRINGINESS.load(Ordering::Relaxed))
}
/// `dt` as the motion sees it at animation speed `speed` (2.0 = twice as fast).
pub fn scaled_dt(dt: f64, speed: f32) -> f64 {
    dt.max(0.) * f64::from(speed)
}
fn ease_out(t: f32) -> f32 {
    1. - (1. - t).powi(3)
}
fn full_spring(t: f32) -> f32 {
    const DAMPING: f32 = 5.;
    const FREQUENCY: f32 = 7.;
    1. - (1. - t) * (-DAMPING * t).exp() * (FREQUENCY * t).cos()
}
/// Spring curve at springiness `k`: a blend of the plain ease-out (k = 0, no
/// overshoot) and the full spring (k = 1: one overshoot of about 9% near
/// t = 0.34, a tiny dip, exact settle). Never past the full spring's peak.
pub fn spring_curve_with(t: f32, k: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let k = k.clamp(0., 1.);
    (1. - k) * ease_out(t) + k * full_spring(t)
}
/// Spring curve at the owner's springiness (SPRING_MOTION.md).
pub fn spring_curve(t: f32) -> f32 {
    spring_curve_with(t, springiness())
}
/// Error function (Abramowitz–Stegun 7.1.26, error < 1.5e-7).
fn erf(x: f32) -> f32 {
    let sign = x.signum();
    let x = x.abs();
    let t = 1. / (1. + 0.327_591_1 * x);
    let poly = t
        * (0.254_829_6
            + t * (-0.284_496_74 + t * (1.421_413_8 + t * (-1.453_152_1 + t * 1.061_405_4))));
    sign * (1. - poly * (-x * x).exp())
}
/// Spread of the bell, as a fraction of the duration.
pub const BELL_SIGMA: f32 = 0.17;
/// Bell-curve speed (CONFIG_SLIDERS.md): the speed over time is a Gaussian
/// centred at the middle, so it starts slowly, is fastest halfway and eases
/// in gently. Exactly 0 at 0 and 1 at 1; never overshoots.
pub fn bell_curve(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let scale = 1. / (BELL_SIGMA * std::f32::consts::SQRT_2);
    let edge = erf(0.5 * scale);
    ((erf((t - 0.5) * scale) + edge) / (2. * edge)).clamp(0., 1.)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Curve {
    EaseOut,
    Spring,
    Bell,
}
#[derive(Clone, Copy, Debug)]
pub struct Ease {
    pub value: f32,
    from: f32,
    target: f32,
    elapsed: f64,
    duration: f64,
    curve: Curve,
}
impl Ease {
    pub fn new(value: f32, duration: f64) -> Self {
        Self {
            value,
            from: value,
            target: value,
            elapsed: duration,
            duration,
            curve: Curve::EaseOut,
        }
    }
    /// Opening, resizing and expanding motion: overshoots and settles in the
    /// same duration. Never goes below 0 when both ends are at or above 0.
    pub fn spring(value: f32, duration: f64) -> Self {
        Self {
            curve: Curve::Spring,
            ..Self::new(value, duration)
        }
    }
    /// Bell-curve speed: slow start, fast middle, gentle landing.
    pub fn bell(value: f32, duration: f64) -> Self {
        Self {
            curve: Curve::Bell,
            ..Self::new(value, duration)
        }
    }
    pub fn target(&mut self, target: f32) {
        if self.target != target {
            self.from = self.value;
            self.target = target;
            self.elapsed = 0.;
        }
    }
    pub fn advance(&mut self, dt: f64) -> bool {
        if !self.active() {
            return false;
        }
        self.elapsed = (self.elapsed + scaled_dt(dt, speed())).min(self.duration);
        let t = (self.elapsed / self.duration) as f32;
        let eased = match self.curve {
            Curve::Spring => spring_curve(t),
            Curve::Bell => bell_curve(t),
            Curve::EaseOut => ease_out(t),
        };
        self.value = if self.elapsed >= self.duration {
            self.target
        } else {
            self.from + (self.target - self.from) * eased
        };
        if self.curve == Curve::Spring && self.from >= 0. && self.target >= 0. {
            self.value = self.value.max(0.);
        }
        self.active()
    }
    /// A spring stays active until its duration ends, even when it passes
    /// through the target on the way to its overshoot.
    pub fn active(&self) -> bool {
        self.value != self.target || (self.curve == Curve::Spring && self.elapsed < self.duration)
    }
}
#[derive(Default)]
pub struct DockMotion {
    tabs: [Option<TabMotion>; 8],
    power: Option<Ease>,
    initialized: bool,
    hover_rect: Option<[Ease; 4]>,
    hover_alpha: Option<Ease>,
    dock_shift: Option<Ease>,
    power_open: Option<Ease>,
    panel_open: Option<Ease>,
    actions: Option<[[Ease; 4]; 3]>,
    status: Option<[[Ease; 4]; 3]>,
    clock: Option<[Ease; 4]>,
}
struct TabMotion {
    height: Ease,
    selection: Ease,
    hover: Ease,
    items: std::collections::BTreeMap<usize, Ease>,
    growth: std::collections::BTreeMap<usize, Ease>,
    previous: Option<crate::home_dock::Tab>,
}
impl DockMotion {
    pub fn update(
        &mut self,
        mut target: crate::home_dock::Layout,
        dt: f64,
    ) -> (crate::home_dock::Layout, bool) {
        use crate::home_dock::Category;
        let fitted = target.clone();
        let s = target.scale;
        let shift = self.dock_shift.get_or_insert_with(|| Ease::spring(0., 0.2));
        shift.target(target.dock_shift);
        let mut active = shift.advance(dt);
        target.dock_shift = shift.value;
        target.outer[1] += shift.value - fitted.dock_shift;
        let mut y = target.outer[1] + target.spacing.start * s;
        let mut views = Vec::new();
        for category in Category::ALL {
            let candidate = target.tabs.iter().find(|t| t.category == category).cloned();
            let present = candidate.is_some();
            let Some(mut view) = candidate.or_else(|| {
                self.tabs[category.index()]
                    .as_ref()
                    .and_then(|m| m.previous.clone())
            }) else {
                continue;
            };
            let wanted = if present {
                view.bounds[3] - view.bounds[1]
            } else {
                0.
            };
            let expanded = present && view.selection > 0.5;
            let motion = self.tabs[category.index()].get_or_insert_with(|| TabMotion {
                height: Ease::spring(if self.initialized { 0. } else { wanted }, 0.20),
                selection: Ease::new(if self.initialized { 0. } else { view.selection }, 0.20),
                hover: Ease::new(0., 0.12),
                items: Default::default(),
                growth: Default::default(),
                previous: None,
            });
            motion.height.target(wanted);
            let height_active = motion.height.advance(dt);
            motion
                .selection
                .target(if present { view.selection } else { 0. });
            motion.hover.target(if present { view.hover } else { 0. });
            active |= height_active | motion.selection.advance(dt) | motion.hover.advance(dt);
            view.selection = motion.selection.value;
            view.hover = motion.hover.value;
            if view.items.is_empty() && height_active && present {
                if let Some(old) = &motion.previous
                    && old.panel.is_none()
                    && view.panel.is_none()
                {
                    view.items = old.items.clone();
                    view.slots = old.slots.clone();
                    view.first = old.first;
                    view.navigation = old.navigation;
                    view.item_hover = vec![0.; view.slots.len()];
                    // Filter stale category rows if a window disappeared or its identity resolved.
                    let keep: Vec<_> = view
                        .slots
                        .iter()
                        .enumerate()
                        .filter(|(_, slot)| {
                            target.categories.get(**slot).is_some_and(|c| {
                                (category == Category::Home
                                    && (!c.quick_access()
                                        || (*c == Category::Recent
                                            && !target
                                                .tabs
                                                .iter()
                                                .any(|t| t.category == Category::Recent))))
                                    || *c == category
                            })
                        })
                        .map(|(i, _)| i)
                        .collect();
                    view.items = keep.iter().map(|i| view.items[*i]).collect();
                    view.slots = keep.iter().map(|i| view.slots[*i]).collect();
                    view.item_hover = vec![0.; view.slots.len()];
                    let offset = view.bounds[1] - old.bounds[1];
                    for r in &mut view.items {
                        r[1] += offset;
                        r[3] += offset;
                    }
                    if let Some(r) = &mut view.navigation {
                        r[1] += offset;
                        r[3] += offset;
                    }
                }
            }
            if !present {
                view.items.clear();
                view.slots.clear();
                view.item_hover.clear();
                view.navigation = None;
            }
            motion.items.retain(|slot, _| view.slots.contains(slot));
            for (slot, hover) in view.slots.iter().zip(&mut view.item_hover) {
                let e = motion
                    .items
                    .entry(*slot)
                    .or_insert_with(|| Ease::new(0., 0.12));
                e.target(*hover);
                active |= e.advance(dt);
                *hover = e.value;
            }
            let shift = y - view.bounds[1];
            view.header[1] += shift;
            view.header[3] += shift;
            if view.panel.is_none() {
                for r in view.items.iter_mut().chain(view.navigation.iter_mut()) {
                    r[1] += shift;
                    r[3] += shift;
                }
            }
            view.bounds[1] = y;
            view.bounds[3] = y + motion.height.value;
            motion.growth.retain(|slot, _| view.slots.contains(slot));
            view.item_scale.clear();
            for (slot, row) in view.slots.iter().zip(&view.items) {
                let grow = motion
                    .growth
                    .entry(*slot)
                    .or_insert_with(|| Ease::spring(0., 0.18));
                grow.target(
                    if expanded && row[1] < view.panel.unwrap_or(view.bounds)[3] - 6. * s {
                        1.
                    } else {
                        0.
                    },
                );
                active |= grow.advance(dt);
                view.item_scale.push(grow.value);
            }
            if motion.height.value > 0. {
                // Gap also eases in/out when a category becomes visible/empty.
                y = view.bounds[3]
                    + target.spacing.gap
                        * s
                        * (motion.height.value / (view.header[2] - view.header[0])).min(1.);
                motion.previous = Some(view.clone());
                views.push(view);
            } else if !present {
                motion.previous = None;
            }
        }
        let power = self.power.get_or_insert_with(|| Ease::new(0., 0.12));
        power.target(target.power_hover);
        active |= power.advance(dt);
        target.power_hover = power.value;
        target.tabs = views;
        target.outer[3] = y;
        let open = self.power_open.get_or_insert_with(|| Ease::spring(0., 0.2));
        open.target(if target.power_open { 1. } else { 0. });
        active |= open.advance(dt);
        target.power_progress = open.value;
        let panel = self.panel_open.get_or_insert_with(|| Ease::spring(0., 0.2));
        panel.target(if target.power_open && target.power_fallback {
            1.
        } else {
            0.
        });
        active |= panel.advance(dt);
        target.panel_progress = panel.value;
        let actions = self
            .actions
            .get_or_insert_with(|| [target.power.map(|v| Ease::spring(v, 0.2)); 3]);
        for (rect, dest) in actions.iter_mut().zip(&mut target.power_actions) {
            let desired = if target.power_open {
                *dest
            } else {
                target.power
            };
            for (e, v) in rect.iter_mut().zip(desired) {
                e.target(v);
                active |= e.advance(dt);
            }
            *dest = rect.map(|e| e.value);
        }
        if let Some(destinations) = &mut target.status {
            let status = self
                .status
                .get_or_insert_with(|| destinations.map(|r| r.map(|v| Ease::spring(v, 0.2))));
            for (rect, dest) in status.iter_mut().zip(destinations) {
                for (e, v) in rect.iter_mut().zip(*dest) {
                    e.target(v);
                    active |= e.advance(dt);
                }
                *dest = rect.map(|e| e.value);
            }
        }
        if let Some(destination) = &mut target.clock {
            let clock = self
                .clock
                .get_or_insert_with(|| destination.map(|v| Ease::spring(v, 0.2)));
            for (e, v) in clock.iter_mut().zip(*destination) {
                e.target(v);
                active |= e.advance(dt);
            }
            *destination = clock.map(|e| e.value);
        } else {
            self.clock = None;
        }
        let destination = target.hover_rect().map(crate::home_dock::circle_rect);
        let alpha = self.hover_alpha.get_or_insert_with(|| Ease::new(0., 0.12));
        if let Some(rect) = destination {
            if self.hover_rect.is_none() || alpha.value == 0. {
                self.hover_rect = Some(rect.map(|v| Ease::new(v, 0.16)));
            }
            for (e, v) in self.hover_rect.as_mut().unwrap().iter_mut().zip(rect) {
                e.target(v);
            }
            let edges = self.hover_rect.as_mut().unwrap();
            let down = (rect[1] + rect[3]) > (edges[1].value + edges[3].value);
            // Leading edge arrives first; the trailing edge catches up finitely.
            edges[1].duration = if down {
                HOVER_TRAIL_SECONDS
            } else {
                HOVER_LEAD_SECONDS
            };
            edges[3].duration = if down {
                HOVER_LEAD_SECONDS
            } else {
                HOVER_TRAIL_SECONDS
            };
        }
        alpha.target(if destination.is_some() { 1. } else { 0. });
        active |= alpha.advance(dt);
        if let Some(rect) = &mut self.hover_rect {
            for e in rect.iter_mut() {
                active |= e.advance(dt);
            }
            let mut displayed = rect.map(|e| e.value);
            // Unequal edge velocities produce the travelling extension. Amplify
            // its amplitude, without extending either easing deadline. Purely
            // derived from current edges, so retargeting at dt=0 is continuous.
            let width = displayed[2] - displayed[0];
            let extension = (displayed[3] - displayed[1] - width).max(0.);
            let amplified = (extension * HOVER_STRETCH_GAIN).min(HOVER_STRETCH_CAP_DIP * s);
            let extra = (amplified - extension) / 2.;
            displayed[1] -= extra;
            displayed[3] += extra;
            target.hover_mark = (alpha.value > 0.).then_some(crate::home_dock::HoverMark {
                rect: displayed,
                opacity: alpha.value,
            });
        }
        if !active {
            // Finite endpoint is the fitted oracle, including power shift and
            // subpixel coordinates; decoration retains its settled hover mark.
            let mark = target.hover_mark;
            target = fitted;
            target.hover_mark = mark;
        }
        target.sync_aliases();
        self.initialized = true;
        (target, active)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// SPRING_MOTION.md gate 1.
    #[test]
    fn spring_overshoots_once_settles_on_time_and_never_goes_negative() {
        assert_eq!(spring_curve(0.), 0.);
        assert_eq!(spring_curve(1.), 1.);
        let peak = (0..=1000)
            .map(|i| spring_curve(i as f32 / 1000.))
            .fold(0f32, f32::max);
        assert!((1.05..=1.12).contains(&peak), "{peak}");
        assert!(
            f64::from(peak) <= 1. + crate::OVERSHOOT_ROOM,
            "fits the reserved room"
        );
        assert!((0..=1000).all(|i| spring_curve(i as f32 / 1000.) >= 0.));
        let mut open = Ease::spring(0., 0.2);
        open.target(1.);
        let mut t = 0.;
        while t < 0.2 - 1e-9 {
            assert!(open.active(), "active before the duration ends");
            // Land exactly on the target mid-flight: still active.
            open.value = 1.;
            open.advance(0.01);
            t += 0.01;
        }
        assert_eq!(open.value, 1.);
        assert!(!open.active() && !open.advance(1.));
        let mut close = Ease::spring(1., 0.2);
        close.target(0.);
        for _ in 0..40 {
            close.advance(0.005);
            assert!(close.value >= 0.);
        }
        assert_eq!(close.value, 0.);
        let mut plain = Ease::new(0., 1.);
        plain.target(1.);
        for (dt, expected) in [
            (0.25, 1. - 0.75f32.powi(3)),
            (0.25, 0.875),
            (0.25, 1. - 0.25f32.powi(3)),
        ] {
            plain.advance(dt);
            assert!((plain.value - expected).abs() < 1e-6);
        }
    }
    #[test]
    fn finite_ease_and_reversal_are_continuous() {
        let mut e = Ease::new(0., 0.2);
        e.target(100.);
        assert_eq!(e.value, 0.);
        e.advance(0.05);
        let mid = e.value;
        assert!(mid > 0. && mid < 100.);
        e.target(0.);
        assert_eq!(e.value, mid);
        e.advance(0.2);
        assert_eq!(e.value, 0.);
        assert!(!e.advance(1.));
    }
    #[test]
    fn dock_height_animates_and_keeps_closing_items_until_clipped() {
        let mut m = DockMotion::default();
        let mut s = crate::home_dock::State::default();
        let (a, _) = m.update(s.layout(39., 900., 1., 5).unwrap(), 0.);
        s.expanded = true;
        let (b, active) = m.update(s.layout(39., 900., 1., 5).unwrap(), 0.);
        assert_eq!(a.outer, b.outer);
        assert_eq!(b.selection, 0.);
        assert!(active);
        let (c, _) = m.update(s.layout(39., 900., 1., 5).unwrap(), 0.1);
        // Spring envelope (SPRING_MOTION.md gate 2): past the start, at most 12% beyond the target.
        assert!(c.outer[3] > a.outer[3] && c.outer[3] <= 285. + 0.12 * (285. - a.outer[3]));
        assert!(c.selection > 0. && c.selection < 1.);
        m.update(s.layout(39., 900., 1., 5).unwrap(), 0.2);
        s.expanded = false;
        let (d, active) = m.update(s.layout(39., 900., 1., 5).unwrap(), 0.);
        assert!(active && !d.items.is_empty());
        assert_eq!(d.selection, 1.);
        let (e, active) = m.update(s.layout(39., 900., 1., 5).unwrap(), 0.2);
        assert!(!active && e.items.is_empty());
        assert_eq!(e.selection, 0.);
    }
}

#[cfg(test)]
mod curve_tests {
    use super::*;
    /// CONFIG_SLIDERS.md gate C1 (pure; never touches the global settings).
    #[test]
    fn bell_curve_is_symmetric_monotonic_and_exact_at_the_ends() {
        assert_eq!(bell_curve(0.), 0.);
        assert_eq!(bell_curve(1.), 1.);
        assert!((bell_curve(0.5) - 0.5).abs() < 1e-4);
        let mut last = 0.;
        let mut fastest = (0., 0.);
        for i in 1..=1000 {
            let t = i as f32 / 1000.;
            let v = bell_curve(t);
            assert!(v >= last && v <= 1.);
            assert!(
                (v + bell_curve(1. - t) - 1.).abs() < 1e-4,
                "symmetric at {t}"
            );
            if v - last > fastest.1 {
                fastest = (t, v - last);
            }
            last = v;
        }
        assert!(
            (1. / 3. ..=2. / 3.).contains(&fastest.0),
            "speed peaks mid-way: {}",
            fastest.0
        );
        // Slow start: the first 10% of time covers well under 10% of the way.
        assert!(bell_curve(0.1) < 0.02);
        let mut e = Ease::bell(0., 1.6);
        e.target(1.);
        let mut t = 0.;
        while e.advance(1. / 60.) {
            t += 1. / 60.;
            assert!(e.value <= 1.);
        }
        assert!((t - 1.6f64).abs() < 2. / 60.);
        assert_eq!(e.value, 1.);
        assert!(!e.active());
    }
    /// Gate C3 (motion parts): springiness blend and speed scaling.
    #[test]
    fn springiness_blends_and_speed_scales() {
        for i in 0..=100 {
            let t = i as f32 / 100.;
            assert_eq!(spring_curve_with(t, 1.), full_spring(t));
            assert!((spring_curve_with(t, 0.) - ease_out(t)).abs() < 1e-6);
            assert!(spring_curve_with(t, 0.) <= 1.);
        }
        for step in 0..=20 {
            let k = step as f32 * 0.05;
            let peak = (0..=1000)
                .map(|i| spring_curve_with(i as f32 / 1000., k))
                .fold(0f32, f32::max);
            assert!(
                f64::from(peak) <= 1. + crate::OVERSHOOT_ROOM,
                "k {k} peak {peak}"
            );
            assert_eq!(spring_curve_with(1., k), 1.);
        }
        assert_eq!(scaled_dt(0.016, 2.), 0.032);
        assert_eq!(scaled_dt(0.016, 0.5), 0.008);
        assert_eq!(scaled_dt(-1., 2.), 0.);
        // The defaults are 0.2.0's motion.
        assert_eq!(speed(), 1.);
        assert_eq!(springiness(), 1.);
    }
}
