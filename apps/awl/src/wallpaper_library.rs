//! Wallpaper picker library (WALLPAPER_PICKER.md): the saved list, Workshop
//! lookup, thumbnails decoded off the UI thread, and applying a wallpaper
//! through a backend. Only paths and Workshop ids are stored; nothing is
//! logged about them.
use awl_core::wallpaper_picker::parse_workshop;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
};

use awl_core::wallpaper_picker::{THUMB_H, THUMB_W};
pub const LIMIT: usize = 1024;
const FILE_LIMIT: u64 = 1_048_576;
const WORKSHOP_APP: &str = "431960";
pub const NOT_SUBSCRIBED: &str = "Subscribe to this wallpaper in Steam first";
const IMAGES: [&str; 6] = ["jpg", "jpeg", "png", "bmp", "webp", "jfif"];

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    /// A still image set as the Windows wallpaper.
    Local(PathBuf),
    /// A Wallpaper Engine project.json chosen from disk.
    Engine(PathBuf),
    /// A Steam Workshop item, resolved in the Steam libraries when used.
    Workshop(u64),
}

/// Applies wallpapers. The real one changes the desktop; tests use a fake.
pub trait Backend {
    fn engine(&mut self, project: &Path, monitor: usize) -> Result<(), String>;
    fn local(&mut self, image: &Path, monitor: usize) -> Result<(), String>;
}

pub struct Library {
    pub entries: Vec<Source>,
    pub titles: Arc<Vec<String>>,
    pub thumbs: Arc<Vec<Option<Arc<Vec<u8>>>>>,
    path: Option<PathBuf>,
    pub libraries: Vec<PathBuf>,
    decoded: HashMap<Source, Option<Arc<Vec<u8>>>>,
    send: mpsc::Sender<(Source, Option<Vec<u8>>)>,
    recv: mpsc::Receiver<(Source, Option<Vec<u8>>)>,
    wake: u32,
    decode: bool,
    pub load_error: bool,
}

pub fn store_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Awl-Rust-Dev/wallpapers.json"))
}

pub fn load(path: &Path) -> std::io::Result<Vec<Source>> {
    use std::io::Read;
    let file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut bytes = Vec::new();
    file.take(FILE_LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > FILE_LIMIT {
        return Err(std::io::Error::other("wallpaper list size limit"));
    }
    let bad = || std::io::Error::other("invalid wallpaper list");
    let json: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| bad())?;
    let rows = json
        .get("wallpapers")
        .and_then(|v| v.as_array())
        .ok_or_else(bad)?;
    if rows.len() > LIMIT {
        return Err(std::io::Error::other("wallpaper count limit"));
    }
    let mut out = Vec::new();
    for row in rows {
        let text = |key: &str| {
            row.get(key)
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty() && s.len() <= 4096)
        };
        let source = if let Some(p) = text("local") {
            Source::Local(p.into())
        } else if let Some(p) = text("engine") {
            Source::Engine(p.into())
        } else if let Some(id) = text("workshop").and_then(parse_workshop) {
            Source::Workshop(id)
        } else {
            return Err(bad());
        };
        if !out.contains(&source) {
            out.push(source);
        }
    }
    Ok(out)
}

pub fn save(path: &Path, entries: &[Source]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let rows: Vec<_> = entries
        .iter()
        .map(|s| match s {
            Source::Local(p) => serde_json::json!({ "local": p.to_string_lossy() }),
            Source::Engine(p) => serde_json::json!({ "engine": p.to_string_lossy() }),
            Source::Workshop(id) => serde_json::json!({ "workshop": id.to_string() }),
        })
        .collect();
    let bytes = serde_json::to_vec_pretty(&serde_json::json!({ "wallpapers": rows }))
        .map_err(std::io::Error::other)?;
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, bytes)?;
    std::fs::rename(&temp, path)
}

/// The downloaded project of a subscribed Workshop item, if any.
pub fn workshop_project(libraries: &[PathBuf], id: u64) -> Option<PathBuf> {
    libraries
        .iter()
        .map(|l| {
            l.join("steamapps/workshop/content")
                .join(WORKSHOP_APP)
                .join(id.to_string())
                .join("project.json")
        })
        .find(|p| p.is_file())
}

fn project_title(project: &Path) -> Option<String> {
    let bytes = std::fs::read(project).ok()?;
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
    let json: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    json.get("title")
        .and_then(|t| t.as_str())
        .map(|t| t.chars().take(80).collect::<String>())
        .filter(|t| !t.trim().is_empty())
}

