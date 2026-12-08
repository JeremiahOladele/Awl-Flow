//! AWL_142: Awl's Spotify player window. Spotify's own Web Player runs in
//! Microsoft Edge (part of Windows 11) as a small app-mode window with its
//! own profile in Awl's data folder and autoplay allowed. Awl controls it
//! through the Web API like any Spotify Connect device. Nothing is embedded
//! in Awl (no WebView: project rule; Spotify's player needs Widevine DRM,
//! which only a full browser has).
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::System::Registry::{HKEY, HKEY_CLASSES_ROOT, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, PCWSTR};

pub const PLAYER_URL: &str = "https://open.spotify.com/";

fn reg_string(root: HKEY, key: &str, value: Option<&str>) -> Option<String> {
    let key = HSTRING::from(key);
    let value = value.map(HSTRING::from);
    let name = value.as_ref().map_or(PCWSTR::null(), |v| PCWSTR(v.as_ptr()));
    let mut size = 0u32;
    let e = unsafe { RegGetValueW(root, &key, name, RRF_RT_REG_SZ, None, None, Some(&mut size)) };
    if e.is_err() {
        return None;
    }
    let mut buffer = vec![0u16; (size as usize).div_ceil(2) + 1];
    let mut bytes = (buffer.len() * 2) as u32;
    let e = unsafe {
        RegGetValueW(root, &key, name, RRF_RT_REG_SZ, None, Some(buffer.as_mut_ptr().cast()), Some(&mut bytes))
    };
    if e.is_err() {
        return None;
    }
    let len = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
    Some(String::from_utf16_lossy(&buffer[..len]))
}

/// Whether an app is registered for `spotify:` links (the Spotify app).
pub fn spotify_app_registered() -> bool {
    reg_string(HKEY_CLASSES_ROOT, r"spotify\shell\open\command", None).is_some_and(|c| !c.trim().is_empty())
}

/// Microsoft Edge's executable, if present.
pub fn edge_path() -> Option<PathBuf> {
    let registered = reg_string(
        HKEY_LOCAL_MACHINE,
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\msedge.exe",
        None,
    )
    .map(|p| PathBuf::from(p.trim_matches('"')));
    let standard = ["ProgramFiles(x86)", "ProgramFiles"].into_iter().filter_map(|v| {
        std::env::var_os(v).map(|d| Path::new(&d).join(r"Microsoft\Edge\Application\msedge.exe"))
    });
    registered.into_iter().chain(standard).find(|p| p.is_file())
}

/// The player window's command-line arguments.
pub fn player_args(profile: &Path) -> Vec<String> {
    vec![
        format!("--app={PLAYER_URL}"),
        format!("--user-data-dir={}", profile.display()),
        "--autoplay-policy=no-user-gesture-required".into(),
        "--no-first-run".into(),
        "--no-default-browser-check".into(),
        "--window-size=460,720".into(),
    ]
}

/// Start the player window (Edge in app mode with Awl's own profile).
pub fn open(profile: &Path) -> Result<(), String> {
    let edge = edge_path().ok_or("Microsoft Edge was not found")?;
    std::fs::create_dir_all(profile).map_err(|e| e.to_string())?;
    std::process::Command::new(edge)
        .args(player_args(profile))
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Whether a window title is the player window's: the Web Player in app
/// mode is titled by the page alone; an ordinary Edge window ends with
/// "Microsoft Edge".
pub fn is_player_title(title: &str) -> bool {
    let t = title.trim();
    !t.contains("Microsoft Edge") && (t.starts_with("Spotify") || t.contains(" • "))
}
/// Whether the window belongs to an msedge.exe process.
fn edge_window(hwnd: HWND) -> bool {
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    let Ok(process) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }) else {
        return false;
    };
    let mut name = [0u16; 520];
    let mut len = name.len() as u32;
    let ok = unsafe {
        QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, windows::core::PWSTR(name.as_mut_ptr()), &mut len)
    }
    .is_ok();
    unsafe {
        let _ = windows::Win32::Foundation::CloseHandle(process);
    }
    ok && String::from_utf16_lossy(&name[..len as usize]).to_lowercase().ends_with("\\msedge.exe")
}

unsafe extern "system" fn minimise_one(hwnd: HWND, found: LPARAM) -> BOOL {
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return true.into();
        }
        let mut class = [0u16; 64];
        let n = GetClassNameW(hwnd, &mut class) as usize;
        if String::from_utf16_lossy(&class[..n]) != "Chrome_WidgetWin_1" {
            return true.into();
        }
        let mut title = [0u16; 256];
        let n = GetWindowTextW(hwnd, &mut title) as usize;
        if is_player_title(&String::from_utf16_lossy(&title[..n])) && edge_window(hwnd) {
            let _ = ShowWindow(hwnd, SW_MINIMIZE);
            *(found.0 as *mut u32) += 1;
        }
        true.into()
    }
}
/// Minimise the player window once it plays; returns how many were found.
pub fn minimise() -> u32 {
    let mut found = 0u32;
    unsafe {
        let _ = EnumWindows(Some(minimise_one), LPARAM(&mut found as *mut u32 as isize));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AWL_142 W1: the player's arguments and title rule; Edge is found on
    /// Windows 11; the registry check answers without opening anything.
    #[test]
    fn w1_player_window() {
        let args = player_args(Path::new(r"C:\data\player"));
        assert_eq!(args[0], "--app=https://open.spotify.com/");
        assert_eq!(args[1], r"--user-data-dir=C:\data\player");
        assert!(args.contains(&"--autoplay-policy=no-user-gesture-required".to_string()));
        assert!(is_player_title("Spotify - Web Player: Music for everyone"));
        assert!(is_player_title("Her Love • Rarin"));
        assert!(!is_player_title("Spotify - Web Player and 3 more pages - Personal - Microsoft Edge"));
        assert!(!is_player_title("Inbox - Mail"));
        assert!(edge_path().is_some(), "Edge ships with Windows 11");
        let _ = spotify_app_registered();
    }
}
