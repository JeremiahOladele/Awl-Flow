//! In-panel Wi-Fi (AWL_132.md) through WlanApi.
//!
//! Only explicit clicks reach scan/connect/disconnect/forget. Windows'
//! notification callback queues an event and posts one wake to the UI thread;
//! there is no polling. Passwords live only for the profile call, are wiped
//! afterwards and never logged. Automated tests use a fake and never call the
//! device functions here; only the pure helpers are unit-tested.
use awl_core::panel_pages::{Auth, ConnectRequest, ListError, Network};
use std::{
    cell::RefCell,
    sync::{
        Mutex,
        atomic::{AtomicU32, Ordering},
    },
};
use windows::{
    Win32::{
        Foundation::*,
        NetworkManagement::WiFi::*,
        UI::WindowsAndMessaging::{KillTimer, PostMessageW, SetTimer},
    },
    core::*,
};

/// Raw events from the callback thread.
#[derive(Debug)]
enum Raw {
    ListChanged,
    Finished { ssid: Vec<u8>, ok: bool },
    Disconnected,
}
/// Results for the UI thread.
#[derive(Debug)]
pub enum Outcome {
    Listed(std::result::Result<Vec<Network>, ListError>),
    /// A connection attempt ended (ours or Windows' own).
    Finished {
        ssid: Vec<u8>,
        ok: bool,
    },
    Disconnected,
}
static RAW: Mutex<Vec<Raw>> = Mutex::new(Vec::new());
static MAIN: AtomicU32 = AtomicU32::new(0);
struct Client {
    handle: HANDLE,
    guid: GUID,
}
thread_local! {
    static CLIENT: RefCell<Option<std::result::Result<Client, ListError>>> = const { RefCell::new(None) };
}

fn push(raw: Raw) {
    let mut q = RAW.lock().unwrap_or_else(|p| p.into_inner());
    if matches!(raw, Raw::ListChanged) && q.iter().any(|r| matches!(r, Raw::ListChanged)) {
        return;
    }
    if q.len() < 64 {
        q.push(raw);
    }
    drop(q);
    crate::wallpaper::wake(MAIN.load(Ordering::Relaxed));
}

unsafe extern "system" fn notify(data: *mut L2_NOTIFICATION_DATA, _: *mut core::ffi::c_void) {
    let Some(d) = (unsafe { data.as_ref() }) else {
        return;
    };
    if d.NotificationSource != WLAN_NOTIFICATION_SOURCE_ACM {
        return;
    }
    let code = WLAN_NOTIFICATION_ACM(d.NotificationCode as i32);
    if code == wlan_notification_acm_scan_complete
        || code == wlan_notification_acm_scan_fail
        || code == wlan_notification_acm_scan_list_refresh
    {
        push(Raw::ListChanged);
    } else if code == wlan_notification_acm_connection_complete
        || code == wlan_notification_acm_connection_attempt_fail
    {
        if d.pData.is_null()
            || (d.dwDataSize as usize)
                < std::mem::size_of::<WLAN_CONNECTION_NOTIFICATION_DATA>() - 2
        {
            return;
        }
        let c = unsafe { &*(d.pData as *const WLAN_CONNECTION_NOTIFICATION_DATA) };
        let n = (c.dot11Ssid.uSSIDLength as usize).min(32);
        push(Raw::Finished {
            ssid: c.dot11Ssid.ucSSID[..n].to_vec(),
            ok: code == wlan_notification_acm_connection_complete
                && c.wlanReasonCode == WLAN_REASON_CODE_SUCCESS,
        });
    } else if code == wlan_notification_acm_disconnected {
        push(Raw::Disconnected);
    }
}

