//! AWL_153: the volume of the app playing media, apart from the device's.
//! The media session's app (its AppUserModelID or display name) is matched
//! to the processes of Windows' audio sessions; each matching session's
//! volume is read or set. One worker thread, latest request wins, no
//! polling. Logs and errors never hold app names.
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use windows::{
    Win32::{
        Foundation::*,
        Media::Audio::*,
        System::{Com::*, Diagnostics::ToolHelp::*, Threading::*},
    },
    core::*,
};

/// Whether an audio session's process (`exe`, its file name) belongs to the
/// media session's app, known by its AppUserModelID `app_id` and display
/// `name`.
pub fn matches(app_id: &str, name: &str, exe: &str) -> bool {
    let stem = exe.rsplit(['\\', '/']).next().unwrap_or(exe).to_lowercase();
    let stem = stem.strip_suffix(".exe").unwrap_or(&stem);
    if stem.len() < 3 {
        return false;
    }
    let id = app_id.to_lowercase();
    let name: String = name.to_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
    // A packaged app's id carries its exe's name ("…!Spotify"); a desktop
    // app's id is often its exe path or name; else the display name.
    id.contains(stem) || (!name.is_empty() && (name.contains(stem) || stem.contains(name.as_str())))
}

/// AWL_155: whether the media app is Awl itself: its built-in players
/// (Spotify, YouTube Music) play in Awl Web, a WebView2 inside Awl.
pub fn is_own(app_id: &str, name: &str) -> bool {
    let both = format!("{app_id} {name}").to_lowercase();
    ["awl.flow", "awlflow", "awl flow", "awl-flow", "webview2", "msedgewebview"]
        .iter()
        .any(|m| both.contains(m))
}
/// AWL_155: whether process `pid` is `own` or descends from it, from a
/// (pid, parent) table; at most 8 parents up, safe against loops.
pub fn descends(pid: u32, own: u32, parents: &[(u32, u32)]) -> bool {
    let mut at = pid;
    for _ in 0..=8 {
        if at == own {
            return true;
        }
        match parents.iter().find(|p| p.0 == at) {
            Some(&(_, parent)) if parent != 0 && parent != at => at = parent,
            _ => return false,
        }
    }
    false
}
/// AWL_155 V2: whose volume the Media tab's slider sets: the playing
/// media app's (id, name); else Awl's own while Awl Web shows a player.
pub fn target(media: Option<(&str, &str)>, awl_web_site: &str) -> Option<(String, String)> {
    match media {
        Some((id, name)) => Some((id.to_owned(), name.to_owned())),
        None if ["open.spotify.com", "music.youtube.com"].contains(&awl_web_site) => {
            Some(("Awl.Flow".into(), "Awl Flow".into()))
        }
        None => None,
    }
}
/// Every process's (pid, parent), from one snapshot.
fn parent_table() -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut e = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        if Process32FirstW(snap, &mut e).is_ok() {
            loop {
                out.push((e.th32ProcessID, e.th32ParentProcessID));
                if Process32NextW(snap, &mut e).is_err() || out.len() > 8192 {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
    out
}

enum Job {
    Read { id: String, name: String },
    Set { id: String, name: String, level: f32 },
}
pub struct AppVolume {
    tx: Option<mpsc::Sender<Job>>,
    /// The latest reading: Some(None) = no audio session for the app.
    shared: Arc<Mutex<Option<Option<f32>>>>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl AppVolume {
    pub fn new(wake: u32) -> Self {
        let (tx, rx) = mpsc::channel::<Job>();
        let shared = Arc::new(Mutex::new(None));
        let out = shared.clone();
        let thread = std::thread::spawn(move || {
            let _com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            while let Ok(mut job) = rx.recv() {
                // Latest wins: skip sets queued behind newer ones.
                while let Ok(newer) = rx.try_recv() {
                    job = newer;
                }
                let level = match &job {
                    Job::Read { id, name } => each(id, name, None),
                    Job::Set { id, name, level } => each(id, name, Some(*level)),
                };
                if let Ok(mut s) = out.lock() {
                    *s = Some(level);
                }
                crate::wake_thread(wake);
            }
            unsafe { CoUninitialize() };
        });
        Self { tx: Some(tx), shared, thread: Some(thread) }
    }
    /// Ask for the app's volume (answered by `take`).
    pub fn read(&self, app_id: &str, name: &str) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(Job::Read { id: app_id.into(), name: name.into() });
        }
    }
    /// Set the app's volume (0..1).
    pub fn set(&self, app_id: &str, name: &str, level: f32) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(Job::Set { id: app_id.into(), name: name.into(), level: level.clamp(0., 1.) });
        }
    }
    /// The latest answer, once: Some(None) when the app has no audio session.
    pub fn take(&self) -> Option<Option<f32>> {
        self.shared.lock().ok().and_then(|mut s| s.take())
    }
}
impl Drop for AppVolume {
    fn drop(&mut self) {
        self.tx = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
/// The file name of process `pid`.
fn exe_of(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 520];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = CloseHandle(h);
        ok.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}
/// Read (or set, then read) the volume of every audio session of the app;
/// the first matching session's level, or None when none match.
fn each(app_id: &str, name: &str, set: Option<f32>) -> Option<f32> {
    unsafe {
        let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
        let manager = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None).ok()?;
        let sessions = manager.GetSessionEnumerator().ok()?;
        // AWL_155: Awl's own players sound from its WebView2 children.
        let own = is_own(app_id, name).then(|| (std::process::id(), parent_table()));
        let mut level = None;
        for k in 0..sessions.GetCount().ok()? {
            let Ok(control) = sessions.GetSession(k) else { continue };
            let Ok(c2) = control.cast::<IAudioSessionControl2>() else { continue };
            let Ok(pid) = c2.GetProcessId() else { continue };
            if pid == 0 {
                continue;
            }
            let mine = own.as_ref().is_some_and(|(me, table)| descends(pid, *me, table));
            if !mine {
                let Some(exe) = exe_of(pid) else { continue };
                if !matches(app_id, name, &exe) {
                    continue;
                }
            }
            let Ok(volume) = control.cast::<ISimpleAudioVolume>() else { continue };
            if let Some(v) = set {
                let _ = volume.SetMasterVolume(v, std::ptr::null());
                let _ = volume.SetMute(v <= 0., std::ptr::null());
            }
            if level.is_none() {
                let muted = volume.GetMute().map(|m| m.as_bool()).unwrap_or(false);
                level = volume.GetMasterVolume().ok().map(|v| if muted { 0. } else { v });
            }
        }
        level
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// AWL_153 V1: the app match (pure; no real volume is touched).
    #[test]
    fn v1_app_match() {
        let spotify = "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify";
        assert!(matches(spotify, "Spotify", r"C:\Program Files\WindowsApps\Spotify\Spotify.exe"));
        assert!(matches("Spotify.exe", "Spotify", r"C:\Users\x\AppData\Roaming\Spotify\Spotify.exe"));
        assert!(matches("MSEdge", "Microsoft Edge", r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"));
        assert!(matches("Chrome", "Google Chrome", r"C:\Program Files\Google\Chrome\Application\chrome.exe"));
        // Firefox's id is a hash; its display name carries it.
        assert!(matches("308046B0AF4A39CB", "Firefox", r"C:\Program Files\Mozilla Firefox\firefox.exe"));
        assert!(!matches(spotify, "Spotify", r"C:\Program Files\Google\Chrome\Application\chrome.exe"));
        assert!(!matches("MSEdge", "Microsoft Edge", r"C:\Windows\System32\svchost.exe"));
        assert!(!matches("", "", r"C:\x\vlc.exe"), "nothing known: no match");
        assert!(!matches("Chrome", "Google Chrome", r"C:\a\ab.exe"), "too short a name");
    }
    /// AWL_155 V1: Awl's own players, and the ancestry walk (pure).
    #[test]
    fn awl155_v1_own_app() {
        assert!(is_own("Awl.Flow_8wekyb3d8bbwe!AwlFlow", ""));
        assert!(is_own("", "Awl Flow"));
        assert!(is_own(r"C:\x\Awl-Flow.exe", ""));
        assert!(is_own("Microsoft.WebView2", "msedgewebview2"));
        assert!(!is_own("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "Spotify"));
        assert!(!is_own("Chrome", "Google Chrome"));
        assert!(!is_own("", ""));
        // 100 = Awl; 200 its WebView2 browser; 300 the audio process.
        let table = [(100, 4), (200, 100), (300, 200), (400, 50), (50, 4), (7, 8), (8, 7)];
        assert!(descends(300, 100, &table) && descends(200, 100, &table) && descends(100, 100, &table));
        assert!(!descends(400, 100, &table), "another app");
        assert!(!descends(7, 100, &table), "a parent loop ends");
        assert!(!descends(999, 100, &table), "unknown");
        let chain: Vec<(u32, u32)> = (1..=12).map(|k| (k + 1, k)).collect();
        assert!(descends(9, 1, &chain), "8 parents up");
        assert!(!descends(11, 1, &chain), "no further than 8");
    }
    /// AWL_155 V2: the slider's target.
    #[test]
    fn awl155_v2_target() {
        assert_eq!(target(Some(("Spotify.exe", "Spotify")), ""), Some(("Spotify.exe".into(), "Spotify".into())));
        assert_eq!(target(Some(("Chrome", "Chrome")), "open.spotify.com").unwrap().0, "Chrome");
        for site in ["open.spotify.com", "music.youtube.com"] {
            let (id, name) = target(None, site).unwrap();
            assert!(is_own(&id, &name));
        }
        assert_eq!(target(None, "www.google.com"), None);
        assert_eq!(target(None, ""), None);
    }
}
