//! AWL_152: core extensions. The manifest's `core` section (script,
//! permissions, sections and where they go), the widget trees scripts
//! return, and one CPU f64 layout and hit-test for every placement.
//! Pure: no script runs here (the app's runtime does that).
use crate::Edge;
use serde_json::{Map, Value};

pub const MAX_SECTIONS: usize = 4;
pub const MAX_WIDGETS: usize = 200;
pub const MAX_DEPTH: usize = 8;
pub const MAX_TEXT: usize = 500;
/// Top-panel tabs and drawer pages extensions may add, all together.
pub const MAX_TABS: usize = 3;
pub const MAX_PAGES: usize = 3;
pub const SCRIPT_MAX: u64 = 256 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Permission {
    Device,
    Files,
    Input,
}
impl Permission {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "device" => Self::Device,
            "files" => Self::Files,
            "input" => Self::Input,
            _ => return None,
        })
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Device => "device",
            Self::Files => "files",
            Self::Input => "input",
        }
    }
    /// How the permission is named when asking.
    pub fn label(self) -> &'static str {
        match self {
            Self::Device => "device data",
            Self::Files => "files",
            Self::Input => "keyboard",
        }
    }
}
/// "Allow device data, files and keyboard?"
pub fn ask_text(perms: &[Permission]) -> String {
    let names: Vec<&str> = perms.iter().map(|p| p.label()).collect();
    let list = match names.len() {
        0 => String::new(),
        1 => names[0].to_owned(),
        n => format!("{} and {}", names[..n - 1].join(", "), names[n - 1]),
    };
    format!("Allow {list}?")
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// A top-panel tab.
    Tab,
    /// A page in the right-edge drawer (the side panel).
    Drawer,
    /// A free section on the border: its side, centre along it (0..1),
    /// length along it and depth into the screen (DIP).
    Border { side: Edge, at: f64, length: f64, depth: f64 },
}
#[derive(Clone, Debug, PartialEq)]
pub struct SectionDef {
    pub id: String,
    pub title: String,
    pub place: Place,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Core {
    pub script: Option<String>,
    pub permissions: Vec<Permission>,
    pub sections: Vec<SectionDef>,
}
fn num(v: &Value, key: &str, lo: f64, hi: f64, default: f64) -> Result<f64, String> {
    match v.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(n) => n
            .as_f64()
            .filter(|x| x.is_finite() && (lo..=hi).contains(x))
            .ok_or_else(|| format!("{key} must be a number from {lo} to {hi}")),
    }
}
fn short_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 24 && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
/// The manifest's `core` section (C1).
pub fn parse(v: &Value) -> Result<Core, String> {
    if v.is_null() {
        return Ok(Core::default());
    }
    let o = v.as_object().ok_or("core must be an object")?;
    let script = match o.get("script") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => {
            crate::extensions::check_path(s)?;
            if !s.to_ascii_lowercase().ends_with(".rhai") {
                return Err("script must be a .rhai file".into());
            }
            Some(s.clone())
        }
        Some(_) => return Err("script must be a file name".into()),
    };
    let mut permissions = Vec::new();
    for p in o.get("permissions").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]) {
        let name = p.as_str().unwrap_or("");
        let perm = Permission::parse(name).ok_or_else(|| format!("unknown permission {name:?}"))?;
        if !permissions.contains(&perm) {
            permissions.push(perm);
        }
    }
    if o.get("permissions").is_some_and(|p| !p.is_array() && !p.is_null()) {
        return Err("permissions must be a list".into());
    }
    permissions.sort();
    let mut sections = Vec::new();
    let list = match o.get("sections") {
        None | Some(Value::Null) => &[][..],
        Some(Value::Array(a)) => a.as_slice(),
        Some(_) => return Err("sections must be a list".into()),
    };
    if list.len() > MAX_SECTIONS {
        return Err(format!("at most {MAX_SECTIONS} sections"));
    }
    for s in list {
        let id = s.get("id").and_then(Value::as_str).unwrap_or("");
        if !short_id(id) {
            return Err("section ids are lowercase letters, digits and -".into());
        }
        if sections.iter().any(|d: &SectionDef| d.id == id) {
            return Err(format!("two sections are called {id:?}"));
        }
        let title = s.get("title").and_then(Value::as_str).unwrap_or("");
        if title.is_empty() || title.chars().count() > 24 {
            return Err("section titles are 1 to 24 characters".into());
        }
        let place = match s.get("place").and_then(Value::as_str) {
            Some("tab") => Place::Tab,
            Some("drawer") => Place::Drawer,
            Some("border") => Place::Border {
                side: match s.get("side").and_then(Value::as_str) {
                    Some("left") => Edge::Left,
                    Some("right") => Edge::Right,
                    Some("top") => Edge::Top,
                    Some("bottom") => Edge::Bottom,
                    _ => return Err("side must be left, right, top or bottom".into()),
                },
                at: num(s, "at", 0., 1., 0.5)?,
                length: num(s, "length", 60., 480., 200.)?,
                depth: num(s, "depth", 40., 320., 80.)?,
            },
            _ => return Err("place must be tab, drawer or border".into()),
        };
        sections.push(SectionDef { id: id.to_owned(), title: title.to_owned(), place });
    }
    Ok(Core { script, permissions, sections })
}
/// The border section's id in the overlay's section list.
pub fn section_id(ext: &str, section: &str) -> String {
    format!("__ext:{ext}:{section}")
}
/// A border section on a `w`×`h` (DIP) monitor, kept on the screen.
pub fn border_section(ext: &str, def: &SectionDef, w: f64, h: f64) -> Option<crate::Section> {
    let Place::Border { side, at, length, depth } = def.place else {
        return None;
    };
    let along = if matches!(side, Edge::Top | Edge::Bottom) { w } else { h };
    let length = length.min(along - 40.).max(20.);
    let from = (at * along - length / 2.).clamp(20., (along - 20. - length).max(20.));
    Some(crate::Section {
        id: section_id(ext, &def.id),
        edge: side,
        from,
        to: from + length,
        depth,
        corner_radius: 16.,
        label: String::new(),
    })
}
/// Border slots' ids: MAX_SECTIONS fixed slots keep the overlay's section
/// list one length; an empty slot has no depth.
pub const SLOT_PREFIX: &str = "__extslot:";
/// Put the border slots at the front of `sections`, shaped like `borders`
/// (in order); slots past them are empty.
pub fn reserve(sections: &mut Vec<crate::Section>, borders: &[crate::Section]) {
    for k in 0..MAX_SECTIONS {
        let id = format!("{SLOT_PREFIX}{k}");
        let shape = match borders.get(k) {
            Some(b) => crate::Section { id: id.clone(), ..b.clone() },
            None => crate::Section {
                id: id.clone(),
                edge: Edge::Top,
                from: 0.,
                to: 2.,
                depth: 0.,
                corner_radius: 16.,
                label: String::new(),
            },
        };
        match sections.iter_mut().find(|s| s.id == id) {
            Some(s) => *s = shape,
            None => sections.insert(k, shape),
        }
    }
}
/// The inside of a border section where its widgets go (DIP): the part
/// past the border's `outset`, inset by a margin.
pub fn border_content(s: &crate::Section, w: f64, h: f64, outset: f64) -> [f64; 4] {
    let m = 10.;
    match s.edge {
        Edge::Left => [outset + m, s.from + m, s.depth - m, s.to - m],
        Edge::Right => [w - s.depth + m, s.from + m, w - outset - m, s.to - m],
        Edge::Top => [s.from + m, outset + m, s.to - m, s.depth - m],
        Edge::Bottom => [s.from + m, h - s.depth + m, s.to - m, h - outset - m],
    }
}

