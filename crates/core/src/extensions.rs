//! AWL_149: extensions. Manifests are data only (no outside code runs in
//! Awl). This module parses and checks manifests and the repo's index,
//! keeps the enable rules, and lays out the Extensions view.
use serde_json::{Map, Value};
use std::sync::Arc;

/// Where the repo's extensions folder is read from (nothing else is
/// downloaded).
pub const RAW_BASE: &str =
    "https://raw.githubusercontent.com/JeremiahOladele/Awl-Flow/main/extensions/";
pub const INDEX: &str = "index.json";
pub const MANIFEST: &str = "extension.json";
pub const MAX_FILES: usize = 64;
pub const MAX_BYTES: usize = 20 << 20;
pub const MAX_ICONS: usize = 64;
pub const ICON_BYTES: usize = 512 << 10;
pub const LATER: &str = "Needs a later Awl Flow";
pub const PLACEHOLDER: &str = "Filter extensions — Backspace to go back";
/// AWL_150: at most this many settings, and options per choice.
pub const MAX_SETTINGS: usize = 12;
pub const MAX_OPTIONS: usize = 8;

/// A decoded picture (premultiplied BGRA), shared cheaply.
#[derive(Clone, Debug, PartialEq)]
pub struct Sprite {
    pub pixels: Arc<Vec<u8>>,
    pub w: u32,
    pub h: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Visual,
    Animation,
    Core,
    Pack,
    /// AWL_150: a minigame on one of Awl's game engines.
    Game,
}
impl Kind {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "visual" => Self::Visual,
            "animation" => Self::Animation,
            "core" => Self::Core,
            "pack" => Self::Pack,
            "game" => Self::Game,
            _ => return None,
        })
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Visual => "Visual",
            Self::Animation => "Animation",
            Self::Core => "Core",
            Self::Pack => "Pack",
            Self::Game => "Game",
        }
    }
    /// The manifest's section name.
    pub fn key(self) -> &'static str {
        match self {
            Self::Visual => "visual",
            Self::Animation => "animation",
            Self::Core => "core",
            Self::Pack => "pack",
            Self::Game => "game",
        }
    }
    /// This Awl can enable it (AWL_149: visual and pack; AWL_150: game).
    pub fn supported(self) -> bool {
        matches!(self, Self::Visual | Self::Pack | Self::Game)
    }
    /// Only one of this type is on at a time (games: any number).
    pub fn exclusive(self) -> bool {
        !matches!(self, Self::Game)
    }
    /// The Segoe Fluent Icons glyph shown when there's no icon picture.
    pub fn glyph(self) -> u16 {
        match self {
            Self::Visual => 0xE790,
            Self::Animation => 0xE945,
            Self::Core => 0xEA86,
            Self::Pack => 0xE8D2,
            Self::Game => 0xE7FC,
        }
    }
}
/// AWL_150: the game engine a game extension runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Template {
    Runner,
    Snake,
}
/// AWL_150: a game extension: Awl's engine with its own title, pace,
/// colours and pictures (player, item, hazard; files in the extension).
#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub template: Template,
    pub title: String,
    pub pace: f64,
    pub player: Option<[f32; 4]>,
    pub item: Option<[f32; 4]>,
    pub hazard: Option<[f32; 4]>,
    pub sprites: [Option<String>; 3],
}
/// AWL_150: how a game extension looks while it plays: its title, colours
/// and decoded pictures (player, item, hazard).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Skin {
    pub title: String,
    pub player: Option<[f32; 4]>,
    pub item: Option<[f32; 4]>,
    pub hazard: Option<[f32; 4]>,
    pub sprites: [Option<Sprite>; 3],
}
/// AWL_150: one setting an extension offers.
#[derive(Clone, Debug, PartialEq)]
pub enum SettingKind {
    Choice(Vec<(String, Value)>),
    Number { min: f64, max: f64, step: f64 },
    Toggle { on: Value, off: Value },
}
#[derive(Clone, Debug, PartialEq)]
pub struct Setting {
    /// A dotted path inside the type's section.
    pub key: String,
    pub label: String,
    pub kind: SettingKind,
    /// The value used until the owner picks one (a bool for a toggle).
    pub default: Value,
}
impl Setting {
    /// Whether `v` is a value this setting takes.
    pub fn accepts(&self, v: &Value) -> bool {
        match &self.kind {
            SettingKind::Choice(options) => options.iter().any(|(_, o)| o == v),
            SettingKind::Number { min, max, .. } => {
                v.as_f64().is_some_and(|x| x.is_finite() && x >= *min - 1e-9 && x <= *max + 1e-9)
            }
            SettingKind::Toggle { .. } => v.is_boolean(),
        }
    }
    /// The value put into the section for `v`.
    fn applied(&self, v: &Value) -> Value {
        match &self.kind {
            SettingKind::Toggle { on, off } => {
                if v.as_bool() == Some(true) { on.clone() } else { off.clone() }
            }
            _ => v.clone(),
        }
    }
    /// The value shown for `v` (a choice's label, a number, On/Off).
    pub fn shown(&self, v: &Value) -> String {
        match &self.kind {
            SettingKind::Choice(options) => options
                .iter()
                .find(|(_, o)| o == v)
                .map_or_else(String::new, |(l, _)| l.clone()),
            SettingKind::Number { step, .. } => {
                let x = v.as_f64().unwrap_or(0.);
                if *step >= 1. { format!("{x:.0}") } else { format!("{x:.2}") }
            }
            SettingKind::Toggle { .. } => {
                if v.as_bool() == Some(true) { "On".into() } else { "Off".into() }
            }
        }
    }
    /// A number moved by `steps` steps, kept in range.
    pub fn stepped(&self, v: &Value, steps: i32) -> Option<Value> {
        let SettingKind::Number { min, max, step } = self.kind else {
            return None;
        };
        let x = v.as_f64().unwrap_or(min) + f64::from(steps) * step;
        let x = ((x - min) / step).round() * step + min;
        let x = (x.clamp(min, max) * 1e6).round() / 1e6;
        serde_json::Number::from_f64(x).map(Value::Number)
    }
}

/// A visual extension: every field optional; None keeps Awl's own.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Visual {
    pub border: Option<[f32; 4]>,
    pub hover: Option<[f32; 4]>,
    pub text: Option<[f32; 4]>,
    pub thickness: Option<f64>,
    pub corner_radius: Option<f64>,
    pub box_radius: Option<f64>,
    pub window_radius: Option<f64>,
    pub blend: Option<f64>,
    pub frost: Option<f32>,
    pub contrast: Option<f32>,
}
/// A pack: fonts and icon pictures. Files are relative to the extension.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pack {
    pub font: Option<String>,
    pub font_file: Option<String>,
    pub icon_font: Option<String>,
    pub icon_font_file: Option<String>,
    /// (Segoe Fluent Icons code point, PNG path).
    pub icons: Vec<(u16, String)>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub kind: Kind,
    pub author: String,
    pub description: String,
    pub visual: Option<Visual>,
    pub pack: Option<Pack>,
    /// AWL_150: a PNG in the folder, settings, a game, and the manifest
    /// as written (settings are applied to it again).
    pub icon: Option<String>,
    pub settings: Vec<Setting>,
    pub game: Option<Game>,
    pub raw: Value,
}

