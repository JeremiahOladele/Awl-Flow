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

pub struct Reveal {
    edges: [Ease; 4],
}
impl Default for Reveal {
    fn default() -> Self {
        Self {
            edges: [Ease::new(0., 0.08); 4],
        }
    }
}
impl Reveal {
    pub fn update(&mut self, contact: [bool; 4], captured: bool, dt: f64) -> bool {
        let old = self.values();
        for (edge, contact) in self.edges.iter_mut().zip(contact) {
            if !captured {
                edge.target(if contact { 1. } else { 0. });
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
    #[test]
    fn finite_reveal_reverses_without_jump_and_capture_keeps_it_open() {
        let mut r = Reveal::default();
        r.update([false, false, false, true], false, 0.05);
        let mid = r.values();
        assert!(mid[3] > 0. && mid[3] < 1.);
        r.update([false; 4], true, 0.2);
        assert_eq!(r.values()[3], 1.);
        r.update([false; 4], false, 0.);
        assert_eq!(r.values()[3], 1.);
        r.update([false; 4], false, 0.2);
        assert_eq!(r.values(), [0.; 4]);
        assert!(!r.active());
        assert!(!r.update([false; 4], false, 1.));
    }
}