// ---- Widgets ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Small,
    Body,
    Title,
    Big,
}
impl Style {
    pub fn size(self) -> f64 {
        match self {
            Self::Small => 11.,
            Self::Body => 13.,
            Self::Title => 17.,
            Self::Big => 30.,
        }
    }
    fn line(self) -> f64 {
        (self.size() * 1.45).ceil()
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Widget {
    Text { text: String, style: Style },
    Row(Vec<Widget>),
    Column(Vec<Widget>),
    Button { id: String, label: String },
    Toggle { id: String, label: String, on: bool },
    Bar { value: f64, label: String },
    Value { label: String, value: String },
    Input { id: String, value: String, hint: String },
    Image { file: String, size: f64 },
    Space(f64),
}
fn clip(s: &str) -> String {
    s.chars().take(MAX_TEXT).collect()
}
fn field(v: &Value, k: &str) -> String {
    match v.get(k) {
        Some(Value::String(s)) => clip(s),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}
/// A script's widget tree; `cut` says limits were hit (C3). Unknown or
/// broken widgets are skipped.
pub fn widgets(v: &Value) -> (Widget, bool) {
    let mut count = 0;
    let mut cut = false;
    let w = widget(v, 0, &mut count, &mut cut).unwrap_or(Widget::Column(Vec::new()));
    (w, cut)
}
fn widget(v: &Value, depth: usize, count: &mut usize, cut: &mut bool) -> Option<Widget> {
    if depth >= MAX_DEPTH || *count >= MAX_WIDGETS {
        *cut = true;
        return None;
    }
    // A bare list is a column; a bare string is body text.
    if let Value::Array(items) = v {
        return Some(Widget::Column(children(items, depth, count, cut)));
    }
    if let Value::String(s) = v {
        *count += 1;
        return Some(Widget::Text { text: clip(s), style: Style::Body });
    }
    let kind = v.get("type").and_then(Value::as_str)?;
    *count += 1;
    if v.get("text").and_then(Value::as_str).is_some_and(|t| t.chars().count() > MAX_TEXT) {
        *cut = true;
    }
    let id = || {
        let id = field(v, "id");
        (!id.is_empty() && id.chars().count() <= 40).then_some(id)
    };
    Some(match kind {
        "text" => Widget::Text {
            text: field(v, "text"),
            style: match v.get("style").and_then(Value::as_str) {
                Some("small") => Style::Small,
                Some("title") => Style::Title,
                Some("big") => Style::Big,
                _ => Style::Body,
            },
        },
        "row" | "column" => {
            let items = v.get("children").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
            let c = children(items, depth, count, cut);
            if kind == "row" { Widget::Row(c) } else { Widget::Column(c) }
        }
        "button" => Widget::Button { id: id()?, label: field(v, "label") },
        "toggle" => Widget::Toggle { id: id()?, label: field(v, "label"), on: v.get("on").and_then(Value::as_bool).unwrap_or(false) },
        "bar" => Widget::Bar {
            value: v.get("value").and_then(Value::as_f64).filter(|x| x.is_finite()).unwrap_or(0.).clamp(0., 1.),
            label: field(v, "label"),
        },
        "value" => Widget::Value { label: field(v, "label"), value: field(v, "value") },
        "input" => Widget::Input { id: id()?, value: field(v, "value"), hint: field(v, "hint") },
        "image" => {
            let file = field(v, "file");
            crate::extensions::check_path(&file).ok()?;
            if !file.to_ascii_lowercase().ends_with(".png") {
                return None;
            }
            Widget::Image { file, size: v.get("size").and_then(Value::as_f64).unwrap_or(48.).clamp(12., 160.) }
        }
        "space" => Widget::Space(v.get("size").and_then(Value::as_f64).unwrap_or(8.).clamp(0., 200.)),
        _ => return None,
    })
}
fn children(items: &[Value], depth: usize, count: &mut usize, cut: &mut bool) -> Vec<Widget> {
    items.iter().filter_map(|c| widget(c, depth + 1, count, cut)).collect()
}

/// Something pressable in a laid-out tree.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Click(String),
    Toggle(String, bool),
    Input(String),
}
/// One drawn piece (DIP).
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Text { rect: [f64; 4], text: String, style: Style },
    Button { rect: [f64; 4], label: String, id: String },
    Toggle { rect: [f64; 4], switch: [f64; 4], label: String, on: bool, id: String },
    Bar { rect: [f64; 4], track: [f64; 4], value: f64, label: String },
    Value { rect: [f64; 4], label: String, value: String },
    Input { rect: [f64; 4], value: String, hint: String, id: String },
    Image { rect: [f64; 4], file: String },
}
impl Piece {
    pub fn rect(&self) -> [f64; 4] {
        match self {
            Self::Text { rect, .. }
            | Self::Button { rect, .. }
            | Self::Toggle { rect, .. }
            | Self::Bar { rect, .. }
            | Self::Value { rect, .. }
            | Self::Input { rect, .. }
            | Self::Image { rect, .. } => *rect,
        }
    }
    pub fn target(&self) -> Option<Target> {
        match self {
            Self::Button { id, .. } => Some(Target::Click(id.clone())),
            Self::Toggle { id, on, .. } => Some(Target::Toggle(id.clone(), !on)),
            Self::Input { id, .. } => Some(Target::Input(id.clone())),
            _ => None,
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub pieces: Vec<Piece>,
    /// The tree's full height (DIP), for scrolling.
    pub height: f64,
}
const GAP: f64 = 8.;
const CONTROL_H: f64 = 30.;
/// Rough text width (DIP); the renderer clips to the rect.
pub fn text_width(s: &str, style: Style) -> f64 {
    s.chars().count() as f64 * style.size() * 0.56
}
/// The width a widget wants in a row (None: it shares what's left).
fn natural(w: &Widget) -> Option<f64> {
    match w {
        Widget::Button { label, .. } => Some((text_width(label, Style::Body) + 28.).max(60.)),
        Widget::Image { size, .. } => Some(*size),
        Widget::Space(s) => Some(*s),
        Widget::Text { text, style } => Some(text_width(text, *style) + 4.),
        _ => None,
    }
}
/// Lay out `w` in `area` (DIP), scrolled up by `scroll`.
pub fn layout(w: &Widget, area: [f64; 4], scroll: f64) -> Layout {
    let mut out = Layout::default();
    let h = place(w, area[0], area[1] - scroll, area[2] - area[0], &mut out.pieces);
    out.height = h;
    out
}
/// Place `w` at (x, y) in `width`; returns the height used.
fn place(w: &Widget, x: f64, y: f64, width: f64, out: &mut Vec<Piece>) -> f64 {
    let width = width.max(0.);
    match w {
        Widget::Text { text, style } => {
            // Wrap by a rough measure: as many lines as the text needs.
            let per = (width / (style.size() * 0.56)).floor().max(1.);
            let lines = (text.chars().count() as f64 / per).ceil().clamp(1., 12.);
            let h = style.line() * lines;
            out.push(Piece::Text { rect: [x, y, x + width, y + h], text: text.clone(), style: *style });
            h
        }
        Widget::Column(items) => {
            let mut at = 0.;
            for (i, c) in items.iter().enumerate() {
                if i > 0 {
                    at += GAP;
                }
                at += place(c, x, y + at, width, out);
            }
            at
        }
        Widget::Row(items) => {
            let fixed: f64 = items.iter().filter_map(natural).sum::<f64>() + GAP * items.len().saturating_sub(1) as f64;
            let flex = items.iter().filter(|c| natural(c).is_none()).count();
            let share = if flex > 0 { ((width - fixed) / flex as f64).max(40.) } else { 0. };
            let mut at = x;
            let mut h: f64 = 0.;
            for c in items {
                let cw = natural(c).unwrap_or(share).min((x + width - at).max(0.));
                h = h.max(place(c, at, y, cw, out));
                at += cw + GAP;
            }
            h
        }
        Widget::Button { id, label } => {
            let bw = natural(w).unwrap_or(60.).min(width);
            out.push(Piece::Button { rect: [x, y, x + bw, y + CONTROL_H], label: label.clone(), id: id.clone() });
            CONTROL_H
        }
        Widget::Toggle { id, label, on } => {
            let switch = [x + width - 44., y + 5., x + width, y + 25.];
            out.push(Piece::Toggle { rect: [x, y, x + width, y + CONTROL_H], switch, label: label.clone(), on: *on, id: id.clone() });
            CONTROL_H
        }
        Widget::Bar { value, label } => {
            let lh = if label.is_empty() { 0. } else { Style::Small.line() };
            let track = [x, y + lh + 2., x + width, y + lh + 10.];
            out.push(Piece::Bar { rect: [x, y, x + width, y + lh + 10.], track, value: *value, label: label.clone() });
            lh + 10.
        }
        Widget::Value { label, value } => {
            let h = Style::Body.line();
            out.push(Piece::Value { rect: [x, y, x + width, y + h], label: label.clone(), value: value.clone() });
            h
        }
        Widget::Input { id, value, hint } => {
            out.push(Piece::Input { rect: [x, y, x + width, y + CONTROL_H + 2.], value: value.clone(), hint: hint.clone(), id: id.clone() });
            CONTROL_H + 2.
        }
        Widget::Image { file, size } => {
            let s = size.min(width);
            out.push(Piece::Image { rect: [x, y, x + s, y + s], file: file.clone() });
            s
        }
        Widget::Space(s) => *s,
    }
}
impl Layout {
    /// The pressable piece at DIP `(x, y)` inside `clip`.
    pub fn hit(&self, x: f64, y: f64, clip: [f64; 4]) -> Option<Target> {
        if x < clip[0] || x >= clip[2] || y < clip[1] || y >= clip[3] {
            return None;
        }
        self.pieces.iter().rev().find_map(|p| {
            let r = p.rect();
            (x >= r[0] && x < r[2] && y >= r[1] && y < r[3]).then(|| p.target()).flatten()
        })
    }
}

/// What a press, wheel or key in a section asks the script.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Click(String),
    Toggle(String, bool),
    Submit(String, String),
    Key(String, String),
}
impl Act {
    /// The event map for the script's `on_event`.
    pub fn event(&self, section: &str) -> Value {
        let s = ("section", Value::String(section.into()));
        match self {
            Self::Click(id) => event("click", &[s, ("id", Value::String(id.clone()))]),
            Self::Toggle(id, on) => event("toggle", &[s, ("id", Value::String(id.clone())), ("on", Value::Bool(*on))]),
            Self::Submit(id, v) => event("submit", &[s, ("id", Value::String(id.clone())), ("value", Value::String(v.clone()))]),
            Self::Key(k, t) => event("key", &[s, ("key", Value::String(k.clone())), ("text", Value::String(t.clone()))]),
        }
    }
}
/// A key while an input of a section has the keyboard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyIn {
    Char(char),
    Back,
    Enter,
    Escape,
}
/// One placed section's state: its latest tree from the script, scroll,
/// hover, the focused input, and the acts waiting for the app.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SectionState {
    pub ext: String,
    pub section: String,
    pub title: String,
    pub tree: Option<Widget>,
    pub cut: bool,
    /// The script stopped (its error kind).
    pub stopped: Option<String>,
    pub scroll: f64,
    /// The input being typed in (needs `input`), and its text so far.
    pub focus: Option<String>,
    pub draft: String,
    /// Granted `input`: inputs can take the keyboard.
    pub keys: bool,
    pub hover: Option<Target>,
    pub acts: Vec<Act>,
}
/// Drawing data for a section (pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct SectionView {
    pub ext: String,
    /// The area pieces are clipped to.
    pub clip: [f32; 4],
    pub pieces: Vec<Piece>,
    pub hover: Option<Target>,
    pub focus: Option<String>,
    /// "Script stopped: too slow", "Loading…", or limits hit.
    pub note: Option<String>,
    pub scale: f32,
}
fn scaled(p: &Piece, s: f64) -> Piece {
    let m = |r: [f64; 4]| r.map(|v| v * s);
    match p.clone() {
        Piece::Text { rect, text, style } => Piece::Text { rect: m(rect), text, style },
        Piece::Button { rect, label, id } => Piece::Button { rect: m(rect), label, id },
        Piece::Toggle { rect, switch, label, on, id } => Piece::Toggle { rect: m(rect), switch: m(switch), label, on, id },
        Piece::Bar { rect, track, value, label } => Piece::Bar { rect: m(rect), track: m(track), value, label },
        Piece::Value { rect, label, value } => Piece::Value { rect: m(rect), label, value },
        Piece::Input { rect, value, hint, id } => Piece::Input { rect: m(rect), value, hint, id },
        Piece::Image { rect, file } => Piece::Image { rect: m(rect), file },
    }
}
impl SectionState {
    pub fn new(ext: &str, def: &SectionDef, keys: bool) -> Self {
        Self { ext: ext.into(), section: def.id.clone(), title: def.title.clone(), keys, ..Default::default() }
    }
    pub fn layout(&self, area: [f64; 4]) -> Layout {
        match (&self.tree, &self.stopped) {
            (Some(t), None) => layout(t, area, self.scroll),
            _ => Layout::default(),
        }
    }
    /// A new tree from the script.
    pub fn set_tree(&mut self, v: &Value) {
        let (tree, cut) = widgets(v);
        self.tree = Some(tree);
        self.cut = cut;
    }
    pub fn view(&self, area: [f64; 4], scale: f32) -> SectionView {
        let s = f64::from(scale);
        let mut pieces: Vec<Piece> = self.layout(area).pieces.iter().map(|p| scaled(p, s)).collect();
        if let Some(f) = &self.focus {
            for p in &mut pieces {
                if let Piece::Input { id, value, .. } = p {
                    if id == f {
                        *value = self.draft.clone();
                    }
                }
            }
        }
        let note = match (&self.stopped, &self.tree) {
            (Some(k), _) => Some(format!("Script stopped: {k}")),
            (None, None) => Some("Loading…".into()),
            (None, Some(_)) if self.cut => Some("Some of this section was cut (too much to show)".into()),
            _ => None,
        };
        SectionView {
            ext: self.ext.clone(),
            clip: area.map(|v| (v * s) as f32),
            pieces,
            hover: self.hover.clone(),
            focus: self.focus.clone(),
            note,
            scale,
        }
    }
    /// A press at DIP `(x, y)`; true when it was on something.
    pub fn press(&mut self, area: [f64; 4], x: f64, y: f64) -> bool {
        let hit = self.layout(area).hit(x, y, area);
        let was = self.focus.take();
        if let Some(id) = was.filter(|id| hit != Some(Target::Input(id.clone()))) {
            // Clicking away submits what was typed.
            self.acts.push(Act::Submit(id, std::mem::take(&mut self.draft)));
        }
        match hit {
            Some(Target::Click(id)) => self.acts.push(Act::Click(id)),
            Some(Target::Toggle(id, on)) => self.acts.push(Act::Toggle(id, on)),
            Some(Target::Input(id)) if self.keys => {
                if self.focus.is_none() {
                    self.draft = self.input_value(area, &id);
                }
                self.focus = Some(id);
            }
            Some(Target::Input(_)) | None => return false,
        }
        true
    }
    fn input_value(&self, area: [f64; 4], id: &str) -> String {
        self.layout(area)
            .pieces
            .into_iter()
            .find_map(|p| match p {
                Piece::Input { id: i, value, .. } if i == id => Some(value),
                _ => None,
            })
            .unwrap_or_default()
    }
    pub fn hover_at(&mut self, area: [f64; 4], x: f64, y: f64) -> bool {
        let h = self.layout(area).hit(x, y, area);
        std::mem::replace(&mut self.hover, h.clone()) != h
    }
    /// Scroll by wheel notches; true when it moved.
    pub fn wheel(&mut self, area: [f64; 4], notches: f64) -> bool {
        let full = self.layout(area).height;
        let max = (full - (area[3] - area[1])).max(0.);
        let next = (self.scroll - notches * 40.).clamp(0., max);
        std::mem::replace(&mut self.scroll, next) != next
    }
    /// A key while an input has the keyboard (needs `input`); true when
    /// it was taken.
    pub fn key(&mut self, k: KeyIn) -> bool {
        let Some(id) = self.focus.clone() else { return false };
        match k {
            KeyIn::Char(c) if !c.is_control() => {
                if self.draft.chars().count() < MAX_TEXT {
                    self.draft.push(c);
                }
            }
            KeyIn::Char(_) => return false,
            KeyIn::Back => {
                self.draft.pop();
            }
            KeyIn::Enter => {
                self.focus = None;
                self.acts.push(Act::Submit(id, std::mem::take(&mut self.draft)));
            }
            KeyIn::Escape => {
                self.focus = None;
                self.draft.clear();
            }
        }
        true
    }
}