/// Classify a chosen file: an image, or a Wallpaper Engine project.json.
pub fn classify(path: &Path) -> Result<Source, String> {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if name == "project.json" {
        Ok(Source::Engine(path.to_owned()))
    } else if IMAGES.contains(&ext.as_str()) {
        Ok(Source::Local(path.to_owned()))
    } else {
        Err("Choose an image or a Wallpaper Engine project.json".into())
    }
}

impl Library {
    pub fn new(path: Option<PathBuf>, libraries: Vec<PathBuf>, decode: bool) -> Self {
        let (send, recv) = mpsc::channel();
        let loaded = path.as_deref().map(load).unwrap_or_else(|| Ok(Vec::new()));
        let mut library = Self {
            load_error: loaded.is_err(),
            entries: loaded.unwrap_or_default(),
            titles: Arc::new(Vec::new()),
            thumbs: Arc::new(Vec::new()),
            path,
            libraries,
            decoded: HashMap::new(),
            send,
            recv,
            wake: awl_platform::wallpaper::thread_id(),
            decode,
        };
        library.refresh();
        library
    }
    pub fn count(&self) -> usize {
        self.entries.len()
    }
    fn project(&self, source: &Source) -> Option<PathBuf> {
        match source {
            Source::Local(_) => None,
            Source::Engine(p) => Some(p.clone()),
            Source::Workshop(id) => workshop_project(&self.libraries, *id),
        }
    }
    fn title(&self, source: &Source) -> String {
        match source {
            Source::Local(p) => p
                .file_stem()
                .map(|s| s.to_string_lossy().chars().take(80).collect())
                .unwrap_or_else(|| "Wallpaper".into()),
            Source::Engine(p) => project_title(p).unwrap_or_else(|| {
                p.parent()
                    .and_then(|d| d.file_name())
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "Wallpaper Engine".into())
            }),
            Source::Workshop(id) => match workshop_project(&self.libraries, *id) {
                Some(p) => project_title(&p).unwrap_or_else(|| format!("Workshop {id}")),
                None => format!("Workshop {id} · not subscribed"),
            },
        }
    }
    /// Rebuild titles and start decoding missing thumbnails.
    fn refresh(&mut self) {
        self.titles = Arc::new(self.entries.iter().map(|s| self.title(s)).collect());
        let mut jobs = Vec::new();
        for source in &self.entries {
            if !self.decoded.contains_key(source) {
                let preview = match source {
                    Source::Local(p) => Some(p.clone()),
                    other => self
                        .project(other)
                        .and_then(|p| super::wallpaper_theme::engine_preview(&p)),
                };
                if let Some(preview) = preview.filter(|_| self.decode) {
                    self.decoded.insert(source.clone(), None);
                    jobs.push((source.clone(), preview));
                }
            }
        }
        if !jobs.is_empty() {
            let send = self.send.clone();
            let wake = self.wake;
            std::thread::spawn(move || {
                let _apartment = awl_platform::Apartment::new();
                for (source, preview) in jobs {
                    let pixels = awl_platform::image::cover(&preview, THUMB_W, THUMB_H).ok();
                    if send.send((source, pixels)).is_err() {
                        return;
                    }
                    awl_platform::wallpaper::wake(wake);
                }
            });
        }
        self.publish_thumbs();
    }
    fn publish_thumbs(&mut self) {
        self.thumbs = Arc::new(
            self.entries
                .iter()
                .map(|s| self.decoded.get(s).cloned().flatten())
                .collect(),
        );
    }
    /// Take finished thumbnails; true when any arrived.
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        while let Ok((source, pixels)) = self.recv.try_recv() {
            self.decoded.insert(source, pixels.map(Arc::new));
            changed = true;
        }
        if changed {
            self.publish_thumbs();
        }
        changed
    }
    /// Append a source (or find it); returns its index. Saves the list.
    pub fn add(&mut self, source: Source) -> Result<usize, String> {
        if let Some(i) = self.entries.iter().position(|s| *s == source) {
            return Ok(i);
        }
        if self.entries.len() >= LIMIT {
            return Err("The wallpaper list is full".into());
        }
        if self.load_error {
            return Err("The wallpaper list couldn't be loaded".into());
        }
        self.entries.push(source);
        if let Some(path) = &self.path {
            if save(path, &self.entries).is_err() {
                self.entries.pop();
                return Err("Couldn't save the wallpaper list".into());
            }
        }
        self.refresh();
        Ok(self.entries.len() - 1)
    }
    pub fn add_link(&mut self, text: &str) -> Result<usize, String> {
        let id = parse_workshop(text).ok_or("Paste a Steam Workshop link or item id")?;
        self.add(Source::Workshop(id))
    }
    pub fn add_file(&mut self, path: &Path) -> Result<usize, String> {
        let source = classify(path)?;
        if !path.is_file() {
            return Err("That file couldn't be found".into());
        }
        self.add(source)
    }
    /// Apply entry `index` on `monitor`. Workshop items must be subscribed.
    pub fn apply(
        &mut self,
        index: usize,
        monitor: usize,
        backend: &mut dyn Backend,
    ) -> Result<(), String> {
        let source = self.entries.get(index).ok_or("No such wallpaper")?.clone();
        // A Workshop item may have finished downloading since the list was built.
        self.titles = Arc::new(self.entries.iter().map(|s| self.title(s)).collect());
        match &source {
            Source::Local(p) => {
                if !p.is_file() {
                    return Err("This wallpaper file is missing".into());
                }
                backend.local(p, monitor)
            }
            Source::Engine(p) => {
                if !p.is_file() {
                    return Err("This Wallpaper Engine project is missing".into());
                }
                backend.engine(p, monitor)
            }
            Source::Workshop(_) => {
                let project = self.project(&source).ok_or(NOT_SUBSCRIBED)?;
                if !self.decoded.contains_key(&source) {
                    self.refresh();
                }
                backend.engine(&project, monitor)
            }
        }
    }
}

