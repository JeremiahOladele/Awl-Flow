//! Only explicit favorite/hidden app identities are persisted; no search history.
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Preferences {
    pub favorites: BTreeSet<String>,
    pub favorite_order: Vec<String>,
    pub hidden: BTreeSet<String>,
}
impl Preferences {
    pub fn path() -> Option<PathBuf> {
        std::env::var_os("LOCALAPPDATA")
            .map(|p| awl_core::product::data_path(Path::new(&p), "search-preferences.json"))
    }
    pub fn load(path: &Path) -> std::io::Result<Self> {
        use std::io::Read;
        let file = match std::fs::File::open(path) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e),
        };
        let mut bytes = Vec::new();
        file.take(1_048_577).read_to_end(&mut bytes)?;
        if bytes.len() > 1_048_576 {
            return Err(std::io::Error::other("preferences size limit"));
        }
        let json: serde_json::Value = serde_json::from_slice(&bytes)
            .map_err(|_| std::io::Error::other("invalid search preferences"))?;
        let read = |name: &str| -> std::io::Result<Vec<String>> {
            let rows = json
                .get(name)
                .and_then(|v| v.as_array())
                .ok_or_else(|| std::io::Error::other("invalid search preferences"))?;
            if rows.len() > 4096 {
                return Err(std::io::Error::other("preference count limit"));
            }
            rows.iter()
                .map(|v| {
                    v.as_str()
                        .filter(|s| s.len() <= 8192)
                        .map(String::from)
                        .ok_or_else(|| std::io::Error::other("invalid search preference"))
                })
                .collect()
        };
        let mut favorite_order = read("favorites")?;
        let mut seen = BTreeSet::new();
        favorite_order.retain(|key| seen.insert(key.clone()));
        Ok(Self {
            favorites: seen,
            favorite_order,
            hidden: read("hidden")?.into_iter().collect(),
        })
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut order: Vec<_> = self
            .favorite_order
            .iter()
            .filter(|key| self.favorites.contains(*key))
            .cloned()
            .collect();
        for key in &self.favorites {
            if !order.contains(key) {
                order.push(key.clone());
            }
        }
        let bytes = serde_json::to_vec_pretty(
            &serde_json::json!({"favorites":order,"hidden":self.hidden}),
        )?;
        if bytes.len() > 1_048_576 || self.favorites.len() > 4096 || self.hidden.len() > 4096 {
            return Err(std::io::Error::other("preference limit"));
        }
        let temp = path.with_extension("json.tmp");
        std::fs::write(&temp, bytes)?;
        std::fs::rename(temp, path)
    }
    pub fn toggle(set: &mut BTreeSet<String>, key: String) {
        if !set.remove(&key) {
            set.insert(key);
        }
    }
    pub fn toggle_favorite(&mut self, key: String) {
        if self.favorites.remove(&key) {
            self.favorite_order.retain(|entry| entry != &key);
        } else {
            self.favorite_order.push(key.clone());
            self.favorites.insert(key);
        }
    }
}
pub fn identity(app: &awl_platform::app_catalog::App) -> String {
    match &app.aumid {
        Some(id) => format!("aumid:{}", id.to_lowercase()),
        None => format!("target:{}", app.target.to_lowercase()),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_malformed_oversize_and_entry_limit_are_bounded() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/favorites-final-preferences");
        std::fs::create_dir_all(&dir).unwrap();
        assert!(
            Preferences::load(&dir.join("never-created.json")).unwrap() == Preferences::default()
        );
        let bad = dir.join("bad.json");
        std::fs::write(&bad, b"invalid").unwrap();
        assert!(Preferences::load(&bad).is_err());
        let large = dir.join("large.json");
        std::fs::write(&large, vec![b' '; 1_048_577]).unwrap();
        assert!(Preferences::load(&large).is_err());
        let many = dir.join("many.json");
        std::fs::write(
            &many,
            serde_json::to_vec(
                &serde_json::json!({"favorites":vec!["generated";4097],"hidden":[]}),
            )
            .unwrap(),
        )
        .unwrap();
        assert!(Preferences::load(&many).is_err());
    }
    #[test]
    fn favorite_order_survives_restart_and_refavorite_appends() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/search-preference-fixture/order.json");
        let mut p = Preferences::default();
        for key in ["target:zeta", "target:alpha", "target:middle"] {
            p.toggle_favorite(key.into());
        }
        p.save(&path).unwrap();
        let mut loaded = Preferences::load(&path).unwrap();
        assert_eq!(
            loaded.favorite_order,
            ["target:zeta", "target:alpha", "target:middle"]
        );
        loaded.toggle_favorite("target:alpha".into());
        loaded.toggle_favorite("target:alpha".into());
        loaded.save(&path).unwrap();
        assert_eq!(
            Preferences::load(&path).unwrap().favorite_order,
            ["target:zeta", "target:middle", "target:alpha"]
        );
    }
    #[test]
    fn favorites_and_hidden_survive_atomic_replacement() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/search-preference-fixture");
        let path = dir.join("synthetic.json");
        let mut p = Preferences::default();
        p.toggle_favorite("target:generated-app-one".into());
        p.hidden.insert("aumid:generated-app-two".into());
        p.save(&path).unwrap();
        assert!(Preferences::load(&path).unwrap() == p);
        p.toggle_favorite("target:generated-app-one".into());
        p.save(&path).unwrap();
        assert!(Preferences::load(&path).unwrap() == p);
        assert!(!path.with_extension("json.tmp").exists());
    }
}
