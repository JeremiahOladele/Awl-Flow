//! Public, identifier-free state used by the existing status worker and renderer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    pub weekday: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
}
impl Clock {
    pub fn lines(self) -> [String; 5] {
        let weekday = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
            .get(self.weekday as usize)
            .copied()
            .unwrap_or("---");
        [
            weekday.into(),
            format!("{:02}", self.day),
            format!(
                "{:02}",
                if self.hour % 12 == 0 {
                    12
                } else {
                    self.hour % 12
                }
            ),
            format!("{:02}", self.minute),
            if self.hour >= 12 { "pm" } else { "am" }.into(),
        ]
    }
}
/// Rolling clock line (owner, 2026-12-02): the old value moves down and fades
/// out while the new one comes from above and fades in, squashed slightly as
/// if on a turning wheel. `p` is the eased roll progress 0..=1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roll {
    /// Vertical offsets as fractions of the line height (down is positive).
    pub old_dy: f32,
    pub new_dy: f32,
    pub old_alpha: f32,
    pub new_alpha: f32,
    /// Vertical squash of each glyph row (1 = flat), like a drum face.
    pub old_scale: f32,
    pub new_scale: f32,
}
/// Slower roll (owner, 2026-12-02).
pub const ROLL_SECONDS: f64 = 0.8;
pub fn roll(p: f32) -> Roll {
    let p = p.clamp(0., 1.);
    let a = p * std::f32::consts::FRAC_PI_2;
    Roll {
        old_dy: a.sin() * 0.75,
        new_dy: -(1. - p) * 0.75 * (a.cos()),
        old_alpha: 1. - p,
        new_alpha: p,
        old_scale: a.cos().max(0.35),
        new_scale: a.sin().max(0.35),
    }
}
#[cfg(test)]
mod clock_tests {
    use super::*;
    #[test]
    fn roll_moves_old_down_and_brings_new_from_above() {
        let start = roll(0.);
        assert_eq!(
            (start.old_dy, start.old_alpha, start.new_alpha),
            (0., 1., 0.)
        );
        assert!(start.new_dy < 0., "new value starts above");
        let end = roll(1.);
        assert_eq!(
            (end.new_dy, end.new_alpha, end.old_alpha, end.new_scale),
            (0., 1., 0., 1.)
        );
        assert!(end.old_dy > 0., "old value ends below");
        let mut last = start;
        for i in 1..=20 {
            let r = roll(i as f32 / 20.);
            assert!(r.old_dy >= last.old_dy && r.new_dy >= last.new_dy);
            assert!(r.old_alpha <= last.old_alpha && r.new_alpha >= last.new_alpha);
            last = r;
        }
    }
    #[test]
    fn reference_stack_and_midnight_noon_format() {
        let mut clock = Clock {
            weekday: 0,
            day: 11,
            hour: 23,
            minute: 2,
        };
        assert_eq!(clock.lines(), ["Sun", "11", "11", "02", "pm"]);
        clock.hour = 0;
        assert_eq!(clock.lines()[2], "12");
        assert_eq!(clock.lines()[4], "am");
        clock.hour = 12;
        assert_eq!(clock.lines()[2], "12");
        assert_eq!(clock.lines()[4], "pm");
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Wifi {
    #[default]
    Unknown,
    Off,
    Disconnected,
    Local,
    Constrained,
    Internet,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Radio {
    #[default]
    Unknown,
    Off,
    On,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Battery {
    #[default]
    Unknown,
    Absent,
    Discharging,
    Charging,
    PluggedIn,
    Idle,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub wifi: Wifi,
    pub bluetooth: Radio,
    /// Mobile broadband radio; Unknown when there is no such hardware.
    pub cellular: Radio,
    /// Mobile hotspot (tethering) state; Unknown when unavailable.
    pub hotspot: Radio,
    pub battery: Battery,
    pub charge: Option<u8>,
    pub network: Option<String>,
}
