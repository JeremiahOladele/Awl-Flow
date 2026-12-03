//! Awl's own settings from the Config view (SEARCH_CONFIG.md). Only explicit
//! choices are stored; a missing value means the config file's default.
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Settings {
    /// Hide Awl's overlays from screenshots and recordings.
    pub hide_from_recordings: Option<bool>,
    /// Print Screen opens Awl Capture (AWL_CAPTURE_SCREENSHOTS.md); None = on.
    pub print_screen_capture: Option<bool>,
    /// Awl Capture recording height in pixels and microphone (step 2);
    /// None = the default (1080p or the monitor's height; microphone on).
    pub capture_quality: Option<u32>,
    pub capture_microphone: Option<bool>,
    /// Appearance sliders (CONFIG_SLIDERS.md); None = the default.
    pub frost: Option<f32>,
    pub contrast: Option<f32>,
    pub speed: Option<f32>,
    pub springiness: Option<f32>,
}
use awl_core::appearance::Slider;
/// The JSON key for each appearance slider.
fn key(slider: Slider) -> &'static str {
    match slider {
        Slider::Frost => "frost",
        Slider::Contrast => "element_contrast",
        Slider::Speed => "animation_speed",
        Slider::Springiness => "springiness",
    }
}
impl Settings {
    pub fn slider(&self, slider: Slider) -> Option<f32> {
        match slider {
            Slider::Frost => self.frost,
            Slider::Contrast => self.contrast,
            Slider::Speed => self.speed,
            Slider::Springiness => self.springiness,
        }
    }
    pub fn set_slider(&mut self, slider: Slider, value: f32) {
        let slot = match slider {
            Slider::Frost => &mut self.frost,
            Slider::Contrast => &mut self.contrast,
            Slider::Speed => &mut self.speed,
            Slider::Springiness => &mut self.springiness,
        };
        *slot = Some(value);
    }
}
const LIMIT: u64 = 64 * 1024;
impl Settings {
    pub fn path() -> Option<PathBuf> {
        std::env::var_os("LOCALAPPDATA")
            .map(|p| awl_core::product::data_path(Path::new(&p), "settings.json"))
    }
    /// A missing file is the default; an unreadable one is an error.
    pub fn load(path: &Path) -> std::io::Result<Self> {
        use std::io::Read;
        let file = match std::fs::File::open(path) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e),
        };
        let mut bytes = Vec::new();
        file.take(LIMIT + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > LIMIT {
            return Err(std::io::Error::other("settings size limit"));
        }
        let json: serde_json::Value = serde_json::from_slice(&bytes)
            .map_err(|_| std::io::Error::other("invalid settings"))?;
        let object = json
            .as_object()
            .ok_or_else(|| std::io::Error::other("invalid settings"))?;
        let flag = |name: &str| -> std::io::Result<Option<bool>> {
            match object.get(name) {
                None => Ok(None),
                Some(v) => v
                    .as_bool()
                    .map(Some)
                    .ok_or_else(|| std::io::Error::other("invalid settings")),
            }
        };
        let mut settings = Self {
            hide_from_recordings: flag("hide_from_recordings")?,
            print_screen_capture: flag("print_screen_capture")?,
            capture_microphone: flag("capture_microphone")?,
            capture_quality: match object.get("capture_quality") {
                None => None,
                Some(v) => Some(
                    v.as_u64()
                        .filter(|q| (2..=8640).contains(q))
                        .map(|q| q as u32)
                        .ok_or_else(|| std::io::Error::other("invalid settings"))?,
                ),
            },
            ..Self::default()
        };
        for slider in awl_core::appearance::SLIDERS {
            if let Some(v) = object.get(key(slider)) {
                let value = v
                    .as_f64()
                    .map(|v| v as f32)
                    .filter(|v| slider.valid(*v))
                    .ok_or_else(|| std::io::Error::other("invalid settings"))?;
                settings.set_slider(slider, slider.clamp(value));
            }
        }
        Ok(settings)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut json = serde_json::Map::new();
        if let Some(v) = self.hide_from_recordings {
            json.insert("hide_from_recordings".into(), v.into());
        }
        if let Some(v) = self.print_screen_capture {
            json.insert("print_screen_capture".into(), v.into());
        }
        if let Some(v) = self.capture_quality {
            json.insert("capture_quality".into(), v.into());
        }
        if let Some(v) = self.capture_microphone {
            json.insert("capture_microphone".into(), v.into());
        }
        for slider in awl_core::appearance::SLIDERS {
            if let Some(v) = self.slider(slider) {
                // Rounded to the slider's step so the file stays readable.
                let v = (f64::from(v) * 100.).round() / 100.;
                json.insert(key(slider).into(), v.into());
            }
        }
        let bytes = serde_json::to_vec_pretty(&serde_json::Value::Object(json))?;
        let temp = path.with_extension("json.tmp");
        std::fs::write(&temp, bytes)?;
        std::fs::rename(temp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_round_trip_default_and_reject_bad_files() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/settings-fixture");
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("settings.json");
        assert_eq!(Settings::load(&path).unwrap(), Settings::default());
        for value in [Some(true), Some(false), None] {
            let s = Settings {
                hide_from_recordings: value,
                ..Default::default()
            };
            s.save(&path).unwrap();
            assert_eq!(Settings::load(&path).unwrap(), s);
        }
        for bytes in [
            b"not json".to_vec(),
            b"[]".to_vec(),
            br#"{"hide_from_recordings":"yes"}"#.to_vec(),
            vec![b' '; LIMIT as usize + 1],
        ] {
            std::fs::write(&path, &bytes).unwrap();
            assert!(Settings::load(&path).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), bytes, "left untouched");
        }
    }
}

