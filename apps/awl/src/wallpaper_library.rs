//! Wallpaper picker library (WALLPAPER_PICKER.md): the saved list, Workshop
//! lookup, thumbnails decoded off the UI thread, and applying a wallpaper
//! through a backend. Only paths and Workshop ids are stored; nothing is
//! logged about them.
use awl_core::wallpaper_picker::parse_workshop;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, mpsc},
};

use awl_core::wallpaper_picker::{NAME_LIMIT, THUMB_H, THUMB_W};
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
    /// AWL_131.md: the picker opened; save the current wallpaper's frame
    /// ahead of a switch. Nothing by default.
    fn prepare(&mut self, _monitor: usize) {}
    /// AWL_151: switches between these run one after another in a single
    /// job (a schedule changes every monitor). Nothing by default.
    fn begin_batch(&mut self) {}
    fn end_batch(&mut self) {}
}

/// The saved list: wallpapers, their custom names, and the last one applied.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct List {
    pub entries: Vec<Source>,
    pub names: Vec<Option<String>>,
    pub current: Option<usize>,
}

pub struct Library {
    pub entries: Vec<Source>,
    /// Custom names, one per entry (None shows the default title).
    pub names: Vec<Option<String>>,
    /// The wallpaper applied last (any monitor).
    pub current: Option<usize>,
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
    std::env::var_os("LOCALAPPDATA")
        .map(|p| awl_core::product::data_path(std::path::Path::new(&p), "wallpapers.json"))
}

#[cfg(test)]
pub fn load(path: &Path) -> std::io::Result<Vec<Source>> {
    load_list(path).map(|l| l.entries)
}

/// A custom name, trimmed and cut to the limit; empty means none.
pub fn clean_name(name: &str) -> Option<String> {
    let name: String = name.trim().chars().take(NAME_LIMIT).collect();
    let name = name.trim_end().to_owned();
    (!name.is_empty()).then_some(name)
}

pub fn load_list(path: &Path) -> std::io::Result<List> {
    use std::io::Read;
    let file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(List::default()),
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
    let mut out = List::default();
    let current_row = json
        .get("current")
        .and_then(|v| v.as_u64())
        .map(|v| v as usize);
    for (row_index, row) in rows.iter().enumerate() {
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
        let index = match out.entries.iter().position(|s| *s == source) {
            Some(i) => i,
            None => {
                out.entries.push(source);
                out.names.push(
                    row.get("name")
                        .and_then(|v| v.as_str())
                        .and_then(clean_name),
                );
                out.entries.len() - 1
            }
        };
        if current_row == Some(row_index) {
            out.current = Some(index);
        }
    }
    Ok(out)
}

#[cfg(test)]
pub fn save(path: &Path, entries: &[Source]) -> std::io::Result<()> {
    save_list(
        path,
        &List {
            entries: entries.to_vec(),
            names: vec![None; entries.len()],
            current: None,
        },
    )
}

