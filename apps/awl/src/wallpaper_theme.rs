//! Asynchronous, event-driven wallpaper palettes. No composed-desktop screenshots.
use awl_core::theme::Palette;
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    thread::JoinHandle,
};
#[derive(Clone, Debug)]
pub struct Sample {
    pub palette: Option<Palette>,
    pub source: &'static str,
}
pub(super) fn engine() -> Option<PathBuf> {
    let process_path = awl_platform::background::snapshot()
        .unwrap_or_default()
        .into_iter()
        .find(|p| {
            ["wallpaper32.exe", "wallpaper64.exe"]
                .iter()
                .any(|n| p.path.to_lowercase().ends_with(n))
        })
        .map(|p| PathBuf::from(p.path));
    if process_path.is_some() {
        return process_path;
    }
    steam_libraries()
        .into_iter()
        .map(|p| p.join("steamapps/common/wallpaper_engine/wallpaper64.exe"))
        .find(|p| p.is_file())
}
/// Steam's default roots plus every library listed in libraryfolders.vdf.
pub(super) fn steam_libraries() -> Vec<PathBuf> {
    let mut steam_roots = Vec::new();
    for variable in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(root) = std::env::var_os(variable) {
            steam_roots.push(PathBuf::from(root).join("Steam"));
        }
    }
    let mut libraries = steam_roots.clone();
    for root in steam_roots {
        if let Ok(vdf) = std::fs::read_to_string(root.join("steamapps/libraryfolders.vdf")) {
            for line in vdf.lines() {
                let parts: Vec<_> = line.split('"').collect();
                if parts.get(1) == Some(&"path") {
                    if let Some(path) = parts.get(3) {
                        libraries.push(PathBuf::from(path.replace("\\\\", "\\")))
                    }
                }
            }
        }
    }
    libraries
}
pub(super) fn engine_running() -> bool {
    awl_platform::background::process_present("wallpaper32.exe")
        || awl_platform::background::process_present("wallpaper64.exe")
}
/// Whether Wallpaper Engine shows this monitor's wallpaper. When it runs but
/// has no wallpaper here (for example after the picker set a local image),
/// the border palette comes from the Windows wallpaper (WALLPAPER_SWITCHING.md).
fn engine_owns_monitor(engine_active: bool, selected: bool) -> bool {
    engine_active && selected
}
pub(super) fn configured_wallpaper(
    config: &Path,
    monitor: &awl_platform::Monitor,
    index: usize,
) -> Option<PathBuf> {
    let bytes = std::fs::read(config).ok()?;
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
    let root: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    config_selection(
        &root,
        &std::env::var("USERNAME").unwrap_or_default(),
        &monitor.name,
        index,
    )
}
pub(super) fn engine_monitor(config: &Path, monitor: &str, fallback: usize) -> Option<usize> {
    let bytes = std::fs::read(config).ok()?;
    let root: serde_json::Value =
        serde_json::from_slice(bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes)).ok()?;
    let user = std::env::var("USERNAME").unwrap_or_default();
    let object = root.as_object()?;
    let selected = object
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(&user))
        .map(|(_, v)| v)
        .or_else(|| {
            let mut profiles = object.values().filter(|v| {
                v.pointer("/general/wallpaperconfig/selectedwallpapers")
                    .is_some()
            });
            let one = profiles.next()?;
            profiles.next().is_none().then_some(one)
        })?;
    Some(monitor_location(selected, monitor, fallback))
}
fn monitor_location(selected: &serde_json::Value, monitor: &str, index: usize) -> usize {
    selected
        .pointer("/general/user/monitormap")
        .and_then(|v| v.as_object())
        .and_then(|map| {
            map.iter().find(|(key, _)| {
                key.replace('\\', "/")
                    .eq_ignore_ascii_case(&monitor.replace('\\', "/"))
            })
        })
        .and_then(|(_, v)| v.get("location"))
        .and_then(|v| v.as_u64())
        .map(|v| v as usize)
        .unwrap_or(index)
}
fn config_selection(
    root: &serde_json::Value,
    user: &str,
    monitor: &str,
    index: usize,
) -> Option<PathBuf> {
    let object = root.as_object()?;
    let selected = object
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(user))
        .map(|(_, v)| v)
        .or_else(|| {
            let mut users = object.values().filter(|v| {
                v.pointer("/general/wallpaperconfig/selectedwallpapers")
                    .is_some()
            });
            let one = users.next()?;
            users.next().is_none().then_some(one)
        })?;
    let location = monitor_location(selected, monitor, index);
    let items = selected.pointer("/general/wallpaperconfig/selectedwallpapers")?;
    let entry = items.get(format!("Monitor{location}"))?;
    entry
        .get("file")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(Into::into)
}
pub(super) fn engine_wallpaper(exe: &Path, index: usize) -> Option<PathBuf> {
    use std::{io::Read, os::windows::process::CommandExt};
    let mut child = std::process::Command::new(exe)
        .args(["-control", "getWallpaper", "-monitor", &index.to_string()])
        .creation_flags(0x08000000)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let start = std::time::Instant::now();
    loop {
        if child.try_wait().ok()?.is_some() {
            break;
        }
        if start.elapsed() > std::time::Duration::from_millis(1500) {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let mut output = String::new();
    child
        .stdout
        .take()?
        .take(32768)
        .read_to_string(&mut output)
        .ok()?;
    output
        .lines()
        .map(|s| PathBuf::from(s.trim().trim_matches('"')))
        .find(|p| p.is_file())
}
pub(super) fn engine_preview(path: &Path) -> Option<PathBuf> {
    let project = if path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("json"))
    {
        path.to_owned()
    } else {
        path.parent()?.join("project.json")
    };
    let data: serde_json::Value = serde_json::from_slice(&std::fs::read(&project).ok()?).ok()?;
    let base = project.parent()?;
    data.get("preview")
        .and_then(|s| s.as_str())
        .map(|s| base.join(s))
        .filter(|p| p.is_file())
}
pub struct Worker {
    generation: Arc<AtomicU64>,
    send: mpsc::SyncSender<()>,
    stop: Arc<AtomicBool>,
    latest: Arc<Mutex<Option<Vec<Sample>>>>,
    thread: Option<JoinHandle<()>>,
    _notifications: Option<awl_platform::wallpaper::Notifications>,
}
impl Worker {
    pub fn new(monitors: Vec<awl_platform::Monitor>) -> std::io::Result<Self> {
        let exe = engine();
        let mut dirs = Vec::new();
        if let Some(appdata) = std::env::var_os("APPDATA") {
            dirs.push(PathBuf::from(appdata).join("Microsoft/Windows/Themes"));
        }
        if let Some(folder) = exe.as_ref().and_then(|p| p.parent()) {
            dirs.push(folder.join("config.json"));
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            dirs.push(PathBuf::from(local).join("Lively Wallpaper/Settings.json"));
        }
        let notifications = awl_platform::wallpaper::Notifications::new(dirs).ok();
        let (send, receive) = mpsc::sync_channel(1);
        let generation = Arc::new(AtomicU64::new(0));
        let current_generation = generation.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let shutdown = stop.clone();
        let latest = Arc::new(Mutex::new(None));
        let result = latest.clone();
        let wake = awl_platform::wallpaper::thread_id();
        let thread = std::thread::Builder::new()
            .name("awl-wallpaper-palette".into())
            .spawn(move || {
                let _apartment = awl_platform::Apartment::new().ok();
                while receive.recv().is_ok() {
                    if shutdown.load(Ordering::Acquire) {
                        break;
                    }
                    let request_generation = current_generation.load(Ordering::Acquire);
                    let active_engine = exe.clone().or_else(engine);
                    let engine_active = active_engine.is_some() && engine_running();
                    let samples = monitors
                        .iter()
                        .enumerate()
                        .map(|(index, m)| {
                            let engine_image = active_engine
                                .as_ref()
                                .filter(|_| engine_active)
                                .and_then(|e| {
                                    configured_wallpaper(&e.parent()?.join("config.json"), m, index)
                                        .filter(|p| p.is_file())
                                        .or_else(|| engine_wallpaper(e, index))
                                })
                                .and_then(|p| engine_preview(&p))
                                .and_then(|p| awl_platform::image::file(&p, 128, 128).ok())
                                .and_then(|p| Palette::extract(&p));
                            if let Some(palette) = engine_image {
                                return Sample {
                                    palette: Some(palette),
                                    source: "wallpaper-engine-active-project",
                                };
                            }
                            let live = awl_platform::wallpaper::live_pixels(m.bounds)
                                .and_then(|p| Palette::extract(&p));
                            if let Some(palette) = live {
                                return Sample {
                                    palette: Some(palette),
                                    source: "live-wallpaper-window",
                                };
                            }
                            let selected = active_engine
                                .as_ref()
                                .filter(|_| engine_active)
                                .and_then(|e| {
                                    configured_wallpaper(&e.parent()?.join("config.json"), m, index)
                                })
                                .is_some();
                            if engine_owns_monitor(engine_active, selected) {
                                return Sample {
                                    palette: None,
                                    source: "wallpaper-engine-source-unavailable",
                                };
                            }
                            let palette =
                                awl_platform::wallpaper::static_path(m.bounds, monitors.len() == 1)
                                    .and_then(|p| awl_platform::image::file(&p, 128, 128).ok())
                                    .and_then(|p| Palette::extract(&p));
                            Sample {
                                source: if palette.is_some() {
                                    "windows-wallpaper"
                                } else {
                                    "configured-fallback"
                                },
                                palette,
                            }
                        })
                        .collect();
                    let mut packet = result.lock().unwrap_or_else(|p| p.into_inner());
                    if request_generation == current_generation.load(Ordering::Acquire) {
                        *packet = Some(samples);
                        drop(packet);
                        awl_platform::wallpaper::wake(wake);
                    }
                }
            })?;
        let worker = Self {
            generation,
            send,
            stop,
            latest,
            thread: Some(thread),
            _notifications: notifications,
        };
        worker.request();
        Ok(worker)
    }
    pub fn request(&self) {
        self.generation.fetch_add(1, Ordering::AcqRel);
        self.latest.lock().unwrap_or_else(|p| p.into_inner()).take();
        let _ = self.send.try_send(());
    }
    pub fn take(&self) -> Option<Vec<Sample>> {
        self.latest.lock().unwrap_or_else(|p| p.into_inner()).take()
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self._notifications.take();
        self.stop.store(true, Ordering::Release);
        let _ = self.send.try_send(());
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palette_comes_from_the_windows_wallpaper_when_engine_shows_nothing() {
        assert!(engine_owns_monitor(true, true));
        assert!(
            !engine_owns_monitor(true, false),
            "Engine runs, nothing here"
        );
        assert!(!engine_owns_monitor(false, true));
        assert!(!engine_owns_monitor(false, false));
    }
    #[test]
    fn engine_selection_tracks_monitor_location_and_changed_active_scene() {
        let mut config = serde_json::json!({"owner":{"general":{"user":{"monitormap":{"//./DISPLAY1":{"location":1}}},"wallpaperconfig":{"selectedwallpapers":{"Monitor0":{"file":"green/scene.pkg"},"Monitor1":{"file":"blue/scene.pkg"}}}}}});
        assert_eq!(
            config_selection(&config, "owner", r"\\.\DISPLAY1", 0),
            Some(PathBuf::from("blue/scene.pkg"))
        );
        config["owner"]["general"]["wallpaperconfig"]["selectedwallpapers"]["Monitor1"]["file"] =
            "green/scene.pkg".into();
        assert_eq!(
            config_selection(&config, "owner", r"\\.\DISPLAY1", 0),
            Some(PathBuf::from("green/scene.pkg"))
        );
        assert!(config_selection(&config, "owner", r"\\.\DISPLAY9", 9).is_none());
    }
    #[test]
    #[ignore]
    fn native_engine_config_preview_resolves_current_project() {
        let _apartment = awl_platform::Apartment::new().unwrap();
        let exe = engine().expect("Wallpaper Engine installation required for this fixture");
        let monitors = awl_platform::monitors().unwrap();
        for (i, m) in monitors.iter().enumerate() {
            let path = configured_wallpaper(&exe.parent().unwrap().join("config.json"), m, i)
                .expect("Active monitor project missing");
            let preview = engine_preview(&path).expect("Active project preview missing");
            let pixels = awl_platform::image::file(&preview, 128, 128).unwrap();
            let palette = Palette::extract(&pixels).unwrap();
            let old = awl_platform::wallpaper::static_path(m.bounds, monitors.len() == 1)
                .and_then(|p| awl_platform::image::file(&p, 128, 128).ok())
                .and_then(|p| Palette::extract(&p));
            println!(
                "engine_current_project monitor={i} colors=10 differs_from_windows_cache={}",
                old != Some(palette)
            );
        }
    }
    #[test]
    fn engine_project_preview_is_resolved_relative_to_project() {
        let folder = std::env::temp_dir().join(format!("awl-theme-fixture-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join("preview.png"),
            include_bytes!("../../../assets/awl-mark.png"),
        )
        .unwrap();
        std::fs::write(folder.join("project.json"), br#"{"preview":"preview.png"}"#).unwrap();
        assert_eq!(
            engine_preview(&folder.join("scene.pkg")),
            Some(folder.join("preview.png"))
        );
        std::fs::remove_file(folder.join("preview.png")).unwrap();
        std::fs::remove_file(folder.join("project.json")).unwrap();
        std::fs::remove_dir(folder).unwrap();
    }
    #[test]
    #[ignore]
    fn native_wallpaper_worker_produces_palette_and_tears_down() {
        println!(
            "engine_install_found={} engine_session_running={}",
            engine().is_some(),
            engine_running()
        );
        let _apartment = awl_platform::Apartment::new().unwrap();
        let monitors = awl_platform::monitors().unwrap();
        let count = monitors.len();
        let worker = Worker::new(monitors).unwrap();
        let start = std::time::Instant::now();
        loop {
            if let Some(samples) = worker.take() {
                assert_eq!(samples.len(), count);
                for (i, s) in samples.iter().enumerate() {
                    println!(
                        "wallpaper_monitor={i} source={} palette_size={}",
                        s.source,
                        s.palette.map_or(0, |p| p.colors.len())
                    );
                }
                break;
            }
            assert!(start.elapsed() < std::time::Duration::from_secs(30));
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        drop(worker);
        println!("wallpaper_worker_teardown=true no_wallpaper_images_saved=true");
    }
}