fn text(v: &Value, key: &str, max: usize, required: bool) -> Result<String, String> {
    match v.get(key) {
        None | Some(Value::Null) if !required => Ok(String::new()),
        None | Some(Value::Null) => Err(format!("{key} is missing")),
        Some(Value::String(s)) => {
            let s = s.trim();
            if s.chars().count() > max {
                Err(format!("{key} is longer than {max} characters"))
            } else if s.chars().any(char::is_control) {
                Err(format!("{key} has control characters"))
            } else if required && s.is_empty() {
                Err(format!("{key} is empty"))
            } else {
                Ok(s.to_owned())
            }
        }
        Some(_) => Err(format!("{key} isn't text")),
    }
}
pub fn valid_id(id: &str) -> bool {
    (1..=40).contains(&id.len())
        && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !id.starts_with('-')
}
pub fn valid_version(v: &str) -> bool {
    let parts: Vec<&str> = v.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| (1..=5).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit()))
}
/// A file path inside an extension: relative, no `..`, an allowed type.
pub fn check_path(p: &str) -> Result<(), String> {
    let bad = || Err(format!("bad file path {p:?}"));
    if p.is_empty() || p.len() > 120 || p.contains('\\') || p.contains(':') || p.starts_with('/') {
        return bad();
    }
    for part in p.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return bad();
        }
        if !part
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        {
            return bad();
        }
    }
    let ext = p.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    if !matches!(ext.as_str(), "json" | "png" | "ttf" | "otf") || !p.contains('.') {
        return Err(format!("file type not allowed {p:?}"));
    }
    Ok(())
}
/// `#rrggbb` as linear-free 0..1 RGBA (as the theme stores colours).
pub fn color(s: &str) -> Option<[f32; 4]> {
    let h = s.strip_prefix('#')?;
    if h.len() != 6 || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let n = u32::from_str_radix(h, 16).ok()?;
    let c = |shift: u32| ((n >> shift) & 0xff) as f32 / 255.;
    Some([c(16), c(8), c(0), 1.])
}
fn number(v: &Value, key: &str, lo: f64, hi: f64) -> Result<Option<f64>, String> {
    match v.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(n) => match n.as_f64() {
            Some(x) if x.is_finite() && (lo..=hi).contains(&x) => Ok(Some(x)),
            _ => Err(format!("{key} must be a number from {lo} to {hi}")),
        },
    }
}
fn font_name(v: &Value, key: &str) -> Result<Option<String>, String> {
    let s = text(v, key, 64, false)?;
    Ok((!s.is_empty()).then_some(s))
}
fn file(v: &Value, key: &str, kinds: &[&str]) -> Result<Option<String>, String> {
    let s = text(v, key, 120, false)?;
    if s.is_empty() {
        return Ok(None);
    }
    check_path(&s)?;
    let ext = s.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    if !kinds.contains(&ext.as_str()) {
        return Err(format!("{key} must be {}", kinds.join(" or ")));
    }
    Ok(Some(s))
}
fn visual(v: &Value) -> Result<Visual, String> {
    let colors = v.get("colors").cloned().unwrap_or(Value::Null);
    let col = |key: &str| -> Result<Option<[f32; 4]>, String> {
        match colors.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(s)) => color(s)
                .map(Some)
                .ok_or_else(|| format!("colors.{key} must be #rrggbb")),
            Some(_) => Err(format!("colors.{key} must be #rrggbb")),
        }
    };
    Ok(Visual {
        border: col("border")?,
        hover: col("hover")?,
        text: col("text")?,
        thickness: number(v, "thickness", 8., 60.)?,
        corner_radius: number(v, "corner_radius", 0., 60.)?,
        box_radius: number(v, "box_radius", 0., 40.)?,
        window_radius: number(v, "window_radius", 0., 40.)?,
        blend: number(v, "blend", 0., 80.)?,
        frost: number(v, "frost", 0., 1.)?.map(|x| x as f32),
        contrast: number(v, "contrast", 0.5, 2.)?.map(|x| x as f32),
    })
}
fn game(v: &Value, name: &str) -> Result<Game, String> {
    let template = match v.get("template").and_then(Value::as_str) {
        Some("runner") => Template::Runner,
        Some("snake") => Template::Snake,
        _ => return Err("game.template must be runner or snake".into()),
    };
    let colors = v.get("colors").cloned().unwrap_or(Value::Null);
    let col = |key: &str| -> Result<Option<[f32; 4]>, String> {
        match colors.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(c) => c
                .as_str()
                .and_then(color)
                .map(Some)
                .ok_or_else(|| format!("colors.{key} must be #rrggbb")),
        }
    };
    let sprites = v.get("sprites").cloned().unwrap_or(Value::Null);
    let sprite = |key: &str| file(&sprites, key, &["png"]);
    let title = text(v, "title", 24, false)?;
    Ok(Game {
        template,
        title: if title.is_empty() { name.to_uppercase() } else { title },
        pace: number(v, "pace", 0.5, 2.)?.unwrap_or(1.),
        player: col("player")?,
        item: col("item")?,
        hazard: col("hazard")?,
        sprites: [sprite("player")?, sprite("item")?, sprite("hazard")?],
    })
}
fn valid_key(k: &str) -> bool {
    (1..=60).contains(&k.len())
        && k.split('.').count() <= 3
        && k.split('.').all(|p| {
            !p.is_empty() && p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        })
}
fn settings(v: &Value) -> Result<Vec<Setting>, String> {
    let list = match v.get("settings") {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(list)) => list,
        Some(_) => return Err("settings must be a list".into()),
    };
    if list.len() > MAX_SETTINGS {
        return Err(format!("more than {MAX_SETTINGS} settings"));
    }
    let mut out: Vec<Setting> = Vec::new();
    for s in list {
        let key = text(s, "key", 60, true)?;
        if !valid_key(&key) || out.iter().any(|o| o.key == key) {
            return Err(format!("setting key {key:?} isn't a field path"));
        }
        let label = text(s, "label", 40, true)?;
        let default = s.get("default").cloned().unwrap_or(Value::Null);
        let kind = match s.get("type").and_then(Value::as_str) {
            Some("choice") => {
                let options = s
                    .get("options")
                    .and_then(Value::as_array)
                    .ok_or_else(|| format!("{key}: options missing"))?;
                if options.is_empty() || options.len() > MAX_OPTIONS {
                    return Err(format!("{key}: 1 to {MAX_OPTIONS} options"));
                }
                let options = options
                    .iter()
                    .map(|o| Ok((text(o, "label", 24, true)?, o.get("value").cloned().unwrap_or(Value::Null))))
                    .collect::<Result<Vec<_>, String>>()?;
                SettingKind::Choice(options)
            }
            Some("number") => {
                let get = |k: &str| s.get(k).and_then(Value::as_f64).filter(|x| x.is_finite());
                let (min, max) = (get("min"), get("max"));
                let (Some(min), Some(max)) = (min, max) else {
                    return Err(format!("{key}: min and max needed"));
                };
                let step = get("step").unwrap_or((max - min) / 10.);
                if !(min < max) || !(step > 0.) || step > max - min {
                    return Err(format!("{key}: bad range"));
                }
                SettingKind::Number { min, max, step }
            }
            Some("toggle") => SettingKind::Toggle {
                on: s.get("on").cloned().unwrap_or(Value::Bool(true)),
                off: s.get("off").cloned().unwrap_or(Value::Null),
            },
            _ => return Err(format!("{key}: type must be choice, number or toggle")),
        };
        let setting = Setting { key, label, kind, default };
        if !setting.accepts(&setting.default) {
            return Err(format!("{}: the default isn't one of its values", setting.key));
        }
        out.push(setting);
    }
    Ok(out)
}
/// Put `value` at dotted `key` inside `section` (made an object as needed).
fn put(section: &mut Value, key: &str, value: Value) {
    let parts: Vec<&str> = key.split('.').collect();
    let mut at = section;
    for p in &parts[..parts.len() - 1] {
        if !at.is_object() {
            *at = Value::Object(Map::new());
        }
        at = at.as_object_mut().unwrap().entry(p.to_string()).or_insert(Value::Null);
    }
    if !at.is_object() {
        *at = Value::Object(Map::new());
    }
    at.as_object_mut().unwrap().insert(parts[parts.len() - 1].to_string(), value);
}
fn pack(v: &Value) -> Result<Pack, String> {
    let mut icons = Vec::new();
    match v.get("icons") {
        None | Some(Value::Null) => {}
        Some(Value::Object(map)) => {
            if map.len() > MAX_ICONS {
                return Err(format!("more than {MAX_ICONS} icons"));
            }
            for (code, path) in map {
                let point = u16::from_str_radix(code.trim_start_matches("U+"), 16)
                    .ok()
                    .filter(|p| (0xE000..=0xF8FF).contains(p))
                    .ok_or_else(|| format!("icon {code:?} isn't an icon code point (E000–F8FF)"))?;
                let path = path.as_str().ok_or_else(|| format!("icon {code} needs a file"))?;
                check_path(path)?;
                if !path.to_ascii_lowercase().ends_with(".png") {
                    return Err(format!("icon {code} must be a .png"));
                }
                icons.push((point, path.to_owned()));
            }
        }
        Some(_) => return Err("icons must map code points to files".into()),
    }
    icons.sort();
    Ok(Pack {
        font: font_name(v, "font")?,
        font_file: file(v, "font_file", &["ttf", "otf"])?,
        icon_font: font_name(v, "icon_font")?,
        icon_font_file: file(v, "icon_font_file", &["ttf", "otf"])?,
        icons,
    })
}
pub fn parse_manifest(src: &str) -> Result<Manifest, String> {
    let v: Value = serde_json::from_str(src).map_err(|_| "extension.json isn't valid JSON".to_string())?;
    parse_with(&v, &Map::new())
}
/// AWL_150: a manifest with the owner's setting values (`config`, by key)
/// over its defaults; every value goes through the section's checks.
pub fn parse_with(raw: &Value, config: &Map<String, Value>) -> Result<Manifest, String> {
    let v = raw;
    let id = text(v, "id", 40, true)?;
    if !valid_id(&id) {
        return Err("id must be lowercase letters, digits and -".into());
    }
    let version = text(v, "version", 17, true)?;
    if !valid_version(&version) {
        return Err("version must be MAJOR.MINOR.PATCH".into());
    }
    let kind_text = text(v, "type", 20, true)?;
    let kind = Kind::parse(&kind_text).ok_or_else(|| format!("unknown type {kind_text:?}"))?;
    let settings = settings(v)?;
    let mut section = v.get(kind_text.as_str()).cloned().unwrap_or(Value::Null);
    for s in &settings {
        let value = config.get(&s.key).filter(|c| s.accepts(c)).unwrap_or(&s.default);
        put(&mut section, &s.key, s.applied(value));
    }
    let icon = file(v, "icon", &["png"])?;
    let name = text(v, "name", 40, true)?;
    Ok(Manifest {
        id,
        version,
        kind,
        author: text(v, "author", 40, false)?,
        description: text(v, "description", 200, false)?,
        visual: if kind == Kind::Visual { Some(visual(&section)?) } else { None },
        pack: if kind == Kind::Pack { Some(pack(&section)?) } else { None },
        game: if kind == Kind::Game { Some(game(&section, &name)?) } else { None },
        name,
        icon,
        settings,
        raw: raw.clone(),
    })
}

