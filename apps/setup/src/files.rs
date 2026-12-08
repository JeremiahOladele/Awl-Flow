//! What the setup writes and removes (AWL_100.md), against a root folder
//! (`%LOCALAPPDATA%` for real, a temporary folder in tests).
use std::path::{Path, PathBuf};

pub const MANIFEST: &[u8] = include_bytes!("../../../packaging/identity/AppxManifest.xml");
pub const DESCRIPTIONS: &[u8] = include_bytes!("../../../config/app-descriptions.json");
pub const LOGOS: [(&str, &[u8]); 3] = [
    (
        "Square150x150Logo.png",
        include_bytes!("../../../packaging/identity/Assets/Square150x150Logo.png"),
    ),
    (
        "Square44x44Logo.png",
        include_bytes!("../../../packaging/identity/Assets/Square44x44Logo.png"),
    ),
    (
        "StoreLogo.png",
        include_bytes!("../../../packaging/identity/Assets/StoreLogo.png"),
    ),
];

pub fn app_dir(root: &Path) -> PathBuf {
    awl_core::product::data_path(root, "app")
}
pub fn package_dir(root: &Path) -> PathBuf {
    awl_core::product::data_path(root, "package")
}
pub fn app_exe(root: &Path) -> PathBuf {
    app_dir(root).join("Awl-Flow.exe")
}
pub fn setup_exe(root: &Path) -> PathBuf {
    app_dir(root).join("Awl-Flow-Setup.exe")
}

/// Every file the install writes, with its bytes.
pub fn plan<'a>(root: &Path, awl: &'a [u8], setup: &'a [u8]) -> Vec<(PathBuf, &'a [u8])> {
    let app = app_dir(root);
    let package = package_dir(root);
    let mut files: Vec<(PathBuf, &[u8])> = vec![
        (app.join("Awl-Flow.exe"), awl),
        (app.join("Awl-Flow-Setup.exe"), setup),
        (
            app.join("config").join("app-descriptions.json"),
            DESCRIPTIONS,
        ),
        (package.join("AppxManifest.xml"), MANIFEST),
    ];
    for (name, bytes) in LOGOS {
        files.push((app.join("Assets").join(name), bytes));
        files.push((package.join("Assets").join(name), bytes));
    }
    files
}

/// Write the planned files. Each file goes to `<name>.new` first and is
/// then moved over the old one, so a failure leaves the old file whole.
pub fn write(root: &Path, awl: &[u8], setup: &[u8]) -> std::io::Result<()> {
    for (path, bytes) in plan(root, awl, setup) {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut new = path.clone().into_os_string();
        new.push(".new");
        let new = PathBuf::from(new);
        std::fs::write(&new, bytes)?;
        std::fs::rename(&new, &path)?;
    }
    Ok(())
}

/// Remove the `app` and `package` folders; settings and logs stay.
pub fn remove(root: &Path) -> std::io::Result<()> {
    for dir in [app_dir(root), package_dir(root)] {
        if dir.exists() {
            std::fs::remove_dir_all(&dir)?;
        }
    }
    Ok(())
}

/// How the setup was started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Double-clicked: ask, then install.
    Install,
    /// From Awl Flow's updater: install without questions, keep choices.
    Update,
    /// From Settings → Apps: ask, then remove.
    Uninstall,
    /// The uninstall, run from a temporary copy of the setup.
    UninstallNow,
    /// Only write the files under this root (tests and release checks).
    Files(PathBuf),
}

pub fn mode(args: &[String]) -> Result<Mode, String> {
    match args {
        [] => Ok(Mode::Install),
        [a] if a == "--update" => Ok(Mode::Update),
        [a] if a == "--uninstall" => Ok(Mode::Uninstall),
        [a] if a == "--uninstall-now" => Ok(Mode::UninstallNow),
        [a, root] if a == "--files" => Ok(Mode::Files(root.into())),
        _ => Err(format!("unknown arguments: {}", args.join(" "))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("awl-setup-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// U5: the planned files, byte-identical; a second install over it;
    /// uninstall keeps the data files.
    #[test]
    fn u5_install_and_remove() {
        let root = temp("u5");
        let awl = b"MZ awl".to_vec();
        let setup = b"MZ setup".to_vec();
        write(&root, &awl, &setup).unwrap();
        let planned = plan(&root, &awl, &setup);
        assert_eq!(planned.len(), 10);
        for (path, bytes) in &planned {
            assert_eq!(&std::fs::read(path).unwrap(), bytes, "{}", path.display());
            assert!(path.starts_with(root.join("Awl-Flow")));
        }
        // Exactly these files: nothing else, no leftover ".new".
        let mut found = Vec::new();
        let mut stack = vec![root.clone()];
        while let Some(dir) = stack.pop() {
            for e in std::fs::read_dir(dir).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    stack.push(p);
                } else {
                    found.push(p);
                }
            }
        }
        assert_eq!(found.len(), planned.len());
        // Over an existing install, with a newer exe.
        let settings = awl_core::product::data_path(&root, "settings.json");
        std::fs::write(&settings, b"{}").unwrap();
        write(&root, b"MZ awl 2", &setup).unwrap();
        assert_eq!(std::fs::read(app_exe(&root)).unwrap(), b"MZ awl 2");
        remove(&root).unwrap();
        assert!(!app_dir(&root).exists() && !package_dir(&root).exists());
        assert_eq!(std::fs::read(&settings).unwrap(), b"{}");
        remove(&root).unwrap();
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// U5: argument parsing.
    #[test]
    fn u5_modes() {
        let m = |a: &[&str]| mode(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(m(&[]), Ok(Mode::Install));
        assert_eq!(m(&["--update"]), Ok(Mode::Update));
        assert_eq!(m(&["--uninstall"]), Ok(Mode::Uninstall));
        assert_eq!(m(&["--uninstall-now"]), Ok(Mode::UninstallNow));
        assert_eq!(m(&["--files", "D:\\x"]), Ok(Mode::Files("D:\\x".into())));
        for bad in [&["--install"][..], &["--update", "x"], &["--files"], &["x"]] {
            assert!(m(bad).is_err(), "{bad:?}");
        }
    }

    /// U6: the setup carries the package manifest Awl Flow's exe expects.
    #[test]
    fn u6_manifest_carried() {
        let text = std::str::from_utf8(MANIFEST).unwrap();
        assert!(text.contains(r#"Name="Awl.Flow""#));
        assert!(text.contains(r#"Publisher="CN=Awl-Flow" Version="1.15.0.0""#));
        // The setup's version check (main.rs package_version) uses the same.
        assert!(text.contains(&format!("Version=\"{}.0\"", env!("CARGO_PKG_VERSION"))));
    }
}