/// Open the client once (UI thread) and subscribe to notifications.
fn with_client<T>(f: impl FnOnce(&Client) -> T) -> std::result::Result<T, ListError> {
    CLIENT.with(|c| {
        let mut c = c.borrow_mut();
        if c.is_none() {
            MAIN.store(crate::wallpaper::thread_id(), Ordering::Relaxed);
            *c = Some(open());
        }
        match c.as_ref() {
            Some(Ok(client)) => Ok(f(client)),
            Some(Err(e)) => Err(*e),
            None => Err(ListError::Failed),
        }
    })
}
fn open() -> std::result::Result<Client, ListError> {
    unsafe {
        let mut version = 0;
        let mut handle = HANDLE::default();
        if WlanOpenHandle(2, None, &mut version, &mut handle) != 0 {
            return Err(ListError::NoAdapter);
        }
        let mut list: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();
        if WlanEnumInterfaces(handle, None, &mut list) != 0 || list.is_null() {
            let _ = WlanCloseHandle(handle, None);
            return Err(ListError::NoAdapter);
        }
        let guid = ((*list).dwNumberOfItems > 0).then(|| (*list).InterfaceInfo[0].InterfaceGuid);
        WlanFreeMemory(list as *const _);
        let Some(guid) = guid else {
            let _ = WlanCloseHandle(handle, None);
            return Err(ListError::NoAdapter);
        };
        let _ = WlanRegisterNotification(
            handle,
            WLAN_NOTIFICATION_SOURCE_ACM,
            true,
            Some(notify),
            None,
            None,
            None,
        );
        Ok(Client { handle, guid })
    }
}

/// Ask for one scan; the cached list is read at once and again when Windows
/// reports the scan finished.
pub fn scan() {
    match with_client(|c| unsafe { WlanScan(c.handle, &c.guid, None, None, None) }) {
        Ok(_) | Err(_) => push(Raw::ListChanged),
    }
}

/// Map Windows' default auth for a network to the panel's view.
pub fn map_auth(algo: DOT11_AUTH_ALGORITHM, security: bool) -> Auth {
    match algo {
        DOT11_AUTH_ALGO_80211_OPEN if !security => Auth::Open,
        DOT11_AUTH_ALGO_RSNA_PSK => Auth::Wpa2Psk,
        DOT11_AUTH_ALGO_WPA_PSK => Auth::WpaPsk,
        DOT11_AUTH_ALGO_WPA3_SAE => Auth::Wpa3Sae,
        DOT11_AUTH_ALGO_RSNA
        | DOT11_AUTH_ALGO_WPA
        | DOT11_AUTH_ALGO_WPA3
        | DOT11_AUTH_ALGO_WPA3_ENT => Auth::Enterprise,
        _ => Auth::Other,
    }
}
fn wide_str(w: &[u16]) -> String {
    let n = w.iter().position(|&c| c == 0).unwrap_or(w.len());
    String::from_utf16_lossy(&w[..n])
}
fn read_list(c: &Client) -> std::result::Result<Vec<Network>, ListError> {
    unsafe {
        let mut list: *mut WLAN_AVAILABLE_NETWORK_LIST = std::ptr::null_mut();
        let r = WlanGetAvailableNetworkList(c.handle, &c.guid, 0, None, &mut list);
        if r == ERROR_ACCESS_DENIED.0 {
            return Err(ListError::LocationDenied);
        }
        if r != 0 || list.is_null() {
            return Err(ListError::Failed);
        }
        let n = (*list).dwNumberOfItems as usize;
        let items = std::slice::from_raw_parts((*list).Network.as_ptr(), n);
        let out = items
            .iter()
            .map(|a| {
                let len = (a.dot11Ssid.uSSIDLength as usize).min(32);
                Network {
                    ssid: a.dot11Ssid.ucSSID[..len].to_vec(),
                    signal: a.wlanSignalQuality.min(100) as u8,
                    auth: map_auth(a.dot11DefaultAuthAlgorithm, a.bSecurityEnabled.as_bool()),
                    profile: (a.dwFlags & WLAN_AVAILABLE_NETWORK_HAS_PROFILE != 0)
                        .then(|| wide_str(&a.strProfileName))
                        .filter(|p| !p.is_empty()),
                    connected: a.dwFlags & WLAN_AVAILABLE_NETWORK_CONNECTED != 0,
                }
            })
            .collect();
        WlanFreeMemory(list as *const _);
        Ok(out)
    }
}

