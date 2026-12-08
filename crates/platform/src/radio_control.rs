//! Inline Wi-Fi/Bluetooth radio requests (RIGHT_SYSTEM_PANEL.md checkpoint1).
//!
//! Only explicit user clicks reach this module: one access request, then at most
//! one SetStateAsync for the selected radio kind. Success is never reported here;
//! the existing status watcher's StateChanged snapshot confirms the actual state.
//! Each request runs on a short-lived worker thread and posts one wake; there is
//! no polling. Automated tests use a fake and never call `Windows`.
use awl_core::system_panel::{Access, RadioKind};
use std::sync::Mutex;
use windows::{
    Devices::Radios::{Radio, RadioAccessStatus, RadioKind as WinKind, RadioState},
    Win32::{
        Foundation::*,
        System::Threading::GetCurrentThreadId,
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::*},
    },
    core::*,
};
#[link(name = "runtimeobject")]
unsafe extern "system" {
    fn RoInitialize(kind: u32) -> HRESULT;
    fn RoUninitialize();
}

/// Result delivered back to the UI thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Access(RadioKind, Access),
    /// SetStateAsync returned Allowed (queued), or failed/was refused.
    Queued(RadioKind, bool),
}
static OUTCOMES: Mutex<Vec<Outcome>> = Mutex::new(Vec::new());
pub fn take() -> Vec<Outcome> {
    std::mem::take(&mut *OUTCOMES.lock().unwrap_or_else(|p| p.into_inner()))
}
fn deliver(main: u32, outcome: Outcome) {
    OUTCOMES
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(outcome);
    unsafe {
        let _ = PostThreadMessageW(main, crate::pointer::WAKE, WPARAM(0), LPARAM(0));
    }
}
fn win_kind(kind: RadioKind) -> WinKind {
    match kind {
        RadioKind::Wifi => WinKind::WiFi,
        RadioKind::Bluetooth => WinKind::Bluetooth,
        RadioKind::Cellular => WinKind::MobileBroadband,
        // Never used for radio enumeration: hotspot goes through tethering.
        RadioKind::Hotspot => WinKind::Other,
    }
}
/// The tethering manager for the current internet profile, if Windows has one.
fn tethering() -> Option<windows::Networking::NetworkOperators::NetworkOperatorTetheringManager> {
    use windows::Networking::{
        Connectivity::NetworkInformation, NetworkOperators::NetworkOperatorTetheringManager,
    };
    let profile = NetworkInformation::GetInternetConnectionProfile().ok()?;
    NetworkOperatorTetheringManager::CreateFromConnectionProfile(&profile).ok()
}
/// Read-only hotspot state for the status snapshot (no change is made).
pub fn hotspot_state() -> awl_core::system_status::Radio {
    map_tethering(tethering().and_then(|m| m.TetheringOperationalState().ok()))
}
pub fn map_tethering(
    state: Option<windows::Networking::NetworkOperators::TetheringOperationalState>,
) -> awl_core::system_status::Radio {
    use awl_core::system_status::Radio;
    use windows::Networking::NetworkOperators::TetheringOperationalState as T;
    match state {
        Some(T::On) => Radio::On,
        Some(T::Off) => Radio::Off,
        _ => Radio::Unknown,
    }
}
pub fn map_access(status: Option<RadioAccessStatus>) -> Access {
    match status {
        Some(RadioAccessStatus::Allowed) => Access::Allowed,
        Some(RadioAccessStatus::DeniedByUser) => Access::DeniedByUser,
        Some(RadioAccessStatus::DeniedBySystem) => Access::DeniedBySystem,
        _ => Access::Unspecified,
    }
}
fn on_worker(name: &str, kind: RadioKind, job: impl FnOnce() -> Outcome + Send + 'static) {
    let main = unsafe { GetCurrentThreadId() };
    let spawned = std::thread::Builder::new()
        .name(name.into())
        .spawn(move || {
            let initialized = unsafe { RoInitialize(1) }.is_ok();
            let outcome = job();
            if initialized {
                unsafe { RoUninitialize() };
            }
            deliver(main, outcome);
        });
    if spawned.is_err() {
        // Treat a failed spawn like a refusal so the Settings fallback appears.
        deliver(main, Outcome::Queued(kind, false));
    }
}
/// Explicit click: ask Windows for radio access. May show consent.
pub fn request_access(kind: RadioKind) {
    if kind == RadioKind::Hotspot {
        // Not a radio: Windows decides at Start/Stop; continue straight away.
        let main = unsafe { GetCurrentThreadId() };
        deliver(main, Outcome::Access(kind, Access::Allowed));
        return;
    }
    on_worker("Awl radio access", kind, move || {
        let status = Radio::RequestAccessAsync().and_then(|op| op.join()).ok();
        Outcome::Access(kind, map_access(status))
    });
}
/// After Allowed only: queue the state change for every radio of this kind.
pub fn set_state(kind: RadioKind, on: bool) {
    if kind == RadioKind::Hotspot {
        on_worker("Awl hotspot", kind, move || {
            use windows::Networking::NetworkOperators::TetheringOperationStatus;
            let ok = tethering()
                .and_then(|m| {
                    if on {
                        m.StartTetheringAsync().and_then(|op| op.join()).ok()
                    } else {
                        m.StopTetheringAsync().and_then(|op| op.join()).ok()
                    }
                })
                .and_then(|r| r.Status().ok())
                == Some(TetheringOperationStatus::Success);
            // Hotspot has no StateChanged event: re-read status once now.
            crate::system_status::device_changed();
            Outcome::Queued(kind, ok)
        });
        return;
    }
    on_worker("Awl radio state", kind, move || {
        let target = if on { RadioState::On } else { RadioState::Off };
        let queued = Radio::GetRadiosAsync()
            .and_then(|op| op.join())
            .ok()
            .map(|radios| {
                let mut any = false;
                for i in 0..radios.Size().unwrap_or(0) {
                    let Ok(radio) = radios.GetAt(i) else { continue };
                    if radio.Kind().ok() != Some(win_kind(kind)) {
                        continue;
                    }
                    let status = radio.SetStateAsync(target).and_then(|op| op.join()).ok();
                    any |= status == Some(RadioAccessStatus::Allowed);
                }
                any
            })
            .unwrap_or(false);
        Outcome::Queued(kind, queued)
    });
}
const TIMEOUT_ID: usize = 0x415A;
/// One-shot confirmation deadline; posts one wake, never repeats.
pub fn arm_timeout(hwnd: usize, milliseconds: u32) {
    let hwnd = HWND(hwnd as *mut core::ffi::c_void);
    unsafe extern "system" fn elapsed(hwnd: HWND, _: u32, _: usize, _: u32) {
        unsafe {
            let _ = KillTimer(Some(hwnd), TIMEOUT_ID);
            let _ = PostMessageW(Some(hwnd), crate::pointer::WAKE, WPARAM(0), LPARAM(0));
        }
    }
    unsafe {
        SetTimer(Some(hwnd), TIMEOUT_ID, milliseconds.max(1), Some(elapsed));
    }
}
/// Open an explicit `ms-settings:` page. Refuses anything else.
pub fn open_settings(uri: &str) -> bool {
    let cast = uri == awl_core::panel_pages::CAST_FLYOUT_URI;
    if !(uri.starts_with("ms-settings:") || cast) || uri.len() > 128 {
        return false;
    }
    let wide = HSTRING::from(uri);
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &wide,
            None,
            None,
            windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL,
        )
        .0 as isize
            > 32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn access_mapping_and_settings_uri_guard() {
        assert_eq!(
            map_access(Some(RadioAccessStatus::Allowed)),
            Access::Allowed
        );
        assert_eq!(
            map_access(Some(RadioAccessStatus::DeniedByUser)),
            Access::DeniedByUser
        );
        assert_eq!(
            map_access(Some(RadioAccessStatus::DeniedBySystem)),
            Access::DeniedBySystem
        );
        assert_eq!(
            map_access(Some(RadioAccessStatus::Unspecified)),
            Access::Unspecified
        );
        assert_eq!(map_access(None), Access::Unspecified);
        // Never launches: the guard rejects before ShellExecuteW.
        assert!(!open_settings("https://example.invalid"));
        assert!(!open_settings("file:///C:/Windows"));
        // AWL_132 C2: only the exact Cast flyout URI is added.
        assert!(!open_settings("ms-settings-connectabledevices:other"));
        assert!(!open_settings("ms-settings-connectabledevices:devicediscovery2"));
        use awl_core::system_status::Radio;
        use windows::Networking::NetworkOperators::TetheringOperationalState as T;
        assert_eq!(map_tethering(Some(T::On)), Radio::On);
        assert_eq!(map_tethering(Some(T::Off)), Radio::Off);
        assert_eq!(map_tethering(Some(T::InTransition)), Radio::Unknown);
        assert_eq!(map_tethering(Some(T::Unknown)), Radio::Unknown);
        assert_eq!(map_tethering(None), Radio::Unknown);
    }
    #[test]
    #[ignore = "native read-only: enumerates radios and their kinds; never requests access or changes state"]
    fn native_radio_enumeration_is_read_only() {
        let _ = unsafe { RoInitialize(1) };
        let radios = Radio::GetRadiosAsync().and_then(|op| op.join()).unwrap();
        let mut kinds = Vec::new();
        for i in 0..radios.Size().unwrap() {
            let radio = radios.GetAt(i).unwrap();
            kinds.push((radio.Kind().unwrap().0, radio.State().unwrap().0));
        }
        println!(
            "radio_count={} hotspot={:?} state_changes=0 access_requests=0",
            kinds.len(),
            hotspot_state()
        );
    }
}
