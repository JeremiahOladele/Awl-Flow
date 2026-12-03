//! The product's name and data folder (AWL_FLOW_RENAME.md). Awl Flow is
//! the Rust edition of Awl; the original WPF Awl ("Awl Classic") keeps its
//! own name and folders and is never touched.
use std::path::{Path, PathBuf};

/// The shown name.
pub const NAME: &str = "Awl Flow";
/// The data folder under %LOCALAPPDATA%.
pub const DATA_DIR: &str = "Awl-Flow";
/// The folder (and auto-start value) used before 0.8.0, read once to carry
/// settings over; never changed or deleted.
pub const LEGACY_DIR: &str = "Awl-Rust-Dev";
/// The files carried over from the old folder (not logs).
pub const CARRIED: [&str; 4] = [
    "settings.json",
    "search-preferences.json",
    "wallpapers.json",
    "sidebar-slots.txt",
];

/// A data file's path under the LOCALAPPDATA root `local`.
pub fn data_path(local: &Path, file: &str) -> PathBuf {
    local.join(DATA_DIR).join(file)
}

/// Copy each carried file that is missing in the new folder and present in
/// the old one. Never overwrites, never touches the old folder. Returns the
/// files copied.
pub fn carry_over(local: &Path) -> Vec<&'static str> {
    let mut copied = Vec::new();
    for file in CARRIED {
        let from = local.join(LEGACY_DIR).join(file);
        let to = data_path(local, file);
        if to.exists() || !from.is_file() {
            continue;
        }
        if let Some(dir) = to.parent() {
            if std::fs::create_dir_all(dir).is_err() {
                continue;
            }
        }
        // create_new: never replaces a file that appeared meanwhile.
        let copied_ok = std::fs::read(&from).ok().is_some_and(|bytes| {
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&to)
                .and_then(|mut f| std::io::Write::write_all(&mut f, &bytes))
                .is_ok()
        });
        if copied_ok {
            copied.push(file);
        }
    }
    copied
}

#[cfg(test)]
mod tests {
    use super::*;
    /// N2: copies exactly the missing files, never overwrites, leaves the old
    /// folder unchanged, copies nothing the second time.
    #[test]
    fn n2_carry_over() {
        let root = std::env::temp_dir().join(format!("awl-flow-n2-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        // No old folder: nothing.
        assert!(carry_over(&root).is_empty());
        assert!(!root.join(DATA_DIR).exists());
        let old = root.join(LEGACY_DIR);
        std::fs::create_dir_all(&old).unwrap();
        std::fs::create_dir_all(old.join("logs")).unwrap();
        std::fs::write(old.join("logs/b2.log"), b"log").unwrap();
        for f in CARRIED {
            std::fs::write(old.join(f), format!("old {f}")).unwrap();
        }
        // A newer settings file already in the new folder stays.
        std::fs::create_dir_all(root.join(DATA_DIR)).unwrap();
        std::fs::write(data_path(&root, "settings.json"), b"new").unwrap();
        let snapshot = |dir: &Path| {
            let mut v: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir)
                .unwrap()
                .filter_map(|e| e.ok())
                .filter(|e| e.path().is_file())
                .map(|e| {
                    (
                        e.file_name().to_string_lossy().into(),
                        std::fs::read(e.path()).unwrap(),
                    )
                })
                .collect();
            v.sort();
            v
        };
        let before = snapshot(&old);
        let copied = carry_over(&root);
        assert_eq!(
            copied,
            [
                "search-preferences.json",
                "wallpapers.json",
                "sidebar-slots.txt"
            ]
        );
        assert_eq!(
            std::fs::read(data_path(&root, "settings.json")).unwrap(),
            b"new"
        );
        for f in &copied {
            assert_eq!(
                std::fs::read(data_path(&root, f)).unwrap(),
                format!("old {f}").into_bytes()
            );
        }
        assert!(!root.join(DATA_DIR).join("logs").exists(), "logs stay");
        assert_eq!(snapshot(&old), before, "old folder unchanged");
        assert!(old.join("logs/b2.log").is_file());
        assert!(carry_over(&root).is_empty(), "second run copies nothing");
        let _ = std::fs::remove_dir_all(&root);
    }
}
