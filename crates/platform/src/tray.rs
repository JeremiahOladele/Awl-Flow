//! AWL_158: the apps Windows shows as background apps, i.e. those with a live
//! notification-area icon. Windows keeps a register of every icon it has
//! shown (read here, never written); each one is checked live. On demand only.
use std::collections::{BTreeMap, BTreeSet};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::CoTaskMemFree, Registry::*},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::*,
};

const REGISTER: PCWSTR = w!("Control Panel\\NotifyIconSettings");

/// An icon Windows has shown at some time.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Icon {
    /// Full path of the program that added it.
    pub path: String,
    pub id: Id,
    pub tooltip: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Id {
    Number(u32),
    Guid(GUID),
}

fn parse_guid(text: &str) -> Option<GUID> {
    let hex: String = text
        .trim()
        .strip_prefix('{')?
        .strip_suffix('}')?
        .chars()
        .filter(|c| *c != '-')
        .collect();
    (hex.len() == 32)
        .then(|| u128::from_str_radix(&hex, 16).ok())
        .flatten()
        .map(GUID::from_u128)
}
/// "{known folder}\rest" as a normal path; other paths as they are.
pub fn resolve_path(path: &str) -> Option<String> {
    if !path.starts_with('{') {
        return Some(path.to_owned());
    }
    let (folder, rest) = path.split_once('\\')?;
    let folder = parse_guid(folder)?;
    unsafe {
        let base = SHGetKnownFolderPath(&folder, KF_FLAG_DEFAULT, None).ok()?;
        let text = base.to_string().ok();
        CoTaskMemFree(Some(base.0.cast()));
        Some(format!("{}\\{rest}", text?.trim_end_matches('\\')))
    }
}
/// The icon's first tooltip line when it reads as a name.
fn title(tooltip: &str) -> Option<String> {
    let line = tooltip.lines().next()?.trim();
    (!line.is_empty() && line.chars().count() <= 32).then(|| line.to_owned())
}

struct Key(HKEY);
impl Drop for Key {
    fn drop(&mut self) {
        let _ = unsafe { RegCloseKey(self.0) };
    }
}
fn string(key: HKEY, sub: PCWSTR, name: PCWSTR) -> Option<String> {
    let mut data = [0u16; 2048];
    let mut bytes = size_of_val(&data) as u32;
    unsafe { RegGetValueW(key, sub, name, RRF_RT_REG_SZ, None, Some(data.as_mut_ptr().cast()), Some(&mut bytes)) }
        .ok()
        .ok()?;
    let end = data.iter().position(|c| *c == 0).unwrap_or(data.len());
    (end > 0).then(|| String::from_utf16_lossy(&data[..end]))
}
fn number(key: HKEY, sub: PCWSTR, name: PCWSTR) -> Option<u32> {
    let mut data = 0u32;
    let mut bytes = size_of::<u32>() as u32;
    unsafe {
        RegGetValueW(key, sub, name, RRF_RT_REG_DWORD, None, Some((&mut data as *mut u32).cast()), Some(&mut bytes))
    }
    .ok()
    .ok()?;
    Some(data)
}
/// Every icon in Windows' register, or None where Windows has no register.
pub(crate) fn icons() -> Option<Vec<Icon>> {
    let mut raw = HKEY::default();
    unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, REGISTER, None, KEY_READ, &mut raw) }.ok().ok()?;
    let key = Key(raw);
    let mut out = Vec::new();
    for index in 0..4096 {
        let mut name = [0u16; 256];
        let mut length = name.len() as u32;
        if unsafe { RegEnumKeyExW(key.0, index, Some(PWSTR(name.as_mut_ptr())), &mut length, None, None, None, None) }
            .is_err()
        {
            break;
        }
        let sub = PCWSTR(name.as_ptr());
        let Some(path) = string(key.0, sub, w!("ExecutablePath")).and_then(|p| resolve_path(&p)) else {
            continue;
        };
        let guid = string(key.0, sub, w!("IconGuid")).and_then(|g| parse_guid(&g));
        let Some(id) = guid.map(Id::Guid).or_else(|| number(key.0, sub, w!("UID")).map(Id::Number)) else {
            continue;
        };
        let tooltip = string(key.0, sub, w!("InitialTooltip")).unwrap_or_default();
        out.push(Icon { path, id, tooltip });
    }
    Some(out)
}

