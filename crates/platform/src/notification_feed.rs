//! Reading Windows notifications for the drawer list (NOTIFICATION_ACCESS.md
//! checkpoint 2). Contents stay in memory: nothing here logs or stores them.
//!
//! `load` and `clear` run on short-lived workers and deliver one result plus
//! one wake. `watch` subscribes to `NotificationChanged`; each event only sets
//! a flag and wakes the main thread, which then starts one reload. Automated
//! tests never call `load`, `clear` or `watch` (the test process has no
//! identity); the pure helpers are tested in `awl_core::system_panel`.
use awl_core::system_panel::{FEED_CAP, Notification, notification_text, windows_time};
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicI64, Ordering},
    },
};
use windows::{
    Foundation::{Size, TypedEventHandler},
    Storage::Streams::DataReader,
    UI::Notifications::{
        KnownNotificationBindings, Management::UserNotificationListener, NotificationKinds,
        UserNotification,
    },
    Win32::System::Threading::GetCurrentThreadId,
};
#[link(name = "runtimeobject")]
unsafe extern "system" {
    fn RoInitialize(kind: u32) -> windows::core::HRESULT;
    fn RoUninitialize();
}
/// Logo edge in pixels (decoded once, scaled into the card's icon circle).
pub const LOGO: u32 = 32;

/// One completed load: newest first, and the logo per app shown.
pub struct Loaded {
    pub entries: Vec<Notification>,
    pub logos: HashMap<String, Arc<[u8]>>,
}
static LOADED: Mutex<Option<Result<Loaded, ()>>> = Mutex::new(None);
static CLEARED: AtomicBool = AtomicBool::new(false);
static CHANGED: AtomicBool = AtomicBool::new(false);
static WATCH_TOKEN: AtomicI64 = AtomicI64::new(0);
/// Per-process logo cache by app display name (None = no logo).
static LOGOS: Mutex<Option<HashMap<String, Option<Arc<[u8]>>>>> = Mutex::new(None);

/// A finished load, if one completed since the last call.
pub fn take_loaded() -> Option<Result<Loaded, ()>> {
    LOADED.lock().unwrap_or_else(|p| p.into_inner()).take()
}
/// Whether a clear finished since the last call.
pub fn take_cleared() -> bool {
    CLEARED.swap(false, Ordering::AcqRel)
}
/// Whether Windows reported a change since the last call.
pub fn take_changed() -> bool {
    CHANGED.swap(false, Ordering::AcqRel)
}

