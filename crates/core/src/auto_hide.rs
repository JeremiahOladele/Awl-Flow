//! Event-driven edge contact with hysteresis, in physical monitor coordinates.
use crate::{Rect, ui_motion::Ease};

#[derive(Clone, Debug)]
pub struct EdgeContact {
    pub bounds: Rect,
    /// Clockwise: top, right, bottom, left. Includes control depth and a leave fringe.
    pub retention: [i32; 4],
    pub revealed: [bool; 4],
}
impl EdgeContact {
    pub fn move_to(&mut self, x: i32, y: i32) -> bool {
        let b = self.bounds;
        let inside = x >= b.x && x < b.right() && y >= b.y && y < b.bottom();
        let distance = [y - b.y, b.right() - 1 - x, b.bottom() - 1 - y, x - b.x];
        let old = self.revealed;
        for (i, d) in distance.into_iter().enumerate() {
            self.revealed[i] = inside && (d == 0 || (old[i] && d < self.retention[i]));
        }
        old != self.revealed
    }
}

/// Covered-edge reveal (AWL_131.md): opening springs over this long (at
/// Config speed 1, shaped by springiness); closing eases out quickly.
pub const REVEAL_OPEN_SECONDS: f64 = 0.32;
pub const REVEAL_CLOSE_SECONDS: f64 = 0.12;
pub struct Reveal {
    edges: [Ease; 4],
    /// Each edge's current target (0 hidden, 1 revealed).
    targets: [f32; 4],
}
impl Default for Reveal {
    fn default() -> Self {
        Self {
            edges: [Ease::new(0., REVEAL_CLOSE_SECONDS); 4],
            targets: [0.; 4],
        }
    }
}
impl Reveal {
    pub fn update(&mut self, contact: [bool; 4], captured: bool, dt: f64) -> bool {
        let old = self.values();
        for ((edge, target), contact) in self.edges.iter_mut().zip(&mut self.targets).zip(contact) {
            let want = if contact { 1. } else { 0. };
            if !captured && *target != want {
                // A new motion starts from where the edge is now: no jump.
                *edge = if contact {
                    Ease::spring(edge.value, REVEAL_OPEN_SECONDS)
                } else {
                    Ease::new(edge.value, REVEAL_CLOSE_SECONDS)
                };
                edge.target(want);
                *target = want;
            }
            edge.advance(dt);
        }
        old != self.values()
    }
    pub fn values(&self) -> [f32; 4] {
        self.edges.map(|e| e.value)
    }
    pub fn active(&self) -> bool {
        self.edges.iter().any(Ease::active)
    }
    pub fn visible(&self) -> bool {
        self.active() || self.values().iter().any(|x| *x > 0.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contact_requires_edge_then_retains_controls_until_leave() {
        let mut c = EdgeContact {
            bounds: Rect {
                x: -1600,
                y: -100,
                width: 1600,
                height: 900,
            },
            retention: [22, 22, 22, 70],
            revealed: [false; 4],
        };
        assert!(!c.move_to(-1580, 200));
        assert!(c.move_to(-1600, 200));
        assert_eq!(c.revealed, [false, false, false, true]);
        assert!(!c.move_to(-1540, 200));
        assert!(c.move_to(-1500, 200));
        assert_eq!(c.revealed, [false; 4]);
        for (point, edge) in [
            ((-800, -100), 0),
            ((-1, 200), 1),
            ((-800, 799), 2),
            ((-1600, 200), 3),
        ] {
            c.move_to(point.0, point.1);
            assert!(c.revealed[edge]);
            c.move_to(10, 10);
            assert_eq!(c.revealed, [false; 4]);
        }
    }
    /// AWL_131.md A2: the reveal springs open over 0.32 s (overshoot, then
    /// exactly 1) and closes within 0.12 s.
    #[test]
    fn a2_reveal_springs_open_and_closes_quickly() {
        let mut r = Reveal::default();
        let mut peak = 0f32;
        let mut t = 0.;
        let open = [false, false, false, true];
        while t < REVEAL_OPEN_SECONDS - 1e-9 {
            r.update(open, false, 1. / 120.);
            t += 1. / 120.;
            peak = peak.max(r.values()[3]);
            assert!(r.values()[3] >= 0.);
        }
        r.update(open, false, 1. / 120.);
        assert!(peak > 1., "overshoot at the default springiness: {peak}");
        assert_eq!(r.values()[3], 1.);
        assert!(!r.active());
        assert!(!r.update(open, false, 1. / 60.));
        let mut t = 0.;
        while t < REVEAL_CLOSE_SECONDS + 1e-9 {
            r.update([false; 4], false, 1. / 120.);
            t += 1. / 120.;
        }
        assert_eq!(r.values(), [0.; 4]);
        assert!(!r.active());
    }
    #[test]
    fn finite_reveal_reverses_without_jump_and_capture_keeps_it_open() {
        let mut r = Reveal::default();
        r.update([false, false, false, true], false, 0.05);
        let mid = r.values();
        assert!(mid[3] > 0. && mid[3] < 1.);
        // AWL_131.md: the open now takes 0.32 s, so the held step is 0.4 s.
        r.update([false; 4], true, 0.4);
        assert_eq!(r.values()[3], 1.);
        r.update([false; 4], false, 0.);
        assert_eq!(r.values()[3], 1.);
        r.update([false; 4], false, 0.2);
        assert_eq!(r.values(), [0.; 4]);
        assert!(!r.active());
        assert!(!r.update([false; 4], false, 1.));
    }
}
