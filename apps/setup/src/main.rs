//! Awl-Flow-Setup.exe (AWL_100.md): installs Awl Flow for the current user
//! with no admin rights and no terminal; also the updater's installer and
//! the uninstaller behind Settings → Apps.
#![windows_subsystem = "windows"]

mod files;

use files::Mode;
use std::path::{Path, PathBuf};
use windows::core::{HSTRING, Interface};

/// The Awl Flow release build this setup carries (see build.rs).
const AWL: &[u8] = include_bytes!(env!("AWL_PAYLOAD"));
const VERSION: &str = env!("CARGO_PKG_VERSION");
const TITLE: &str = "Awl Flow Setup";
const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Awl-Flow";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = match files::mode(&args) {
        Ok(m) => m,
        Err(e) => {
            awl_platform::dialog::tell(TITLE, "Awl Flow Setup", &e, true);
            std::process::exit(2);
        }
    };
    let result = match &mode {
        Mode::Files(root) => self_bytes().and_then(|setup| {
            files::write(root, AWL, &setup).map_err(|e| format!("Couldn't write the files: {e}"))
        }),
        _ => run(&mode),
    };
    if let Err(e) = result {
        if !matches!(mode, Mode::Files(_)) {
            awl_platform::dialog::tell(TITLE, "Something went wrong", &e, true);
        }
        std::process::exit(1);
    }
}

fn self_bytes() -> Result<Vec<u8>, String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    std::fs::read(me).map_err(|e| e.to_string())
}

fn local() -> Result<PathBuf, String> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| "LOCALAPPDATA is not set".into())
}

fn run(mode: &Mode) -> Result<(), String> {
    let root = local()?;
    match mode {
        Mode::Install => {
            if AWL.is_empty() {
                return Err("This setup was built without Awl Flow.".into());
            }
            let answer = awl_platform::dialog::ask(&awl_platform::dialog::Ask {
                title: TITLE,
                heading: &format!("Install Awl Flow {VERSION}"),
                body: "Awl Flow is installed for you only (no admin rights) in your \
                       AppData folder. It starts when setup is done.",
                yes: "Install",
                no: "Cancel",
                check: Some("Start Awl Flow when I sign in"),
                checked: true,
            });
            if !answer.yes {
                return Ok(());
            }
            install(&root, Some(answer.checked))
        }
        Mode::Update => install(&root, None),
        Mode::Uninstall => {
            let answer = awl_platform::dialog::ask(&awl_platform::dialog::Ask {
                title: TITLE,
                heading: "Uninstall Awl Flow?",
                body: "Awl Flow closes and is removed. Your settings stay in \
                       AppData\\Local\\Awl-Flow.",
                yes: "Uninstall",
                no: "Cancel",
                check: None,
                checked: false,
            });
            if !answer.yes {
                return Ok(());
            }
            // The setup in the app folder can't delete itself: a temporary
            // copy does the work.
            let copy =
                std::env::temp_dir().join(format!("Awl-Flow-Uninstall-{}.exe", std::process::id()));
            std::fs::write(&copy, self_bytes()?).map_err(|e| e.to_string())?;
            std::process::Command::new(&copy)
                .arg("--uninstall-now")
                .spawn()
                .map_err(|e| e.to_string())?;
            Ok(())
        }
        Mode::UninstallNow => {
            close_running(&root)?;
            uninstall(&root)?;
            awl_platform::dialog::tell(TITLE, "Awl Flow was uninstalled", "", false);
            Ok(())
        }
        Mode::Files(_) => unreachable!(),
    }
}

