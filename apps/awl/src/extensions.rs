//! AWL_149: the extension manager: installed extensions in
//! %LOCALAPPDATA%\Awl-Flow\extensions, the repo's index, install (a
//! worker thread; files only from the repo's extensions folder), enable,
//! disable and delete. The log holds ids and outcomes only.
use awl_core::extensions::{
    self as ext, Active, Entry, ExtView, Hit, INDEX, Item, MANIFEST, Manifest, RAW_BASE, Store, Tab,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

/// Fetch `url` (at most `cap` bytes). The app uses HTTPS; tests a fake.
pub type Fetch = Arc<dyn Fn(&str, usize) -> Result<Vec<u8>, String> + Send + Sync>;

enum Msg {
    Index(Result<Vec<Entry>, String>),
    Installed(String, Result<Manifest, String>),
}

pub struct Manager {
    dir: PathBuf,
    pub store: Store,
    /// The repo's index once read.
    pub index: Option<Vec<Entry>>,
    loading: bool,
    pub tab: Tab,
    pub first: usize,
    /// The id whose Delete asks once more.
    pub confirm: Option<String>,
    /// The id being installed.
    pub busy: Option<String>,
    pub note: Option<String>,
    pub hovered: Option<Hit>,
    pub pressed: Option<Hit>,
    pub wake: u32,
    fetch: Fetch,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    changed: bool,
    saved: bool,
}
pub fn https() -> Fetch {
    Arc::new(|url: &str, cap: usize| awl_platform::http::get(url, "*/*", cap))
}
/// %LOCALAPPDATA%\Awl-Flow\extensions.
pub fn default_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|p| awl_core::product::data_path(Path::new(&p), "extensions"))
}
/// Each `<dir>/<id>/extension.json` that parses and whose id is its folder.
pub fn scan(dir: &Path) -> Vec<Manifest> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if !ext::valid_id(&name) || !e.path().is_dir() {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(e.path().join(MANIFEST)) else {
            continue;
        };
        if let Ok(m) = ext::parse_manifest(&text) {
            if m.id == name {
                out.push(m);
            }
        }
    }
    out
}
/// Download `entry`'s files into `<dir>/<id>` (replacing an older copy).
fn install(dir: &Path, entry: &Entry, fetch: &Fetch) -> Result<Manifest, String> {
    let temp = dir.join(format!(".{}.part", entry.id));
    let _ = std::fs::remove_dir_all(&temp);
    let result = (|| {
        let mut total = 0usize;
        for f in &entry.files {
            ext::check_path(f)?;
            let cap = if f.ends_with(".png") { ext::ICON_BYTES } else { ext::MAX_BYTES - total };
            let bytes = fetch(&format!("{RAW_BASE}{}/{f}", entry.id), cap)
                .map_err(|_| "Couldn't download the extension".to_string())?;
            total += bytes.len();
            if total > ext::MAX_BYTES || bytes.len() > cap {
                return Err("The extension is too large".to_string());
            }
            let path = temp.join(f);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|_| "Couldn't save the extension")?;
            }
            std::fs::write(&path, bytes).map_err(|_| "Couldn't save the extension")?;
        }
        let text = std::fs::read_to_string(temp.join(MANIFEST))
            .map_err(|_| "The extension has no extension.json")?;
        let m = ext::parse_manifest(&text)?;
        if m.id != entry.id {
            return Err("The extension's id doesn't match the list".into());
        }
        let target = dir.join(&entry.id);
        if target.exists() {
            std::fs::remove_dir_all(&target).map_err(|_| "Couldn't replace the old copy")?;
        }
        std::fs::rename(&temp, &target).map_err(|_| "Couldn't save the extension")?;
        Ok(m)
    })();
    let _ = std::fs::remove_dir_all(&temp);
    result
}
impl Manager {
    pub fn new(dir: PathBuf, enabled: &[String], fetch: Fetch) -> Self {
        let (tx, rx) = channel();
        let store = Store::new(scan(&dir), enabled);
        Self {
            dir,
            store,
            index: None,
            loading: false,
            tab: Tab::Installed,
            first: 0,
            confirm: None,
            busy: None,
            note: None,
            hovered: None,
            pressed: None,
            wake: 0,
            fetch,
            tx,
            rx,
            // The first frame applies what settings enabled.
            changed: true,
            saved: false,
        }
    }
    pub fn folder(&self, id: &str) -> PathBuf {
        self.dir.join(id)
    }
    /// The rows of the current tab.
    pub fn items(&self) -> Vec<Item> {
        match self.tab {
            Tab::Installed => self
                .store
                .installed
                .iter()
                .map(|i| Item {
                    id: i.manifest.id.clone(),
                    name: i.manifest.name.clone(),
                    kind: i.manifest.kind,
                    version: i.manifest.version.clone(),
                    description: i.manifest.description.clone(),
                    installed: true,
                    enabled: i.enabled,
                    busy: false,
                })
                .collect(),
            Tab::Browse => self
                .index
                .iter()
                .flatten()
                .map(|e| {
                    let have = self.store.get(&e.id);
                    Item {
                        id: e.id.clone(),
                        name: e.name.clone(),
                        kind: e.kind,
                        version: e.version.clone(),
                        description: e.description.clone(),
                        installed: have.is_some_and(|h| h.manifest.version == e.version),
                        enabled: have.is_some_and(|h| h.enabled),
                        busy: self.busy.as_deref() == Some(e.id.as_str()),
                    }
                })
                .collect(),
        }
    }
    pub fn view(&self, query: &str, bounds: [f32; 4], scale: f32) -> ExtView {
        let items = self.items();
        let shown = ext::filter(&items, query);
        let note = self.note.clone().or_else(|| match self.tab {
            Tab::Installed if items.is_empty() => {
                Some("No extensions yet — open Browse to find some".into())
            }
            Tab::Browse if self.loading => Some("Loading the extensions list…".into()),
            _ if !items.is_empty() && shown.is_empty() => Some("No extension matches".into()),
            _ => None,
        });
        let mut v = ExtView::layout(&shown, self.tab, self.first, self.confirm.as_deref(), note, bounds, scale);
        v.hovered = self.hovered;
        v.pressed = self.pressed;
        v
    }
    /// Entering the view: the list starts at the top, notes are cleared.
    pub fn enter(&mut self) {
        self.first = 0;
        self.confirm = None;
        self.note = None;
        self.hovered = None;
        self.pressed = None;
    }
    pub fn set_tab(&mut self, tab: Tab) {
        self.tab = tab;
        self.first = 0;
        self.confirm = None;
        self.note = None;
        if tab == Tab::Browse {
            self.load_index();
        }
    }
    /// Read the repo's index (once; again after a failure).
    pub fn load_index(&mut self) {
        if self.loading || self.index.is_some() {
            return;
        }
        self.loading = true;
        let (fetch, tx, wake) = (self.fetch.clone(), self.tx.clone(), self.wake);
        std::thread::spawn(move || {
            let result = fetch(&format!("{RAW_BASE}{INDEX}"), 1 << 20)
                .map_err(|_| "Couldn't reach the extensions list".to_string())
                .and_then(|b| ext::parse_index(&String::from_utf8_lossy(&b)));
            let _ = tx.send(Msg::Index(result));
            awl_platform::wake_thread(wake);
        });
    }
    pub fn scroll(&mut self, rows: i32, count: usize) {
        self.first = (self.first as i64 + rows as i64).clamp(0, count.saturating_sub(1) as i64) as usize;
    }
    /// Act on a target of the view for `query`'s rows.
    pub fn act(&mut self, hit: Hit, query: &str, log: &mut impl std::io::Write) {
        let items = self.items();
        let shown = ext::filter(&items, query);
        let cap = shown.len();
        let first = self.first.min(cap);
        let row = |n: usize| shown.get(first + n).map(|i| (*i).clone());
        match hit {
            Hit::Tab(tab) => self.set_tab(tab),
            Hit::Primary(n) => {
                let Some(item) = row(n) else { return };
                self.confirm = None;
                match self.tab {
                    Tab::Installed if item.enabled => {
                        self.store.disable(&item.id);
                        self.changed = true;
                        self.note = Some(format!("Disabled {}", item.name));
                        let _ = writeln!(log, "extension disable id={}", item.id);
                    }
                    Tab::Installed => match self.store.enable(&item.id) {
                        Ok(()) => {
                            self.changed = true;
                            self.note = Some(format!("Enabled {}", item.name));
                            let _ = writeln!(log, "extension enable id={}", item.id);
                        }
                        Err(why) => self.note = Some(why.into()),
                    },
                    Tab::Browse => self.install(&item.id, log),
                }
            }
            Hit::Delete(n) => {
                let Some(item) = row(n) else { return };
                if self.confirm.as_deref() != Some(item.id.as_str()) {
                    self.confirm = Some(item.id);
                    return;
                }
                self.confirm = None;
                self.delete(&item.id, &item.name, log);
            }
        }
    }
    fn install(&mut self, id: &str, log: &mut impl std::io::Write) {
        if self.busy.is_some() {
            self.note = Some("One install at a time".into());
            return;
        }
        let Some(entry) = self.index.iter().flatten().find(|e| e.id == id).cloned() else {
            return;
        };
        let _ = std::fs::create_dir_all(&self.dir);
        self.busy = Some(entry.id.clone());
        self.note = Some(format!("Installing {}…", entry.name));
        let _ = writeln!(log, "extension install id={} files={}", entry.id, entry.files.len());
        let (dir, fetch, tx, wake) = (self.dir.clone(), self.fetch.clone(), self.tx.clone(), self.wake);
        std::thread::spawn(move || {
            let result = install(&dir, &entry, &fetch);
            let _ = tx.send(Msg::Installed(entry.id.clone(), result));
            awl_platform::wake_thread(wake);
        });
    }
    fn delete(&mut self, id: &str, name: &str, log: &mut impl std::io::Write) {
        // Only a folder named by a valid id, directly in the extensions folder.
        if !ext::valid_id(id) {
            return;
        }
        let path = self.dir.join(id);
        let inside = path.parent() == Some(self.dir.as_path());
        let removed = inside && (!path.exists() || std::fs::remove_dir_all(&path).is_ok());
        if removed {
            let was = self.store.get(id).is_some_and(|i| i.enabled);
            self.store.remove(id);
            self.changed |= was;
            self.saved = true;
            self.note = Some(format!("Deleted {name}"));
        } else {
            self.note = Some(format!("Couldn't delete {name}"));
        }
        let _ = writeln!(log, "extension delete id={id} ok={removed}");
    }
    /// Worker results; true when anything changed.
    pub fn poll(&mut self, log: &mut impl std::io::Write) -> bool {
        let mut any = false;
        while let Ok(msg) = self.rx.try_recv() {
            any = true;
            match msg {
                Msg::Index(result) => {
                    self.loading = false;
                    match result {
                        Ok(list) => {
                            let _ = writeln!(log, "extension index count={}", list.len());
                            self.index = Some(list);
                        }
                        Err(e) => {
                            let _ = writeln!(log, "extension index failed");
                            self.note = Some(e);
                        }
                    }
                }
                Msg::Installed(id, result) => {
                    self.busy = None;
                    match result {
                        Ok(m) => {
                            let _ = writeln!(log, "extension installed id={id}");
                            self.note = Some(format!("Installed {} — enable it under Installed", m.name));
                            let was = self.store.get(&id).is_some_and(|i| i.enabled);
                            self.store.insert(m);
                            self.changed |= was;
                        }
                        Err(e) => {
                            let _ = writeln!(log, "extension install failed id={id}");
                            self.note = Some(e);
                        }
                    }
                }
            }
        }
        any
    }
    /// The active set when it changed since the last call (applied by main).
    pub fn take_change(&mut self) -> Option<Active> {
        if !std::mem::take(&mut self.changed) {
            return None;
        }
        self.saved = true;
        Some(self.store.active())
    }
    /// The enabled ids when they should be saved.
    pub fn take_save(&mut self) -> Option<Vec<String>> {
        std::mem::take(&mut self.saved).then(|| self.store.enabled_ids())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    const MIDNIGHT: &str = r##"{"id":"midnight","name":"Midnight","version":"1.0.0","type":"visual",
        "visual":{"colors":{"border":"#0b0f1a"},"thickness":20}}"##;
    const BAHN: &str = r##"{"id":"bahn","name":"Bahnschrift","version":"1.0.0","type":"pack",
        "pack":{"font":"Bahnschrift","icons":{"E721":"icons/search.png"}}}"##;
    fn fake(files: HashMap<String, Vec<u8>>) -> Fetch {
        Arc::new(move |url: &str, cap: usize| {
            assert!(url.starts_with(RAW_BASE), "only the repo's folder: {url}");
            let key = &url[RAW_BASE.len()..];
            match files.get(key) {
                Some(b) if b.len() <= cap => Ok(b.clone()),
                Some(_) => Err("too large".into()),
                None => Err("status 404".into()),
            }
        })
    }
    fn wait(m: &mut Manager, until: impl Fn(&Manager) -> bool) {
        let mut log = Vec::new();
        for _ in 0..500 {
            m.poll(&mut log);
            if until(m) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("timed out");
    }
    /// AWL_149 X4: browse, install, enable, restart, delete; with a fake
    /// fetch and a temp folder (no network).
    #[test]
    fn x4_install_enable_delete() {
        let dir = std::env::temp_dir().join(format!("awl-x4-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let index = r#"{"extensions":[
            {"id":"midnight","name":"Midnight","version":"1.0.0","type":"visual","files":["extension.json"]},
            {"id":"bahn","name":"Bahnschrift","version":"1.0.0","type":"pack","files":["extension.json","icons/search.png"]},
            {"id":"liar","name":"Liar","version":"1.0.0","type":"visual","files":["extension.json"]},
            {"id":"huge","name":"Huge","version":"1.0.0","type":"pack","files":["extension.json","icons/big.png"]}
        ]}"#;
        let mut files: HashMap<String, Vec<u8>> = HashMap::new();
        files.insert("index.json".into(), index.into());
        files.insert("midnight/extension.json".into(), MIDNIGHT.into());
        files.insert("bahn/extension.json".into(), BAHN.into());
        files.insert("bahn/icons/search.png".into(), vec![1, 2, 3]);
        files.insert("liar/extension.json".into(), MIDNIGHT.into());
        files.insert("huge/extension.json".into(), BAHN.replace("bahn", "huge").into());
        files.insert("huge/icons/big.png".into(), vec![0; ext::ICON_BYTES + 1]);
        let mut log = Vec::new();
        let mut m = Manager::new(dir.clone(), &[], fake(files.clone()));
        assert_eq!(m.take_change(), Some(Active::default()));
        assert!(m.items().is_empty());
        m.act(Hit::Tab(Tab::Browse), "", &mut log);
        wait(&mut m, |m| m.index.is_some());
        assert_eq!(m.items().len(), 4);
        // Install two; one at a time.
        m.act(Hit::Primary(1), "", &mut log); // sorted as listed: bahn is row 1
        wait(&mut m, |m| m.busy.is_none());
        assert!(dir.join("bahn/icons/search.png").exists());
        m.act(Hit::Primary(0), "", &mut log);
        wait(&mut m, |m| m.busy.is_none());
        assert!(m.items()[0].installed);
        // A wrong id and a too-large picture are refused, nothing left behind.
        m.act(Hit::Primary(2), "", &mut log);
        wait(&mut m, |m| m.busy.is_none());
        assert_eq!(m.note.as_deref(), Some("The extension's id doesn't match the list"));
        m.act(Hit::Primary(3), "", &mut log);
        wait(&mut m, |m| m.busy.is_none());
        assert!(!dir.join("huge").exists() && !dir.join("liar").exists());
        assert!(!dir.join(".huge.part").exists());
        // Enable both under Installed.
        m.act(Hit::Tab(Tab::Installed), "", &mut log);
        let names: Vec<String> = m.items().iter().map(|i| i.name.clone()).collect();
        assert_eq!(names, ["Bahnschrift", "Midnight"]);
        m.act(Hit::Primary(0), "", &mut log);
        m.act(Hit::Primary(1), "", &mut log);
        let active = m.take_change().unwrap();
        assert_eq!(active.visual.unwrap().1.thickness, Some(20.));
        assert_eq!(active.pack.unwrap().1.font.as_deref(), Some("Bahnschrift"));
        let saved = m.take_save().unwrap();
        assert_eq!(saved, ["bahn", "midnight"]);
        // Restart: the folder and the saved list give the same state.
        let mut again = Manager::new(dir.clone(), &saved, fake(files));
        assert_eq!(again.store.enabled_ids(), ["bahn", "midnight"]);
        // Delete asks once more, then removes only that folder.
        again.act(Hit::Delete(1), "", &mut log);
        assert_eq!(again.confirm.as_deref(), Some("midnight"));
        assert!(dir.join("midnight").exists());
        again.act(Hit::Delete(1), "", &mut log);
        assert!(!dir.join("midnight").exists() && dir.join("bahn").exists());
        let active = again.take_change().unwrap();
        assert!(active.visual.is_none() && active.pack.is_some());
        assert_eq!(again.take_save().unwrap(), ["bahn"]);
        // The filter applies to the rows acted on.
        again.act(Hit::Primary(0), "zzz", &mut log);
        assert_eq!(again.store.enabled_ids(), ["bahn"], "no row 0 under a filter that matches nothing");
        let text = String::from_utf8(log).unwrap();
        assert!(!text.contains("Bahnschrift\"") && text.contains("extension delete id=midnight ok=true"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod repo_tests {
    /// AWL_149 X2: the repo's `extensions/` folder: the index parses, every
    /// listed file exists, and each manifest is valid with its folder's id.
    #[test]
    fn x2_repo_folder_is_valid() {
        use awl_core::extensions as ext;
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions");
        let src = std::fs::read_to_string(root.join(ext::INDEX)).unwrap();
        let raw: serde_json::Value = serde_json::from_str(&src).unwrap();
        let list = ext::parse_index(&src).unwrap();
        assert_eq!(list.len(), raw["extensions"].as_array().unwrap().len(), "no entry was skipped");
        for e in &list {
            for f in &e.files {
                assert!(root.join(&e.id).join(f).is_file(), "{}/{f} is missing", e.id);
            }
            let m = ext::parse_manifest(&std::fs::read_to_string(root.join(&e.id).join(ext::MANIFEST)).unwrap()).unwrap();
            assert_eq!((&m.id, &m.version, m.kind), (&e.id, &e.version, e.kind));
        }
    }
}