/// The desktop backend. Engine items go through the existing owner-verified
/// `--switch-wallpaper` helper when Wallpaper Engine is running (with the
/// shape reveal), else start Engine on that project. Local images close
/// Engine's wallpaper on that monitor, then set the Windows wallpaper.
pub struct Desktop;
impl Desktop {
    fn engine_monitor(monitor: usize) -> Option<(PathBuf, usize)> {
        let engine = super::wallpaper_theme::engine()?;
        let display = awl_platform::monitors().ok()?.get(monitor)?.clone();
        let config = engine.parent()?.join("config.json");
        let index = super::wallpaper_theme::engine_monitor(&config, &display.name, monitor)
            .unwrap_or(monitor);
        Some((engine, index))
    }
}
impl Backend for Desktop {
    fn engine(&mut self, project: &Path, monitor: usize) -> Result<(), String> {
        use std::os::windows::process::CommandExt;
        if super::wallpaper_theme::engine_running() {
            super::wallpaper_switch::request(project, monitor)
                .map(|_| ())
                .map_err(|_| "Couldn't start the wallpaper switch".into())
        } else {
            let (engine, index) =
                Self::engine_monitor(monitor).ok_or("Wallpaper Engine isn't installed")?;
            std::process::Command::new(engine)
                .arg("-control")
                .arg("openWallpaper")
                .arg("-file")
                .arg(project)
                .arg("-monitor")
                .arg(index.to_string())
                .creation_flags(0x08000000)
                .spawn()
                .map(|_| ())
                .map_err(|_| "Couldn't start Wallpaper Engine".into())
        }
    }
    fn local(&mut self, image: &Path, monitor: usize) -> Result<(), String> {
        use std::os::windows::process::CommandExt;
        let bounds = awl_platform::monitors()
            .ok()
            .and_then(|m| m.get(monitor).map(|m| m.bounds))
            .ok_or("Monitor unavailable")?;
        let engine = super::wallpaper_theme::engine_running()
            .then(|| Self::engine_monitor(monitor))
            .flatten();
        let image = image.to_owned();
        // Off the UI thread: Engine's command and the shell call can block.
        std::thread::spawn(move || {
            if let Some((engine, index)) = engine {
                let _ = std::process::Command::new(engine)
                    .arg("-control")
                    .arg("closeWallpaper")
                    .arg("-monitor")
                    .arg(index.to_string())
                    .creation_flags(0x08000000)
                    .status();
            }
            let _apartment = awl_platform::Apartment::new();
            let _ = awl_platform::wallpaper_set::set_local(&image, bounds);
        });
        Ok(())
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    #[derive(Default)]
    pub struct Fake {
        pub calls: Vec<(String, PathBuf, usize)>,
    }
    impl Backend for Fake {
        fn engine(&mut self, project: &Path, monitor: usize) -> Result<(), String> {
            self.calls
                .push(("engine".into(), project.to_owned(), monitor));
            Ok(())
        }
        fn local(&mut self, image: &Path, monitor: usize) -> Result<(), String> {
            self.calls.push(("local".into(), image.to_owned(), monitor));
            Ok(())
        }
    }
    pub fn fixture(name: &str) -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/wallpaper-picker-fixture")
            .join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
    /// A generated Steam library with one subscribed Workshop item.
    pub fn steam(dir: &Path, id: u64) -> PathBuf {
        let item = dir
            .join("steam/steamapps/workshop/content/431960")
            .join(id.to_string());
        std::fs::create_dir_all(&item).unwrap();
        std::fs::write(item.join("project.json"), br#"{"title":"Generated scene"}"#).unwrap();
        dir.join("steam")
    }
    #[test]
    fn list_round_trips_and_bad_files_load_as_errors() {
        let dir = fixture("store");
        let path = dir.join("wallpapers.json");
        let entries = vec![
            Source::Local(dir.join("generated.png")),
            Source::Engine(dir.join("scene/project.json")),
            Source::Workshop(123456789),
        ];
        save(&path, &entries).unwrap();
        assert_eq!(load(&path).unwrap(), entries);
        assert!(load(&dir.join("missing.json")).unwrap().is_empty());
        for (name, bytes) in [
            ("bad", b"not json".to_vec()),
            ("shape", br#"{"wallpapers":[{"other":"x"}]}"#.to_vec()),
            ("id", br#"{"wallpapers":[{"workshop":"abc"}]}"#.to_vec()),
            ("large", vec![b' '; FILE_LIMIT as usize + 1]),
        ] {
            let p = dir.join(name);
            std::fs::write(&p, bytes).unwrap();
            assert!(load(&p).is_err(), "{name}");
            let library = Library::new(Some(p), Vec::new(), false);
            assert!(library.load_error && library.entries.is_empty());
        }
        let many: Vec<_> = (1..=LIMIT as u64 + 1).map(Source::Workshop).collect();
        save(&dir.join("many.json"), &many).unwrap();
        assert!(load(&dir.join("many.json")).is_err());
    }
    #[test]
    fn workshop_items_resolve_only_when_subscribed() {
        let dir = fixture("steam");
        let steam = steam(&dir, 42);
        let libraries = vec![dir.join("empty"), steam.clone()];
        assert!(
            workshop_project(&libraries, 42)
                .unwrap()
                .ends_with("42/project.json")
        );
        assert_eq!(workshop_project(&libraries, 43), None);
        let mut library = Library::new(None, libraries, false);
        library
            .add_link("https://steamcommunity.com/sharedfiles/filedetails/?id=42")
            .unwrap();
        library.add_link("43").unwrap();
        assert_eq!(library.titles[0], "Generated scene");
        assert_eq!(library.titles[1], "Workshop 43 · not subscribed");
    }
    #[test]
    fn apply_checks_subscription_and_files_before_one_backend_call() {
        let dir = fixture("apply");
        let steam = steam(&dir, 42);
        let image = dir.join("generated.png");
        std::fs::write(&image, b"generated").unwrap();
        let project = dir.join("scene/project.json");
        std::fs::create_dir_all(project.parent().unwrap()).unwrap();
        std::fs::write(&project, b"{}").unwrap();
        let store = dir.join("wallpapers.json");
        let mut library = Library::new(Some(store.clone()), vec![steam], false);
        let unsubscribed = library.add_link("43").unwrap();
        let subscribed = library
            .add_link("steam://url/CommunityFilePage/42")
            .unwrap();
        let local = library.add_file(&image).unwrap();
        let engine = library.add_file(&project).unwrap();
        assert_eq!(library.add_link("42").unwrap(), subscribed, "no duplicates");
        assert!(library.add_link("example.com/42").is_err());
        assert!(library.add_file(&dir.join("program.exe")).is_err());
        assert!(library.add_file(&dir.join("missing.png")).is_err());
        assert_eq!(load(&store).unwrap(), library.entries);
        let mut fake = Fake::default();
        assert_eq!(
            library.apply(unsubscribed, 0, &mut fake),
            Err(NOT_SUBSCRIBED.into())
        );
        assert!(fake.calls.is_empty());
        library.apply(subscribed, 1, &mut fake).unwrap();
        assert_eq!(fake.calls.len(), 1);
        assert_eq!(fake.calls[0].0, "engine");
        assert!(fake.calls[0].1.ends_with("42/project.json"));
        assert_eq!(fake.calls[0].2, 1);
        library.apply(local, 0, &mut fake).unwrap();
        assert_eq!(fake.calls[1], ("local".into(), image.clone(), 0));
        library.apply(engine, 0, &mut fake).unwrap();
        assert_eq!(fake.calls[2], ("engine".into(), project.clone(), 0));
        std::fs::remove_file(&image).unwrap();
        assert!(library.apply(local, 0, &mut fake).is_err());
        assert_eq!(fake.calls.len(), 3);
        assert!(library.apply(99, 0, &mut fake).is_err());
        // A failed save keeps the list unchanged.
        let mut broken = Library::new(Some(store.join("not-a-directory.json")), Vec::new(), false);
        broken.entries.clear();
        assert!(broken.add_link("7").is_err());
        assert!(broken.entries.is_empty());
    }
}