/// An event for the script, as a map (`kind` and its fields).
pub fn event(kind: &str, fields: &[(&str, Value)]) -> Value {
    let mut m = Map::new();
    m.insert("kind".into(), Value::String(kind.into()));
    for (k, v) in fields {
        m.insert((*k).into(), v.clone());
    }
    Value::Object(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn manifest() -> Value {
        json!({ "script": "main.rhai", "permissions": ["files", "device"],
            "sections": [
                { "id": "main", "title": "Focus", "place": "tab" },
                { "id": "side", "title": "Focus", "place": "drawer" },
                { "id": "pill", "title": "Focus", "place": "border", "side": "left", "at": 0.5, "length": 200, "depth": 90 }
            ] })
    }
    #[test]
    fn border_slots_keep_one_length() {
        let mut list = vec![crate::Section {
            id: "x".into(),
            edge: Edge::Bottom,
            from: 10.,
            to: 20.,
            depth: 5.,
            corner_radius: 0.,
            label: String::new(),
        }];
        reserve(&mut list, &[]);
        assert_eq!(list.len(), 1 + MAX_SECTIONS);
        assert!(list[..MAX_SECTIONS].iter().all(|s| s.depth == 0.));
        let def = parse(&serde_json::json!({ "sections": [
            { "id": "p", "title": "P", "place": "border", "side": "right", "at": 0.5, "length": 100, "depth": 90 }] }))
        .unwrap();
        let b = border_section("e", &def.sections[0], 1000., 800.).unwrap();
        reserve(&mut list, &[b]);
        assert_eq!(list.len(), 1 + MAX_SECTIONS, "reserving again keeps the length");
        assert_eq!((list[0].edge, list[0].from, list[0].depth), (Edge::Right, 350., 90.));
        assert_eq!(list[MAX_SECTIONS].id, "x");
    }
    #[test]
    fn c1_core_manifests_parse_and_bad_ones_are_refused() {
        let c = parse(&manifest()).unwrap();
        assert_eq!(c.script.as_deref(), Some("main.rhai"));
        assert_eq!(c.permissions, vec![Permission::Device, Permission::Files]);
        assert_eq!(c.sections.len(), 3);
        assert_eq!(c.sections[2].place, Place::Border { side: Edge::Left, at: 0.5, length: 200., depth: 90. });
        assert_eq!(ask_text(&c.permissions), "Allow device data and files?");
        assert_eq!(ask_text(&[Permission::Device, Permission::Files, Permission::Input]), "Allow device data, files and keyboard?");
        let with = |path: &str, v: Value| {
            let mut m = manifest();
            let mut at = &mut m;
            let parts: Vec<&str> = path.split('/').collect();
            for p in &parts[..parts.len() - 1] {
                at = match p.parse::<usize>() {
                    Ok(i) => &mut at[i],
                    Err(_) => &mut at[*p],
                };
            }
            at[parts[parts.len() - 1]] = v;
            m
        };
        for bad in [
            with("sections/0/place", json!("window")),
            with("sections/2/side", json!("middle")),
            with("sections/2/at", json!(1.5)),
            with("sections/2/length", json!(20)),
            with("sections/2/depth", json!(400)),
            with("permissions", json!(["camera"])),
            with("script", json!("main.js")),
            with("script", json!("../main.rhai")),
            with("sections/1/id", json!("main")),
            with("sections/0/title", json!("")),
        ] {
            assert!(parse(&bad).is_err(), "{bad}");
        }
        let five: Vec<Value> = (0..5).map(|i| json!({ "id": format!("s{i}"), "title": "T", "place": "tab" })).collect();
        assert!(parse(&json!({ "sections": five })).is_err());
        assert_eq!(parse(&Value::Null).unwrap(), Core::default(), "a schedule-only core");
    }
    #[test]
    fn c3_widgets_layout_and_hit_test() {
        let tree = json!({ "type": "column", "children": [
            { "type": "text", "text": "Focus", "style": "title" },
            { "type": "row", "children": [
                { "type": "button", "id": "start", "label": "Start" },
                { "type": "button", "id": "stop", "label": "Stop" } ] },
            { "type": "toggle", "id": "sound", "label": "Sound", "on": true },
            { "type": "bar", "value": 2.0, "label": "Done" },
            { "type": "value", "label": "CPU", "value": 12 },
            { "type": "input", "id": "note", "value": "", "hint": "A note" },
            { "type": "button", "label": "no id" },
            { "type": "mystery" },
            "plain text"
        ] });
        let (w, cut) = widgets(&tree);
        assert!(!cut);
        let Widget::Column(items) = &w else { panic!() };
        assert_eq!(items.len(), 7, "the id-less button and the unknown widget are skipped");
        assert!(matches!(items[3], Widget::Bar { value, .. } if value == 1.), "bars clamp to 0..1");
        let area = [100., 50., 400., 600.];
        let l = layout(&w, area, 0.);
        let find = |t: Target| l.pieces.iter().find(|p| p.target() == Some(t.clone())).map(Piece::rect).unwrap();
        for t in [Target::Click("start".into()), Target::Click("stop".into()), Target::Toggle("sound".into(), false), Target::Input("note".into())] {
            let r = find(t.clone());
            assert_eq!(l.hit((r[0] + r[2]) / 2., (r[1] + r[3]) / 2., area), Some(t));
        }
        let start = find(Target::Click("start".into()));
        let stop = find(Target::Click("stop".into()));
        assert!(stop[0] >= start[2] && (stop[1] - start[1]).abs() < 1e-9, "a row goes across");
        assert!(l.pieces.iter().all(|p| p.rect()[0] >= area[0] - 1e-9 && p.rect()[2] <= area[2] + 1e-9));
        assert_eq!(l.hit(start[0] + 2., start[1] + 2., [0., 0., 1., 1.]), None, "outside the clip");
        let scrolled = layout(&w, area, 40.);
        assert!((scrolled.pieces[0].rect()[1] - (area[1] - 40.)).abs() < 1e-9);
        // Limits: 200 widgets, depth 8, 500 characters.
        let many: Vec<Value> = (0..300).map(|i| json!({ "type": "text", "text": format!("{i}") })).collect();
        let (w, cut) = widgets(&json!(many));
        assert!(cut);
        let Widget::Column(c) = w else { panic!() };
        assert_eq!(c.len(), MAX_WIDGETS);
        let mut deep = json!({ "type": "text", "text": "x" });
        for _ in 0..12 {
            deep = json!({ "type": "column", "children": [deep] });
        }
        assert!(widgets(&deep).1);
        let (w, cut) = widgets(&json!({ "type": "text", "text": "y".repeat(900) }));
        assert!(cut);
        assert!(matches!(w, Widget::Text { ref text, .. } if text.chars().count() == MAX_TEXT));
    }
    #[test]
    fn c5_border_sections_stay_on_screen() {
        let c = parse(&manifest()).unwrap();
        let s = border_section("focus", &c.sections[2], 1600., 900.).unwrap();
        assert_eq!(s.id, "__ext:focus:pill");
        assert_eq!((s.from, s.to, s.depth), (350., 550., 90.));
        assert!(border_section("focus", &c.sections[0], 1600., 900.).is_none());
        let edge = SectionDef { id: "e".into(), title: "E".into(), place: Place::Border { side: Edge::Top, at: 1., length: 480., depth: 60. } };
        let s = border_section("x", &edge, 800., 600.).unwrap();
        assert!(s.to <= 780. && s.from >= 20.);
        let content = border_content(&s, 800., 600., 18.);
        assert!(content[1] >= 18. && content[3] <= 60.);
    }
    #[test]
    fn c3_section_state_presses_keys_and_scroll() {
        let def = SectionDef { id: "main".into(), title: "Focus".into(), place: Place::Tab };
        let mut st = SectionState::new("focus", &def, true);
        let area = [0., 0., 300., 120.];
        assert_eq!(st.view(area, 1.).note.as_deref(), Some("Loading…"));
        st.set_tree(&json!([{ "type": "button", "id": "go", "label": "Go" },
            { "type": "input", "id": "note", "value": "hi", "hint": "Note" },
            { "type": "space", "size": 300 }]));
        let l = st.layout(area);
        let go = l.pieces[0].rect();
        assert!(st.press(area, go[0] + 2., go[1] + 2.));
        assert_eq!(st.acts.pop(), Some(Act::Click("go".into())));
        let input = l.pieces[1].rect();
        assert!(st.press(area, input[0] + 4., input[1] + 4.));
        assert_eq!(st.focus.as_deref(), Some("note"));
        assert!(st.key(KeyIn::Char('!')) && st.key(KeyIn::Back) && st.key(KeyIn::Char('?')));
        assert!(matches!(&st.view(area, 1.).pieces[1], Piece::Input { value, .. } if value == "hi?"));
        assert!(st.key(KeyIn::Enter));
        assert_eq!(st.acts.pop(), Some(Act::Submit("note".into(), "hi?".into())));
        assert!(!st.key(KeyIn::Char('x')), "no input has the keyboard now");
        // Without `input`, inputs don't take the keyboard.
        let mut locked = SectionState::new("focus", &def, false);
        locked.set_tree(&json!([{ "type": "input", "id": "note", "value": "", "hint": "" }]));
        let r = locked.layout(area).pieces[0].rect();
        assert!(!locked.press(area, r[0] + 2., r[1] + 2.));
        assert!(locked.focus.is_none());
        // Scrolling stops at the end.
        assert!(st.wheel(area, -1.));
        assert!(st.scroll > 0.);
        for _ in 0..20 {
            st.wheel(area, -1.);
        }
        let end = st.scroll;
        assert!(!st.wheel(area, -1.) && end <= st.layout([0., 0., 300., 120.]).height);
        st.stopped = Some("too slow".into());
        assert_eq!(st.view(area, 1.).note.as_deref(), Some("Script stopped: too slow"));
        assert!(st.view(area, 1.).pieces.is_empty());
        assert_eq!(Act::Click("go".into()).event("main")["id"], "go");
    }
}
