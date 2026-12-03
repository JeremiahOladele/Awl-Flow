//! Finite hold activation; the shell supplies monotonic elapsed time.
use crate::home_dock::Hit;
#[derive(Default)]
pub struct Hold {
    target: Option<Hit>,
    elapsed: f64,
}
impl Hold {
    pub fn start(&mut self, target: Hit) {
        self.target = Some(target);
        self.elapsed = 0.;
    }
    pub fn cancel(&mut self) {
        self.target = None;
        self.elapsed = 0.;
    }
    pub fn active(&self) -> bool {
        self.target.is_some()
    }
    pub fn progress(&self) -> Option<(Hit, f32)> {
        self.target.map(|t| {
            (
                t,
                (self.elapsed
                    / if matches!(t, Hit::BackgroundApp(_)) {
                        2.
                    } else {
                        1.
                    })
                .min(1.) as f32,
            )
        })
    }
    pub fn advance(&mut self, dt: f64) -> Option<Hit> {
        let target = self.target?;
        self.elapsed += dt.max(0.);
        if self.elapsed
            >= if matches!(target, Hit::BackgroundApp(_)) {
                2.
            } else {
                1.
            }
        {
            self.cancel();
            Some(target)
        } else {
            None
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn background_requires_two_seconds_and_cancel_never_fires() {
        let mut h = Hold::default();
        h.start(Hit::BackgroundApp(4));
        assert_eq!(h.advance(1.), None);
        assert_eq!(h.progress().unwrap().1, 0.5);
        assert_eq!(h.advance(0.999), None);
        assert_eq!(h.advance(0.0011), Some(Hit::BackgroundApp(4)));
        assert_eq!(h.advance(5.), None);
        h.start(Hit::BackgroundApp(2));
        h.advance(1.9);
        h.cancel();
        assert_eq!(h.advance(5.), None);
    }
    #[test]
    fn requires_one_second_fires_once_and_cancels() {
        for target in [
            Hit::PowerAction(1),
            Hit::PowerAction(2),
            Hit::Status(0),
            Hit::Status(1),
            Hit::Status(2),
        ] {
            let mut h = Hold::default();
            h.start(target);
            assert_eq!(h.advance(0.999), None);
            assert!(h.progress().unwrap().1 < 1.);
            assert_eq!(h.advance(0.0011), Some(target));
            assert_eq!(h.advance(9.), None);
            h.start(target);
            h.advance(0.5);
            h.cancel();
            assert_eq!(h.advance(4.), None);
            h.start(target);
            assert_eq!(h.progress().unwrap().1, 0.);
        }
    }
}