/// One extension in the repo's index.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub version: String,
    pub kind: Kind,
    pub author: String,
    pub description: String,
    /// Paths inside `extensions/<id>/`, `extension.json` among them.
    pub files: Vec<String>,
    /// AWL_150: its icon (one of `files`).
    pub icon: Option<String>,
}
fn entry(v: &Value) -> Result<Entry, String> {
    let id = text(v, "id", 40, true)?;
    if !valid_id(&id) {
        return Err("bad id".into());
    }
    let version = text(v, "version", 17, true)?;
    if !valid_version(&version) {
        return Err("bad version".into());
    }
    let kind = Kind::parse(&text(v, "type", 20, true)?).ok_or("unknown type")?;
    let files: Vec<String> = v
        .get("files")
        .and_then(Value::as_array)
        .ok_or("files missing")?
        .iter()
        .map(|f| f.as_str().map(str::to_owned).ok_or_else(|| "bad file".to_string()))
        .collect::<Result<_, _>>()?;
    if files.is_empty() || files.len() > MAX_FILES || !files.iter().any(|f| f == MANIFEST) {
        return Err("files must list extension.json (at most 64 files)".into());
    }
    for f in &files {
        check_path(f)?;
    }
    let icon = file(v, "icon", &["png"])?;
    if icon.as_ref().is_some_and(|i| !files.contains(i)) {
        return Err("the icon must be one of the files".into());
    }
    Ok(Entry {
        icon,
        id,
        name: text(v, "name", 40, true)?,
        version,
        kind,
        author: text(v, "author", 40, false)?,
        description: text(v, "description", 200, false)?,
        files,
    })
}
/// The repo's index: good entries in order; bad ones skipped. Err when
/// the index itself can't be read.
pub fn parse_index(src: &str) -> Result<Vec<Entry>, String> {
    let v: Value = serde_json::from_str(src).map_err(|_| "The extensions list isn't valid".to_string())?;
    let list = v
        .get("extensions")
        .and_then(Value::as_array)
        .ok_or("The extensions list isn't valid")?;
    let mut out: Vec<Entry> = Vec::new();
    for e in list.iter().take(500) {
        if let Ok(e) = entry(e) {
            if !out.iter().any(|o| o.id == e.id) {
                out.push(e);
            }
        }
    }
    Ok(out)
}

/// The theme with a visual extension's colours over it (AWL_149).
pub fn colored(mut theme: crate::theme::Theme, visual: Option<&Visual>) -> crate::theme::Theme {
    if let Some(v) = visual {
        theme.border = v.border.unwrap_or(theme.border);
        theme.hover = v.hover.unwrap_or(theme.hover);
        theme.text = v.text.unwrap_or(theme.text);
    }
    theme
}
/// The appearance with a visual extension's frost, contrast and border
/// thickness over the owner's (AWL_149).
pub fn appearance(
    mut a: crate::appearance::Appearance,
    visual: Option<&Visual>,
) -> crate::appearance::Appearance {
    if let Some(v) = visual {
        a.frost = v.frost.unwrap_or(a.frost);
        a.contrast = v.contrast.unwrap_or(a.contrast);
        a.outset = v.thickness.map_or(a.outset, |t| t as f32);
    }
    a
}
/// An installed extension.
#[derive(Clone, Debug, PartialEq)]
pub struct Installed {
    pub manifest: Manifest,
    pub enabled: bool,
}
/// What is enabled, for applying.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Active {
    pub visual: Option<(String, Visual)>,
    pub pack: Option<(String, Pack)>,
    /// AWL_150: every game that is on.
    pub games: Vec<(String, Game)>,
}
/// AWL_150: the owner's setting values, by extension id then key.
pub type Config = std::collections::BTreeMap<String, Map<String, Value>>;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Store {
    pub installed: Vec<Installed>,
    pub config: Config,
}
impl Store {
    /// Installed manifests, the enabled ids and setting values remembered
    /// in settings (values that no longer fit are dropped).
    pub fn new(manifests: Vec<Manifest>, enabled: &[String]) -> Self {
        Self::with_config(manifests, enabled, Config::new())
    }
    pub fn with_config(mut manifests: Vec<Manifest>, enabled: &[String], config: Config) -> Self {
        manifests.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        let mut s = Self {
            installed: manifests
                .into_iter()
                .map(|manifest| Installed { manifest, enabled: false })
                .collect(),
            config: Config::new(),
        };
        for (id, values) in config {
            for (key, value) in values {
                let _ = s.configure(&id, &key, value);
            }
        }
        for id in enabled {
            let _ = s.enable(id);
        }
        s
    }
    /// AWL_150: set one setting; refused when it isn't one of its values
    /// or the extension's checks fail with it.
    pub fn configure(&mut self, id: &str, key: &str, value: Value) -> Result<(), String> {
        let i = self.installed.iter().position(|i| i.manifest.id == id).ok_or("Not installed")?;
        let m = &self.installed[i].manifest;
        let setting = m.settings.iter().find(|s| s.key == key).ok_or("No such setting")?;
        if !setting.accepts(&value) {
            return Err(format!("{} can't be that", setting.label));
        }
        let mut values = self.config.get(id).cloned().unwrap_or_default();
        values.insert(key.to_owned(), value);
        let parsed = parse_with(&m.raw, &values)?;
        self.installed[i].manifest = parsed;
        self.config.insert(id.to_owned(), values);
        Ok(())
    }
    /// AWL_150: back to the extension's own defaults.
    pub fn reset(&mut self, id: &str) {
        self.config.remove(id);
        if let Some(i) = self.installed.iter_mut().find(|i| i.manifest.id == id) {
            if let Ok(m) = parse_with(&i.manifest.raw, &Map::new()) {
                i.manifest = m;
            }
        }
    }
    /// A setting's current value (the owner's, else the default).
    pub fn value(&self, id: &str, key: &str) -> Option<Value> {
        let m = &self.get(id)?.manifest;
        let s = m.settings.iter().find(|s| s.key == key)?;
        Some(self.config.get(id).and_then(|c| c.get(key)).cloned().unwrap_or_else(|| s.default.clone()))
    }
    pub fn get(&self, id: &str) -> Option<&Installed> {
        self.installed.iter().find(|i| i.manifest.id == id)
    }
    /// Enable `id`; another of the same type is disabled.
    pub fn enable(&mut self, id: &str) -> Result<(), &'static str> {
        let kind = self.get(id).ok_or("Not installed")?.manifest.kind;
        if !kind.supported() {
            return Err(LATER);
        }
        for i in &mut self.installed {
            if i.manifest.id == id {
                i.enabled = true;
            } else if kind.exclusive() && i.manifest.kind == kind {
                i.enabled = false;
            }
        }
        Ok(())
    }
    pub fn disable(&mut self, id: &str) {
        for i in &mut self.installed {
            if i.manifest.id == id {
                i.enabled = false;
            }
        }
    }
    /// Add or replace (an update keeps it enabled).
    pub fn insert(&mut self, manifest: Manifest) {
        let id = manifest.id.clone();
        let enabled = self.get(&id).is_some_and(|i| i.enabled);
        self.installed.retain(|i| i.manifest.id != id);
        self.installed.push(Installed { manifest, enabled: false });
        self.installed
            .sort_by(|a, b| a.manifest.name.to_lowercase().cmp(&b.manifest.name.to_lowercase()));
        if enabled {
            let _ = self.enable(&id);
        }
    }
    pub fn remove(&mut self, id: &str) {
        self.installed.retain(|i| i.manifest.id != id);
        self.config.remove(id);
    }
    pub fn enabled_ids(&self) -> Vec<String> {
        self.installed
            .iter()
            .filter(|i| i.enabled)
            .map(|i| i.manifest.id.clone())
            .collect()
    }
    pub fn active(&self) -> Active {
        let mut a = Active::default();
        for i in self.installed.iter().filter(|i| i.enabled) {
            let m = &i.manifest;
            if let Some(v) = &m.visual {
                a.visual = Some((m.id.clone(), v.clone()));
            }
            if let Some(p) = &m.pack {
                a.pack = Some((m.id.clone(), p.clone()));
            }
            if let Some(g) = &m.game {
                a.games.push((m.id.clone(), g.clone()));
            }
        }
        a
    }
}