#[cfg(test)]
mod appearance_tests {
    use super::*;
    /// CONFIG_SLIDERS.md gate C4.
    #[test]
    fn appearance_values_round_trip_and_bad_values_are_errors() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/settings-fixture-appearance");
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("settings.json");
        let mut s = Settings::default();
        s.hide_from_recordings = Some(false);
        s.frost = Some(0.35);
        s.contrast = Some(1.7);
        s.speed = Some(0.5);
        s.springiness = Some(0.);
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), s);
        // Missing values stay unset (the defaults apply).
        std::fs::write(&path, br#"{"hide_from_recordings":true}"#).unwrap();
        let only = Settings::load(&path).unwrap();
        assert_eq!(
            (only.frost, only.contrast, only.speed, only.springiness),
            (None, None, None, None)
        );
        for bad in [
            br#"{"frost":5}"#.to_vec(),
            br#"{"element_contrast":0.1}"#.to_vec(),
            br#"{"animation_speed":"fast"}"#.to_vec(),
            br#"{"springiness":-1}"#.to_vec(),
        ] {
            std::fs::write(&path, &bad).unwrap();
            assert!(Settings::load(&path).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), bad, "left untouched");
        }
    }
}

#[cfg(test)]
mod capture_tests {
    use super::*;
    /// AWL_CAPTURE_SCREENSHOTS.md gate K2.
    #[test]
    fn print_screen_switch_round_trips_defaults_on_and_rejects_bad_values() {
        let dir =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/settings-fixture-capture");
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("settings.json");
        let missing = Settings::load(&path).unwrap();
        assert_eq!(missing.print_screen_capture, None);
        assert!(
            missing.print_screen_capture.unwrap_or(true),
            "on when missing"
        );
        for value in [Some(true), Some(false)] {
            let s = Settings {
                print_screen_capture: value,
                hide_from_recordings: Some(true),
                ..Default::default()
            };
            s.save(&path).unwrap();
            assert_eq!(Settings::load(&path).unwrap(), s);
        }
        for bytes in [
            br#"{"print_screen_capture":"yes"}"#.to_vec(),
            br#"{"print_screen_capture":1}"#.to_vec(),
        ] {
            std::fs::write(&path, &bytes).unwrap();
            assert!(Settings::load(&path).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), bytes, "left untouched");
        }
    }
    /// AWL_CAPTURE_SCREENSHOTS.md gate R5.
    #[test]
    fn capture_quality_and_microphone_round_trip_default_and_reject_bad_values() {
        let dir =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/settings-fixture-record");
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("settings.json");
        let missing = Settings::load(&path).unwrap();
        assert_eq!(
            (missing.capture_quality, missing.capture_microphone),
            (None, None)
        );
        assert!(
            missing.capture_microphone.unwrap_or(true),
            "microphone on when missing"
        );
        for (q, mic) in [
            (Some(720), Some(false)),
            (Some(1440), Some(true)),
            (None, None),
        ] {
            let s = Settings {
                capture_quality: q,
                capture_microphone: mic,
                print_screen_capture: Some(true),
                ..Default::default()
            };
            s.save(&path).unwrap();
            assert_eq!(Settings::load(&path).unwrap(), s);
        }
        for bytes in [
            br#"{"capture_quality":"720p"}"#.to_vec(),
            br#"{"capture_quality":-5}"#.to_vec(),
            br#"{"capture_quality":720.5}"#.to_vec(),
            br#"{"capture_microphone":"on"}"#.to_vec(),
            br#"{"capture_microphone":0}"#.to_vec(),
        ] {
            std::fs::write(&path, &bytes).unwrap();
            assert!(Settings::load(&path).is_err(), "{bytes:?}");
            assert_eq!(std::fs::read(&path).unwrap(), bytes, "left untouched");
        }
    }
}