/// Drain events (UI thread). A list change becomes one fresh read.
pub fn take() -> Vec<Outcome> {
    let raw = std::mem::take(&mut *RAW.lock().unwrap_or_else(|p| p.into_inner()));
    raw.into_iter()
        .map(|r| match r {
            Raw::ListChanged => Outcome::Listed(with_client(read_list).and_then(|r| r)),
            Raw::Finished { ssid, ok } => Outcome::Finished { ssid, ok },
            Raw::Disconnected => Outcome::Disconnected,
        })
        .collect()
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}
/// Profile name for a new network: its SSID text.
pub fn profile_name(ssid: &[u8]) -> String {
    String::from_utf8_lossy(ssid).into_owned()
}
/// WLAN profile XML for a new open or personal network. The caller wipes it.
pub fn profile_xml(ssid: &[u8], auth: Auth, password: Option<&str>) -> Option<String> {
    let (authentication, encryption) = match auth {
        Auth::Open => ("open", "none"),
        Auth::WpaPsk => ("WPAPSK", "TKIP"),
        Auth::Wpa2Psk => ("WPA2PSK", "AES"),
        Auth::Wpa3Sae => ("WPA3SAE", "AES"),
        Auth::Enterprise | Auth::Other => return None,
    };
    let hex: String = ssid.iter().map(|b| format!("{b:02X}")).collect();
    let name = escape(&profile_name(ssid));
    let key = match (auth, password) {
        (Auth::Open, _) => String::new(),
        (_, Some(p)) => {
            let kind = if p.len() == 64 && p.chars().all(|c| c.is_ascii_hexdigit()) {
                "networkKey"
            } else {
                "passPhrase"
            };
            format!(
                "<sharedKey><keyType>{kind}</keyType><protected>false</protected><keyMaterial>{}</keyMaterial></sharedKey>",
                escape(p)
            )
        }
        (_, None) => return None,
    };
    Some(format!(
        "<?xml version=\"1.0\"?><WLANProfile xmlns=\"http://www.microsoft.com/networking/WLAN/profile/v1\"><name>{name}</name><SSIDConfig><SSID><hex>{hex}</hex></SSID></SSIDConfig><connectionType>ESS</connectionType><connectionMode>auto</connectionMode><MSM><security><authEncryption><authentication>{authentication}</authentication><encryption>{encryption}</encryption><useOneX>false</useOneX></authEncryption>{key}</security></MSM></WLANProfile>"
    ))
}
fn wipe_string(mut s: String) {
    // SAFETY: zero bytes are valid UTF-8.
    unsafe { s.as_bytes_mut().fill(0) };
}
fn connect_profile(c: &Client, name: &str) -> bool {
    let wide = HSTRING::from(name);
    let params = WLAN_CONNECTION_PARAMETERS {
        wlanConnectionMode: wlan_connection_mode_profile,
        strProfile: PCWSTR(wide.as_ptr()),
        pDot11Ssid: std::ptr::null_mut(),
        pDesiredBssidList: std::ptr::null_mut(),
        dot11BssType: dot11_BSS_type_infrastructure,
        dwFlags: 0,
    };
    unsafe { WlanConnect(c.handle, &c.guid, &params, None) == 0 }
}
/// Start a connection (explicit click). Ok(Some(name)) names a profile made
/// for this attempt, which the caller forgets if the attempt fails.
pub fn connect(mut req: ConnectRequest) -> std::result::Result<Option<String>, ()> {
    let result = with_client(|c| {
        if let Some(name) = req.profile.as_deref() {
            return connect_profile(c, name).then_some(None).ok_or(());
        }
        let xml = profile_xml(
            &req.ssid,
            req.auth,
            req.password.as_ref().map(|p| p.as_str()),
        )
        .ok_or(())?;
        if let Some(p) = req.password.as_mut() {
            p.wipe();
        }
        let mut wide: Vec<u16> = xml.encode_utf16().chain(std::iter::once(0)).collect();
        wipe_string(xml);
        let mut reason = 0u32;
        let set = unsafe {
            WlanSetProfile(
                c.handle,
                &c.guid,
                0,
                PCWSTR(wide.as_ptr()),
                PCWSTR::null(),
                true,
                None,
                &mut reason,
            )
        };
        wide.fill(0);
        if set != 0 {
            return Err(());
        }
        let name = profile_name(&req.ssid);
        if connect_profile(c, &name) {
            Ok(Some(name))
        } else {
            forget_with(c, &name);
            Err(())
        }
    });
    result.unwrap_or(Err(()))
}
pub fn disconnect() {
    let _ = with_client(|c| unsafe { WlanDisconnect(c.handle, &c.guid, None) });
}
fn forget_with(c: &Client, name: &str) {
    let wide = HSTRING::from(name);
    unsafe {
        let _ = WlanDeleteProfile(c.handle, &c.guid, &wide, None);
    }
}
/// Delete a profile Awl made for an attempt that failed.
pub fn forget(name: &str) {
    let _ = with_client(|c| forget_with(c, name));
}

