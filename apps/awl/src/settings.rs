//! Awl's own settings from the Config view (SEARCH_CONFIG.md). Only explicit
//! choices are stored; a missing value means the config file's default.
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// Hide Awl's overlays from screenshots and recordings.
    pub hide_from_recordings: Option<bool>,
}
const LIMIT: u64 = 64 * 1024;
impl Settings {
    pub fn path() -> Option<PathBuf> {
        std::env::var_os("LOCALAPPDATA")
            .map(|p| PathBuf::from(p).join("Awl-Rust-Dev/settings.json"))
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
        let hide_from_recordings = match object.get("hide_from_recordings") {
            None => None,
            Some(v) => Some(
                v.as_bool()
                    .ok_or_else(|| std::io::Error::other("invalid settings"))?,
            ),
        };
        Ok(Self {
            hide_from_recordings,
        })
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut json = serde_json::Map::new();
        if let Some(v) = self.hide_from_recordings {
            json.insert("hide_from_recordings".into(), v.into());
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