pub fn save_list(path: &Path, list: &List) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let rows: Vec<_> = list
        .entries
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let mut row = match s {
                Source::Local(p) => serde_json::json!({ "local": p.to_string_lossy() }),
                Source::Engine(p) => serde_json::json!({ "engine": p.to_string_lossy() }),
                Source::Workshop(id) => serde_json::json!({ "workshop": id.to_string() }),
            };
            if let Some(name) = list.names.get(i).cloned().flatten() {
                row["name"] = name.into();
            }
            row
        })
        .collect();
    let mut json = serde_json::json!({ "wallpapers": rows });
    if let Some(current) = list.current.filter(|c| *c < list.entries.len()) {
        json["current"] = current.into();
    }
    let bytes = serde_json::to_vec_pretty(&json).map_err(std::io::Error::other)?;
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
        let loaded = path
            .as_deref()
            .map(load_list)
            .unwrap_or_else(|| Ok(List::default()));
        let load_error = loaded.is_err();
        let list = loaded.unwrap_or_default();
        let mut library = Self {
            load_error,
            entries: list.entries,
            names: list.names,
            current: list.current,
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
    fn titles(&self) -> Vec<String> {
        self.entries
            .iter()
            .enumerate()
            .map(|(i, s)| {
                self.names
                    .get(i)
                    .cloned()
                    .flatten()
                    .unwrap_or_else(|| self.title(s))
            })
            .collect()
    }
    fn list(&self) -> List {
        List {
            entries: self.entries.clone(),
            names: self.names.clone(),
            current: self.current,
        }
    }
    fn store(&self) -> bool {
        self.path
            .as_deref()
            .is_none_or(|path| save_list(path, &self.list()).is_ok())
    }
    /// Give entry `index` a custom name; an empty name restores the default.
    /// A failed save keeps the old name.
    pub fn rename(&mut self, index: usize, name: &str) -> Result<(), String> {
        if index >= self.entries.len() {
            return Err("No such wallpaper".into());
        }
        if self.load_error {
            return Err("The wallpaper list couldn't be loaded".into());
        }
        let old = std::mem::replace(&mut self.names[index], clean_name(name));
        if !self.store() {
            self.names[index] = old;
            return Err("Couldn't save the wallpaper list".into());
        }
        self.titles = Arc::new(self.titles());
        Ok(())
    }
    /// Remove entry `index` from the list only; files on disk are never
    /// touched (WALLPAPER_DELETE.md). A failed save restores the list.
    pub fn remove(&mut self, index: usize) -> Result<(), String> {
        if index >= self.entries.len() {
            return Err("No such wallpaper".into());
        }
        if self.load_error {
            return Err("The wallpaper list couldn't be loaded".into());
        }
        let source = self.entries.remove(index);
        let name = self.names.remove(index);
        let current = self.current;
        self.current = match current {
            Some(c) if c == index => None,
            Some(c) if c > index => Some(c - 1),
            c => c,
        };
        if !self.store() {
            self.entries.insert(index, source);
            self.names.insert(index, name);
            self.current = current;
            return Err("Couldn't save the wallpaper list".into());
        }
        self.titles = Arc::new(self.titles());
        self.publish_thumbs();
        Ok(())
    }
    /// The name shown for entry `index` (custom or default).
    pub fn display_name(&self, index: usize) -> String {
        self.titles.get(index).cloned().unwrap_or_default()
    }
    /// Remember the last applied wallpaper (best effort; not an error).
    pub fn set_current(&mut self, index: usize) {
        if self.current != Some(index) && index < self.entries.len() {
            self.current = Some(index);
            if !self.load_error {
                let _ = self.store();
            }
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
        self.names.resize(self.entries.len(), None);
        self.titles = Arc::new(self.titles());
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
        self.names.push(None);
        if !self.store() {
            self.entries.pop();
            self.names.pop();
            return Err("Couldn't save the wallpaper list".into());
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
        self.apply_source(&source, monitor, backend)
    }
    /// AWL_151: apply `source` on `monitor`, in the library or not.
    pub fn apply_source(
        &mut self,
        source: &Source,
        monitor: usize,
        backend: &mut dyn Backend,
    ) -> Result<(), String> {
        // A Workshop item may have finished downloading since the list was built.
        self.titles = Arc::new(self.titles());
        match source {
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
                let project = self.project(source).ok_or(NOT_SUBSCRIBED)?;
                if !self.decoded.contains_key(source) {
                    self.refresh();
                }
                backend.engine(&project, monitor)
            }
        }
    }
}

/// One job at a time on a worker thread. A job submitted while another runs
/// replaces any job still waiting (latest wins), so fast cycling never stacks
/// switches. The worker sleeps on a condition variable when idle.
pub struct Queue<J> {
    /// The waiting job, and whether the queue was dropped.
    slot: Arc<(Mutex<(Option<J>, bool)>, Condvar)>,
}
impl<J: Send + 'static> Queue<J> {
    pub fn new(mut run: impl FnMut(J) + Send + 'static) -> Self {
        let slot = Arc::new((Mutex::new((None::<J>, false)), Condvar::new()));
        let worker = slot.clone();
        std::thread::spawn(move || {
            loop {
                let job = {
                    let (lock, ready) = &*worker;
                    let mut waiting = lock.lock().unwrap_or_else(|e| e.into_inner());
                    loop {
                        if let Some(job) = waiting.0.take() {
                            break job;
                        }
                        if waiting.1 {
                            return;
                        }
                        waiting = ready.wait(waiting).unwrap_or_else(|e| e.into_inner());
                    }
                };
                run(job);
            }
        });
        Self { slot }
    }
    pub fn submit(&self, job: J) {
        let (lock, ready) = &*self.slot;
        lock.lock().unwrap_or_else(|e| e.into_inner()).0 = Some(job);
        ready.notify_one();
    }
    #[cfg(test)]
    pub fn waiting(&self) -> Option<J>
    where
        J: Clone,
    {
        self.slot
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .0
            .clone()
    }
}
impl<J> Drop for Queue<J> {
    fn drop(&mut self) {
        let (lock, ready) = &*self.slot;
        lock.lock().unwrap_or_else(|e| e.into_inner()).1 = true;
        ready.notify_all();
    }
}