const DEADLINE_ID: usize = 0xA132;
/// One-shot connect deadline: posts one wake to `hwnd`.
pub fn arm_deadline(hwnd: usize, milliseconds: u32) {
    let hwnd = HWND(hwnd as *mut core::ffi::c_void);
    unsafe extern "system" fn elapsed(hwnd: HWND, _: u32, _: usize, _: u32) {
        unsafe {
            let _ = KillTimer(Some(hwnd), DEADLINE_ID);
            let _ = PostMessageW(Some(hwnd), crate::pointer::WAKE, WPARAM(0), LPARAM(0));
        }
    }
    unsafe {
        SetTimer(Some(hwnd), DEADLINE_ID, milliseconds.max(1), Some(elapsed));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Pure helpers only: no radio, network or profile is touched.
    #[test]
    fn auth_mapping_and_profile_xml() {
        assert_eq!(map_auth(DOT11_AUTH_ALGO_80211_OPEN, false), Auth::Open);
        assert_eq!(map_auth(DOT11_AUTH_ALGO_80211_OPEN, true), Auth::Other);
        assert_eq!(map_auth(DOT11_AUTH_ALGO_RSNA_PSK, true), Auth::Wpa2Psk);
        assert_eq!(map_auth(DOT11_AUTH_ALGO_WPA3_SAE, true), Auth::Wpa3Sae);
        assert_eq!(map_auth(DOT11_AUTH_ALGO_RSNA, true), Auth::Enterprise);
        assert_eq!(map_auth(DOT11_AUTH_ALGO_OWE, true), Auth::Other);
        let xml = profile_xml(b"Caf\xc3\xa9 & <Co>", Auth::Wpa2Psk, Some("p&ss<word>\"'")).unwrap();
        assert!(xml.contains("<name>Café &amp; &lt;Co&gt;</name>"), "{xml}");
        assert!(xml.contains("<hex>436166C3A92026203C436F3E</hex>"));
        assert!(
            xml.contains("<authentication>WPA2PSK</authentication><encryption>AES</encryption>")
        );
        assert!(xml.contains("<keyType>passPhrase</keyType>"));
        assert!(xml.contains("<keyMaterial>p&amp;ss&lt;word&gt;&quot;&apos;</keyMaterial>"));
        let open = profile_xml(b"Open", Auth::Open, None).unwrap();
        assert!(
            open.contains("<authentication>open</authentication><encryption>none</encryption>")
        );
        assert!(!open.contains("sharedKey"));
        let hex = "ab".repeat(32);
        assert!(
            profile_xml(b"N", Auth::Wpa3Sae, Some(&hex))
                .unwrap()
                .contains("networkKey")
        );
        assert_eq!(profile_xml(b"N", Auth::Wpa2Psk, None), None);
        assert_eq!(profile_xml(b"N", Auth::Enterprise, Some("12345678")), None);
    }
}
