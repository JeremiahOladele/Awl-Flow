//! Logo triple-click recognition using the owner's system double-click interval.
/// Brief paint-only logo vibration; hit geometry stays fixed and idle work stops.
pub struct Vibration {
    elapsed: f64,
}
impl Default for Vibration {
    fn default() -> Self {
        Self { elapsed: 0.18 }
    }
}
impl Vibration {
    pub fn click(&mut self) {
        self.elapsed = 0.;
    }
    pub fn advance(&mut self, dt: f64) -> f32 {
        self.elapsed = (self.elapsed + dt.max(0.)).min(0.18);
        let t = self.elapsed / 0.18;
        if !self.active() {
            return 0.;
        }
        (1.6 * (1. - t) * (t * std::f64::consts::TAU * 3.).sin()) as f32
    }
    pub fn active(&self) -> bool {
        self.elapsed < 0.18
    }
}
#[derive(Default)]
pub struct TripleClick {
    count: u8,
    last: Option<f64>,
}
impl TripleClick {
    pub fn reset(&mut self) {
        self.count = 0;
        self.last = None;
    }
    pub fn click(&mut self, now: f64, interval: f64) -> bool {
        if self
            .last
            .is_none_or(|last| now < last || now - last > interval)
        {
            self.count = 0;
        }
        self.last = Some(now);
        self.count += 1;
        if self.count == 3 {
            self.reset();
            true
        } else {
            false
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn logo_vibration_is_bounded_and_fully_stops() {
        let mut v = Vibration::default();
        assert!(!v.active());
        assert_eq!(v.advance(1.), 0.);
        v.click();
        let mut positive = false;
        let mut negative = false;
        for _ in 0..36 {
            let x = v.advance(0.005);
            assert!(x.abs() <= 1.6);
            positive |= x > 0.;
            negative |= x < 0.;
        }
        assert!(positive && negative);
        assert!(!v.active());
        assert_eq!(v.advance(1.), 0.);
        v.click();
        assert!(v.active());
    }
    #[test]
    fn reserved_logo_slot_routes_to_logo_and_compact_layout_hides_it() {
        use crate::home_dock::{Groups, Hit};
        let groups = Groups {
            status_enabled: true,
            ..Default::default()
        };
        let view = groups.layout(58.5, 900., 1., &[]).unwrap();
        let r = view.logo.unwrap();
        assert_eq!(
            view.hit((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.),
            Some(Hit::Logo)
        );
        assert!(groups.layout(58.5, 300., 1., &[]).unwrap().logo.is_none());
    }
    #[test]
    fn exactly_three_clicks_and_intervening_input_reset() {
        let mut c = TripleClick::default();
        assert!(!c.click(0., 0.5));
        assert!(!c.click(0.2, 0.5));
        assert!(c.click(0.4, 0.5));
        assert!(!c.click(0.5, 0.5));
        c.reset();
        assert!(!c.click(0.6, 0.5));
        assert!(!c.click(1.2, 0.5));
        assert!(!c.click(1.3, 0.5));
        assert!(c.click(1.4, 0.5));
    }
}
