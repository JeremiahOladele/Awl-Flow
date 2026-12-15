//! AWL_149: the extension manager: installed extensions in
//! %LOCALAPPDATA%\Awl-Flow\extensions, the repo's index, install (a
//! worker thread; files only from the repo's extensions folder), enable,
//! disable and delete. The log holds ids and outcomes only.
use awl_core::extensions::{
    self as ext, Active, Config, Details, Entry, ExtView, Hit, INDEX, Item, MANIFEST, Manifest, Page, PanelHit,
    RAW_BASE, SettingRow, Skin, Sprite, Store, Tab,
};
use awl_core::core_extension::Permission;
use awl_core::schedule::Wallpaper;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

/// Fetch `url` (at most `cap` bytes). The app uses HTTPS; tests a fake.
pub type Fetch = Arc<dyn Fn(&str, usize) -> Result<Vec<u8>, String> + Send + Sync>;

enum Msg {
    Index(Result<Vec<Entry>, String>),
    /// AWL_150: a Browse icon, fetched after the list.
    Icon(String, Sprite),
    Installed(String, Result<Manifest, String>),
    /// AWL_153: a Browse entry's extension.json, then each example picture
    /// (None when it couldn't be shown), for Search's or the panel's
    /// details.
    Details(Shown, String, Result<Manifest, String>),
    Shot(Shown, String, usize, Option<Sprite>),
}
/// AWL_153: where details show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    Search,
    Panel,
}
/// AWL_153: example pictures are decoded to fit this (pixels).
pub const SHOT_PX: u32 = 480;
fn shot(bytes: &[u8], cap: usize) -> Option<Sprite> {
    if bytes.len() > cap {
        return None;
    }
    let (pixels, w, h) = awl_platform::media::picture(bytes, SHOT_PX)?;
    Some(Sprite { pixels: Arc::new(pixels), w, h })
}
/// AWL_150: icons and game pictures are decoded to fit this (pixels).
pub const ICON_PX: u32 = 64;
pub const SPRITE_PX: u32 = 128;
/// AWL_151: schedule thumbnails are decoded to fit this, from files up to
/// this size (wallpaper pictures may be large).
pub const THUMB_PX: u32 = 96;
pub const PICTURE_BYTES: usize = 8 * 1024 * 1024;
/// AWL_152: granted permissions, by extension id.
pub type Grants = BTreeMap<String, Vec<Permission>>;
/// AWL_151: a wallpaper from the owner's library, offered in the
/// schedule editor: its name, where it is, and its thumbnail.
pub type LibraryChoice = (String, Wallpaper, Option<Sprite>);
/// A PNG decoded to fit `max` square; None when unreadable or too large.
pub fn decode(bytes: &[u8], max: u32) -> Option<Sprite> {
    if bytes.len() > ext::ICON_BYTES {
        return None;
    }
    let (pixels, w, h) = awl_platform::media::picture(bytes, max)?;
    Some(Sprite { pixels: std::sync::Arc::new(pixels), w, h })
}
fn read_icon(dir: &Path, m: &Manifest) -> Option<Sprite> {
    decode(&std::fs::read(dir.join(&m.id).join(m.icon.as_ref()?)).ok()?, ICON_PX)
}
/// AWL_150: a game extension's look, its pictures read from `folder`.
pub fn skin(folder: &Path, g: &ext::Game) -> Skin {
    let sprite = |f: &Option<String>| {
        f.as_ref().and_then(|f| decode(&std::fs::read(folder.join(f)).ok()?, SPRITE_PX))
    };
    Skin {
        title: g.title.clone(),
        player: g.player,
        item: g.item,
        hazard: g.hazard,
        sprites: [sprite(&g.sprites[0]), sprite(&g.sprites[1]), sprite(&g.sprites[2])],
        // AWL_155: a custom game's pictures, by its image index.
        images: std::sync::Arc::new(
            g.custom.as_ref().map_or_else(Vec::new, |p| p.images.iter().map(|(_, f)| sprite(&Some(f.clone()))).collect()),
        ),
    }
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
    /// AWL_150: icons of installed extensions and of Browse's list, the
    /// panel's settings page, its note, and a count of changes the panel
    /// shows.
    icons: HashMap<String, Sprite>,
    browse_icons: HashMap<String, Sprite>,
    pub page: Option<String>,
    pub panel_note: Option<String>,
    pub revision: u64,
    /// AWL_152: what each core extension was allowed.
    pub grants: Grants,
    /// AWL_151: schedule thumbnails, by file path.
    thumbs: HashMap<PathBuf, Option<Sprite>>,
    /// AWL_153: the details open in Search and in the top panel.
    pub details: Option<Details>,
    pub panel_details: Option<Details>,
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
            // PNGs (icons, sprites) up to 512 KB; AWL_151: JPGs (wallpapers)
            // up to 8 MB.
            let lower = f.to_ascii_lowercase();
            let cap = if lower.ends_with(".png") {
                ext::ICON_BYTES
            } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
                PICTURE_BYTES.min(ext::MAX_BYTES - total)
            } else {
                ext::MAX_BYTES - total
            };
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
    pub fn new(dir: PathBuf, enabled: &[String], config: Config, fetch: Fetch) -> Self {
        let (tx, rx) = channel();
        let store = Store::with_config(scan(&dir), enabled, config);
        let icons = store
            .installed
            .iter()
            .filter_map(|i| Some((i.manifest.id.clone(), read_icon(&dir, &i.manifest)?)))
            .collect();
        Self {
            icons,
            browse_icons: HashMap::new(),
            page: None,
            panel_note: None,
            revision: 1,
            grants: Grants::new(),
            thumbs: HashMap::new(),
            details: None,
            panel_details: None,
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
    /// AWL_152: the saved grants; an enabled extension that now asks for
    /// more than it was given is turned off until the owner allows it.
    pub fn set_grants(&mut self, grants: Grants) {
        self.grants = grants;
        let waiting: Vec<String> = self
            .store
            .installed
            .iter()
            .filter(|i| i.enabled && !self.asks(&i.manifest).is_empty())
            .map(|i| i.manifest.id.clone())
            .collect();
        for id in waiting {
            self.store.disable(&id);
            self.changed = true;
            self.saved = true;
        }
    }
    /// AWL_152: permissions `m` wants that it hasn't been given.
    pub fn asks(&self, m: &Manifest) -> Vec<Permission> {
        let given = self.grants.get(&m.id);
        m.core
            .iter()
            .flat_map(|c| c.permissions.iter().copied())
            .filter(|p| !given.is_some_and(|g| g.contains(p)))
            .collect()
    }
    /// AWL_152: what `id` may use (granted and still asked for).
    pub fn granted(&self, id: &str) -> Vec<Permission> {
        let Some(i) = self.store.get(id) else { return Vec::new() };
        let given = self.grants.get(id);
        i.manifest
            .core
            .iter()
            .flat_map(|c| c.permissions.iter().copied())
            .filter(|p| given.is_some_and(|g| g.contains(p)))
            .collect()
    }
    /// AWL_152: grant what `id` asks for, then enable it.
    fn allow(&mut self, id: &str, log: &mut impl std::io::Write) -> Result<(), String> {
        let m = self.store.get(id).ok_or("Not installed")?.manifest.clone();
        let mut given = self.grants.get(id).cloned().unwrap_or_default();
        given.extend(self.asks(&m));
        given.sort();
        given.dedup();
        let _ = writeln!(log, "extension allow id={id} permissions={}", given.len());
        self.grants.insert(id.to_owned(), given);
        self.store.enable(id)?;
        self.changed = true;
        self.saved = true;
        Ok(())
    }
    /// Enable `id`, unless it must ask for permissions first.
    fn try_enable(&mut self, id: &str) -> Result<(), String> {
        let m = &self.store.get(id).ok_or("Not installed")?.manifest;
        if !self.asks(m).is_empty() {
            return Err(awl_core::core_extension::ask_text(&self.asks(m)));
        }
        self.store.enable(id).map_err(str::to_owned)
    }
    /// AWL_151: a schedule picture's thumbnail (read once).
    fn thumb(&mut self, path: PathBuf) -> Option<Sprite> {
        self.thumbs
            .entry(path)
            .or_insert_with_key(|p| {
                let bytes = std::fs::read(p).ok()?;
                if bytes.len() > PICTURE_BYTES {
                    return None;
                }
                let (pixels, w, h) = awl_platform::media::picture(&bytes, THUMB_PX)?;
                Some(Sprite { pixels: Arc::new(pixels), w, h })
            })
            .clone()
    }
    // ------------------------------------------------ AWL_157: the Terminal
    /// What the terminal's `?` and Tab need.
    pub fn term_context(&self) -> awl_core::terminal::Context {
        use awl_core::terminal::{ExtInfo, SettingInfo};
        let installed = self
            .store
            .installed
            .iter()
            .map(|i| {
                let id = &i.manifest.id;
                ExtInfo {
                    id: id.clone(),
                    name: i.manifest.name.clone(),
                    enabled: i.enabled,
                    settings: i
                        .manifest
                        .settings
                        .iter()
                        .map(|s| {
                            let now = self.store.value(id, &s.key).unwrap_or_else(|| s.default.clone());
                            let mut info = SettingInfo { key: s.key.clone(), label: s.label.clone(), ..Default::default() };
                            match &s.kind {
                                ext::SettingKind::Choice(options) => {
                                    info.choices = options.iter().map(|(l, _)| l.clone()).collect();
                                    info.value = options
                                        .iter()
                                        .find(|(_, v)| *v == now)
                                        .map(|(l, _)| l.clone())
                                        .unwrap_or_else(|| now.to_string());
                                }
                                ext::SettingKind::Number { min, max, .. } => {
                                    info.range = Some((*min, *max));
                                    info.value = now.to_string();
                                }
                                ext::SettingKind::Toggle { .. } => {
                                    info.toggle = true;
                                    info.value = if now.as_bool() == Some(true) { "on" } else { "off" }.into();
                                }
                            }
                            info
                        })
                        .collect(),
                }
            })
            .collect();
        let available = self
            .index
            .as_ref()
            .map(|list| list.iter().map(|e| (e.id.clone(), e.name.clone())).collect());
        awl_core::terminal::Context { installed, available }
    }
    /// The online list is read (or failed: its note says why).
    pub fn index_state(&self) -> Option<Result<(), String>> {
        if self.index.is_some() {
            Some(Ok(()))
        } else if self.loading {
            None
        } else {
            Some(Err(self.note.clone().unwrap_or_else(|| "Couldn't reach the extensions list".into())))
        }
    }
    /// Start an install from the online list (it must be read).
    pub fn term_install(&mut self, id: &str, log: &mut impl std::io::Write) -> Result<String, String> {
        let entry = self.index.iter().flatten().find(|e| e.id == id).cloned().ok_or(format!("No extension {id} (awl extension available lists them)"))?;
        if self.busy.is_some() {
            return Err("One install at a time".into());
        }
        self.note = None;
        self.install(&entry.id, log);
        Ok(format!("Installing {} {}…", entry.name, entry.version))
    }
    pub fn installing(&self) -> bool {
        self.busy.is_some()
    }
    /// The last note (install results), once.
    pub fn take_note(&mut self) -> Option<String> {
        self.note.take()
    }
    pub fn term_remove(&mut self, id: &str, log: &mut impl std::io::Write) -> Result<String, String> {
        let name = self.store.get(id).ok_or(format!("{id} isn't installed"))?.manifest.name.clone();
        self.delete(id, &name, log);
        let note = self.note.take().unwrap_or_default();
        if self.store.get(id).is_some() { Err(note) } else { Ok(note) }
    }
    pub fn term_enable(&mut self, id: &str, on: bool, allow: bool, log: &mut impl std::io::Write) -> Result<String, String> {
        let i = self.store.get(id).ok_or(format!("{id} isn't installed"))?;
        let name = i.manifest.name.clone();
        self.revision += 1;
        if !on {
            if !i.enabled {
                return Ok(format!("{name} is already off"));
            }
            self.store.disable(id);
            self.changed = true;
            let _ = writeln!(log, "extension disable id={id} from=terminal");
            return Ok(format!("Disabled {name}"));
        }
        if i.enabled {
            return Ok(format!("{name} is already on"));
        }
        if allow {
            self.allow(id, log)?;
            return Ok(format!("Allowed and enabled {name}"));
        }
        match self.try_enable(id) {
            Ok(()) => {
                self.changed = true;
                let _ = writeln!(log, "extension enable id={id} from=terminal");
                Ok(format!("Enabled {name}"))
            }
            Err(why) => Err(format!("{name} {why} To allow it: awl extension enable {id} allow")),
        }
    }
    pub fn term_reset(&mut self, id: &str, log: &mut impl std::io::Write) -> Result<String, String> {
        let name = self.store.get(id).ok_or(format!("{id} isn't installed"))?.manifest.name.clone();
        self.panel_act(PanelHit::Reset(id.into()), log);
        Ok(format!("{name}'s settings are back to their defaults"))
    }
    /// Set a setting from a typed word: a choice's label (or value), a
    /// number, or on/off.
    pub fn term_set(&mut self, id: &str, key: &str, word: &str, log: &mut impl std::io::Write) -> Result<String, String> {
        let m = &self.store.get(id).ok_or(format!("{id} isn't installed"))?.manifest;
        let s = m
            .settings
            .iter()
            .find(|s| s.key.eq_ignore_ascii_case(key))
            .ok_or(format!("{} has no setting {key} (awl extension config {id} ? lists them)", m.name))?
            .clone();
        let w = word.trim();
        let value = match &s.kind {
            ext::SettingKind::Choice(options) => options
                .iter()
                .find(|(l, v)| l.eq_ignore_ascii_case(w) || v.as_str().is_some_and(|v| v.eq_ignore_ascii_case(w)) || v.to_string() == w)
                .map(|(_, v)| v.clone())
                .ok_or(format!(
                    "{} is one of: {}",
                    s.label,
                    options.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>().join(", ")
                ))?,
            ext::SettingKind::Number { min, max, .. } => {
                let n: f64 = w.parse().map_err(|_| format!("{} takes a number {min}–{max}", s.label))?;
                serde_json::json!(n)
            }
            ext::SettingKind::Toggle { .. } => match w.to_ascii_lowercase().as_str() {
                "on" | "true" | "yes" | "1" => serde_json::json!(true),
                "off" | "false" | "no" | "0" => serde_json::json!(false),
                _ => return Err(format!("{} is on or off", s.label)),
            },
        };
        self.panel_act(PanelHit::Set(id.into(), s.key.clone(), value), log);
        match self.panel_note.take() {
            Some(why) => Err(why),
            None => Ok(format!("{} set to {w}", s.label)),
        }
    }
    /// What `id` is (installed, or from the online list).
    pub fn term_info(&self, id: &str) -> Option<Vec<String>> {
        if let Some(i) = self.store.get(id) {
            let m = &i.manifest;
            return Some(vec![
                format!("{} {} by {} ({})", m.name, m.version, m.author, if i.enabled { "on" } else { "off" }),
                m.description.clone(),
            ]);
        }
        let e = self.index.iter().flatten().find(|e| e.id == id)?;
        Some(vec![format!("{} {} by {} (not installed)", e.name, e.version, e.author), e.description.clone()])
    }
    /// AWL_150: every installed extension (the panel's rows).
    pub fn installed_items(&self) -> Vec<Item> {
        self.store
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
                icon: self.icons.get(&i.manifest.id).cloned(),
                settings: !i.manifest.settings.is_empty()
                    || i.manifest.schedule.as_ref().is_some_and(|s| s.editable)
                    || i.manifest.core.as_ref().is_some_and(|c| !c.permissions.is_empty()),
                asks: self.asks(&i.manifest),
            })
            .collect()
    }
    /// AWL_150: the panel's settings page, if one is open. AWL_151: a
    /// schedule's editor offers its pictures, then `library`; `minute` is
    /// now (for the slot on now).
    pub fn page_view(&mut self, library: &[LibraryChoice], minute: Option<u16>) -> Option<Page> {
        let id = self.page.clone()?;
        let m = self.store.get(&id)?.manifest.clone();
        let schedule = match m.schedule.as_ref().filter(|s| s.editable) {
            None => None,
            Some(sch) => {
                let folder = self.folder(&id);
                let mut choices = Vec::new();
                for pic in &sch.images {
                    choices.push(ext::Choice {
                        label: pic.name.clone(),
                        wallpaper: Wallpaper::Image(pic.file.clone()),
                        thumb: self.thumb(folder.join(&pic.file)),
                    });
                }
                // Pictures a slot uses but the list doesn't name.
                for s in &sch.slots {
                    if let Some(Wallpaper::Image(f)) = &s.wallpaper {
                        if !choices.iter().any(|c| c.wallpaper == Wallpaper::Image(f.clone())) {
                            let label = f.rsplit('/').next().unwrap_or(f).to_owned();
                            let thumb = self.thumb(folder.join(f));
                            choices.push(ext::Choice { label, wallpaper: Wallpaper::Image(f.clone()), thumb });
                        }
                    }
                }
                for (label, wallpaper, thumb) in library {
                    if !choices.iter().any(|c| &c.wallpaper == wallpaper) {
                        choices.push(ext::Choice { label: label.clone(), wallpaper: wallpaper.clone(), thumb: thumb.clone() });
                    }
                }
                Some(ext::SchedulePage {
                    current: minute.map(|now| awl_core::schedule::current(&sch.slots, now)),
                    slots: sch.slots.clone(),
                    choices,
                })
            }
        };
        let granted = self.granted(&id);
        let id = &id;
        Some(Page {
            granted,
            schedule,
            id: id.clone(),
            name: m.name.clone(),
            rows: m
                .settings
                .iter()
                .map(|s| SettingRow {
                    key: s.key.clone(),
                    label: s.label.clone(),
                    kind: s.kind.clone(),
                    value: self.store.value(id, &s.key).unwrap_or_default(),
                })
                .collect(),
        })
    }
    /// AWL_150: a press on the panel's Extensions tab (Browse is the
    /// app's: it opens Search). Delete was already confirmed there.
    pub fn panel_act(&mut self, hit: PanelHit, log: &mut impl std::io::Write) {
        self.revision += 1;
        self.panel_note = None;
        match hit {
            PanelHit::Switch(id) => {
                let Some(i) = self.store.get(&id) else { return };
                let (on, name) = (i.enabled, i.manifest.name.clone());
                if on {
                    self.store.disable(&id);
                    self.changed = true;
                    let _ = writeln!(log, "extension disable id={id} from=panel");
                } else {
                    match self.try_enable(&id) {
                        Ok(()) => {
                            self.changed = true;
                            let _ = writeln!(log, "extension enable id={id} from=panel");
                        }
                        Err(why) => self.panel_note = Some(format!("{name}: {why}")),
                    }
                }
            }
            PanelHit::Allow(id) => {
                if let Err(why) = self.allow(&id, log) {
                    self.panel_note = Some(why);
                }
            }
            PanelHit::Revoke(id) => {
                self.grants.remove(&id);
                self.store.disable(&id);
                self.changed = true;
                self.saved = true;
                let _ = writeln!(log, "extension revoke id={id}");
            }
            PanelHit::Cancel => {}
            PanelHit::Settings(id) => self.page = Some(id),
            PanelHit::Back => {
                self.page = None;
                self.panel_details = None;
            }
            PanelHit::Details(id) => self.open_details(Shown::Panel, &id, false, log),
            PanelHit::Delete(id) => {
                let name = self.store.get(&id).map(|i| i.manifest.name.clone()).unwrap_or_default();
                self.delete(&id, &name, log);
                self.panel_note = self.note.take();
                if self.page.as_deref() == Some(id.as_str()) {
                    self.page = None;
                }
                if self.panel_details.as_ref().is_some_and(|d| d.id == id) {
                    self.panel_details = None;
                }
            }
            PanelHit::Reset(id) => {
                self.store.reset(&id);
                self.changed |= self.store.get(&id).is_some_and(|i| i.enabled);
                self.saved = true;
                let _ = writeln!(log, "extension reset id={id}");
            }
            PanelHit::Set(id, key, value) => match self.store.configure(&id, &key, value) {
                Ok(()) => {
                    self.changed |= self.store.get(&id).is_some_and(|i| i.enabled);
                    self.saved = true;
                    let _ = writeln!(log, "extension setting id={id} key={key}");
                }
                Err(why) => self.panel_note = Some(why),
            },
            PanelHit::Browse => {}
        }
    }
    /// Press a target of the list as drawn (tests).
    #[cfg(test)]
    fn press(&mut self, hit: Hit, query: &str, log: &mut impl std::io::Write) {
        let view = self.view(query, [0., 600., 0., 2000.], 1.);
        self.act(hit, view.row_id(hit), log);
    }
    /// The rows of the current tab.
    pub fn items(&self) -> Vec<Item> {
        match self.tab {
            Tab::Installed => self.installed_items(),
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
                        icon: self.browse_icons.get(&e.id).or_else(|| self.icons.get(&e.id)).cloned(),
                        settings: false,
                        asks: Vec::new(),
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
        // AWL_153: the details replace the list.
        if let Some(d) = &self.details {
            let primary = items.iter().find(|i| i.id == d.id).map(|i| ext::primary_for(i, self.tab));
            let [left, right, top, bottom] = bounds.map(f64::from);
            let mut dv = ext::details_view(d, primary, true, [left + 16., top + 12., right - 16., bottom - 8.], scale);
            if d.note.is_none() && let Some(n) = &self.note {
                dv.note = dv.note.map(|(r, _)| (r, n.clone()));
            }
            v.details = Some(dv);
            v.rows.clear();
        }
        v
    }
    /// AWL_153: show `id`'s details in Search or the panel. Installed ones
    /// read their pictures from their folder; Browse entries fetch their
    /// extension.json, then only its pictures, from the repo folder.
    pub fn open_details(&mut self, shown: Shown, id: &str, browse: bool, log: &mut impl std::io::Write) {
        self.revision += 1;
        let (fetch, tx, wake) = (self.fetch.clone(), self.tx.clone(), self.wake);
        let send = move |m: Msg| {
            let _ = tx.send(m);
            awl_platform::wake_thread(wake);
        };
        let details = if browse {
            let Some(e) = self.index.iter().flatten().find(|e| e.id == id).cloned() else { return };
            let icon = self.browse_icons.get(id).or_else(|| self.icons.get(id)).cloned();
            let _ = writeln!(log, "extension details id={id} from=browse");
            let details = Details::from_entry(&e, icon);
            std::thread::spawn(move || {
                let base = format!("{RAW_BASE}{}/", e.id);
                let m = fetch(&format!("{base}{MANIFEST}"), 64 << 10)
                    .map_err(|_| "Couldn't load the details".to_string())
                    .and_then(|b| ext::parse_manifest(&String::from_utf8_lossy(&b)))
                    .and_then(|m| if m.id == e.id { Ok(m) } else { Err("The extension's id doesn't match the list".into()) });
                let shots = m.as_ref().map(|m| m.screenshots.clone()).unwrap_or_default();
                send(Msg::Details(shown, e.id.clone(), m));
                for (k, f) in shots.iter().enumerate() {
                    let cap = ext::shot_cap(f);
                    let sprite = fetch(&format!("{base}{f}"), cap).ok().and_then(|b| shot(&b, cap));
                    send(Msg::Shot(shown, e.id.clone(), k, sprite));
                }
            });
            details
        } else {
            let Some(i) = self.store.get(id) else { return };
            let m = i.manifest.clone();
            let _ = writeln!(log, "extension details id={id} from=installed pictures={}", m.screenshots.len());
            let folder = self.dir.join(id);
            let (id, shots) = (m.id.clone(), m.screenshots.clone());
            if !shots.is_empty() {
                std::thread::spawn(move || {
                    for (k, f) in shots.iter().enumerate() {
                        let cap = ext::shot_cap(f);
                        let path = folder.join(f);
                        let small = std::fs::metadata(&path).is_ok_and(|md| md.len() as usize <= cap);
                        let sprite = small.then(|| std::fs::read(&path).ok()).flatten().and_then(|b| shot(&b, cap));
                        send(Msg::Shot(shown, id.clone(), k, sprite));
                    }
                });
            }
            Details::from_manifest(&m, self.icons.get(&m.id).cloned())
        };
        match shown {
            Shown::Search => self.details = Some(details),
            Shown::Panel => self.panel_details = Some(details),
        }
    }
    /// Entering the view: the list starts at the top, notes are cleared.
    pub fn enter(&mut self) {
        self.details = None;
        self.first = 0;
        self.confirm = None;
        self.note = None;
        self.hovered = None;
        self.pressed = None;
    }
    pub fn set_tab(&mut self, tab: Tab) {
        self.details = None;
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
            let icons: Vec<(String, String)> = result
                .iter()
                .flatten()
                .filter_map(|e| Some((e.id.clone(), e.icon.clone()?)))
                .take(100)
                .collect();
            let _ = tx.send(Msg::Index(result));
            awl_platform::wake_thread(wake);
            // AWL_150: then each icon, from the repo folder only.
            for (id, icon) in icons {
                let Ok(bytes) = fetch(&format!("{RAW_BASE}{id}/{icon}"), ext::ICON_BYTES) else {
                    continue;
                };
                if let Some(sprite) = decode(&bytes, ICON_PX) {
                    let _ = tx.send(Msg::Icon(id, sprite));
                    awl_platform::wake_thread(wake);
                }
            }
        });
    }
    /// Scroll a list of `count` rows that shows `shown` at a time; the last
    /// page is the end (AWL_158).
    pub fn scroll(&mut self, rows: i32, count: usize, shown: usize) {
        if self.details.is_some() {
            return;
        }
        let last = count.saturating_sub(shown.max(1));
        self.first = (self.first.min(last) as i64 + rows as i64).clamp(0, last as i64) as usize;
        self.pressed = None;
    }
    /// Act on a target of the drawn view. `id` is the extension of the row
    /// it is on, as drawn, never a position (AWL_158).
    pub fn act(&mut self, hit: Hit, id: Option<&str>, log: &mut impl std::io::Write) {
        self.revision += 1;
        let items = self.items();
        let row = || items.iter().find(|i| Some(i.id.as_str()) == id).cloned();
        match hit {
            Hit::Tab(tab) => self.set_tab(tab),
            Hit::Open(_) => {
                let Some(item) = row() else { return };
                self.confirm = None;
                self.note = None;
                self.open_details(Shown::Search, &item.id, self.tab == Tab::Browse, log);
            }
            Hit::Back => {
                self.details = None;
                self.note = None;
            }
            Hit::DetailsPrimary => {
                let id = self.details.as_ref().map(|d| d.id.clone());
                if let Some(item) = items.iter().find(|i| Some(&i.id) == id.as_ref()).cloned() {
                    self.primary(item, log);
                }
            }
            Hit::Primary(_) => {
                let Some(item) = row() else { return };
                self.primary(item, log);
            }
            Hit::Delete(_) => {
                let Some(item) = row() else { return };
                if self.confirm.as_deref() != Some(item.id.as_str()) {
                    self.confirm = Some(item.id);
                    return;
                }
                self.confirm = None;
                self.delete(&item.id, &item.name, log);
            }
        }
    }
    /// A row's (or its details') main button.
    fn primary(&mut self, item: Item, log: &mut impl std::io::Write) {
        self.confirm = None;
        match self.tab {
            Tab::Installed if item.enabled => {
                self.store.disable(&item.id);
                self.changed = true;
                self.note = Some(format!("Disabled {}", item.name));
                let _ = writeln!(log, "extension disable id={}", item.id);
            }
            // AWL_152: the row shows what it asks for and the
            // button says Allow, so this press is the owner's yes.
            Tab::Installed if !item.asks.is_empty() => match self.allow(&item.id, log) {
                Ok(()) => self.note = Some(format!("Allowed and enabled {}", item.name)),
                Err(why) => self.note = Some(why),
            },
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
            self.icons.remove(id);
            self.revision += 1;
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
                Msg::Icon(id, sprite) => {
                    self.browse_icons.insert(id, sprite);
                }
                Msg::Details(shown, id, result) => {
                    self.revision += 1;
                    let slot = match shown {
                        Shown::Search => &mut self.details,
                        Shown::Panel => &mut self.panel_details,
                    };
                    if let Some(d) = slot.as_mut().filter(|d| d.id == id) {
                        match result {
                            Ok(m) => {
                                let _ = writeln!(log, "extension details_loaded id={id} pictures={}", m.screenshots.len());
                                *d = Details::from_manifest(&m, d.icon.clone());
                            }
                            Err(e) => {
                                let _ = writeln!(log, "extension details_failed id={id}");
                                d.loading = false;
                                d.note = Some(e);
                            }
                        }
                    }
                }
                Msg::Shot(shown, id, k, sprite) => {
                    self.revision += 1;
                    let slot = match shown {
                        Shown::Search => &mut self.details,
                        Shown::Panel => &mut self.panel_details,
                    };
                    if let Some(d) = slot.as_mut().filter(|d| d.id == id && k < d.images.len()) {
                        match sprite {
                            Some(sp) => d.images[k] = Some(sp),
                            None => d.note = Some("A picture couldn't be shown".into()),
                        }
                    }
                }
                Msg::Installed(id, result) => {
                    self.busy = None;
                    self.revision += 1;
                    match result {
                        Ok(m) => {
                            match read_icon(&self.dir, &m) {
                                Some(icon) => self.icons.insert(id.clone(), icon),
                                None => self.icons.remove(&id),
                            };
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
    /// The enabled ids, setting values and grants when they should be saved.
    pub fn take_save(&mut self) -> Option<(Vec<String>, Config, Grants)> {
        std::mem::take(&mut self.saved)
            .then(|| (self.store.enabled_ids(), self.store.config.clone(), self.grants.clone()))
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
    /// AWL_158 E1/E2: more extensions than fit, scrolled past the end: every
    /// drawn button acts on its own row, and one step up moves one row.
    #[test]
    fn rows_at_the_end_of_the_list_act_on_themselves() {
        let dir = std::env::temp_dir().join(format!("awl-e1-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let ids: Vec<String> = (0..12).map(|n| format!("look-{n:02}")).collect();
        let mut files: HashMap<String, Vec<u8>> = HashMap::new();
        let rows: Vec<String> = ids
            .iter()
            .map(|id| format!(r#"{{"id":"{id}","name":"{id}","version":"1.0.0","type":"visual","files":["extension.json"]}}"#))
            .collect();
        files.insert("index.json".into(), format!(r#"{{"extensions":[{}]}}"#, rows.join(",")).into());
        for id in &ids {
            files.insert(format!("{id}/extension.json"), MIDNIGHT.replace("midnight", id).into());
        }
        let mut log = Vec::new();
        let mut m = Manager::new(dir.clone(), &[], Config::new(), fake(files));
        m.set_tab(Tab::Browse);
        wait(&mut m, |m| m.index.is_some());
        let bounds = [0., 600., 0., 440.];
        let drawn = |m: &Manager| m.view("", bounds, 1.).rows.iter().map(|r| r.id.clone()).collect::<Vec<_>>();
        let shown = drawn(&m).len();
        assert!(shown > 1 && shown < 12);
        for _ in 0..30 {
            m.scroll(1, 12, shown);
        }
        assert_eq!(drawn(&m), ids[12 - shown..]);
        for n in 0..shown {
            let view = m.view("", bounds, 1.);
            let b = view.rows[n].primary.unwrap().0;
            let hit = view.hit((b[0] + b[2]) / 2., (b[1] + b[3]) / 2.).unwrap();
            assert_eq!(hit, Hit::Primary(n));
            m.act(hit, view.row_id(hit), &mut log);
            assert_eq!(m.busy.as_deref(), Some(ids[12 - shown + n].as_str()), "row {n}");
            wait(&mut m, |m| m.busy.is_none());
            assert!(dir.join(&ids[12 - shown + n]).join("extension.json").exists());
        }
        m.scroll(-1, 12, shown);
        assert_eq!(drawn(&m), ids[11 - shown..11]);
        let _ = std::fs::remove_dir_all(&dir);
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
        let mut m = Manager::new(dir.clone(), &[], Config::new(), fake(files.clone()));
        assert_eq!(m.take_change(), Some(Active::default()));
        assert!(m.items().is_empty());
        m.press(Hit::Tab(Tab::Browse), "", &mut log);
        wait(&mut m, |m| m.index.is_some());
        assert_eq!(m.items().len(), 4);
        // Install two; one at a time.
        m.press(Hit::Primary(1), "", &mut log); // sorted as listed: bahn is row 1
        wait(&mut m, |m| m.busy.is_none());
        assert!(dir.join("bahn/icons/search.png").exists());
        m.press(Hit::Primary(0), "", &mut log);
        wait(&mut m, |m| m.busy.is_none());
        assert!(m.items()[0].installed);
        // A wrong id and a too-large picture are refused, nothing left behind.
        m.press(Hit::Primary(2), "", &mut log);
        wait(&mut m, |m| m.busy.is_none());
        assert_eq!(m.note.as_deref(), Some("The extension's id doesn't match the list"));
        m.press(Hit::Primary(3), "", &mut log);
        wait(&mut m, |m| m.busy.is_none());
        assert!(!dir.join("huge").exists() && !dir.join("liar").exists());
        assert!(!dir.join(".huge.part").exists());
        // Enable both under Installed.
        m.press(Hit::Tab(Tab::Installed), "", &mut log);
        let names: Vec<String> = m.items().iter().map(|i| i.name.clone()).collect();
        assert_eq!(names, ["Bahnschrift", "Midnight"]);
        m.press(Hit::Primary(0), "", &mut log);
        m.press(Hit::Primary(1), "", &mut log);
        let active = m.take_change().unwrap();
        assert_eq!(active.visual.unwrap().1.thickness, Some(20.));
        assert_eq!(active.pack.unwrap().1.font.as_deref(), Some("Bahnschrift"));
        let saved = m.take_save().unwrap();
        assert_eq!(saved.0, ["bahn", "midnight"]);
        // Restart: the folder and the saved list give the same state.
        let mut again = Manager::new(dir.clone(), &saved.0, saved.1.clone(), fake(files));
        assert_eq!(again.store.enabled_ids(), ["bahn", "midnight"]);
        // Delete asks once more, then removes only that folder.
        again.press(Hit::Delete(1), "", &mut log);
        assert_eq!(again.confirm.as_deref(), Some("midnight"));
        assert!(dir.join("midnight").exists());
        again.press(Hit::Delete(1), "", &mut log);
        assert!(!dir.join("midnight").exists() && dir.join("bahn").exists());
        let active = again.take_change().unwrap();
        assert!(active.visual.is_none() && active.pack.is_some());
        assert_eq!(again.take_save().unwrap().0, ["bahn"]);
        // The filter applies to the rows acted on.
        again.press(Hit::Primary(0), "zzz", &mut log);
        assert_eq!(again.store.enabled_ids(), ["bahn"], "no row 0 under a filter that matches nothing");
        let text = String::from_utf8(log).unwrap();
        assert!(!text.contains("Bahnschrift\"") && text.contains("extension delete id=midnight ok=true"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod panel_tests {
    use super::*;
    /// AWL_150 Y5 and Y4: Browse icons come from the repo folder only and
    /// are capped; the panel's presses reach the manager: switch, a
    /// setting (saved), a page, delete.
    #[test]
    fn y5_icons_and_panel_actions() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions");
        let dir = std::env::temp_dir().join(format!("awl-y5-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut files: HashMap<String, Vec<u8>> = HashMap::new();
        for f in ["index.json", "space-dash/extension.json", "space-dash/icon.png", "space-dash/ship.png", "space-dash/asteroid.png"] {
            files.insert(f.into(), std::fs::read(root.join(f)).unwrap());
        }
        // Another entry whose icon is too large to fetch.
        files.insert("neon-snake/icon.png".into(), vec![0; ext::ICON_BYTES + 1]);
        let asked = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let log_asked = asked.clone();
        let fetch: Fetch = Arc::new(move |url: &str, cap: usize| {
            assert!(url.starts_with(RAW_BASE), "only the repo's folder: {url}");
            let key = url[RAW_BASE.len()..].to_string();
            log_asked.lock().unwrap().push(key.clone());
            match files.get(&key) {
                Some(b) if b.len() <= cap => Ok(b.clone()),
                Some(_) => Err("too large".into()),
                None => Err("status 404".into()),
            }
        });
        let mut log = Vec::new();
        let mut m = Manager::new(dir.clone(), &[], Config::new(), fetch);
        m.set_tab(Tab::Browse);
        let wait = |m: &mut Manager, until: &dyn Fn(&Manager) -> bool| {
            for _ in 0..500 {
                m.poll(&mut Vec::new());
                if until(m) {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            panic!("timed out");
        };
        wait(&mut m, &|m| m.browse_icons.contains_key("space-dash"));
        let items = m.items();
        let dash = items.iter().find(|i| i.id == "space-dash").unwrap();
        assert!(dash.icon.as_ref().is_some_and(|i| i.w <= ICON_PX && i.h <= ICON_PX));
        // The over-cap icon was refused; a missing one shows the glyph.
        std::thread::sleep(std::time::Duration::from_millis(100));
        m.poll(&mut Vec::new());
        assert!(m.items().iter().find(|i| i.id == "neon-snake").unwrap().icon.is_none());
        assert!(asked.lock().unwrap().iter().all(|k| k == "index.json" || k.ends_with("icon.png")), "only icons after the list");
        // Install Space Dash; its icon comes from its folder.
        let row = m.items().iter().position(|i| i.id == "space-dash").unwrap();
        m.press(Hit::Primary(row), "", &mut log);
        wait(&mut m, &|m| m.busy.is_none());
        let installed = m.installed_items();
        assert_eq!(installed.len(), 1);
        assert!(installed[0].icon.is_some() && installed[0].settings);
        // The panel: switch on, a setting, the page, then delete.
        let before = m.revision;
        m.panel_act(PanelHit::Switch("space-dash".into()), &mut log);
        assert!(m.revision > before);
        let active = m.take_change().unwrap();
        assert_eq!(active.games.len(), 1);
        m.panel_act(PanelHit::Settings("space-dash".into()), &mut log);
        let page = m.page_view(&[], None).unwrap();
        assert_eq!(page.rows[0].value, serde_json::json!(1.1));
        m.panel_act(PanelHit::Set("space-dash".into(), "pace".into(), serde_json::json!(1.3)), &mut log);
        assert_eq!(m.take_change().unwrap().games[0].1.pace, 1.3, "an enabled game applies at once");
        let (ids, config, _) = m.take_save().unwrap();
        assert_eq!(ids, ["space-dash"]);
        assert_eq!(config["space-dash"]["pace"], serde_json::json!(1.3));
        m.panel_act(PanelHit::Set("space-dash".into(), "pace".into(), serde_json::json!(4)), &mut log);
        assert!(m.panel_note.is_some(), "refused with a note");
        // A restart keeps the setting.
        let again = Manager::new(dir.clone(), &ids, config, Arc::new(|_: &str, _: usize| Err("offline".to_string())));
        assert_eq!(again.store.active().games[0].1.pace, 1.3);
        m.panel_act(PanelHit::Delete("space-dash".into()), &mut log);
        assert!(!dir.join("space-dash").exists() && m.page.is_none());
        assert!(m.take_change().unwrap().games.is_empty());
        let text = String::from_utf8(log).unwrap();
        assert!(text.contains("extension setting id=space-dash key=pace") && !text.contains("1.3"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod details_tests {
    use super::*;
    /// AWL_153 D2: Browse details fetch extension.json, then only its
    /// pictures, from the repo folder; an over-size picture is refused;
    /// installed details read their folder and fetch nothing.
    #[test]
    fn d2_details_fetch() {
        let dir = std::env::temp_dir().join(format!("awl-d2-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // A real 2×2 PNG for the good picture.
        let png = {
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions");
            std::fs::read(root.join("space-dash/icon.png")).unwrap()
        };
        let manifest = r##"{"id":"shots","name":"Shots","version":"1.0.0","type":"visual",
            "visual":{"thickness":20},"screenshots":["a.png","big.jpg"]}"##;
        let index = r#"{"extensions":[{"id":"shots","name":"Shots","version":"1.0.0","type":"visual",
            "files":["extension.json","a.png","big.jpg"]}]}"#;
        let mut files: HashMap<String, Vec<u8>> = HashMap::new();
        files.insert("index.json".into(), index.into());
        files.insert("shots/extension.json".into(), manifest.into());
        files.insert("shots/a.png".into(), png.clone());
        files.insert("shots/big.jpg".into(), vec![0; ext::SHOT_JPG_BYTES + 1]);
        let asked = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let seen = asked.clone();
        let fetch: Fetch = Arc::new(move |url: &str, cap: usize| {
            assert!(url.starts_with(RAW_BASE), "only the repo's folder: {url}");
            let key = url[RAW_BASE.len()..].to_string();
            seen.lock().unwrap().push(key.clone());
            match files.get(&key) {
                Some(b) if b.len() <= cap => Ok(b.clone()),
                Some(_) => Err("too large".into()),
                None => Err("status 404".into()),
            }
        });
        let mut m = Manager::new(dir.clone(), &[], Config::new(), fetch);
        m.set_tab(Tab::Browse);
        let wait = |m: &mut Manager, until: &dyn Fn(&Manager) -> bool| {
            for _ in 0..500 {
                m.poll(&mut Vec::new());
                if until(m) {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            panic!("timed out: {:?} {:?} {:?}", m.index.as_ref().map(Vec::len), m.details.as_ref().map(|d| (d.loading, d.images.iter().map(Option::is_some).collect::<Vec<_>>(), d.note.clone())), m.panel_details.as_ref().map(|d| (d.images.iter().map(Option::is_some).collect::<Vec<_>>(), d.note.clone())));
        };
        wait(&mut m, &|m| m.index.is_some());
        asked.lock().unwrap().clear();
        let mut log = Vec::new();
        m.press(Hit::Open(0), "", &mut log);
        assert!(m.details.as_ref().is_some_and(|d| d.loading));
        wait(&mut m, &|m| m.details.as_ref().is_some_and(|d| d.images.first().is_some_and(Option::is_some) && d.note.is_some()));
        let d = m.details.clone().unwrap();
        assert_eq!(d.screenshots, ["a.png", "big.jpg"]);
        assert!(d.images[1].is_none(), "the over-size picture is refused");
        assert_eq!(d.note.as_deref(), Some("A picture couldn't be shown"));
        assert_eq!(*asked.lock().unwrap(), ["shots/extension.json", "shots/a.png", "shots/big.jpg"], "the manifest, then only its pictures");
        let v = m.view("", [0., 900., 0., 600.], 1.);
        assert!(v.details.is_some() && v.rows.is_empty());
        m.press(Hit::Back, "", &mut log);
        assert!(m.details.is_none());
        // Install it, then its installed details read the folder only.
        m.press(Hit::Open(0), "", &mut log);
        m.press(Hit::DetailsPrimary, "", &mut log);
        wait(&mut m, &|m| m.busy.is_none() && m.store.get("shots").is_some());
        asked.lock().unwrap().clear();
        m.panel_act(PanelHit::Details("shots".into()), &mut log);
        assert!(m.panel_details.as_ref().is_some_and(|d| !d.loading));
        wait(&mut m, &|m| m.panel_details.as_ref().is_some_and(|d| d.images[0].is_some() && d.note.is_some()));
        assert!(asked.lock().unwrap().is_empty(), "nothing fetched for installed ones");
        m.panel_act(PanelHit::Back, &mut log);
        assert!(m.panel_details.is_none());
        let text = String::from_utf8(log).unwrap();
        assert!(text.contains("extension details id=shots from=browse") && text.contains("from=installed pictures=2"));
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
            // AWL_150 Y5: every example has an icon that decodes.
            assert_eq!(m.icon, e.icon, "{}: the same icon in both", e.id);
            let icon = super::read_icon(&root, &m).unwrap_or_else(|| panic!("{}: icon", e.id));
            assert!(icon.w > 0 && icon.w <= super::ICON_PX && icon.h <= super::ICON_PX);
            // AWL_153: example pictures are listed files, under their caps.
            for f in &m.screenshots {
                assert!(e.files.contains(f), "{}: screenshot {f} is in files", e.id);
                let len = std::fs::metadata(root.join(&e.id).join(f)).unwrap().len() as usize;
                assert!(len <= ext::shot_cap(f), "{}: screenshot {f} is too large", e.id);
            }
            if let Some(g) = &m.game {
                let skin = super::skin(&root.join(&e.id), g);
                for (k, f) in g.sprites.iter().enumerate() {
                    assert_eq!(f.is_some(), skin.sprites[k].is_some(), "{}: sprite {k}", e.id);
                }
                // AWL_155: every custom game's picture is listed and decodes.
                if let Some(p) = &g.custom {
                    for (k, (name, f)) in p.images.iter().enumerate() {
                        assert!(e.files.contains(f), "{}: picture {f} is in files", e.id);
                        assert!(skin.images[k].is_some(), "{}: picture {name} decodes", e.id);
                    }
                }
            }
        }
        let kinds: Vec<_> = list.iter().map(|e| e.kind).collect();
        assert!(kinds.contains(&ext::Kind::Game), "the repo has a game example");
    }
}
