//! User-authored local description database; reads run on the catalog worker.
use std::{collections::BTreeMap, io::Read, path::Path};
pub const WARNING: &str = "Custom descriptions couldn't be loaded";
pub fn apply_from(path: &Path, catalog: &mut awl_platform::app_catalog::Catalog) {
    catalog.warning = None;
    match Descriptions::load(path) {
        Ok(descriptions) => descriptions.apply(&mut catalog.apps),
        Err(_) => catalog.warning = Some(WARNING),
    }
}

#[derive(Default)]
pub struct Descriptions(BTreeMap<String, Option<String>>);
impl Descriptions {
    pub fn load(path: &Path) -> std::io::Result<Self> {
        let file = match std::fs::File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => return Err(error),
        };
        let mut bytes = Vec::new();
        file.take(1_048_577).read_to_end(&mut bytes)?;
        if bytes.len() > 1_048_576 {
            return Err(std::io::Error::other("description database limit"));
        }
        Self::parse(&bytes)
    }
    fn parse(bytes: &[u8]) -> std::io::Result<Self> {
        let invalid = || std::io::Error::other("invalid description database");
        let root: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| invalid())?;
        if root.get("version").and_then(|v| v.as_u64()) != Some(1) {
            return Err(invalid());
        }
        let entries = root
            .get("descriptions")
            .and_then(|v| v.as_object())
            .ok_or_else(invalid)?;
        if entries.len() > 4096 {
            return Err(invalid());
        }
        let mut descriptions = BTreeMap::new();
        for (name, value) in entries {
            let key = name.trim().to_lowercase();
            if key.is_empty() || key.len() > 512 {
                return Err(invalid());
            }
            let value = value.as_str().ok_or_else(invalid)?;
            let text = value.split_whitespace().collect::<Vec<_>>().join(" ");
            if text.chars().count() > 200 {
                return Err(invalid());
            }
            if descriptions
                .insert(key, (!text.is_empty()).then_some(text))
                .is_some()
            {
                return Err(invalid());
            }
        }
        Ok(Self(descriptions))
    }
    pub fn apply(&self, apps: &mut [awl_platform::app_catalog::App]) {
        for app in apps {
            if let Some(description) = self.0.get(&app.name.trim().to_lowercase()) {
                app.description = description.clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edited_database_reloads_changes_revision_and_invalid_file_keeps_metadata() {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/search-description-fixture/reload.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let catalog = || awl_platform::app_catalog::Catalog {
            apps: vec![awl_platform::app_catalog::App {
                name: "Generated Alpha".into(),
                description: Some("Metadata".into()),
                target: "generated-target".into(),
                aumid: None,
                icon: awl_platform::dock::generic(32, 0),
            }],
            revision: 0,
            warning: None,
        };
        std::fs::write(
            &path,
            br#"{"version":1,"descriptions":{"Generated Alpha":"First custom"}}"#,
        )
        .unwrap();
        let mut first = catalog();
        apply_from(&path, &mut first);
        first.refresh_revision();
        assert_eq!(first.apps[0].description.as_deref(), Some("First custom"));
        std::fs::write(
            &path,
            br#"{"version":1,"descriptions":{"Generated Alpha":"Second custom"}}"#,
        )
        .unwrap();
        let mut second = catalog();
        apply_from(&path, &mut second);
        second.refresh_revision();
        assert_eq!(second.apps[0].description.as_deref(), Some("Second custom"));
        assert_ne!(first.revision, second.revision);
        std::fs::write(&path, b"invalid owner edit").unwrap();
        let mut fallback = catalog();
        apply_from(&path, &mut fallback);
        assert_eq!(fallback.apps[0].description.as_deref(), Some("Metadata"));
        assert_eq!(fallback.warning, Some(WARNING));
    }
    #[test]
    fn custom_descriptions_override_fill_and_suppress_without_changing_other_apps() {
        let db = Descriptions::parse(br#"{"version":1,"descriptions":{" Generated Alpha ":" Custom   description ","Generated Beta":"New subtitle","Generated Gamma":""}}"#).unwrap();
        let mut apps: Vec<_> = [
            "generated alpha",
            "Generated Beta",
            "Generated Gamma",
            "Generated Delta",
        ]
        .into_iter()
        .map(|name| awl_platform::app_catalog::App {
            name: name.into(),
            description: (name != "Generated Beta").then(|| "Metadata".into()),
            target: "generated-target".into(),
            aumid: None,
            icon: awl_platform::dock::generic(32, 0),
        })
        .collect();
        db.apply(&mut apps);
        assert_eq!(apps[0].description.as_deref(), Some("Custom description"));
        assert_eq!(apps[1].description.as_deref(), Some("New subtitle"));
        assert_eq!(apps[2].description, None);
        assert_eq!(apps[3].description.as_deref(), Some("Metadata"));
    }
    #[test]
    fn malformed_and_oversized_databases_are_rejected_without_writes() {
        for bytes in [
            b"{".as_slice(),
            br#"{"version":2,"descriptions":{}}"#,
            br#"{"version":1,"descriptions":{"A":4}}"#,
            br#"{"version":1,"descriptions":{"A":"one","a":"two"}}"#,
        ] {
            assert!(Descriptions::parse(bytes).is_err());
        }
        let oversized =
            serde_json::json!({"version":1,"descriptions":{"Generated": "x".repeat(201)}});
        assert!(Descriptions::parse(&serde_json::to_vec(&oversized).unwrap()).is_err());
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/search-description-fixture/invalid.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"owner invalid edit").unwrap();
        assert!(Descriptions::load(&path).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"owner invalid edit");
        assert!(
            Descriptions::load(&path.with_file_name("missing.json"))
                .unwrap()
                .0
                .is_empty()
        );
        std::fs::write(&path, vec![b' '; 1_048_577]).unwrap();
        assert!(Descriptions::load(&path).is_err());
    }
}
