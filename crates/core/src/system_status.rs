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
#[cfg(test)]
mod clock_tests {
    use super::*;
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
    pub battery: Battery,
    pub charge: Option<u8>,
    pub network: Option<String>,
}
