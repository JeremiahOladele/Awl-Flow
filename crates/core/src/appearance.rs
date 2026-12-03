//! Owner appearance settings from the Config view (CONFIG_SLIDERS.md): frost,
//! element contrast, animation speed and springiness. Pure ranges, steps,
//! defaults and text; the app saves them and applies them live.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slider {
    Frost,
    Contrast,
    Speed,
    Springiness,
}
pub const SLIDERS: [Slider; 4] = [
    Slider::Frost,
    Slider::Contrast,
    Slider::Speed,
    Slider::Springiness,
];
impl Slider {
    pub fn label(self) -> &'static str {
        match self {
            Self::Frost => "Frost",
            Self::Contrast => "Element contrast",
            Self::Speed => "Animation speed",
            Self::Springiness => "Springiness",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Frost => "How solid the frosted glass is",
            Self::Contrast => "How far pills and panels stand out from the border",
            Self::Speed => "How fast things open, move and settle",
            Self::Springiness => "How much things bounce as they settle",
        }
    }
    /// Smallest and largest value.
    pub fn range(self) -> (f32, f32) {
        match self {
            Self::Frost => (0.2, 1.),
            Self::Contrast | Self::Speed => (0.5, 2.),
            Self::Springiness => (0., 1.),
        }
    }
    pub fn step(self) -> f32 {
        match self {
            Self::Frost | Self::Springiness => 0.05,
            Self::Contrast | Self::Speed => 0.1,
        }
    }
    /// The default; Frost's comes from the config file.
    pub fn default(self, config_frost: f32) -> f32 {
        match self {
            Self::Frost => self.clamp(config_frost),
            Self::Contrast | Self::Speed | Self::Springiness => 1.,
        }
    }
    pub fn clamp(self, value: f32) -> f32 {
        let (lo, hi) = self.range();
        value.clamp(lo, hi)
    }
    /// Snapped to the step grid from the low end, then clamped.
    pub fn snap(self, value: f32) -> f32 {
        let (lo, _) = self.range();
        let steps = ((value - lo) / self.step()).round();
        self.clamp(lo + steps * self.step())
    }
    pub fn text(self, value: f32) -> String {
        match self {
            Self::Frost | Self::Springiness => format!("{}%", (value * 100.).round() as i32),
            Self::Contrast | Self::Speed => format!("{value:.1}×"),
        }
    }
    /// Position on the track, 0..1.
    pub fn fraction(self, value: f32) -> f32 {
        let (lo, hi) = self.range();
        ((value - lo) / (hi - lo)).clamp(0., 1.)
    }
    pub fn from_fraction(self, fraction: f32) -> f32 {
        let (lo, hi) = self.range();
        self.snap(lo + (hi - lo) * fraction.clamp(0., 1.))
    }
    /// One step up (`up`) or down, clamped.
    pub fn stepped(self, value: f32, up: bool) -> f32 {
        self.snap(value + if up { self.step() } else { -self.step() })
    }
    pub fn valid(self, value: f32) -> bool {
        let (lo, hi) = self.range();
        value.is_finite() && value >= lo - 1e-4 && value <= hi + 1e-4
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Appearance {
    pub frost: f32,
    pub contrast: f32,
    pub speed: f32,
    pub springiness: f32,
}
impl Appearance {
    pub fn defaults(config_frost: f32) -> Self {
        Self {
            frost: Slider::Frost.default(config_frost),
            contrast: 1.,
            speed: 1.,
            springiness: 1.,
        }
    }
    pub fn get(&self, slider: Slider) -> f32 {
        match slider {
            Slider::Frost => self.frost,
            Slider::Contrast => self.contrast,
            Slider::Speed => self.speed,
            Slider::Springiness => self.springiness,
        }
    }
    pub fn set(&mut self, slider: Slider, value: f32) {
        let value = slider.snap(value);
        match slider {
            Slider::Frost => self.frost = value,
            Slider::Contrast => self.contrast = value,
            Slider::Speed => self.speed = value,
            Slider::Springiness => self.springiness = value,
        }
    }
}
/// Section tint for a border `frost`: sections keep the config's offset above
/// the border (config 60% / 80% → +20%), within 0..1.
pub fn section_tint(frost: f32, config_border: f32, config_section: f32) -> f32 {
    if frost == config_border {
        // Exactly the config's value at the default (no float drift).
        return config_section;
    }
    (frost + (config_section - config_border)).clamp(0., 1.)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// CONFIG_SLIDERS.md gate C3 (value parts).
    #[test]
    fn sliders_map_step_clamp_and_format() {
        for s in SLIDERS {
            let (lo, hi) = s.range();
            for v in [lo, (lo + hi) / 2., hi] {
                let v = s.snap(v);
                assert!(
                    (s.from_fraction(s.fraction(v)) - v).abs() < 1e-5,
                    "{s:?} {v}"
                );
            }
            assert_eq!(s.stepped(lo, false), lo, "clamps low");
            assert_eq!(s.stepped(hi, true), hi, "clamps high");
            assert!((s.stepped(lo, true) - (lo + s.step())).abs() < 1e-5);
            assert!(s.valid(lo) && s.valid(hi) && !s.valid(hi + 0.5) && !s.valid(f32::NAN));
            assert!(!s.label().is_empty() && !s.description().is_empty());
        }
        assert_eq!(Slider::Frost.text(0.6), "60%");
        assert_eq!(Slider::Contrast.text(1.), "1.0×");
        assert_eq!(Slider::Speed.text(2.), "2.0×");
        assert_eq!(Slider::Springiness.text(1.), "100%");
        assert_eq!(Slider::Frost.default(0.6), 0.6);
        assert_eq!(
            Slider::Frost.default(0.1),
            0.2,
            "config value clamped into range"
        );
        assert_eq!(Slider::Frost.from_fraction(0.5), 0.6);
        assert_eq!(Slider::Speed.from_fraction(0.), 0.5);
        let d = Appearance::defaults(0.6);
        assert_eq!(
            (d.frost, d.contrast, d.speed, d.springiness),
            (0.6, 1., 1., 1.)
        );
        let mut a = d;
        a.set(Slider::Contrast, 1.73);
        assert!(
            (a.get(Slider::Contrast) - 1.7).abs() < 1e-5,
            "snaps to the step"
        );
        assert!((section_tint(0.6, 0.6, 0.8) - 0.8).abs() < 1e-6);
        assert!((section_tint(0.3, 0.6, 0.8) - 0.5).abs() < 1e-6);
        assert_eq!(section_tint(0.95, 0.6, 0.8), 1.);
    }
}