/// `autostart`: Some(choice) from the install question; None for an
/// update, which keeps the user's choice.
fn install(root: &Path, autostart: Option<bool>) -> Result<(), String> {
    if AWL.is_empty() {
        return Err("This setup was built without Awl Flow.".into());
    }
    close_running(root)?;
    let setup = self_bytes()?;
    files::write(root, AWL, &setup).map_err(|e| format!("Couldn't copy Awl Flow: {e}"))?;
    let exe = files::app_exe(root);
    let app = files::app_dir(root);
    let identity = register_package(&files::package_dir(root), &app);
    let _ = shortcut(&exe);
    uninstall_entry(root)?;
    set_autostart(&exe, &app, autostart);
    std::process::Command::new(&exe)
        .current_dir(&app)
        .spawn()
        .map_err(|e| format!("Couldn't start Awl Flow: {e}"))?;
    if let (Err(e), Some(_)) = (identity, autostart) {
        awl_platform::dialog::tell(
            TITLE,
            "Awl Flow is installed",
            &format!(
                "Windows didn't allow notification access for Awl Flow, so the \
                 Notifications tab stays empty. Everything else works. Turning on \
                 Developer Mode in Windows Settings and running setup again \
                 allows it.\n\n{e}"
            ),
            false,
        );
    }
    Ok(())
}

fn uninstall(root: &Path) -> Result<(), String> {
    use awl_platform::autostart::Store;
    let mut store = awl_platform::autostart::Registry;
    let _ = store.remove(awl_core::product::DATA_DIR);
    if let Some(link) = shortcut_path() {
        let _ = std::fs::remove_file(link);
    }
    remove_package();
    unsafe {
        let _ = windows::Win32::System::Registry::RegDeleteTreeW(
            windows::Win32::System::Registry::HKEY_CURRENT_USER,
            &HSTRING::from(UNINSTALL_KEY),
        );
    }
    files::remove(root).map_err(|e| format!("Couldn't remove the files: {e}"))
}

