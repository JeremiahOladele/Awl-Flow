//! The Dashboard's now playing (AWL_120 D5): Windows' media sessions
//! (GlobalSystemMediaTransportControls). Event-driven: the session
//! manager's and the current session's change events read the state on
//! the event's own thread, store it and wake the overlay thread once. No
//! polling. Titles are never logged.
use awl_core::dashboard::{Art, Media, Now, Source};
use std::sync::{Arc, Mutex};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};

/// Local wall-clock time and Windows' uptime.
pub fn now() -> Now {
    use windows::Win32::System::SystemInformation::{GetLocalTime, GetTickCount64};
    let t = unsafe { GetLocalTime() };
    Now {
        year: i32::from(t.wYear),
        month: u32::from(t.wMonth),
        day: u32::from(t.wDay),
        hour: u32::from(t.wHour),
        minute: u32::from(t.wMinute),
        uptime_seconds: unsafe { GetTickCount64() } / 1000,
        tick_ms: unsafe { GetTickCount64() },
    }
}

#[derive(Default)]
struct Shared {
    /// The latest state not yet taken (Some(None) = nothing playing).
    latest: Option<Option<Media>>,
    /// The session whose events are subscribed, and its tokens
    /// (playback, properties, timeline).
    session: Option<(Session, i64, i64, i64)>,
    /// The last decoded album art and the song it belongs to (AWL_135).
    art: Option<(String, Option<Art>)>,
    /// The latest state read (for shuffle/repeat/seek presses).
    current: Option<Media>,
    /// AWL_137: the owner's chosen session (None = follow Windows' current
    /// one) and the sessions as last listed (the picker's order).
    pinned: Option<Session>,
    sessions: Vec<Session>,
    /// AWL_141: Spotify mode: with nothing chosen, the Spotify app's
    /// session is shown when Windows has one.
    prefer_spotify: bool,
}
/// Whether a session belongs to the Spotify app.
fn is_spotify(session: &Session) -> bool {
    source_name(session).to_lowercase().contains("spotify")
        || session
            .SourceAppUserModelId()
            .is_ok_and(|id| id.to_string().to_lowercase().contains("spotify"))
}
pub struct Watcher {
    manager: Manager,
    shared: Arc<Mutex<Shared>>,
    tokens: (i64, i64),
    wake: u32,
}
/// 100 ns units → ms.
fn ms(ticks: i64) -> u64 {
    (ticks.max(0) / 10_000) as u64
}
/// The app's display name from its AppUserModelID; a cleaned-up ID when
/// Windows has no name for it.
fn source_name(session: &Session) -> String {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    // Names are looked up once per app (the Start menu lookup is slow).
    static NAMES: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    let Ok(id) = session.SourceAppUserModelId().map(|h| h.to_string()) else {
        return String::new();
    };
    let names = NAMES.get_or_init(Default::default);
    if let Some(name) = names.lock().ok().and_then(|n| n.get(&id).cloned()) {
        return name;
    }
    let name = lookup_name(&id);
    if let Ok(mut n) = names.lock() {
        n.insert(id, name.clone());
    }
    name
}
fn lookup_name(id: &str) -> String {
    let id = id.to_string();
    if let Ok(name) = windows::ApplicationModel::AppInfo::GetFromAppUserModelId(&id.clone().into())
        .and_then(|a| a.DisplayInfo())
        .and_then(|d| d.DisplayName())
    {
        let name = name.to_string();
        if !name.trim().is_empty() {
            return name.chars().take(48).collect();
        }
    }
    // Desktop apps: the Start menu's entry for the ID (AWL_136).
    if let Some(name) = with_com(|| apps_folder_name(&id)) {
        return name;
    }
    tidy_id(&id)
}
/// The Start menu ("shell:AppsFolder") name for an AppUserModelID.
fn apps_folder_name(id: &str) -> Option<String> {
    use windows::Win32::UI::Shell::{IShellItem, SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY};
    let path: Vec<u16> = format!("shell:AppsFolder\\{id}")
        .encode_utf16()
        .chain([0])
        .collect();
    unsafe {
        let item: IShellItem =
            SHCreateItemFromParsingName(windows::core::PCWSTR(path.as_ptr()), None).ok()?;
        let name = item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
        let text = name.to_string().ok();
        windows::Win32::System::Com::CoTaskMemFree(Some(name.0 as *const _));
        text.filter(|t| !t.trim().is_empty() && t != id)
            .map(|t| t.chars().take(48).collect())
    }
}
/// A readable name from a raw ID: "OperaSoftware.OperaGXWebBrowser.123"
/// → "Opera GX Web Browser"; "Spotify.exe" → "Spotify".
pub fn tidy_id(id: &str) -> String {
    let tail = id.rsplit(['!', '\\', '/']).next().unwrap_or(id);
    let tail = tail.strip_suffix(".exe").unwrap_or(tail);
    let parts: Vec<&str> = tail
        .split(['.', '_'])
        .filter(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphabetic()))
        .collect();
    // "Vendor.Product": the product part names the app.
    let pick = match parts.as_slice() {
        [] => tail,
        [one] => one,
        [_, product, ..] => product,
    };
    let mut out = String::new();
    let chars: Vec<char> = pick.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        let next_lower = chars.get(i + 1).is_some_and(|n| n.is_lowercase());
        let prev = i.checked_sub(1).map(|j| chars[j]);
        if i > 0
            && c.is_uppercase()
            && (prev.is_some_and(|p| p.is_lowercase()) || next_lower)
        {
            out.push(' ');
        }
        out.push(if i == 0 { c.to_ascii_uppercase() } else { *c });
    }
    out.chars().take(48).collect()
}
/// Run `f` with COM set up on this thread (balanced; a thread that already
/// has COM keeps its own).
fn with_com<T>(f: impl FnOnce() -> T) -> T {
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
    let ok = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
    let out = f();
    if ok {
        unsafe { CoUninitialize() };
    }
    out
}
/// Album art: the session's thumbnail decoded to ART_PX square.
fn read_art(props: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties) -> Option<Art> {
    use windows::Storage::Streams::DataReader;
    let stream = props.Thumbnail().ok()?.OpenReadAsync().ok()?.join().ok()?;
    let size = u32::try_from(stream.Size().ok()?).ok()?;
    if size == 0 || size > 8 << 20 {
        return None;
    }
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0).ok()?).ok()?;
    reader.LoadAsync(size).ok()?.join().ok()?;
    let mut bytes = vec![0u8; size as usize];
    reader.ReadBytes(&mut bytes).ok()?;
    art_from_bytes(&bytes)
}
/// AWL_145: an album picture (any WIC format) as ART_PX square art; any
/// thread.
/// AWL_147: a web picture's thumbnail, centre-cropped to ART_PX square.
pub fn art_cover(bytes: &[u8]) -> Option<Art> {
    let px = awl_core::media_tab::ART_PX;
    let pixels = with_com(|| crate::image::cover_bytes(bytes, px, px)).ok()?;
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    pixels.hash(&mut h);
    Some(Art {
        key: h.finish(),
        pixels: Arc::new(pixels),
    })
}
/// AWL_147: a web picture decoded to fit `max` square (aspect kept).
pub fn picture(bytes: &[u8], max: u32) -> Option<(Vec<u8>, u32, u32)> {
    with_com(|| crate::image::fit_bytes(bytes, max)).ok()
}
pub fn art_from_bytes(bytes: &[u8]) -> Option<Art> {
    let px = awl_core::media_tab::ART_PX;
    // Event threads may not have COM; WIC needs it (AWL_136).
    let pixels = with_com(|| crate::image::decode(bytes, px, px)).ok()?;
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    pixels.hash(&mut h);
    Some(Art {
        key: h.finish(),
        pixels: Arc::new(pixels),
    })
}
fn read(session: &Session, shared: &Arc<Mutex<Shared>>) -> Option<Media> {
    let props = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    let info = session.GetPlaybackInfo().ok()?;
    let controls = info.Controls().ok();
    let title = props.Title().ok()?.to_string();
    if title.trim().is_empty() {
        return None;
    }
    let playing = info.PlaybackStatus().ok() == Some(Status::Playing);
    let album: String = props
        .AlbumTitle()
        .map(|a| a.to_string().chars().take(128).collect())
        .unwrap_or_default();
    let artist: String = props
        .Artist()
        .map(|a| a.to_string().chars().take(128).collect())
        .unwrap_or_default();
    // Timeline: the position as of now on the tick clock.
    let tick = unsafe { windows::Win32::System::SystemInformation::GetTickCount64() };
    let (mut position_ms, mut duration_ms) = (0, 0);
    if let Ok(t) = session.GetTimelineProperties() {
        let start = t.StartTime().map_or(0, |d| d.Duration);
        let end = t.EndTime().map_or(0, |d| d.Duration);
        duration_ms = ms(end - start);
        position_ms = ms(t.Position().map_or(0, |d| d.Duration) - start);
        if playing {
            if let Ok(updated) = t.LastUpdatedTime() {
                let now = unsafe { windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime() };
                let now = (i64::from(now.dwHighDateTime) << 32) | i64::from(now.dwLowDateTime);
                let since = ms(now - updated.UniversalTime);
                // Apps refresh it at least on every change; ignore nonsense.
                if since < 24 * 3600 * 1000 {
                    position_ms += since;
                }
            }
        }
        if duration_ms > 0 {
            position_ms = position_ms.min(duration_ms);
        }
    }
    let flag = |f: fn(&windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackControls) -> windows::core::Result<bool>| {
        controls.as_ref().and_then(|c| f(c).ok()).unwrap_or(false)
    };
    let shuffle = flag(|c| c.IsShuffleEnabled()).then(|| {
        info.IsShuffleActive()
            .and_then(|r| r.Value())
            .unwrap_or(false)
    });
    let repeat = flag(|c| c.IsRepeatEnabled()).then(|| {
        info.AutoRepeatMode()
            .and_then(|r| r.Value())
            .map_or(0, |m| m.0.clamp(0, 2) as u8)
    });
    // Album art once per song (decoding is the costly part).
    let song = format!("{title}\u{1f}{artist}\u{1f}{album}");
    let cached = shared
        .lock()
        .ok()
        .and_then(|s| s.art.clone())
        .filter(|(key, _)| *key == song);
    let art = match cached {
        Some((_, art)) => art,
        None => {
            // Only a decoded picture is kept: a miss is tried again on the
            // song's next event (AWL_136).
            let art = read_art(&props);
            if art.is_some() {
                if let Ok(mut s) = shared.lock() {
                    s.art = Some((song, art.clone()));
                }
            }
            art
        }
    };
    Some(Media {
        album,
        position_ms,
        duration_ms,
        sampled_ms: tick,
        can_seek: flag(|c| c.IsPlaybackPositionEnabled()),
        shuffle,
        repeat,
        source: source_name(session),
        app_id: session.SourceAppUserModelId().map(|h| h.to_string()).unwrap_or_default(),
        art,
        // Filled by `refresh`.
        sources: Vec::new(),
        shown: 0,
        pinned: false,
        title: title.chars().take(128).collect(),
        artist,
        playing,
        can_previous: controls
            .as_ref()
            .and_then(|c| c.IsPreviousEnabled().ok())
            .unwrap_or(false),
        can_next: controls
            .as_ref()
            .and_then(|c| c.IsNextEnabled().ok())
            .unwrap_or(false),
    })
}
/// The picker's line for one session: app, song, playing.
fn describe(session: &Session) -> Source {
    let playing = session
        .GetPlaybackInfo()
        .and_then(|i| i.PlaybackStatus())
        .ok()
        == Some(Status::Playing);
    let title = session
        .TryGetMediaPropertiesAsync()
        .and_then(|a| a.join())
        .and_then(|p| p.Title())
        .map(|t| t.to_string().chars().take(80).collect())
        .unwrap_or_default();
    Source {
        name: source_name(session),
        title,
        playing,
    }
}
/// Re-read the shown session (the chosen one, else Windows' current one;
/// subscribing to it if it changed) and the session list, store the state
/// and wake `wake`.
fn refresh(manager: &Manager, shared: &Arc<Mutex<Shared>>, wake: u32) {
    let sessions: Vec<Session> = manager
        .GetSessions()
        .map(|list| list.into_iter().collect())
        .unwrap_or_default();
    let (pinned, prefer) = shared
        .lock()
        .map(|s| (s.pinned.clone(), s.prefer_spotify))
        .unwrap_or((None, false));
    let preferred = if prefer && pinned.is_none() {
        sessions.iter().find(|x| is_spotify(x)).cloned()
    } else {
        None
    };
    let pinned_by_owner = pinned.is_some();
    // A chosen session that closed (or has nothing to show) lets Windows
    // pick again.
    let mut chosen = pinned.or(preferred).filter(|p| sessions.contains(p));
    let mut media = chosen.as_ref().and_then(|c| read(c, shared));
    if media.is_none() {
        chosen = None;
    }
    let current = match chosen.clone() {
        Some(c) => Some(c),
        None => {
            let c = manager.GetCurrentSession().ok();
            media = c.as_ref().and_then(|c| read(c, shared));
            c
        }
    };
    let pinned = chosen.is_some() && pinned_by_owner;
    if let Some(m) = media.as_mut() {
        m.sources = sessions.iter().map(describe).collect();
        m.shown = current
            .as_ref()
            .and_then(|c| sessions.iter().position(|s| s == c))
            .unwrap_or(usize::MAX);
        m.pinned = pinned;
    }
    if let Ok(mut s) = shared.lock() {
        if !pinned {
            s.pinned = None;
        }
        s.sessions = sessions;
        let same = match (&s.session, &current) {
            (Some((a, ..)), Some(b)) => a == b,
            (None, None) => true,
            _ => false,
        };
        if !same {
            if let Some((old, p, m, t)) = s.session.take() {
                let _ = old.RemovePlaybackInfoChanged(p);
                let _ = old.RemoveMediaPropertiesChanged(m);
                let _ = old.RemoveTimelinePropertiesChanged(t);
            }
            if let Some(session) = current {
                let manager_p = manager.clone();
                let shared_p = shared.clone();
                let manager_m = manager.clone();
                let shared_m = shared.clone();
                let p = session.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
                    refresh(&manager_p, &shared_p, wake);
                    Ok(())
                }));
                let m = session.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
                    refresh(&manager_m, &shared_m, wake);
                    Ok(())
                }));
                let (manager_t, shared_t) = (manager.clone(), shared.clone());
                let t = session.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| {
                    refresh(&manager_t, &shared_t, wake);
                    Ok(())
                }));
                if let (Ok(p), Ok(m), Ok(t)) = (p, m, t) {
                    s.session = Some((session, p, m, t));
                }
            }
        }
        s.current = media.clone();
        s.latest = Some(media);
    }
    crate::wake_thread(wake);
}
impl Watcher {
    /// Subscribe; the first state arrives through `take` after a wake.
    pub fn new(wake: u32) -> windows::core::Result<Self> {
        // The manager is agile; ask for it off this (UI) thread.
        let manager = std::thread::spawn(|| Manager::RequestAsync()?.join())
            .join()
            .map_err(|_| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))??;
        let shared = Arc::new(Mutex::new(Shared::default()));
        let (m1, s1) = (manager.clone(), shared.clone());
        let (m2, s2) = (manager.clone(), shared.clone());
        let a = manager.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
            refresh(&m1, &s1, wake);
            Ok(())
        }))?;
        let b = manager.SessionsChanged(&TypedEventHandler::new(move |_, _| {
            refresh(&m2, &s2, wake);
            Ok(())
        }))?;
        let (m3, s3) = (manager.clone(), shared.clone());
        std::thread::spawn(move || {
            // Album art decoding (WIC) needs COM on this thread.
            unsafe {
                let _ = windows::Win32::System::Com::CoInitializeEx(
                    None,
                    windows::Win32::System::Com::COINIT_MULTITHREADED,
                );
            }
            refresh(&m3, &s3, wake);
        });
        Ok(Self {
            manager,
            shared,
            tokens: (a, b),
            wake,
        })
    }
    /// Re-read everything on a worker thread (the picker opened: other
    /// sessions' play state and songs may have moved since).
    /// AWL_141: in Spotify mode, show the Spotify app's session when
    /// nothing else was chosen.
    pub fn prefer_spotify(&self, on: bool) {
        let changed = self
            .shared
            .lock()
            .map(|mut s| std::mem::replace(&mut s.prefer_spotify, on) != on)
            .unwrap_or(false);
        if changed {
            self.rescan();
        }
    }
    fn rescan(&self) {
        let (manager, shared, wake) = (self.manager.clone(), self.shared.clone(), self.wake);
        std::thread::spawn(move || with_com(|| refresh(&manager, &shared, wake)));
    }
    /// The session the tab shows (chosen, else Windows' current one).
    fn target(&self) -> Option<Session> {
        let shown = self
            .shared
            .lock()
            .ok()
            .and_then(|s| s.session.as_ref().map(|t| t.0.clone()));
        shown.or_else(|| self.manager.GetCurrentSession().ok())
    }
    /// A changed state, once (Some(None) = nothing playing now).
    pub fn take(&self) -> Option<Option<Media>> {
        self.shared.lock().ok()?.latest.take()
    }
    /// Previous (-1), play/pause (0) or next (1) on the current session.
    /// Fire and forget: the session's events bring the new state.
    pub fn control(&self, action: i32) {
        let Some(session) = self.target() else {
            return;
        };
        let _ = match action {
            -1 => session.TrySkipPreviousAsync().map(|_| ()),
            1 => session.TrySkipNextAsync().map(|_| ()),
            _ => session.TryTogglePlayPauseAsync().map(|_| ()),
        };
    }
    /// Seek the shown session to `ms` from the start (AWL_139: wheel over
    /// the desktop lyrics, Awl's own loop). Fire and forget.
    pub fn seek_ms(&self, ms: u64) {
        let Some(session) = self.target() else {
            return;
        };
        let start = session
            .GetTimelineProperties()
            .and_then(|t| t.StartTime())
            .map_or(0, |d| d.Duration);
        let _ = session.TryChangePlaybackPositionAsync(start + ms as i64 * 10_000);
    }
    /// A Media tab press (AWL_135): playback buttons, shuffle, repeat
    /// (AWL_139: loop this track on/off) and seeking. Fire and forget.
    pub fn press(&self, press: awl_core::media_tab::Press) {
        use awl_core::media_tab::Press;
        use windows::Media::MediaPlaybackAutoRepeatMode as Repeat;
        match press {
            Press::SourceMenu => return self.rescan(),
            Press::CloseMenu | Press::DesktopLyrics | Press::Volume(_) | Press::Library => return,
            // AWL_140: choosing Spotify shows the Spotify app's session
            // when Windows has one; YouTube Music plays in a browser
            // (whatever Windows shows).
            Press::Provider(p) => {
                if p == awl_core::music_library::Provider::Spotify
                    && let Ok(mut s) = self.shared.lock()
                {
                    let spotify = s
                        .sessions
                        .iter()
                        .find(|x| describe(x).name.to_lowercase().contains("spotify"))
                        .cloned();
                    if spotify.is_some() {
                        s.pinned = spotify;
                    }
                }
                return self.rescan();
            }
            Press::Source(i) => {
                if let Ok(mut s) = self.shared.lock() {
                    s.pinned = i.and_then(|i| s.sessions.get(i).cloned());
                }
                return self.rescan();
            }
            _ => {}
        }
        let Some(session) = self.target() else {
            return;
        };
        let current = self.shared.lock().ok().and_then(|s| s.current.clone());
        let _ = match press {
            Press::Previous => session.TrySkipPreviousAsync().map(|_| ()),
            Press::Next => session.TrySkipNextAsync().map(|_| ()),
            Press::PlayPause => session.TryTogglePlayPauseAsync().map(|_| ()),
            // AWL_156: pause first (apps that ignore stop still stop
            // playing), then stop.
            Press::Stop => {
                let _ = session.TryPauseAsync();
                session.TryStopAsync().map(|_| ())
            }
            Press::Shuffle => {
                let on = current.and_then(|m| m.shuffle).unwrap_or(false);
                session.TryChangeShuffleActiveAsync(!on).map(|_| ())
            }
            Press::Repeat => {
                // AWL_139: a loop toggle: this track on or off.
                let next = match current.and_then(|m| m.repeat).unwrap_or(0) {
                    1 => Repeat::None,
                    _ => Repeat::Track,
                };
                session.TryChangeAutoRepeatModeAsync(next).map(|_| ())
            }
            Press::RepeatTo(mode) => {
                // AWL_153: the loop button's three modes.
                let to = match mode {
                    1 => Repeat::Track,
                    2 => Repeat::List,
                    _ => Repeat::None,
                };
                session.TryChangeAutoRepeatModeAsync(to).map(|_| ())
            }
            Press::Seek(f) => {
                let Some(m) = current.filter(|m| m.duration_ms > 0) else {
                    return;
                };
                let start = session
                    .GetTimelineProperties()
                    .and_then(|t| t.StartTime())
                    .map_or(0, |d| d.Duration);
                let to = start + (f.clamp(0., 1.) * m.duration_ms as f64) as i64 * 10_000;
                session.TryChangePlaybackPositionAsync(to).map(|_| ())
            }
            Press::SourceMenu
            | Press::CloseMenu
            | Press::Source(_)
            | Press::DesktopLyrics
            | Press::Volume(_)
            | Press::Library
            | Press::Provider(_) => Ok(()),
        };
    }
}
impl Drop for Watcher {
    fn drop(&mut self) {
        let _ = self.manager.RemoveCurrentSessionChanged(self.tokens.0);
        let _ = self.manager.RemoveSessionsChanged(self.tokens.1);
        if let Ok(mut s) = self.shared.lock() {
            if let Some((session, p, m, t)) = s.session.take() {
                let _ = session.RemovePlaybackInfoChanged(p);
                let _ = session.RemoveMediaPropertiesChanged(m);
                let _ = session.RemoveTimelinePropertiesChanged(t);
            }
        }
    }
}

