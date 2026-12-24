//! Awl's own settings from the Config view (SEARCH_CONFIG.md). Only explicit
//! choices are stored; a missing value means the config file's default.
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    /// Hide Awl's overlays from screenshots and recordings.
    pub hide_from_recordings: Option<bool>,
    /// Print Screen opens Awl Capture (AWL_CAPTURE_SCREENSHOTS.md); None = on.
    pub print_screen_capture: Option<bool>,
    /// The home dock's Recent category (AWL_110.md); None = off.
    pub recent_apps: Option<bool>,
    /// Awl Capture recording height in pixels and microphone (step 2);
    /// None = the default (1080p or the monitor's height; microphone on).
    pub capture_quality: Option<u32>,
    pub capture_microphone: Option<bool>,
    /// Appearance sliders (CONFIG_SLIDERS.md); None = the default.
    pub frost: Option<f32>,
    pub contrast: Option<f32>,
    pub speed: Option<f32>,
    pub springiness: Option<f32>,
    /// Border outset (AWL_120 D4).
    pub outset: Option<f32>,
    /// The Dashboard's weather place, as typed (AWL_120 D5).
    pub weather_location: Option<String>,
    /// AWL_138: lyrics on the desktop; the island's switches and place
    /// (centre as fractions of the main monitor).
    pub desktop_lyrics: Option<bool>,
    pub island_always_on: Option<bool>,
    pub island_above_fullscreen: Option<bool>,
    pub island_place: Option<[f64; 2]>,
    /// AWL_153: the island's quarter turns (0..=3).
    pub island_turn: Option<u8>,
    /// AWL_160: the Christmas touches in season; None = on.
    pub christmas_lights: Option<bool>,
    /// AWL_139: where the desktop lyrics sit (a fraction of the height).
    pub desktop_lyrics_at: Option<f64>,
    /// AWL_149: the enabled extensions' ids (bad entries are skipped).
    pub extensions: Option<Vec<String>>,
    /// AWL_150: extension setting values, by id then key (checked again
    /// against each extension when it loads).
    pub extension_config: Option<awl_core::extensions::Config>,
    /// AWL_152: permissions granted, by extension id.
    pub extension_grants: Option<std::collections::BTreeMap<String, Vec<awl_core::core_extension::Permission>>>,
    /// AWL_151: the schedule occurrences applied last, one key per
    /// schedule (each occurrence is applied once).
    pub schedule_applied: Option<Vec<String>>,
}
use awl_core::appearance::Slider;
/// The JSON key for each appearance slider.
fn key(slider: Slider) -> &'static str {
    match slider {
        Slider::Frost => "frost",
        Slider::Contrast => "element_contrast",
        Slider::Speed => "animation_speed",
        Slider::Springiness => "springiness",
        Slider::Outset => "border_outset",
    }
}
impl Settings {
    pub fn slider(&self, slider: Slider) -> Option<f32> {
        match slider {
            Slider::Frost => self.frost,
            Slider::Contrast => self.contrast,
            Slider::Speed => self.speed,
            Slider::Springiness => self.springiness,
            Slider::Outset => self.outset,
        }
    }
    pub fn set_slider(&mut self, slider: Slider, value: f32) {
        let slot = match slider {
            Slider::Frost => &mut self.frost,
            Slider::Contrast => &mut self.contrast,
            Slider::Speed => &mut self.speed,
            Slider::Springiness => &mut self.springiness,
            Slider::Outset => &mut self.outset,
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
            recent_apps: flag("recent_apps")?,
            desktop_lyrics: flag("desktop_lyrics")?,
            christmas_lights: flag("christmas_lights")?,
            island_always_on: flag("island_always_on")?,
            island_above_fullscreen: flag("island_above_fullscreen")?,
            desktop_lyrics_at: match object.get("desktop_lyrics_at") {
                None => None,
                Some(v) => Some(
                    v.as_f64()
                        .filter(|f| (0. ..=1.).contains(f))
                        .ok_or_else(|| std::io::Error::other("invalid settings"))?,
                ),
            },
            island_turn: match object.get("island_turn") {
                None => None,
                Some(v) => Some(
                    v.as_u64()
                        .filter(|t| *t <= 3)
                        .map(|t| t as u8)
                        .ok_or_else(|| std::io::Error::other("invalid settings"))?,
                ),
            },
            island_place: match object.get("island_place") {
                None => None,
                Some(v) => {
                    let pair = v
                        .as_array()
                        .filter(|a| a.len() == 2)
                        .and_then(|a| Some([a[0].as_f64()?, a[1].as_f64()?]))
                        .filter(|p| p.iter().all(|f| (0. ..=1.).contains(f)))
                        .ok_or_else(|| std::io::Error::other("invalid settings"))?;
                    Some(pair)
                }
            },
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
            weather_location: match object.get("weather_location") {
                None => None,
                Some(v) => Some(
                    v.as_str()
                        .filter(|p| !p.trim().is_empty() && p.chars().count() <= 64)
                        .map(str::to_string)
                        .ok_or_else(|| std::io::Error::other("invalid settings"))?,
                ),
            },
            extensions: object.get("extensions").and_then(|v| v.as_array()).map(|list| {
                list.iter()
                    .filter_map(|v| v.as_str())
                    .filter(|id| awl_core::extensions::valid_id(id))
                    .take(64)
                    .map(str::to_string)
                    .collect()
            }),
            extension_config: object.get("extension_config").and_then(|v| v.as_object()).map(|map| {
                map.iter()
                    .filter(|(id, _)| awl_core::extensions::valid_id(id))
                    .filter_map(|(id, v)| Some((id.clone(), v.as_object()?.clone())))
                    .take(64)
                    .collect()
            }),
            extension_grants: object.get("extension_grants").and_then(|v| v.as_object()).map(|map| {
                map.iter()
                    .filter(|(id, _)| awl_core::extensions::valid_id(id))
                    .filter_map(|(id, v)| {
                        let perms = v
                            .as_array()?
                            .iter()
                            .filter_map(|p| awl_core::core_extension::Permission::parse(p.as_str()?))
                            .collect();
                        Some((id.clone(), perms))
                    })
                    .take(64)
                    .collect()
            }),
            schedule_applied: object.get("schedule_applied").and_then(|v| v.as_array()).map(|list| {
                list.iter()
                    .filter_map(|v| v.as_str())
                    .filter(|s| s.len() <= 1200)
                    .take(64)
                    .map(str::to_owned)
                    .collect()
            }),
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
        if let Some(v) = self.recent_apps {
            json.insert("recent_apps".into(), v.into());
        }
        if let Some(v) = self.capture_quality {
            json.insert("capture_quality".into(), v.into());
        }
        if let Some(v) = self.capture_microphone {
            json.insert("capture_microphone".into(), v.into());
        }
        for (name, v) in [
            ("desktop_lyrics", self.desktop_lyrics),
            ("christmas_lights", self.christmas_lights),
            ("island_always_on", self.island_always_on),
            ("island_above_fullscreen", self.island_above_fullscreen),
        ] {
            if let Some(v) = v {
                json.insert(name.into(), v.into());
            }
        }
        if let Some(at) = self.desktop_lyrics_at {
            json.insert("desktop_lyrics_at".into(), ((at * 10_000.).round() / 10_000.).into());
        }
        if let Some(t) = self.island_turn {
            json.insert("island_turn".into(), t.into());
        }
        if let Some([x, y]) = self.island_place {
            let round = |f: f64| (f * 10_000.).round() / 10_000.;
            json.insert("island_place".into(), serde_json::json!([round(x), round(y)]));
        }
        if let Some(v) = &self.weather_location {
            json.insert("weather_location".into(), v.clone().into());
        }
        if let Some(ids) = &self.extensions {
            json.insert("extensions".into(), serde_json::json!(ids));
        }
        if let Some(c) = self.extension_config.as_ref().filter(|c| !c.is_empty()) {
            json.insert("extension_config".into(), serde_json::json!(c));
        }
        if let Some(g) = self.extension_grants.as_ref().filter(|g| !g.is_empty()) {
            let g: serde_json::Map<String, serde_json::Value> = g
                .iter()
                .map(|(id, perms)| (id.clone(), serde_json::json!(perms.iter().map(|p| p.key()).collect::<Vec<_>>())))
                .collect();
            json.insert("extension_grants".into(), serde_json::Value::Object(g));
        }
        if let Some(a) = self.schedule_applied.as_ref().filter(|a| !a.is_empty()) {
            json.insert("schedule_applied".into(), serde_json::json!(a));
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
mod outset_tests {
    use super::*;
    /// AWL_120 D4: the border outset round-trips; out of range is an error.
    #[test]
    fn d4_outset_round_trips() {
        let dir =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/settings-fixture-outset");
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("settings.json");
        let mut s = Settings::default();
        s.outset = Some(34.);
        // AWL_120 D5: the weather place round-trips too.
        s.weather_location = Some("São Paulo".into());
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), s);
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .contains("border_outset")
        );
        std::fs::write(&path, br#"{"border_outset":300}"#).unwrap();
        assert!(Settings::load(&path).is_err());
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
    /// AWL_110 R5: the Recent switch round-trips, is off when missing and
    /// rejects bad values.
    #[test]
    fn r5_recent_switch_round_trips_defaults_off() {
        let dir =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/settings-fixture-recent");
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("settings.json");
        let missing = Settings::load(&path).unwrap();
        assert!(!missing.recent_apps.unwrap_or(false), "off when missing");
        for value in [Some(true), Some(false)] {
            let s = Settings {
                recent_apps: value,
                print_screen_capture: Some(false),
                ..Default::default()
            };
            s.save(&path).unwrap();
            assert_eq!(Settings::load(&path).unwrap(), s);
        }
        std::fs::write(&path, br#"{"recent_apps":"on"}"#).unwrap();
        assert!(Settings::load(&path).is_err());
        let _ = std::fs::remove_dir_all(&dir);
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

#[cfg(test)]
mod island_tests {
    use super::*;
    /// AWL_138 S1: desktop lyrics and the island's settings round-trip; a
    /// bad place is an error.
    #[test]
    fn s1_island_settings_round_trip() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/settings-fixture-island");
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("settings.json");
        let s = Settings {
            desktop_lyrics: Some(true),
            christmas_lights: Some(false),
            island_always_on: Some(false),
            island_above_fullscreen: Some(true),
            island_place: Some([0.25, 0.75]),
            island_turn: Some(3),
            desktop_lyrics_at: Some(0.4),
            ..Default::default()
        };
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), s);
        for bad in [
            br#"{"island_place":[2,0.5]}"#.to_vec(),
            br#"{"island_place":[0.5]}"#.to_vec(),
            br#"{"desktop_lyrics":1}"#.to_vec(),
            br#"{"christmas_lights":"on"}"#.to_vec(),
            br#"{"desktop_lyrics_at":1.5}"#.to_vec(),
        ] {
            std::fs::write(&path, &bad).unwrap();
            assert!(Settings::load(&path).is_err());
        }
    }
}
