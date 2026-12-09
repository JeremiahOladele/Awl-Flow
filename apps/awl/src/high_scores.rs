//! AWL_150: each game's best score, kept in
//! %LOCALAPPDATA%\Awl-Flow\high-scores.json (`runner`, `snake`, `ext:<id>`).
//! Only raised, never lowered.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HighScores {
    path: Option<PathBuf>,
    scores: BTreeMap<String, u32>,
}
/// A key this file keeps: the built-in games or an extension's id.
pub fn valid_key(k: &str) -> bool {
    matches!(k, "runner" | "snake")
        || k.strip_prefix("ext:").is_some_and(awl_core::extensions::valid_id)
}
impl HighScores {
    pub fn default_path() -> Option<PathBuf> {
        std::env::var_os("LOCALAPPDATA")
            .map(|p| awl_core::product::data_path(Path::new(&p), "high-scores.json"))
    }
    /// The saved scores (none when the file is missing or unreadable).
    pub fn load(path: Option<PathBuf>) -> Self {
        let scores = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .and_then(|v| v.as_object().cloned())
            .map(|m| {
                m.into_iter()
                    .filter(|(k, _)| valid_key(k))
                    .filter_map(|(k, v)| Some((k, u32::try_from(v.as_u64()?).ok()?)))
                    .take(256)
                    .collect()
            })
            .unwrap_or_default();
        Self { path, scores }
    }
    pub fn get(&self, key: &str) -> u32 {
        self.scores.get(key).copied().unwrap_or(0)
    }
    /// Raise `key` to `score` when higher, and save. Whether it rose.
    pub fn raise(&mut self, key: &str, score: u32) -> bool {
        if !valid_key(key) || score <= self.get(key) {
            return false;
        }
        self.scores.insert(key.to_owned(), score);
        if let Some(p) = &self.path {
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let text = serde_json::to_string_pretty(&self.scores).unwrap_or_default();
            let temp = p.with_extension("json.part");
            if std::fs::write(&temp, text).is_ok() {
                let _ = std::fs::rename(&temp, p);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// AWL_150 Y3: scores are kept per game, survive a reload, and only rise.
    #[test]
    fn y3_high_scores_persist_and_only_rise() {
        let dir = std::env::temp_dir().join(format!("awl-y3-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("high-scores.json");
        let mut s = HighScores::load(Some(path.clone()));
        assert_eq!(s.get("runner"), 0);
        assert!(s.raise("runner", 120));
        assert!(s.raise("ext:space-dash", 40));
        assert!(!s.raise("runner", 90), "never lowered");
        assert!(!s.raise("ext:../x", 5) && !s.raise("other", 5), "only known keys");
        let again = HighScores::load(Some(path.clone()));
        assert_eq!((again.get("runner"), again.get("ext:space-dash"), again.get("snake")), (120, 40, 0));
        std::fs::write(&path, "not json").unwrap();
        assert_eq!(HighScores::load(Some(path)).get("runner"), 0, "a bad file reads as empty");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