/// The Extensions view's tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Installed,
    Browse,
}
/// One row's data (the app makes these from the store and the index).
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub version: String,
    pub description: String,
    pub installed: bool,
    pub enabled: bool,
    /// Installing or deleting now.
    pub busy: bool,
    /// AWL_150: its icon picture, and whether it has settings.
    pub icon: Option<Sprite>,
    pub settings: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Tab(Tab),
    /// Enable / Disable (Installed) or Install (Browse) on row `n`.
    Primary(usize),
    Delete(usize),
}
#[derive(Clone, Debug, PartialEq)]
pub struct RowView {
    pub rect: [f32; 4],
    /// AWL_150: the icon square, its picture or the type's glyph.
    pub icon_rect: [f32; 4],
    pub icon: Option<Sprite>,
    pub glyph: u16,
    pub id: String,
    pub name: String,
    /// "Visual · 1.0.0".
    pub detail: String,
    pub description: String,
    pub lit: bool,
    /// (rect, label, usable).
    pub primary: Option<([f32; 4], &'static str, bool)>,
    pub delete: Option<[f32; 4]>,
    /// Delete was pressed once: the button asks "Delete?".
    pub confirm: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ExtView {
    pub tabs: [[f32; 4]; 2],
    pub tab: Tab,
    pub rows: Vec<RowView>,
    /// Rows above and below the ones shown.
    pub above: usize,
    pub below: usize,
    pub note: Option<String>,
    pub hovered: Option<Hit>,
    pub pressed: Option<Hit>,
}
pub const ROW_H: f32 = 64.;
pub const ROW_GAP: f32 = 8.;
const TAB_H: f32 = 32.;
const TAB_W: f32 = 110.;
const BUTTON_W: f32 = 88.;
const BUTTON_H: f32 = 30.;
/// Items whose name (or type) holds the filter, case-insensitively.
pub fn filter<'a>(items: &'a [Item], query: &str) -> Vec<&'a Item> {
    let q = query.trim().to_lowercase();
    items
        .iter()
        .filter(|i| {
            q.is_empty() || i.name.to_lowercase().contains(&q) || i.kind.name().to_lowercase().contains(&q)
        })
        .collect()
}
/// How many rows fit between `top` and `bottom` (DIP).
pub fn capacity(top: f32, bottom: f32) -> usize {
    let body = bottom - (top + 12. + TAB_H + 12.);
    ((body + ROW_GAP) / (ROW_H + ROW_GAP)).floor().max(1.) as usize
}
impl ExtView {
    /// Lay out in DIP bounds, returned in pixels (`scale`). `first` is the
    /// first row shown; `confirm` the id whose Delete asks again.
    #[allow(clippy::too_many_arguments)]
    pub fn layout(
        items: &[&Item],
        tab: Tab,
        first: usize,
        confirm: Option<&str>,
        note: Option<String>,
        [left, right, top, bottom]: [f32; 4],
        scale: f32,
    ) -> Self {
        let px = |r: [f32; 4]| r.map(|v| v * scale);
        let (x0, x1) = (left + 16., right - 16.);
        let y0 = top + 12.;
        let tabs = [
            px([x0, y0, x0 + TAB_W, y0 + TAB_H]),
            px([x0 + TAB_W + 8., y0, x0 + 2. * TAB_W + 8., y0 + TAB_H]),
        ];
        let cap = capacity(top, bottom);
        let first = first.min(items.len().saturating_sub(cap));
        let mut y = y0 + TAB_H + 12.;
        let mut rows = Vec::new();
        for item in items.iter().skip(first).take(cap) {
            let r = [x0, y, x1, y + ROW_H];
            let by = y + (ROW_H - BUTTON_H) / 2.;
            let primary_r = [x1 - 12. - BUTTON_W, by, x1 - 12., by + BUTTON_H];
            let delete_r = [primary_r[0] - 8. - BUTTON_W, by, primary_r[0] - 8., by + BUTTON_H];
            let (primary, delete) = match tab {
                Tab::Installed => {
                    let label = if item.busy {
                        "Working…"
                    } else if !item.kind.supported() {
                        "Later"
                    } else if item.enabled {
                        "Disable"
                    } else {
                        "Enable"
                    };
                    let usable = !item.busy && item.kind.supported();
                    (Some((px(primary_r), label, usable)), (!item.busy).then(|| px(delete_r)))
                }
                Tab::Browse => {
                    let (label, usable) = if item.busy {
                        ("Installing…", false)
                    } else if item.installed {
                        ("Installed ✓", false)
                    } else {
                        ("Install", true)
                    };
                    (Some((px(primary_r), label, usable)), None)
                }
            };
            let mut description = item.description.clone();
            if tab == Tab::Installed && !item.kind.supported() {
                description = format!("{LATER} · {description}");
            }
            rows.push(RowView {
                rect: px(r),
                icon_rect: px([x0 + 12., y + (ROW_H - 40.) / 2., x0 + 52., y + (ROW_H + 40.) / 2.]),
                icon: item.icon.clone(),
                glyph: item.kind.glyph(),
                id: item.id.clone(),
                name: item.name.clone(),
                detail: format!("{} · {}", item.kind.name(), item.version),
                description,
                lit: item.enabled && tab == Tab::Installed,
                primary,
                delete,
                confirm: confirm == Some(item.id.as_str()),
            });
            y += ROW_H + ROW_GAP;
        }
        let shown = rows.len();
        Self {
            tabs,
            tab,
            rows,
            above: first,
            below: items.len() - first - shown,
            note,
            hovered: None,
            pressed: None,
        }
    }
    pub fn targets(&self) -> Vec<(Hit, [f32; 4])> {
        let mut t = vec![
            (Hit::Tab(Tab::Installed), self.tabs[0]),
            (Hit::Tab(Tab::Browse), self.tabs[1]),
        ];
        for (n, r) in self.rows.iter().enumerate() {
            if let Some((rect, _, true)) = r.primary {
                t.push((Hit::Primary(n), rect));
            }
            if let Some(rect) = r.delete {
                t.push((Hit::Delete(n), rect));
            }
        }
        t
    }
    pub fn hit(&self, x: f32, y: f32) -> Option<Hit> {
        self.targets()
            .into_iter()
            .find(|(_, r)| x >= r[0] && x < r[2] && y >= r[1] && y < r[3])
            .map(|(h, _)| h)
    }
}