/// Whether the notification area has this icon now.
fn live(window: HWND, id: Id) -> bool {
    let mut which = NOTIFYICONIDENTIFIER {
        cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
        ..Default::default()
    };
    match id {
        Id::Number(n) => (which.hWnd, which.uID) = (window, n),
        Id::Guid(g) => which.guidItem = g,
    }
    unsafe { Shell_NotifyIconGetRect(&which) }.is_ok()
}
/// Every window (message-only ones too: many icons belong to those) of `pids`.
fn windows_of(pids: &BTreeSet<u32>) -> BTreeMap<u32, Vec<HWND>> {
    struct Found<'a>(&'a BTreeSet<u32>, BTreeMap<u32, Vec<HWND>>);
    impl Found<'_> {
        fn add(&mut self, hwnd: HWND) {
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
            if self.0.contains(&pid) {
                self.1.entry(pid).or_default().push(hwnd);
            }
        }
    }
    unsafe extern "system" fn each(hwnd: HWND, data: LPARAM) -> BOOL {
        unsafe { &mut *(data.0 as *mut Found) }.add(hwnd);
        BOOL(1)
    }
    let mut found = Found(pids, BTreeMap::new());
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut found as *mut _ as isize));
        let mut last = None;
        // Bounded: windows can come and go while walking.
        for _ in 0..20_000 {
            match FindWindowExW(Some(HWND_MESSAGE), last, None, None) {
                Ok(hwnd) if !hwnd.is_invalid() => {
                    found.add(hwnd);
                    last = Some(hwnd);
                }
                _ => break,
            }
        }
    }
    found.1
}

/// For each program (its processes), the process and name of a live icon.
/// None: the program has no icon now.
pub(crate) fn owners(icons: &[Icon], programs: &[(String, Vec<u32>)]) -> Vec<Option<(Option<u32>, Option<String>)>> {
    let pids = programs.iter().flat_map(|(_, p)| p.iter().copied()).collect();
    let windows = windows_of(&pids);
    programs
        .iter()
        .map(|(path, pids)| {
            let file = crate::background::program_key(path);
            let mut owner = None;
            for icon in icons.iter().filter(|i| crate::background::program_key(&i.path) == file) {
                let pid = match icon.id {
                    Id::Guid(_) => live(HWND::default(), icon.id).then_some(None),
                    Id::Number(_) => pids
                        .iter()
                        .find(|p| windows.get(p).is_some_and(|w| w.iter().any(|h| live(*h, icon.id))))
                        .map(|p| Some(*p)),
                };
                if let Some(pid) = pid {
                    owner = Some((pid, title(&icon.tooltip)));
                    break;
                }
            }
            owner
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn register_values_are_read_as_paths_ids_and_names() {
        assert_eq!(
            parse_guid("{6D809377-6AF0-444B-8957-A3773F02200E}"),
            Some(GUID::from_u128(0x6D809377_6AF0_444B_8957_A3773F02200E))
        );
        for bad in ["", "{}", "6D809377-6AF0-444B-8957-A3773F02200E", "{6D809377}", "{zz809377-6AF0-444B-8957-A3773F02200E}"] {
            assert_eq!(parse_guid(bad), None, "{bad}");
        }
        assert_eq!(resolve_path(r"C:\Apps\Example.exe").as_deref(), Some(r"C:\Apps\Example.exe"));
        let windows = resolve_path(r"{F38BF404-1D43-42F2-9305-67DE0B28FC23}\explorer.exe").unwrap();
        assert!(windows.to_lowercase().ends_with(r"\explorer.exe") && windows.contains(":\\"));
        assert_eq!(resolve_path(r"{bad}\x.exe"), None);
        assert_eq!(title("Example\r\nUp to date").as_deref(), Some("Example"));
        assert_eq!(title(&"long ".repeat(20)), None);
        assert_eq!(title("  "), None);
    }
    /// B1: only a program whose icon is live is listed.
    #[test]
    fn an_icon_that_is_not_shown_has_no_owner() {
        let icon = |id| Icon { path: r"C:\Apps\Example.exe".into(), id, tooltip: "Example".into() };
        let programs = [(r"C:\Apps\Example.exe".to_owned(), vec![std::process::id()])];
        let gone = GUID::from_u128(0x1580_0000_0000_4000_8000_000000000158);
        assert_eq!(owners(&[icon(Id::Number(0x158)), icon(Id::Guid(gone))], &programs), [None]);
        assert_eq!(owners(&[], &programs), [None]);
    }
}