enum Job {
    /// AWL_151: several jobs in order (a schedule's switch on each monitor).
    Many(Vec<Job>),
    /// `--prepare-wallpaper`: save the current Engine frame (AWL_131.md);
    /// waits for it, so a later switch in the queue finds the frame.
    Prepare(usize),
    /// Through the `--switch-wallpaper` helper; waits for it to finish.
    Switch(PathBuf, usize),
    /// Through the helper with `--local` (dim overlay and shape reveal);
    /// if it fails, close Engine's wallpaper (if any) and set the Windows
    /// wallpaper directly.
    Local {
        image: PathBuf,
        monitor: usize,
        bounds: awl_core::Rect,
        engine: Option<(PathBuf, usize)>,
    },
}
fn run_job(job: Job) {
    use std::os::windows::process::CommandExt;
    match job {
        Job::Many(jobs) => {
            for j in jobs {
                run_job(j);
            }
        }
        Job::Prepare(monitor) => {
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe)
                    .arg("--prepare-wallpaper")
                    .arg("--monitor")
                    .arg(monitor.to_string())
                    .creation_flags(0x08000000)
                    .status();
            }
        }
        Job::Switch(project, monitor) => {
            if let Ok(mut child) = super::wallpaper_switch::request(&project, monitor, false) {
                let _ = child.wait();
            }
        }
        Job::Local {
            image,
            monitor,
            bounds,
            engine,
        } => {
            // Keep the keyboard with search while Engine closes its
            // wallpaper and the shell sets the new one.
            awl_platform::app_search::lock_foreground(true);
            let revealed = super::wallpaper_switch::request(&image, monitor, true)
                .and_then(|mut child| child.wait())
                .is_ok_and(|status| status.success());
            if revealed {
                awl_platform::app_search::lock_foreground(false);
                return;
            }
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
            awl_platform::app_search::lock_foreground(false);
        }
    }
}