/// Close every running Awl Flow and wait (up to 15 s) until the installed
/// exe can be replaced.
fn close_running(root: &Path) -> Result<(), String> {
    let exe = files::app_exe(root);
    let start = std::time::Instant::now();
    loop {
        let open = awl_platform::request_shutdown_for(None).is_ok();
        let free = !exe.exists() || std::fs::OpenOptions::new().write(true).open(&exe).is_ok();
        if !open && free {
            return Ok(());
        }
        if start.elapsed() > std::time::Duration::from_secs(15) {
            return Err("Awl Flow is still running. Quit it and try again.".into());
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}

/// Register the package identity (notification access): a loose package
/// with external location, which Windows accepts only with Developer Mode
/// on (no code-signing certificate yet); otherwise setup goes on without it. A registration with another publisher
/// or version is replaced; the same one is kept (keeping the user's
/// notification consent).
fn register_package(package: &Path, app: &Path) -> Result<(), String> {
    use windows::Foundation::Uri;
    use windows::Management::Deployment::{PackageManager, RegisterPackageOptions};
    let manager = PackageManager::new().map_err(|e| e.to_string())?;
    let publisher = "CN=Awl-Flow";
    if let Ok(found) = manager.FindPackagesByUserSecurityId(&HSTRING::new()) {
        for p in found {
            let Ok(id) = p.Id() else { continue };
            if id.Name().map(|n| n.to_string()).as_deref() != Ok("Awl.Flow") {
                continue;
            }
            let same = id.Publisher().map(|s| s.to_string()).as_deref() == Ok(publisher)
                && id
                    .Version()
                    .is_ok_and(|v| (v.Major, v.Minor, v.Build, v.Revision) == (1, 0, 0, 0))
                && p.InstalledPath()
                    .is_ok_and(|l| Path::new(&l.to_string()) == package);
            if same {
                return Ok(());
            }
            if let Ok(full) = id.FullName() {
                let _ = manager.RemovePackageAsync(&full).and_then(|op| op.join());
            }
        }
    }
    let manifest = Uri::CreateUri(&HSTRING::from(
        package.join("AppxManifest.xml").to_string_lossy().as_ref(),
    ))
    .map_err(|e| e.to_string())?;
    let external = Uri::CreateUri(&HSTRING::from(app.to_string_lossy().as_ref()))
        .map_err(|e| e.to_string())?;
    let options = RegisterPackageOptions::new().map_err(|e| e.to_string())?;
    options
        .SetExternalLocationUri(&external)
        .map_err(|e| e.to_string())?;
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

fn remove_package() {
    use windows::Management::Deployment::PackageManager;
    let Ok(manager) = PackageManager::new() else {
        return;
    };
    let Ok(found) = manager.FindPackagesByUserSecurityId(&HSTRING::new()) else {
        return;
    };
    for p in found {
        let Ok(id) = p.Id() else { continue };
        if id.Name().map(|n| n.to_string()).as_deref() == Ok("Awl.Flow") {
            if let Ok(full) = id.FullName() {
                let _ = manager.RemovePackageAsync(&full).and_then(|op| op.join());
            }
        }
    }
}

fn shortcut_path() -> Option<PathBuf> {
    use windows::Win32::UI::Shell::{FOLDERID_Programs, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
    let path = unsafe { SHGetKnownFolderPath(&FOLDERID_Programs, KF_FLAG_DEFAULT, None) }.ok()?;
    let dir = PathBuf::from(unsafe { path.to_string() }.ok()?);
    unsafe { windows::Win32::System::Com::CoTaskMemFree(Some(path.0 as *const _)) };
    Some(dir.join("Awl Flow.lnk"))
}

/// Start menu → Awl Flow.
fn shortcut(exe: &Path) -> windows::core::Result<()> {
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
    let Some(link) = shortcut_path() else {
        return Ok(());
    };
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let shell: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        shell.SetPath(&HSTRING::from(exe.as_os_str()))?;
        if let Some(dir) = exe.parent() {
            shell.SetWorkingDirectory(&HSTRING::from(dir.as_os_str()))?;
        }
        shell.SetDescription(&HSTRING::from("Awl Flow"))?;
        shell.SetIconLocation(&HSTRING::from(exe.as_os_str()), 0)?;
        let file: IPersistFile = shell.cast()?;
        file.Save(&HSTRING::from(link.as_os_str()), true)?;
    }
    Ok(())
}

/// Settings → Apps → Awl Flow, with Uninstall.
fn uninstall_entry(root: &Path) -> Result<(), String> {
    use windows::Win32::System::Registry::*;
    let setup = files::setup_exe(root);
    let exe = files::app_exe(root);
    let size_kb = ((AWL.len() * 2) / 1024) as u32;
    let strings = [
        ("DisplayName", "Awl Flow".to_owned()),
        ("DisplayVersion", VERSION.to_owned()),
        ("Publisher", "Awl Flow".to_owned()),
        ("DisplayIcon", exe.display().to_string()),
        (
            "InstallLocation",
            files::app_dir(root).display().to_string(),
        ),
        (
            "UninstallString",
            format!("\"{}\" --uninstall", setup.display()),
        ),
        (
            "URLInfoAbout",
            "https://github.com/JeremiahOladele/Awl-Flow".to_owned(),
        ),
    ];
    let key = HSTRING::from(UNINSTALL_KEY);
    for (name, value) in strings {
        let wide: Vec<u16> = value.encode_utf16().chain(Some(0)).collect();
        let status = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                &key,
                &HSTRING::from(name),
                REG_SZ.0,
                Some(wide.as_ptr() as *const _),
                (wide.len() * 2) as u32,
            )
        };
        if status.is_err() {
            return Err(format!(
                "Couldn't add Awl Flow to Settings → Apps ({status:?})"
            ));
        }
    }
    for (name, value) in [
        ("NoModify", 1u32),
        ("NoRepair", 1),
        ("EstimatedSize", size_kb),
    ] {
        let _ = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                &key,
                &HSTRING::from(name),
                REG_DWORD.0,
                Some(&value as *const u32 as *const _),
                4,
            )
        };
    }
    Ok(())
}

/// The sign-in start: on or off as chosen at install; on an update, an
/// existing value is pointed at the installed exe (with `--autostart`).
fn set_autostart(exe: &Path, app: &Path, choice: Option<bool>) {
    use awl_platform::autostart::{Registry, Store, command};
    let name = awl_core::product::DATA_DIR;
    let mut store = Registry;
    let _ = store.remove(awl_core::product::LEGACY_DIR);
    let on = choice.unwrap_or_else(|| matches!(store.get(name), Ok(Some(_))));
    if on {
        let _ = store.set(name, &command(exe, &[], app));
    } else if choice == Some(false) {
        let _ = store.remove(name);
    }
}