fn worker(name: &str, job: impl FnOnce() + Send + 'static) -> bool {
    std::thread::Builder::new()
        .name(name.into())
        .spawn(move || {
            // Multithreaded apartment: every call here blocks on `join`.
            let initialized = unsafe { RoInitialize(1) }.is_ok();
            job();
            if initialized {
                unsafe { RoUninitialize() };
            }
        })
        .is_ok()
}
/// Read the current toasts (at most `FEED_CAP`) on a worker.
pub fn load() {
    let main = unsafe { GetCurrentThreadId() };
    let spawned = worker("Awl notification load", move || {
        let result = read();
        *LOADED.lock().unwrap_or_else(|p| p.into_inner()) = Some(result);
        crate::wallpaper::wake(main);
    });
    if !spawned {
        *LOADED.lock().unwrap_or_else(|p| p.into_inner()) = Some(Err(()));
        crate::wallpaper::wake(main);
    }
}
/// Explicit click only: remove every notification from Windows.
pub fn clear() {
    let main = unsafe { GetCurrentThreadId() };
    worker("Awl notification clear", move || {
        let _ = UserNotificationListener::Current().and_then(|l| l.ClearNotifications());
        CLEARED.store(true, Ordering::Release);
        crate::wallpaper::wake(main);
    });
}
/// Explicit click only (after its swipe): remove one notification from Windows.
pub fn remove(id: u32) {
    worker("Awl notification remove", move || {
        let _ = UserNotificationListener::Current().and_then(|l| l.RemoveNotification(id));
    });
}
/// Subscribe to change events once; returns whether the subscription holds.
pub fn watch() -> bool {
    if WATCH_TOKEN.load(Ordering::Acquire) != 0 {
        return true;
    }
    let main = unsafe { GetCurrentThreadId() };
    let token = UserNotificationListener::Current().and_then(|l| {
        l.NotificationChanged(&TypedEventHandler::new(move |_, _| {
            CHANGED.store(true, Ordering::Release);
            crate::wallpaper::wake(main);
            Ok(())
        }))
    });
    match token {
        Ok(t) if t != 0 => {
            WATCH_TOKEN.store(t, Ordering::Release);
            true
        }
        _ => false,
    }
}
fn read() -> Result<Loaded, ()> {
    let listener = UserNotificationListener::Current().map_err(|_| ())?;
    let list = listener
        .GetNotificationsAsync(NotificationKinds::Toast)
        .and_then(|op| op.join())
        .map_err(|_| ())?;
    let mut entries = Vec::new();
    for n in &list {
        if entries.len() >= FEED_CAP {
            break;
        }
        if let Some(e) = entry(&n) {
            entries.push(e);
        }
    }
    entries.sort_by(|a: &Notification, b| b.arrived.cmp(&a.arrived));
    let mut logos = HashMap::new();
    let mut cache = LOGOS.lock().unwrap_or_else(|p| p.into_inner());
    let cache = cache.get_or_insert_with(HashMap::new);
    for n in &list {
        let Some(name) = app_name(&n) else { continue };
        if logos.contains_key(&name) {
            continue;
        }
        let logo = cache
            .entry(name.clone())
            .or_insert_with(|| logo(&n))
            .clone();
        if let Some(logo) = logo {
            logos.insert(name, logo);
        }
    }
    Ok(Loaded { entries, logos })
}
fn app_name(n: &UserNotification) -> Option<String> {
    let name = n
        .AppInfo()
        .and_then(|a| a.DisplayInfo())
        .and_then(|d| d.DisplayName())
        .ok()?
        .to_string();
    (!name.is_empty()).then_some(name)
}
fn entry(n: &UserNotification) -> Option<Notification> {
    let id = n.Id().ok()?;
    let app = app_name(n).unwrap_or_else(|| "Notification".into());
    let texts: Vec<String> = n
        .Notification()
        .and_then(|x| x.Visual())
        .and_then(|v| v.GetBinding(&KnownNotificationBindings::ToastGeneric()?))
        .and_then(|b| b.GetTextElements())
        .map(|elements| {
            elements
                .into_iter()
                .filter_map(|t| t.Text().ok().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    let (title, body) = notification_text(&texts);
    let arrived = n
        .CreationTime()
        .map(|t| windows_time(t.UniversalTime))
        .unwrap_or(0);
    Some(Notification {
        id,
        app,
        title,
        body,
        arrived,
    })
}
fn logo(n: &UserNotification) -> Option<Arc<[u8]>> {
    let stream = n
        .AppInfo()
        .and_then(|a| a.DisplayInfo())
        .and_then(|d| {
            d.GetLogo(Size {
                Width: LOGO as f32,
                Height: LOGO as f32,
            })
        })
        .and_then(|r| r.OpenReadAsync())
        .and_then(|op| op.join())
        .ok()?;
    let size = stream.Size().ok()?;
    if size == 0 || size > 4 * 1024 * 1024 {
        return None;
    }
    let reader = DataReader::CreateDataReader(&stream).ok()?;
    let loaded = reader
        .LoadAsync(size as u32)
        .and_then(|op| op.join())
        .ok()?;
    let mut bytes = vec![0u8; loaded as usize];
    reader.ReadBytes(&mut bytes).ok()?;
    crate::image::decode(&bytes, LOGO, LOGO).ok().map(Arc::from)
}
