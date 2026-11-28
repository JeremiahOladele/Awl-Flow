//! Read-only installed-app catalog from the Windows AppsFolder; worker only.
use std::sync::{Arc, Mutex, mpsc};
use windows::{
    Win32::{
        System::Com::CoTaskMemFree,
        UI::{Shell::*, WindowsAndMessaging::SW_SHOWNORMAL},
    },
    core::*,
};
#[derive(Clone)]
pub struct App {
    pub name: String,
    pub description: Option<String>,
    pub target: String,
    pub aumid: Option<String>,
    pub icon: crate::dock::Pixels,
}
fn clean_description(value: &str, name: &str) -> Option<String> {
    let text = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty()
        || text.eq_ignore_ascii_case(name)
        || text.starts_with('@')
        || text.starts_with("ms-resource:")
    {
        return None;
    }
    Some(text.chars().take(200).collect())
}
fn description(item: &IShellItem, name: &str) -> Option<String> {
    use windows::Win32::Foundation::PROPERTYKEY;
    let item: IShellItem2 = item.cast().ok()?;
    // Documented System.Comment, then System.FileDescription; local metadata only.
    for key in [
        PROPERTYKEY {
            fmtid: GUID::from_u128(0xf29f85e0_4ff9_1068_ab91_08002b27b3d9),
            pid: 6,
        },
        PROPERTYKEY {
            fmtid: GUID::from_u128(0x0cef7d53_fa64_11d1_a203_0000f81fedee),
            pid: 3,
        },
    ] {
        if let Ok(p) = unsafe { item.GetString(&key) } {
            let text = unsafe { p.to_string() }.ok();
            unsafe {
                CoTaskMemFree(Some(p.0.cast()));
            }
            if let Some(value) = text.and_then(|s| clean_description(&s, name)) {
                return Some(value);
            }
        }
    }
    None
}
fn shortcut_descriptions() -> std::collections::BTreeMap<String, Option<String>> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, CoCreateInstance, IPersistFile, STGM_READ,
    };
    let mut roots = Vec::new();
    for folder in [&FOLDERID_Programs, &FOLDERID_CommonPrograms] {
        if let Ok(path) = unsafe { SHGetKnownFolderPath(folder, KF_FLAG_DEFAULT, None) } {
            if let Ok(path) = unsafe { path.to_string() } {
                if !path.starts_with("\\\\") {
                    roots.push((std::path::PathBuf::from(path), 0));
                }
            }
            unsafe {
                CoTaskMemFree(Some(path.0.cast()));
            }
        }
    }
    let mut result = std::collections::BTreeMap::new();
    let mut visited = 0;
    while let Some((dir, depth)) = roots.pop() {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            visited += 1;
            if visited > 4096 {
                return result;
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_symlink() {
                continue;
            }
            let path = entry.path();
            if kind.is_dir() && depth < 8 {
                roots.push((path, depth + 1));
                continue;
            }
            if !kind.is_file()
                || !path
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("lnk"))
            {
                continue;
            }
            let Some(name) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let value = (|| -> Option<String> {
                unsafe {
                    let link: IShellLinkW =
                        CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
                    let persist: IPersistFile = link.cast().ok()?;
                    use std::os::windows::ffi::OsStrExt;
                    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
                    persist.Load(PCWSTR(wide.as_ptr()), STGM_READ).ok()?;
                    let mut text = [0u16; 1024];
                    if link.GetDescription(&mut text).is_ok() {
                        let end = text.iter().position(|c| *c == 0).unwrap_or(text.len());
                        if let Some(value) =
                            clean_description(&String::from_utf16_lossy(&text[..end]), name)
                        {
                            return Some(value);
                        }
                    }
                    let target = crate::taskbar_pins::link_target(&link)?;
                    if target.starts_with("\\\\") || !std::path::Path::new(&target).is_absolute() {
                        return None;
                    }
                    let wide: Vec<u16> = target.encode_utf16().chain([0]).collect();
                    let item: IShellItem =
                        SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None).ok()?;
                    description(&item, name)
                }
            })();
            let key = name.to_lowercase();
            // Never guess between shortcuts with the same displayed name.
            if result.contains_key(&key) {
                result.insert(key, None);
            } else {
                result.insert(key, value);
            }
        }
    }
    result
}
pub struct Catalog {
    pub apps: Vec<App>,
    pub revision: u64,
    pub warning: Option<&'static str>,
}
impl Catalog {
    pub fn refresh_revision(&mut self) {
        use std::hash::{Hash, Hasher};
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        for a in &self.apps {
            a.name.hash(&mut hash);
            a.description.hash(&mut hash);
            a.target.hash(&mut hash);
            a.icon.hash(&mut hash);
        }
        self.revision = hash.finish();
    }
}
fn text(item: &IShellItem, kind: SIGDN) -> Result<String> {
    unsafe {
        let p = item.GetDisplayName(kind)?;
        let s = p.to_string();
        CoTaskMemFree(Some(p.0.cast()));
        Ok(s?)
    }
}
pub fn scan() -> Result<Catalog> {
    unsafe {
        let shortcut_descriptions = shortcut_descriptions();
        let folder: IShellItem = SHCreateItemFromParsingName(w!("shell:AppsFolder"), None)?;
        let enumerator: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        let mut apps = Vec::new();
        let mut seen = std::collections::HashSet::new();
        while apps.len() < 2048 {
            let mut items = [None];
            let mut fetched = 0;
            if enumerator.Next(&mut items, Some(&mut fetched)).is_err() || fetched == 0 {
                break;
            }
            let Some(item) = items[0].take() else {
                break;
            };
            let Ok(name) = text(&item, SIGDN_NORMALDISPLAY) else {
                continue;
            };
            let name = name.trim().to_string();
            let name = if name.to_lowercase().ends_with(".exe") {
                name[..name.len() - 4].to_string()
            } else {
                name
            };
            if name.is_empty() || !seen.insert(name.to_lowercase()) {
                continue;
            }
            let Ok(target) = text(&item, SIGDN_DESKTOPABSOLUTEPARSING) else {
                continue;
            };
            let aumid = crate::dock_property::object_aumid(&item.cast()?)
                .ok()
                .flatten();
            let icon = crate::dock::extract_shell_item(&item, 32)
                .or_else(|| {
                    aumid
                        .as_ref()
                        .and_then(|id| crate::dock::extract(&format!("shell:AppsFolder\\{id}"), 32))
                })
                .or_else(|| crate::dock::extract(&target, 32))
                .unwrap_or_else(|| crate::dock::generic(32, 0));
            let description = description(&item, &name).or_else(|| {
                shortcut_descriptions
                    .get(&name.to_lowercase())
                    .and_then(|s| s.as_deref())
                    .and_then(|s| clean_description(s, &name))
            });
            apps.push(App {
                name,
                description,
                target,
                aumid,
                icon,
            });
        }
        apps.sort_by_key(|a| a.name.to_lowercase());
        use std::hash::{Hash, Hasher};
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        for a in &apps {
            a.name.hash(&mut hash);
            a.description.hash(&mut hash);
            a.target.hash(&mut hash);
            a.icon.hash(&mut hash);
        }
        Ok(Catalog {
            apps,
            revision: hash.finish(),
            warning: None,
        })
    }
}
pub fn launch(app: &App) -> Result<()> {
    if let Some(id) = &app.aumid {
        if crate::dock::launch_packaged(id).is_ok() {
            return Ok(());
        }
    }
    let target: Vec<u16> = app.target.encode_utf16().chain(Some(0)).collect();
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(target.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize > 32 {
        Ok(())
    } else {
        Err(Error::new(
            windows::Win32::Foundation::E_FAIL,
            "Windows could not open this application",
        ))
    }
}
pub struct Worker {
    sender: Option<mpsc::SyncSender<()>>,
    latest: Arc<Mutex<Option<std::result::Result<Catalog, String>>>>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Worker {
    pub fn new() -> std::io::Result<Self> {
        Self::new_with_transform(|_| {})
    }
    pub fn new_with_transform(
        transform: impl Fn(&mut Catalog) + Send + 'static,
    ) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::sync_channel(1);
        let latest = Arc::new(Mutex::new(None));
        let result = latest.clone();
        let owner = crate::wallpaper::thread_id();
        let thread = std::thread::Builder::new()
            .name("awl-app-catalog".into())
            .spawn(move || {
                let _a = crate::Apartment::new().ok();
                while rx.recv().is_ok() {
                    let catalog = scan().map(|mut c| {
                        transform(&mut c);
                        c.refresh_revision();
                        c
                    });
                    *result.lock().unwrap() = Some(catalog.map_err(|e| e.to_string()));
                    crate::wallpaper::wake(owner);
                }
            })?;
        let worker = Self {
            sender: Some(tx),
            latest,
            thread: Some(thread),
        };
        worker.refresh();
        Ok(worker)
    }
    pub fn refresh(&self) {
        if let Some(s) = &self.sender {
            let _ = s.try_send(());
        }
    }
    pub fn take(&self) -> Option<std::result::Result<Catalog, String>> {
        self.latest.lock().unwrap().take()
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.sender.take();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn description_metadata_is_clean_bounded_and_not_a_duplicate() {
        assert_eq!(
            clean_description("  Voice\n and text   chat ", "Chat"),
            Some("Voice and text chat".into())
        );
        assert!(clean_description("Chat", "Chat").is_none());
        assert!(clean_description("ms-resource:Description", "Chat").is_none());
        assert_eq!(
            clean_description(&"🦉".repeat(201), "Chat")
                .unwrap()
                .chars()
                .count(),
            200
        );
    }
    #[test]
    #[ignore = "read-only app description coverage; counts only, no names/text exported"]
    fn native_description_coverage() {
        let _a = crate::Apartment::new().unwrap();
        let catalog = scan().unwrap();
        assert!(!catalog.apps.is_empty());
        let mut found = 0;
        for app in &catalog.apps {
            if let Some(description) = &app.description {
                assert!(description.chars().count() <= 200);
                assert!(!description.eq_ignore_ascii_case(&app.name));
                found += 1;
            }
        }
        println!(
            "description_coverage apps={} with_subtitle={found} names_exported=0 descriptions_exported=0",
            catalog.apps.len()
        );
    }
    #[test]
    #[ignore = "read-only native AppsFolder artwork; counts only, no names/images exported"]
    fn apps_folder_original_item_artwork() {
        let _a = crate::Apartment::new().unwrap();
        unsafe {
            let folder: IShellItem =
                SHCreateItemFromParsingName(w!("shell:AppsFolder"), None).unwrap();
            let enumerator: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems).unwrap();
            let mut examined = 0;
            let mut original_artwork = 0;
            let generic = crate::dock::generic(32, 0);
            for _ in 0..64 {
                let mut items = [None];
                let mut fetched = 0;
                if enumerator.Next(&mut items, Some(&mut fetched)).is_err() || fetched == 0 {
                    break;
                }
                let Some(item) = items[0].take() else {
                    break;
                };
                examined += 1;
                if let Some(pixels) = crate::dock::extract_shell_item(&item, 32) {
                    assert_eq!(pixels.len(), 32 * 32 * 4);
                    assert!(pixels.chunks_exact(4).any(|p| p[3] > 0));
                    if pixels != generic {
                        original_artwork += 1;
                    }
                }
            }
            assert!(examined > 0);
            assert!(original_artwork > 0, "No original-item artwork available");
            println!(
                "shell_artwork examined={examined} original_item_icons={original_artwork} names_exported=0 images_exported=0"
            );
        }
    }
}