/// AWL_150: one setting on the panel's settings page.
#[derive(Clone, Debug, PartialEq)]
pub struct SettingRow {
    pub key: String,
    pub label: String,
    pub kind: SettingKind,
    pub value: Value,
}
/// AWL_150: an extension's settings page (the app fills it).
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub id: String,
    pub name: String,
    pub rows: Vec<SettingRow>,
}
/// AWL_150: what a press on the top panel's Extensions tab asks for.
#[derive(Clone, Debug, PartialEq)]
pub enum PanelHit {
    Switch(String),
    Settings(String),
    Delete(String),
    /// Open Search's >Extensions on Browse.
    Browse,
    Back,
    Reset(String),
    Set(String, String, Value),
}
#[derive(Clone, Debug, PartialEq)]
pub struct PanelRow {
    pub id: String,
    pub rect: [f32; 4],
    pub icon_rect: [f32; 4],
    pub icon: Option<Sprite>,
    pub glyph: u16,
    pub name: String,
    pub detail: String,
    pub on: bool,
    /// The switch (None for types this Awl can't run yet).
    pub switch: Option<[f32; 4]>,
    pub settings: Option<[f32; 4]>,
    pub delete: [f32; 4],
    pub confirm: bool,
}
/// A control on a settings row: (rect, label, press, selected).
pub type Control = ([f32; 4], String, PanelHit, bool);
#[derive(Clone, Debug, PartialEq)]
pub struct SettingView {
    pub rect: [f32; 4],
    pub label: String,
    /// The value as text (a number between its − and +).
    pub value: Option<([f32; 4], String)>,
    pub controls: Vec<Control>,
    /// A toggle's switch and state.
    pub switch: Option<([f32; 4], bool)>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PanelView {
    pub title: ([f32; 4], String),
    /// Browse more (the list) or Reset (a settings page).
    pub action: ([f32; 4], String, PanelHit),
    pub back: Option<[f32; 4]>,
    pub rows: Vec<PanelRow>,
    pub settings: Vec<SettingView>,
    pub above: usize,
    pub below: usize,
    pub note: Option<([f32; 4], String)>,
    pub hover: Option<PanelHit>,
}
pub const PANEL_ROW_H: f64 = 52.;
const PANEL_HEAD_H: f64 = 34.;
/// Rows that fit the tab's area (DIP).
pub fn panel_capacity(area: [f64; 4]) -> usize {
    (((area[3] - area[1] - PANEL_HEAD_H - 8.) + 6.) / (PANEL_ROW_H + 6.)).floor().max(1.) as usize
}
/// Lay out the panel's Extensions tab in `area` (DIP) for `scale`.
#[allow(clippy::too_many_arguments)]
pub fn panel_view(
    items: &[Item],
    page: Option<&Page>,
    area: [f64; 4],
    first: usize,
    confirm: Option<&str>,
    note: Option<&str>,
    hover: Option<PanelHit>,
    scale: f32,
) -> PanelView {
    let s = f64::from(scale);
    let px = |r: [f64; 4]| r.map(|v| (v * s) as f32);
    let [l, t, r, b] = area;
    let head = [l, t, r, t + PANEL_HEAD_H];
    let action_r = [r - 140., t + 2., r, t + 30.];
    let mut out = PanelView {
        title: (px([l + 4., t, r - 150., t + 30.]), String::new()),
        action: (px(action_r), "Browse more".into(), PanelHit::Browse),
        back: None,
        rows: Vec::new(),
        settings: Vec::new(),
        above: 0,
        below: 0,
        note: None,
        hover,
    };
    let _ = head;
    let body_top = t + PANEL_HEAD_H + 8.;
    if let Some(page) = page {
        let back = [l, t + 2., l + 32., t + 30.];
        out.back = Some(px(back));
        out.title = (px([l + 40., t, r - 150., t + 30.]), format!("{} settings", page.name));
        out.action = (px(action_r), "Reset".into(), PanelHit::Reset(page.id.clone()));
        let cap = panel_capacity(area);
        let first = first.min(page.rows.len().saturating_sub(cap));
        let mut y = body_top;
        for row in page.rows.iter().skip(first).take(cap) {
            let rect = [l, y, r, y + PANEL_ROW_H];
            let cy = y + PANEL_ROW_H / 2.;
            let set = |v: Value| PanelHit::Set(page.id.clone(), row.key.clone(), v);
            let mut view = SettingView {
                rect: px(rect),
                label: row.label.clone(),
                value: None,
                controls: Vec::new(),
                switch: None,
            };
            match &row.kind {
                SettingKind::Choice(options) => {
                    // Pills from the right, at most what fits beside the label.
                    let mut x = r - 12.;
                    let mut pills = Vec::new();
                    for (label, value) in options.iter().rev() {
                        let w = (label.chars().count() as f64 * 7.4 + 26.).clamp(54., 140.);
                        if x - w < l + 190. {
                            break;
                        }
                        pills.push((px([x - w, cy - 14., x, cy + 14.]), label.clone(), set(value.clone()), *value == row.value));
                        x -= w + 6.;
                    }
                    pills.reverse();
                    view.controls = pills;
                }
                SettingKind::Number { .. } => {
                    let setting = Setting { key: row.key.clone(), label: row.label.clone(), kind: row.kind.clone(), default: Value::Null };
                    let plus = [r - 44., cy - 14., r - 12., cy + 14.];
                    let minus = [r - 156., cy - 14., r - 124., cy + 14.];
                    view.value = Some((px([minus[2], cy - 14., plus[0], cy + 14.]), setting.shown(&row.value)));
                    if let Some(v) = setting.stepped(&row.value, -1) {
                        view.controls.push((px(minus), "−".into(), set(v), false));
                    }
                    if let Some(v) = setting.stepped(&row.value, 1) {
                        view.controls.push((px(plus), "+".into(), set(v), false));
                    }
                }
                SettingKind::Toggle { .. } => {
                    let on = row.value.as_bool() == Some(true);
                    let sw = [r - 60., cy - 12., r - 12., cy + 12.];
                    view.switch = Some((px(sw), on));
                    view.controls.push((px(sw), String::new(), set(Value::Bool(!on)), on));
                }
            }
            out.settings.push(view);
            y += PANEL_ROW_H + 6.;
        }
        out.above = first;
        out.below = page.rows.len() - first - out.settings.len();
        if page.rows.is_empty() {
            out.note = Some((px([l, body_top, r, body_top + 40.]), "This extension has no settings".into()));
        }
    } else {
        out.title.1 = format!("Installed extensions · {}", items.len());
        let cap = panel_capacity(area);
        let first = first.min(items.len().saturating_sub(cap));
        let mut y = body_top;
        for item in items.iter().skip(first).take(cap) {
            let rect = [l, y, r, y + PANEL_ROW_H];
            let cy = y + PANEL_ROW_H / 2.;
            let delete = [r - 92., cy - 14., r - 12., cy + 14.];
            let settings = [delete[0] - 88., cy - 14., delete[0] - 8., cy + 14.];
            let switch = [settings[0] - 60., cy - 12., settings[0] - 12., cy + 12.];
            let mut detail = format!("{} · {}", item.kind.name(), item.version);
            if !item.kind.supported() {
                detail = format!("{detail} · {LATER}");
            }
            out.rows.push(PanelRow {
                id: item.id.clone(),
                rect: px(rect),
                icon_rect: px([l + 10., cy - 16., l + 42., cy + 16.]),
                icon: item.icon.clone(),
                glyph: item.kind.glyph(),
                name: item.name.clone(),
                detail,
                on: item.enabled,
                switch: item.kind.supported().then(|| px(switch)),
                settings: item.settings.then(|| px(settings)),
                delete: px(delete),
                confirm: confirm == Some(item.id.as_str()),
            });
            y += PANEL_ROW_H + 6.;
        }
        out.above = first;
        out.below = items.len() - first - out.rows.len();
        if items.is_empty() {
            out.note = Some((
                px([l, body_top, r, body_top + 60.]),
                "No extensions yet — Browse more to find themes, packs and games".into(),
            ));
        }
    }
    if let Some(n) = note {
        out.note = Some((px([l, b - 24., r, b]), n.to_owned()));
    }
    out
}
impl PanelView {
    pub fn targets(&self) -> Vec<(PanelHit, [f32; 4])> {
        let mut t = vec![(self.action.2.clone(), self.action.0)];
        if let Some(b) = self.back {
            t.push((PanelHit::Back, b));
        }
        for r in &self.rows {
            if let Some(sw) = r.switch {
                t.push((PanelHit::Switch(r.id.clone()), sw));
            }
            if let Some(st) = r.settings {
                t.push((PanelHit::Settings(r.id.clone()), st));
            }
            t.push((PanelHit::Delete(r.id.clone()), r.delete));
        }
        for v in &self.settings {
            for c in &v.controls {
                t.push((c.2.clone(), c.0));
            }
        }
        t
    }
    pub fn hit(&self, x: f32, y: f32) -> Option<PanelHit> {
        self.targets()
            .into_iter()
            .find(|(_, r)| x >= r[0] && x < r[2] && y >= r[1] && y < r[3])
            .map(|(h, _)| h)
    }
}
/// AWL_150: the panel tab's state: rows and page from the app, and the
/// presses waiting for it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PanelState {
    pub items: Vec<Item>,
    pub page: Option<Page>,
    pub first: usize,
    pub confirm: Option<String>,
    pub note: Option<String>,
    pub hover: Option<PanelHit>,
    pub actions: Vec<PanelHit>,
}
impl PanelState {
    pub fn view(&self, area: [f64; 4], scale: f32) -> PanelView {
        panel_view(
            &self.items,
            self.page.as_ref(),
            area,
            self.first,
            self.confirm.as_deref(),
            self.note.as_deref(),
            self.hover.clone(),
            scale,
        )
    }
    /// A press at DIP `(x, y)`: Delete asks once more, Back and Settings
    /// change the page; the rest wait in `actions` for the app.
    pub fn press(&mut self, area: [f64; 4], x: f64, y: f64) -> bool {
        let Some(hit) = self.view(area, 1.).hit(x as f32, y as f32) else {
            self.confirm = None;
            return false;
        };
        match &hit {
            PanelHit::Delete(id) if self.confirm.as_deref() != Some(id.as_str()) => {
                self.confirm = Some(id.clone());
                return true;
            }
            PanelHit::Back => {
                self.page = None;
                self.first = 0;
            }
            PanelHit::Settings(_) => self.first = 0,
            _ => {}
        }
        self.confirm = None;
        self.actions.push(hit);
        true
    }
    /// Hover at DIP `(x, y)`: whether the lit target changed.
    pub fn hover_at(&mut self, area: [f64; 4], x: f64, y: f64) -> bool {
        let h = self.view(area, 1.).hit(x as f32, y as f32);
        std::mem::replace(&mut self.hover, h.clone()) != h
    }
    pub fn wheel(&mut self, area: [f64; 4], notches: f64) -> bool {
        let count = self.page.as_ref().map_or(self.items.len(), |p| p.rows.len());
        let cap = panel_capacity(area);
        let max = count.saturating_sub(cap);
        let next = (self.first as i64 - notches.signum() as i64).clamp(0, max as i64) as usize;
        std::mem::replace(&mut self.first, next) != next
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const VISUAL: &str = r##"{"id":"midnight","name":"Midnight","version":"1.0.0","type":"visual",
        "author":"Awl","description":"Dark blue glass",
        "visual":{"colors":{"border":"#0b0f1a","hover":"#3a4a6a","text":"#e8ecf5"},
        "thickness":20,"corner_radius":36,"box_radius":10,"window_radius":12,"blend":50,"frost":0.7,"contrast":1.2}}"##;
    const PACK: &str = r##"{"id":"bahn","name":"Bahnschrift","version":"0.1.0","type":"pack",
        "pack":{"font":"Bahnschrift","icon_font_file":"fonts/icons.ttf","icons":{"E721":"icons/search.png"}}}"##;
    fn with(field: &str, value: &str) -> String {
        let mut v: Value = serde_json::from_str(VISUAL).unwrap();
        let parts: Vec<&str> = field.split('.').collect();
        let mut at = &mut v;
        for p in &parts[..parts.len() - 1] {
            at = at.get_mut(*p).unwrap();
        }
        at[parts[parts.len() - 1]] = serde_json::from_str(value).unwrap();
        v.to_string()
    }
    /// AWL_149 X1: good manifests parse; bad ones are refused with a reason.
    #[test]
    fn x1_manifests() {
        let m = parse_manifest(VISUAL).unwrap();
        assert_eq!((m.id.as_str(), m.kind, m.version.as_str()), ("midnight", Kind::Visual, "1.0.0"));
        let v = m.visual.unwrap();
        assert_eq!(v.thickness, Some(20.));
        assert_eq!(v.frost, Some(0.7));
        let b = v.border.unwrap();
        assert!((b[0] - 11. / 255.).abs() < 1e-6 && b[3] == 1.);
        let p = parse_manifest(PACK).unwrap().pack.unwrap();
        assert_eq!(p.font.as_deref(), Some("Bahnschrift"));
        assert_eq!(p.icons, vec![(0xE721, "icons/search.png".to_string())]);
        for kind in ["animation", "core"] {
            let src = format!(r#"{{"id":"x","name":"X","version":"1.0.0","type":"{kind}"}}"#);
            assert_eq!(parse_manifest(&src).unwrap().kind.supported(), false);
        }
        let bad = [
            with("id", r#""Bad Id""#),
            with("id", r#""../up""#),
            with("type", r#""theme""#),
            with("version", r#""1.0""#),
            with("name", &format!("{:?}", "n".repeat(41))),
            with("visual.thickness", "200"),
            with("visual.frost", "-1"),
            with("visual.colors.border", r#""blue""#),
            PACK.replace("fonts/icons.ttf", "../icons.ttf"),
            PACK.replace("fonts/icons.ttf", "C:/fonts/icons.ttf"),
            PACK.replace("fonts/icons.ttf", "fonts/icons.exe"),
            PACK.replace("icons/search.png", "icons/search.svg"),
            PACK.replace("E721", "41"),
            "not json".to_string(),
        ];
        for b in &bad {
            assert!(parse_manifest(b).is_err(), "accepted: {b}");
        }
        assert!(check_path("icons/a.png").is_ok());
        for p in ["/a.png", "a\\b.png", "a/../b.png", "./a.png", "a.dll", "a", "a b.png"] {
            assert!(check_path(p).is_err(), "{p}");
        }
    }
    /// AWL_149 X2: the index: good entries kept in order, bad ones skipped.
    #[test]
    fn x2_index() {
        let src = r#"{"extensions":[
            {"id":"midnight","name":"Midnight","version":"1.0.0","type":"visual","files":["extension.json"]},
            {"id":"bad","name":"Bad","version":"1.0.0","type":"visual","files":["../x.json","extension.json"]},
            {"id":"nomanifest","name":"No","version":"1.0.0","type":"pack","files":["a.png"]},
            {"id":"midnight","name":"Again","version":"1.0.1","type":"visual","files":["extension.json"]},
            {"id":"bahn","name":"Bahnschrift","version":"0.1.0","type":"pack","files":["extension.json","icons/search.png"]}
        ]}"#;
        let list = parse_index(src).unwrap();
        let ids: Vec<&str> = list.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, ["midnight", "bahn"]);
        assert_eq!(list[1].files.len(), 2);
        assert!(parse_index("{}").is_err());
        assert!(parse_index("<html>").is_err());
    }
    /// AWL_149 X3: enable rules, one visual and one pack, later types
    /// refused, delete, and the active set.
    #[test]
    fn x3_rules() {
        let m = |src: &str| parse_manifest(src).unwrap();
        let other = VISUAL.replace("\"midnight\"", "\"dawn\"").replace("\"Midnight\"", "\"Dawn\"");
        let core = r#"{"id":"timer","name":"Timer","version":"1.0.0","type":"core"}"#;
        let mut s = Store::new(
            vec![m(VISUAL), m(&other), m(PACK), m(core)],
            &["midnight".into(), "bahn".into(), "timer".into(), "gone".into()],
        );
        assert_eq!(s.enabled_ids(), ["bahn", "midnight"], "sorted by name; unknown and later dropped");
        assert_eq!(s.enable("timer"), Err(LATER));
        s.enable("dawn").unwrap();
        assert_eq!(s.enabled_ids(), ["bahn", "dawn"], "one visual at a time");
        let a = s.active();
        assert_eq!(a.visual.as_ref().map(|v| v.0.as_str()), Some("dawn"));
        assert_eq!(a.pack.as_ref().map(|p| p.0.as_str()), Some("bahn"));
        s.insert(m(&other.replace("1.0.0", "1.1.0")));
        assert_eq!(s.enabled_ids(), ["bahn", "dawn"], "an update stays enabled");
        s.disable("bahn");
        assert!(s.active().pack.is_none());
        s.remove("dawn");
        assert!(s.active().visual.is_none());
        assert_eq!(s.installed.len(), 3);
        // The view: rows, buttons, hits.
        let items = vec![
            Item { id: "midnight".into(), name: "Midnight".into(), kind: Kind::Visual, version: "1.0.0".into(), description: "d".into(), installed: true, enabled: true, busy: false, icon: None, settings: false },
            Item { id: "timer".into(), name: "Timer".into(), kind: Kind::Core, version: "1.0.0".into(), description: "t".into(), installed: true, enabled: false, busy: false, icon: None, settings: false },
        ];
        let shown = filter(&items, "");
        let v = ExtView::layout(&shown, Tab::Installed, 0, Some("timer"), None, [0., 800., 0., 600.], 1.);
        assert_eq!(v.rows[0].primary.unwrap().1, "Disable");
        assert_eq!(v.rows[1].primary.unwrap().1, "Later");
        assert!(v.rows[1].description.starts_with(LATER));
        assert!(v.rows[1].confirm);
        let p = v.rows[0].primary.unwrap().0;
        assert_eq!(v.hit(p[0] + 1., p[1] + 1.), Some(Hit::Primary(0)));
        let later = v.rows[1].primary.unwrap().0;
        assert_eq!(v.hit(later[0] + 1., later[1] + 1.), None, "Later isn't a button");
        let d = v.rows[1].delete.unwrap();
        assert_eq!(v.hit(d[0] + 1., d[1] + 1.), Some(Hit::Delete(1)));
        assert_eq!(v.hit(v.tabs[1][0] + 1., v.tabs[1][1] + 1.), Some(Hit::Tab(Tab::Browse)));
        assert_eq!(filter(&items, "core").len(), 1, "filters by type too");
        let b = ExtView::layout(&shown, Tab::Browse, 0, None, None, [0., 800., 0., 600.], 1.);
        assert_eq!(b.rows[0].primary.unwrap().1, "Installed ✓");
        assert!(b.rows[0].delete.is_none());
        // Many rows: only what fits, with counts.
        let many: Vec<Item> = (0..30).map(|n| Item { id: format!("e{n}"), ..items[0].clone() }).collect();
        let refs = filter(&many, "");
        let v = ExtView::layout(&refs, Tab::Installed, 5, None, None, [0., 800., 0., 400.], 1.);
        assert_eq!(v.above + v.rows.len() + v.below, 30);
        assert!(v.rows.last().unwrap().rect[3] <= 400.);
    }
    const GAME: &str = r##"{"id":"space-dash","name":"Space Dash","version":"1.0.0","type":"game",
        "icon":"icon.png",
        "game":{"template":"runner","pace":1.1,"colors":{"player":"#78dcff"},"sprites":{"player":"ship.png"}},
        "settings":[
          {"key":"pace","label":"Speed","type":"number","min":0.8,"max":1.6,"step":0.1,"default":1.1},
          {"key":"sprites.player","label":"Ship picture","type":"toggle","default":true,"on":"ship.png","off":null},
          {"key":"colors.player","label":"Colour","type":"choice","default":"#78dcff",
           "options":[{"label":"Sky","value":"#78dcff"},{"label":"Rose","value":"#ff78aa"}]}
        ]}"##;
    /// AWL_150 Y1: icons, settings and games parse; bad ones are refused.
    #[test]
    fn y1_icons_settings_games() {
        let m = parse_manifest(GAME).unwrap();
        assert_eq!(m.icon.as_deref(), Some("icon.png"));
        assert_eq!(m.settings.len(), 3);
        let g = m.game.unwrap();
        assert_eq!((g.template, g.pace, g.title.as_str()), (Template::Runner, 1.1, "SPACE DASH"));
        assert_eq!(g.sprites[0].as_deref(), Some("ship.png"));
        assert!(Kind::Game.supported() && !Kind::Game.exclusive());
        let set = |from: &str, to: &str| {
            assert!(GAME.contains(from), "{from}");
            GAME.replacen(from, to, 1)
        };
        let bad = [
            set(r#""icon":"icon.png""#, r#""icon":"../icon.png""#),
            set(r#""icon":"icon.png""#, r#""icon":"icon.ttf""#),
            set(r#""template":"runner""#, r#""template":"tetris""#),
            r#"{"id":"g","name":"G","version":"1.0.0","type":"game","game":{"template":"snake","pace":5}}"#.to_string(),
            set(r#""sprites":{"player":"ship.png"}"#, r#""sprites":{"player":"ship.png","hazard":"rock.exe"}"#),
            set(r#""on":"ship.png""#, r#""on":"ship.exe""#),
            set(r#""key":"pace""#, r#""key":"../pace""#),
            set(r#""key":"pace""#, r#""key":"Pace""#),
            // A default outside the section's limits.
            set(r#""min":0.8,"max":1.6,"step":0.1,"default":1.1"#, r#""min":0.8,"max":3,"step":0.1,"default":3"#),
            // A default that isn't one of the options.
            set(r##""default":"#78dcff""##, r##""default":"#000000""##),
            set(r#""type":"number""#, r#""type":"slider""#),
            set(r#""min":0.8,"max":1.6"#, r#""min":1.6,"max":0.8"#),
        ];
        for b in &bad {
            assert!(parse_manifest(b).is_err(), "accepted: {b}");
        }
        let many: Vec<String> = (0..13)
            .map(|k| format!(r#"{{"key":"k{k}","label":"K","type":"toggle","default":false}}"#))
            .collect();
        let too_many = format!(r#"{{"id":"x","name":"X","version":"1.0.0","type":"visual","settings":[{}]}}"#, many.join(","));
        assert!(parse_manifest(&too_many).is_err(), "more than 12 settings");
        let options: Vec<String> = (0..9).map(|k| format!(r#"{{"label":"o{k}","value":{k}}}"#)).collect();
        let too_wide = format!(
            r#"{{"id":"x","name":"X","version":"1.0.0","type":"visual","settings":[{{"key":"frost","label":"F","type":"choice","default":0,"options":[{}]}}]}}"#,
            options.join(",")
        );
        assert!(parse_manifest(&too_wide).is_err(), "more than 8 options");
        // The index: an icon must be one of the files.
        let idx = r#"{"extensions":[
            {"id":"a","name":"A","version":"1.0.0","type":"game","icon":"icon.png","files":["extension.json","icon.png"]},
            {"id":"b","name":"B","version":"1.0.0","type":"game","icon":"icon.png","files":["extension.json"]}]}"#;
        let list = parse_index(idx).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].icon.as_deref(), Some("icon.png"));
    }
    /// AWL_150 Y2: settings change the extension, are refused outside their
    /// values, survive a new store, and reset; many games are on at once.
    #[test]
    fn y2_settings_and_games_on_together() {
        let game = parse_manifest(GAME).unwrap();
        let snake = parse_manifest(
            r#"{"id":"neon","name":"Neon","version":"1.0.0","type":"game","game":{"template":"snake"}}"#,
        )
        .unwrap();
        let mut s = Store::new(vec![game, snake, parse_manifest(VISUAL).unwrap()], &[]);
        s.configure("space-dash", "pace", serde_json::json!(1.5)).unwrap();
        s.configure("space-dash", "sprites.player", serde_json::json!(false)).unwrap();
        s.configure("space-dash", "colors.player", serde_json::json!("#ff78aa")).unwrap();
        let g = s.get("space-dash").unwrap().manifest.game.clone().unwrap();
        assert_eq!(g.pace, 1.5);
        assert_eq!(g.sprites[0], None, "the toggle's off value");
        assert_eq!(g.player, color("#ff78aa"));
        assert!(s.configure("space-dash", "pace", serde_json::json!(9)).is_err(), "out of range");
        assert!(s.configure("space-dash", "colors.player", serde_json::json!("#123456")).is_err(), "not an option");
        assert!(s.configure("space-dash", "nope", serde_json::json!(1)).is_err());
        assert!(s.configure("midnight", "frost", serde_json::json!(0.5)).is_err(), "midnight has no settings");
        assert_eq!(s.value("space-dash", "pace"), Some(serde_json::json!(1.5)));
        // Reload with the saved values.
        let saved = s.config.clone();
        let mut again = Store::with_config(
            vec![parse_manifest(GAME).unwrap()],
            &["space-dash".into()],
            saved,
        );
        assert_eq!(again.get("space-dash").unwrap().manifest.game.as_ref().unwrap().pace, 1.5);
        // A saved value that no longer fits is dropped.
        let mut stale = Config::new();
        stale.insert("space-dash".into(), [("pace".to_string(), serde_json::json!(7))].into_iter().collect());
        let fresh = Store::with_config(vec![parse_manifest(GAME).unwrap()], &[], stale);
        assert_eq!(fresh.get("space-dash").unwrap().manifest.game.as_ref().unwrap().pace, 1.1);
        assert!(fresh.config.is_empty());
        again.reset("space-dash");
        assert_eq!(again.get("space-dash").unwrap().manifest.game.as_ref().unwrap().pace, 1.1);
        assert!(again.config.is_empty());
        // Games: any number on; visuals: one.
        s.enable("space-dash").unwrap();
        s.enable("neon").unwrap();
        s.enable("midnight").unwrap();
        let a = s.active();
        assert_eq!(a.games.len(), 2);
        assert!(a.visual.is_some());
        // Stepping a number stays on its steps and in range.
        let st = &s.get("space-dash").unwrap().manifest.settings[0];
        assert_eq!(st.stepped(&serde_json::json!(1.5), 1), Some(serde_json::json!(1.6)));
        assert_eq!(st.stepped(&serde_json::json!(1.6), 1), Some(serde_json::json!(1.6)));
        assert_eq!(st.stepped(&serde_json::json!(0.8), -1), Some(serde_json::json!(0.8)));
        assert_eq!(st.shown(&serde_json::json!(1.2)), "1.20");
    }
    /// AWL_150 Y4: the panel's Extensions tab: rows, switch, settings,
    /// delete twice, browse, and a settings page's controls.
    #[test]
    fn y4_panel_tab() {
        let item = |id: &str, kind: Kind, settings: bool| Item {
            id: id.into(),
            name: id.into(),
            kind,
            version: "1.0.0".into(),
            description: String::new(),
            installed: true,
            enabled: false,
            busy: false,
            icon: None,
            settings,
        };
        let area = [0., 0., 700., 286.];
        let mut st = PanelState {
            items: vec![item("space-dash", Kind::Game, true), item("timer", Kind::Core, false)],
            ..Default::default()
        };
        let v = st.view(area, 1.);
        assert_eq!(v.rows.len(), 2);
        assert!(v.rows[0].settings.is_some() && v.rows[1].settings.is_none());
        assert!(v.rows[1].switch.is_none(), "core can't be switched on yet");
        let c = |r: [f32; 4]| (f64::from(r[0] + r[2]) / 2., f64::from(r[1] + r[3]) / 2.);
        let (x, y) = c(v.rows[0].switch.unwrap());
        assert!(st.press(area, x, y));
        assert_eq!(st.actions, [PanelHit::Switch("space-dash".into())]);
        let (x, y) = c(v.rows[1].delete);
        st.press(area, x, y);
        assert_eq!(st.confirm.as_deref(), Some("timer"), "Delete asks once more");
        assert_eq!(st.actions.len(), 1);
        st.press(area, x, y);
        assert_eq!(st.actions[1], PanelHit::Delete("timer".into()));
        let (x, y) = c(v.action.0);
        st.press(area, x, y);
        assert_eq!(st.actions[2], PanelHit::Browse);
        let (x, y) = c(v.rows[0].settings.unwrap());
        st.press(area, x, y);
        assert_eq!(st.actions[3], PanelHit::Settings("space-dash".into()));
        // The settings page (the app fills it).
        let m = parse_manifest(GAME).unwrap();
        st.page = Some(Page {
            id: "space-dash".into(),
            name: "Space Dash".into(),
            rows: m
                .settings
                .iter()
                .map(|s| SettingRow { key: s.key.clone(), label: s.label.clone(), kind: s.kind.clone(), value: s.default.clone() })
                .collect(),
        });
        st.actions.clear();
        let v = st.view(area, 1.);
        assert_eq!(v.action.2, PanelHit::Reset("space-dash".into()));
        assert_eq!(v.settings.len(), 3);
        assert_eq!(v.settings[0].value.as_ref().unwrap().1, "1.10");
        let plus = v.settings[0].controls.iter().find(|c| c.1 == "+").unwrap();
        let (x, y) = c(plus.0);
        st.press(area, x, y);
        let (x, y) = c(v.settings[1].switch.unwrap().0);
        st.press(area, x, y);
        let rose = v.settings[2].controls.iter().find(|c| c.1 == "Rose").unwrap();
        assert!(!rose.3 && v.settings[2].controls[0].3, "the current option is lit");
        let (x, y) = c(rose.0);
        st.press(area, x, y);
        let id = || "space-dash".to_string();
        assert_eq!(
            st.actions,
            [
                PanelHit::Set(id(), "pace".into(), serde_json::json!(1.2)),
                PanelHit::Set(id(), "sprites.player".into(), serde_json::json!(false)),
                PanelHit::Set(id(), "colors.player".into(), serde_json::json!("#ff78aa")),
            ]
        );
        let (x, y) = c(v.back.unwrap());
        st.press(area, x, y);
        assert!(st.page.is_none() && st.actions.last() == Some(&PanelHit::Back));
        // Many rows scroll by wheel.
        st.items = (0..12).map(|k| item(&format!("e{k}"), Kind::Visual, false)).collect();
        let cap = panel_capacity(area);
        assert!(st.wheel(area, -1.));
        let v = st.view(area, 1.);
        assert_eq!((v.above, v.rows.len(), v.below), (1, cap, 12 - cap - 1));
        assert!(v.rows.last().unwrap().rect[3] as f64 <= area[3]);
    }

}