/// The desktop backend. Engine items go through the existing owner-verified
/// `--switch-wallpaper` helper when Wallpaper Engine is running (with the
/// shape reveal), else start Engine on that project. Local images close
/// Engine's wallpaper on that monitor, then set the Windows wallpaper.
/// Switches and local sets run one at a time through a latest-wins queue.
#[derive(Default)]
pub struct Desktop {
    queue: Option<Queue<Job>>,
    /// AWL_151: jobs gathered for one batch.
    batch: Option<Vec<Job>>,
}
impl Desktop {
    fn submit(&mut self, job: Job) {
        if let Some(b) = &mut self.batch {
            b.push(job);
            return;
        }
        self.queue
            .get_or_insert_with(|| Queue::new(run_job))
            .submit(job);
    }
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
    fn begin_batch(&mut self) {
        self.batch = Some(Vec::new());
    }
    fn end_batch(&mut self) {
        if let Some(jobs) = self.batch.take().filter(|j| !j.is_empty()) {
            self.submit(Job::Many(jobs));
        }
    }
    fn prepare(&mut self, monitor: usize) {
        if super::wallpaper_theme::engine_running() {
            self.submit(Job::Prepare(monitor));
        }
    }
    fn engine(&mut self, project: &Path, monitor: usize) -> Result<(), String> {
        use std::os::windows::process::CommandExt;
        if super::wallpaper_theme::engine_running() {
            self.submit(Job::Switch(project.to_owned(), monitor));
            Ok(())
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
        let bounds = awl_platform::monitors()
            .ok()
            .and_then(|m| m.get(monitor).map(|m| m.bounds))
            .ok_or("Monitor unavailable")?;
        let engine = super::wallpaper_theme::engine_running()
            .then(|| Self::engine_monitor(monitor))
            .flatten();
        // Off the UI thread: Engine's command and the shell call can block.
        self.submit(Job::Local {
            image: image.to_owned(),
            monitor,
            bounds,
            engine,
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
    fn names_and_current_round_trip_and_old_lists_still_load() {
        let dir = fixture("names");
        let path = dir.join("wallpapers.json");
        let list = List {
            entries: vec![
                Source::Local(dir.join("generated.png")),
                Source::Workshop(42),
                Source::Workshop(43),
            ],
            names: vec![Some("Morning".into()), None, Some("Night sky".into())],
            current: Some(1),
        };
        save_list(&path, &list).unwrap();
        assert_eq!(load_list(&path).unwrap(), list);
        // An old list (no names, no current) loads with neither.
        std::fs::write(
            &path,
            br#"{"wallpapers":[{"workshop":"42"},{"local":"C:/x.png"}]}"#,
        )
        .unwrap();
        let old = load_list(&path).unwrap();
        assert_eq!(old.entries.len(), 2);
        assert_eq!(old.names, vec![None, None]);
        assert_eq!(old.current, None);
        // A duplicate row is dropped with its name; current follows it.
        std::fs::write(
            &path,
            br#"{"wallpapers":[{"workshop":"42","name":"A"},{"workshop":"42","name":"B"},{"workshop":"7"}],"current":1}"#,
        )
        .unwrap();
        let dup = load_list(&path).unwrap();
        assert_eq!(dup.entries, vec![Source::Workshop(42), Source::Workshop(7)]);
        assert_eq!(dup.names, vec![Some("A".into()), None]);
        assert_eq!(dup.current, Some(0));
    }
    #[test]
    fn rename_saves_clears_cuts_and_keeps_the_old_name_on_failure() {
        let dir = fixture("rename");
        let steam = steam(&dir, 42);
        let store = dir.join("wallpapers.json");
        let mut library = Library::new(Some(store.clone()), vec![steam], false);
        library.add_link("42").unwrap();
        library.add_link("43").unwrap();
        assert_eq!(library.titles[0], "Generated scene");
        library.rename(0, "  Sunset  ").unwrap();
        assert_eq!(library.titles[0], "Sunset");
        assert_eq!(library.display_name(0), "Sunset");
        let saved = load_list(&store).unwrap();
        assert_eq!(saved.names, vec![Some("Sunset".into()), None]);
        library.set_current(1);
        assert_eq!(load_list(&store).unwrap().current, Some(1));
        // Reopening keeps the name and the current wallpaper.
        let again = Library::new(Some(store.clone()), library.libraries.clone(), false);
        assert_eq!(again.titles[0], "Sunset");
        assert_eq!(again.current, Some(1));
        // Empty restores the default; long names are cut to the limit.
        library.rename(0, "   ").unwrap();
        assert_eq!(library.titles[0], "Generated scene");
        assert_eq!(load_list(&store).unwrap().names[0], None);
        library.rename(1, &"n".repeat(NAME_LIMIT + 20)).unwrap();
        assert_eq!(library.titles[1].chars().count(), NAME_LIMIT);
        assert!(library.rename(5, "x").is_err());
        // A failed save keeps the old name.
        library.path = Some(store.join("not-a-directory.json"));
        assert!(library.rename(1, "Other").is_err());
        assert_eq!(library.titles[1], "n".repeat(NAME_LIMIT));
        assert_eq!(library.names[1], Some("n".repeat(NAME_LIMIT)));
    }
    /// WALLPAPER_DELETE.md gate W1.
    #[test]
    fn remove_deletes_the_entry_shifts_current_and_never_touches_files() {
        let dir = fixture("remove");
        let image = dir.join("generated.png");
        std::fs::write(&image, b"generated").unwrap();
        let store = dir.join("wallpapers.json");
        save_list(
            &store,
            &List {
                entries: vec![
                    Source::Workshop(1),
                    Source::Local(image.clone()),
                    Source::Workshop(3),
                    Source::Workshop(4),
                ],
                names: vec![
                    Some("One".into()),
                    Some("Two".into()),
                    None,
                    Some("Four".into()),
                ],
                current: Some(2),
            },
        )
        .unwrap();
        let mut library = Library::new(Some(store.clone()), Vec::new(), false);
        library.remove(1).unwrap();
        assert!(image.exists(), "files on disk are untouched");
        let saved = load_list(&store).unwrap();
        assert_eq!(
            saved.entries,
            vec![
                Source::Workshop(1),
                Source::Workshop(3),
                Source::Workshop(4)
            ]
        );
        assert_eq!(
            saved.names,
            vec![Some("One".into()), None, Some("Four".into())]
        );
        assert_eq!(saved.current, Some(1), "current shifts down");
        assert_eq!(library.titles.len(), 3);
        assert_eq!(library.titles[2], "Four");
        // Removing the current one clears it.
        library.remove(1).unwrap();
        assert_eq!(load_list(&store).unwrap().current, None);
        assert!(library.remove(9).is_err());
        // A failed save restores the list.
        library.path = Some(store.join("not-a-directory.json"));
        assert!(library.remove(0).is_err());
        assert_eq!(library.count(), 2);
        assert_eq!(library.titles[0], "One");
        // A list that failed to load refuses.
        library.load_error = true;
        library.path = Some(store.clone());
        assert!(library.remove(0).is_err());
        assert_eq!(library.count(), 2);
    }
    #[test]
    fn queue_runs_one_job_at_a_time_and_the_latest_waiting_job_wins() {
        let (started_tx, started) = mpsc::channel();
        let (go, go_rx) = mpsc::channel::<()>();
        let go_rx = Mutex::new(go_rx);
        let ran = Arc::new(Mutex::new(Vec::new()));
        let log = ran.clone();
        let queue = Queue::new(move |job: u32| {
            started_tx.send(job).unwrap();
            go_rx.lock().unwrap().recv().unwrap();
            log.lock().unwrap().push(job);
        });
        let wait = std::time::Duration::from_secs(10);
        queue.submit(1);
        assert_eq!(started.recv_timeout(wait), Ok(1));
        for job in [2, 3, 4] {
            queue.submit(job);
        }
        assert_eq!(queue.waiting(), Some(4), "only the last one waits");
        go.send(()).unwrap();
        assert_eq!(started.recv_timeout(wait), Ok(4));
        assert_eq!(queue.waiting(), None);
        assert_eq!(*ran.lock().unwrap(), vec![1], "one at a time");
        go.send(()).unwrap();
        queue.submit(5);
        assert_eq!(started.recv_timeout(wait), Ok(5));
        go.send(()).unwrap();
        drop(queue);
        let deadline = std::time::Instant::now() + wait;
        while ran.lock().unwrap().len() < 3 && std::time::Instant::now() < deadline {
            std::thread::yield_now();
        }
        assert_eq!(*ran.lock().unwrap(), vec![1, 4, 5], "in order");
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
