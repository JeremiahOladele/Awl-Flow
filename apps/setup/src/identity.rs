//! Package identity registration (notification access), AWL_101.md.
use std::path::Path;
use windows::Foundation::Uri;
use windows::Management::Deployment::{PackageManager, RegisterPackageOptions};
use windows::core::HSTRING;

/// Register the loose package whose AppxManifest.xml is in `package`, with
/// its executables in `app` (external location).
pub fn register(manager: &PackageManager, package: &Path, app: &Path) -> Result<(), String> {
    let manifest = Uri::CreateUri(&file_uri(&package.join("AppxManifest.xml"), false))
        .map_err(|e| e.to_string())?;
    let external = Uri::CreateUri(&file_uri(app, true)).map_err(|e| e.to_string())?;
    let options = RegisterPackageOptions::new().map_err(|e| e.to_string())?;
    options
        .SetExternalLocationUri(&external)
        .map_err(|e| e.to_string())?;
    // Loose files (not a staged .msix) register only as a development
    // registration, as Add-AppxPackage -Register does (AWL_101 B1 attempt 2).
    options.SetDeveloperMode(true).map_err(|e| e.to_string())?;
    let result = manager
        .RegisterPackageByUriAsync(&manifest, &options)
        .and_then(|op| op.join())
        .map_err(|e| e.message().to_string())?;
    match result.ExtendedErrorCode() {
        Ok(code) if code.is_err() => Err(result
            .ErrorText()
            .map(|t| t.to_string())
            .unwrap_or_else(|_| format!("{code:?}"))),
        _ => Ok(()),
    }
}

/// `file:///C:/a%20b/c` (AWL_101 B1 attempt 1); `dir` adds a final `/`.
pub fn file_uri(path: &Path, dir: bool) -> HSTRING {
    let mut text = String::from("file:///");
    for c in path.to_string_lossy().chars() {
        match c {
            '\\' => text.push('/'),
            ' ' => text.push_str("%20"),
            '%' => text.push_str("%25"),
            '#' => text.push_str("%23"),
            c => text.push(c),
        }
    }
    if dir && !text.ends_with('/') {
        text.push('/');
    }
    HSTRING::from(text)
}

/// Remove every registration of `name` for this user.
pub fn remove(manager: &PackageManager, name: &str) {
    let Ok(found) = manager.FindPackagesByUserSecurityId(&HSTRING::new()) else {
        return;
    };
    for p in found {
        let Ok(id) = p.Id() else { continue };
        if id.Name().map(|n| n.to_string()).as_deref() == Ok(name) {
            if let Ok(full) = id.FullName() {
                let _ = manager.RemovePackageAsync(&full).and_then(|op| op.join());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// U7 (AWL_101 G1/G2): register a THROWAWAY package (Awl.Flow.Repro,
    /// never the real Awl.Flow) from a folder whose path has a space, then
    /// remove it. Changes only this test package; needs Developer Mode on.
    /// Run alone: cargo test -p awl-setup u7 -- --ignored --nocapture
    #[test]
    #[ignore]
    fn u7_register_throwaway_package() {
        const NAME: &str = "Awl.Flow.Repro";
        let root = std::env::temp_dir().join(format!("awl repro {}", std::process::id()));
        let package = root.join("package");
        let app = root.join("app");
        std::fs::create_dir_all(package.join("Assets")).unwrap();
        std::fs::create_dir_all(app.join("Assets")).unwrap();
        let manifest = String::from_utf8(crate::files::MANIFEST.to_vec())
            .unwrap()
            .replace("Name=\"Awl.Flow\"", &format!("Name=\"{NAME}\""));
        assert!(manifest.contains(NAME));
        std::fs::write(package.join("AppxManifest.xml"), manifest).unwrap();
        for (file, bytes) in crate::files::LOGOS {
            std::fs::write(package.join("Assets").join(file), bytes).unwrap();
            std::fs::write(app.join("Assets").join(file), bytes).unwrap();
        }
        std::fs::copy(std::env::current_exe().unwrap(), app.join("Awl-Flow.exe")).unwrap();

        let manager = PackageManager::new().unwrap();
        remove(&manager, NAME);
        let result = register(&manager, &package, &app);
        println!("register: {result:?}");
        let registered = manager
            .FindPackagesByUserSecurityId(&HSTRING::new())
            .unwrap()
            .into_iter()
            .any(|p| {
                p.Id()
                    .and_then(|i| i.Name())
                    .map(|n| n.to_string())
                    .as_deref()
                    == Ok(NAME)
            });
        remove(&manager, NAME);
        let _ = std::fs::remove_dir_all(&root);
        assert!(result.is_ok(), "{result:?}");
        assert!(registered);
    }
}
