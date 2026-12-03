//! Read-only installed-app catalog from the Windows AppsFolder; worker only.
use std::sync::{Arc, Mutex, mpsc};
use windows::{
    Win32::{
        System::Com::CoTaskMemFree,
        UI::{Shell::*, WindowsAndMessaging::*},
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
/// Display formatting is deliberately separate from the exact Shell identity.
fn catalog_names(display: &str, exact_identity: String) -> (String, String) {
    let display = display.trim();
    let name = if display.to_lowercase().ends_with(".exe") {
        &display[..display.len() - 4]
    } else {
        display
    };
    (name.to_string(), exact_identity)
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
            let Ok(display) = text(&item, SIGDN_NORMALDISPLAY) else {
                continue;
            };
            let Ok(exact_identity) = text(&item, SIGDN_DESKTOPABSOLUTEPARSING) else {
                continue;
            };
            let (name, target) = catalog_names(&display, exact_identity);
            if name.is_empty() || !seen.insert(name.to_lowercase()) {
                continue;
            }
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
struct DefaultCommand {
    context: IContextMenu,
    menu: HMENU,
    offset: u32,
}
impl Drop for DefaultCommand {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyMenu(self.menu);
        }
    }
}
fn launch_error() -> Error {
    Error::new(
        windows::Win32::Foundation::E_FAIL,
        "Windows could not open this application",
    )
}
fn resolve_shell_item(target: &str) -> Result<IShellItem> {
    if target.trim().is_empty() || target.contains('\0') {
        return Err(launch_error());
    }
    let wide: Vec<_> = target.encode_utf16().chain([0]).collect();
    unsafe {
        if let Ok(item) = SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None) {
            return Ok(item);
        }
        // AppsFolder returns child parsing identities which are not necessarily
        // reparsable against the desktop. Qualify the lookup, never the stored
        // identity: no trimming, case changes, extension stripping or escaping.
        let qualified: Vec<_> = format!("shell:AppsFolder\\{target}")
            .encode_utf16()
            .chain([0])
            .collect();
        SHCreateItemFromParsingName(PCWSTR(qualified.as_ptr()), None)
    }
}
/// Read-only executable matching metadata; never replaces the launch identity.
/// System.Link.TargetParsingPath is documented by Microsoft (propID2).
pub fn matching_executable(app: &App) -> Option<String> {
    unsafe {
        let item = resolve_shell_item(&app.target).ok()?;
        let path = |item: &IShellItem| -> Option<String> {
            let text = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
            let result = text.to_string().ok();
            CoTaskMemFree(Some(text.0.cast()));
            result
        };
        let linked = item.cast::<IShellItem2>().ok().and_then(|i| {
            let key = windows::Win32::Foundation::PROPERTYKEY {
                fmtid: GUID::from_u128(0xb9b4b3fc_2b51_4a42_b5d8_324146afcf25),
                pid: 2,
            };
            let text = i.GetString(&key).ok()?;
            let result = text.to_string().ok();
            CoTaskMemFree(Some(text.0.cast()));
            result
        });
        let candidate = linked
            .and_then(|s| resolve_shell_item(&s).ok())
            .and_then(|i| path(&i))
            .or_else(|| path(&item))?;
        if candidate.to_ascii_lowercase().ends_with(".lnk") {
            use windows::Win32::System::Com::{
                CLSCTX_INPROC_SERVER, CoCreateInstance, IPersistFile, STGM_READ,
            };
            let link: IShellLinkW =
                CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
            let persist: IPersistFile = link.cast().ok()?;
            let wide: Vec<_> = candidate.encode_utf16().chain([0]).collect();
            persist.Load(PCWSTR(wide.as_ptr()), STGM_READ).ok()?;
            return crate::taskbar_pins::link_target(&link)
                .filter(|s| s.to_ascii_lowercase().ends_with(".exe"));
        }
        candidate
            .to_ascii_lowercase()
            .ends_with(".exe")
            .then_some(candidate)
    }
}
fn default_command(target: &str) -> Result<DefaultCommand> {
    unsafe {
        let item = resolve_shell_item(target)?;
        let context: IContextMenu = item.BindToHandler(None, &BHID_SFUIObject)?;
        let mut command = DefaultCommand {
            context,
            menu: CreatePopupMenu()?,
            offset: 0,
        };
        // Populate only the default verb. The native menu is never shown and
        // adds no HWND. Shell namespace items are not ordinary file paths.
        command
            .context
            .QueryContextMenu(command.menu, 0, 1, 0x7fff, CMF_DEFAULTONLY)
            .ok()?;
        let id = GetMenuDefaultItem(command.menu, 0, GET_MENU_DEFAULT_ITEM_FLAGS(0));
        if !(1..=0x7fff).contains(&id) {
            return Err(launch_error());
        }
        command.offset = id - 1;
        Ok(command)
    }
}
fn explorer_fallback(exact_identity: &str) -> Result<()> {
    if exact_identity.trim().is_empty() || exact_identity.contains(['\0', '"']) {
        return Err(launch_error());
    }
    unsafe {
        let windows = SHGetKnownFolderPath(&FOLDERID_Windows, KF_FLAG_DEFAULT, None)?;
        let root = windows.to_string();
        CoTaskMemFree(Some(windows.0.cast()));
        let executable: Vec<_> = std::path::PathBuf::from(root?)
            .join("explorer.exe")
            .to_string_lossy()
            .encode_utf16()
            .chain([0])
            .collect();
        // One quoted Shell namespace argument to Explorer, never a command
        // interpreter or query. Preserve the exact enumerated identity inside it.
        let argument: Vec<_> = format!("\"shell:AppsFolder\\{exact_identity}\"")
            .encode_utf16()
            .chain([0])
            .collect();
        let result = ShellExecuteW(
            None,
            PCWSTR::null(),
            PCWSTR(executable.as_ptr()),
            PCWSTR(argument.as_ptr()),
            None,
            SW_SHOWNORMAL,
        );
        if result.0 as isize > 32 {
            Ok(())
        } else {
            Err(launch_error())
        }
    }
}
pub fn launch(app: &App) -> Result<()> {
    if app.target.trim().is_empty() || app.target.contains('\0') {
        return Err(launch_error());
    }
    if let Some(id) = app.aumid.as_deref().filter(|id| id.contains('!')) {
        if crate::dock::launch_packaged(id).is_ok() {
            return Ok(());
        }
    }
    let result = (|| unsafe {
        let command = default_command(&app.target)?;
        // An integer verb is the offset supplied by QueryContextMenu, not text.
        // Let the namespace/shortcut handler activate desktop or packaged apps
        // and preserve any registered arguments. Never execute the search query.
        command.context.InvokeCommand(&CMINVOKECOMMANDINFO {
            cbSize: std::mem::size_of::<CMINVOKECOMMANDINFO>() as u32,
            fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
            lpVerb: PCSTR(command.offset as usize as *const u8),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        })
    })();
    result
        .or_else(|_| explorer_fallback(&app.target))
        .map_err(|_| launch_error())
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
    fn generated_catalog_identities_are_byte_identical() {
        for (display, exact) in [
            ("  Generated Package.exe  ", "Generated.Package_abcdef!App"),
            (
                "  Generated Desktop.EXE ",
                r"{01234567-89AB-CDEF-0123-456789ABCDEF}\path\app.exe",
            ),
            (
                "  Generated Unicode.exe ",
                "C:\\Generated Folder\\Unicode Ω (Sample)\\App.exe ",
            ),
            (
                " Generated escaping.exe ",
                r"{01234567-89AB-CDEF-0123-456789ABCDEF}\\path\\app.exe",
            ),
        ] {
            let original = exact.as_bytes().to_vec();
            let (name, identity) = catalog_names(display, exact.into());
            assert!(!name.ends_with(".exe") && !name.ends_with(".EXE"));
            assert_eq!(identity.as_bytes(), original);
        }
    }
    #[test]
    #[ignore = "mixed live target resolution only; boolean/count/HRESULT output, no launch"]
    fn native_mixed_launch_target_resolution() {
        let _a = crate::Apartment::new().unwrap();
        let catalog = scan().unwrap();
        let mut counts = std::collections::BTreeMap::<&str, (usize, usize, usize)>::new();
        let mut errors = std::collections::BTreeMap::<(&str, i32), usize>::new();
        for app in &catalog.apps {
            let kind = entry_kind(&app.target);
            let count = counts.entry(kind).or_default();
            if count.0 + count.1 >= 32 {
                continue;
            }
            let wide: Vec<_> = app.target.encode_utf16().chain([0]).collect();
            let direct: Result<IShellItem> =
                unsafe { SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None) };
            count.2 += usize::from(direct.is_err());
            match resolve_shell_item(&app.target) {
                Ok(_) => count.0 += 1,
                Err(error) => {
                    count.1 += 1;
                    *errors.entry((kind, error.code().0)).or_default() += 1;
                }
            }
        }
        for (kind, (success, failure, raw_failures)) in &counts {
            println!(
                "kind={kind} api=SHCreateItemFromParsingName success={success} failure={failure} raw_desktop_parse_failures={raw_failures} stored_identity_modified=false installed_apps_launched=false"
            );
        }
        for ((kind, hr), count) in errors {
            println!("kind={kind} count={count} api=SHCreateItemFromParsingName hr={hr:#010x}");
        }
        assert!(
            counts.values().map(|c| c.0 + c.1).sum::<usize>() >= 20,
            "Live resolution sample insufficient"
        );
        assert!(
            counts.len() >= 2,
            "Live resolution sample must include mixed kinds"
        );
        assert!(
            counts.values().all(|c| c.1 == 0),
            "Sampled Shell launch target resolution failed"
        );
    }
    fn entry_kind(identity: &str) -> &'static str {
        if identity.contains('!') {
            "packaged"
        } else if identity.starts_with('{') {
            "desktop_brace"
        } else {
            "other"
        }
    }
    #[test]
    #[ignore = "boolean-only diagnosis; read-only AppsFolder, no launches or identities exported"]
    fn native_launch_identity_diagnosis() {
        let _a = crate::Apartment::new().unwrap();
        let catalog = scan().unwrap();
        let mut groups = std::collections::BTreeMap::new();
        let folder: IShellItem =
            unsafe { SHCreateItemFromParsingName(w!("shell:AppsFolder"), None) }.unwrap();
        let enumerator: IEnumShellItems =
            unsafe { folder.BindToHandler(None, &BHID_EnumItems) }.unwrap();
        let mut counts = std::collections::BTreeMap::<&str, usize>::new();
        for _ in 0..2048 {
            let mut items = [None];
            let mut fetched = 0;
            if unsafe { enumerator.Next(&mut items, Some(&mut fetched)) }.is_err() || fetched == 0 {
                break;
            }
            let Some(item) = items[0].take() else {
                break;
            };
            let Ok(display) = text(&item, SIGDN_NORMALDISPLAY) else {
                continue;
            };
            let name = display.trim();
            let name = if name.to_lowercase().ends_with(".exe") {
                &name[..name.len() - 4]
            } else {
                name
            };
            let Some(app) = catalog.apps.iter().find(|app| app.name == name) else {
                continue;
            };
            let original = text(&item, SIGDN_DESKTOPABSOLUTEPARSING)
                .expect("Enumeration identity unavailable");
            let kind = entry_kind(&original);
            let count = counts.entry(kind).or_default();
            if *count >= 32 {
                continue;
            }
            *count += 1;
            let same = app.target.as_bytes() == original.as_bytes();
            let brace_trim = !same && app.target == original.trim_matches(['{', '}']);
            let slash_trim = !same && app.target == original.trim_matches('\\');
            let case_change = !same && app.target.eq_ignore_ascii_case(&original);
            let exe_strip = !same
                && original.to_lowercase().ends_with(".exe")
                && app.target == original[..original.len() - 4];
            let trailing_change = !same && app.target == original.trim_end();
            let double_escape = !same && app.target.replace("\\\\", "\\") == original;
            let wide: Vec<_> = app.target.encode_utf16().chain([0]).collect();
            let parsed: Result<IShellItem> =
                unsafe { SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None) };
            let raw_hr = parsed.err().map_or(0, |e| e.code().0);
            let old_hr = default_command(&app.target).err().map_or(0, |e| e.code().0);
            let original_context: Result<IContextMenu> =
                unsafe { item.BindToHandler(None, &BHID_SFUIObject) };
            let context_hr = original_context.err().map_or(0, |e| e.code().0);
            *groups
                .entry((
                    kind,
                    same,
                    brace_trim,
                    slash_trim,
                    case_change,
                    exe_strip,
                    trailing_change,
                    double_escape,
                    raw_hr,
                    old_hr,
                    context_hr,
                ))
                .or_insert(0usize) += 1;
        }
        for ((kind, same, brace, slash, case, exe, trailing, escaped, raw, old, context), count) in
            groups
        {
            println!(
                "kind={kind} count={count} stored_equals_enumerated={same} normalization_touched={} brace_trim={brace} backslash_trim={slash} case_change={case} exe_strip={exe} trailing_change={trailing} double_escape={escaped} identity_rebuilt=false api=SHCreateItemFromParsingName hr={raw:#010x} prior_api=default_command prior_hr={old:#010x} original_api=IShellItem_BindToHandler original_hr={context:#010x}",
                !same
            );
        }
        assert!(
            counts.values().sum::<usize>() >= 20,
            "Live diagnosis sample insufficient"
        );
        println!("installed_apps_launched=false identities_exported=false");
    }
    fn generated_app(target: String) -> App {
        App {
            name: "Generated launch fixture".into(),
            description: None,
            target,
            aumid: None,
            icon: crate::dock::generic(32, 0),
        }
    }
    #[test]
    fn invalid_launch_targets_return_only_fixed_error() {
        for target in ["", "  ", "generated\0target"] {
            let error = launch(&generated_app(target.into())).unwrap_err();
            assert_eq!(error.code(), windows::Win32::Foundation::E_FAIL);
            assert_eq!(error.message(), "Windows could not open this application");
        }
    }
    #[test]
    #[ignore = "native generated shortcut/helper launch only; no installed-app activation"]
    fn native_launch_generated_shortcut() {
        use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, IPersistFile};
        let _a = crate::Apartment::new().unwrap();
        let helper = std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("examples/search_launch_fixture.exe");
        assert!(
            helper.is_file(),
            "Build the dedicated search_launch_fixture example first"
        );
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/search-launch-fixture/Generated space 🦉");
        std::fs::create_dir_all(&dir).unwrap();
        let canonical = dir.canonicalize().unwrap();
        // Shell receives a normal absolute path, as in the catalog; Rust's
        // canonicalize adds a verbatim filesystem prefix on Windows.
        let dir = std::path::PathBuf::from(canonical.to_string_lossy().trim_start_matches(r"\\?\"));
        let receipt = dir.join("generated receipt.txt");
        let shortcut = dir.join("Generated launch shortcut.lnk");
        if receipt.exists() {
            std::fs::remove_file(&receipt).unwrap();
        }
        let wide = |value: &str| value.encode_utf16().chain([0]).collect::<Vec<_>>();
        unsafe {
            let link: IShellLinkW =
                CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            let helper_wide = wide(&helper.to_string_lossy());
            link.SetPath(PCWSTR(helper_wide.as_ptr())).unwrap();
            let args = wide(&format!(
                "--awl-generated-launch-fixture \"{}\"",
                receipt.display()
            ));
            link.SetArguments(PCWSTR(args.as_ptr())).unwrap();
            let persist: IPersistFile = link.cast().unwrap();
            let dest = wide(&shortcut.to_string_lossy());
            persist.Save(PCWSTR(dest.as_ptr()), true).unwrap();
        }
        let generated = generated_app(shortcut.to_string_lossy().into_owned());
        let matched = matching_executable(&generated)
            .expect("Generated executable matching identity unavailable");
        assert!(crate::dock::same_exe(&matched, &helper.to_string_lossy()));
        launch(&generated).expect("Generated Shell default command failed");
        let started = std::time::Instant::now();
        while !receipt.exists() && started.elapsed() < std::time::Duration::from_secs(5) {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(
            std::fs::read(&receipt).expect("Generated launch receipt missing"),
            b"generated launch completed"
        );
        println!(
            "generated_shell_launch=true shortcut_arguments_preserved=true unicode_space_path=true installed_apps_launched=0"
        );
    }
    #[test]
    #[ignore = "read-only AppsFolder default command resolution; counts only, no launches"]
    fn native_apps_folder_default_commands() {
        let _a = crate::Apartment::new().unwrap();
        let catalog = scan().unwrap();
        let mut examined = 0;
        for app in catalog.apps.iter().take(32) {
            default_command(&app.target).expect("Catalog Shell default command unavailable");
            examined += 1;
        }
        assert!(examined > 0);
        println!(
            "catalog_default_commands_resolved={examined} installed_apps_launched=0 identities_exported=0"
        );
    }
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