#[cfg(test)]
mod diagnose {
    /// Owner-machine diagnostic (read-only; prints sizes, never titles):
    /// does the current session give a thumbnail, and does it decode?
    #[test]
    #[ignore = "reads the machine's real media session"]
    fn art_diagnose() {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_MULTITHREADED,
            );
        }
        let manager = super::Manager::RequestAsync().unwrap().join().unwrap();
        let session = manager.GetCurrentSession().expect("a session");
        let props = session.TryGetMediaPropertiesAsync().unwrap().join().unwrap();
        let thumb = props.Thumbnail();
        println!("thumbnail_ref={}", thumb.is_ok());
        if let Ok(t) = thumb {
            let stream = t.OpenReadAsync().unwrap().join();
            println!("open={}", stream.is_ok());
            if let Ok(s) = stream {
                println!("size={:?} type={:?}", s.Size(), s.ContentType().map(|c| c.to_string()));
            }
        }
        println!("art={}", super::read_art(&props).is_some());
        println!("source_raw_len={:?}", session.SourceAppUserModelId().map(|s| s.len()));
        let name = super::source_name(&session);
        println!("source_tidy={}", name != session.SourceAppUserModelId().unwrap().to_string());
    }
    #[test]
    fn tidy_ids() {
        assert_eq!(super::tidy_id("OperaSoftware.OperaGXWebBrowser.1234567890"), "Opera GX Web Browser");
        assert_eq!(super::tidy_id("Spotify.exe"), "Spotify");
        assert_eq!(super::tidy_id("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), "Spotify");
        assert_eq!(super::tidy_id("chrome"), "Chrome");
        assert_eq!(super::tidy_id("C:\\Apps\\vlc.exe"), "Vlc");
    }
}
