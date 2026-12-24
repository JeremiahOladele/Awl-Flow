//! AWL_157: the Terminal tab. One command tree drives parsing, `?` (the
//! options at that point) and Tab completion; the screen keeps the output,
//! the prompt line and its history. Pure: the app runs each `Cmd`.
use std::collections::VecDeque;

pub const MAX_LINES: usize = 500;
pub const HISTORY_MAX: usize = 50;
pub const INPUT_MAX: usize = 400;
/// Monospace (Consolas) advance as a fraction of the font size.
pub const ADVANCE: f64 = 0.55;
pub const FONT: f64 = 13.;
pub const LINE_H: f64 = 18.;

// ------------------------------------------------------------------ words

/// Split a line into words: spaces separate, double quotes keep spaces,
/// backslashes are literal (Windows paths).
pub fn words(line: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let (mut quoted, mut any) = (false, false);
    for c in line.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            c if c.is_whitespace() && !quoted => {
                if any {
                    out.push(std::mem::take(&mut cur));
                    any = false;
                }
            }
            c => {
                cur.push(c);
                any = true;
            }
        }
    }
    if quoted {
        return Err("A quote isn't closed".into());
    }
    if any {
        out.push(cur);
    }
    Ok(out)
}
fn quote(w: &str) -> String {
    if w.is_empty() || w.contains(char::is_whitespace) {
        format!("\"{w}\"")
    } else {
        w.to_string()
    }
}

// ------------------------------------------------------------------ context

/// One installed extension setting, as the terminal shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SettingInfo {
    pub key: String,
    pub label: String,
    /// Choice labels (typed as words; the app maps them to values).
    pub choices: Vec<String>,
    pub range: Option<(f64, f64)>,
    pub toggle: bool,
    pub value: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtInfo {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub settings: Vec<SettingInfo>,
}
/// What the app knows that options and completion need.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Context {
    pub installed: Vec<ExtInfo>,
    /// The online list (id, name) once read.
    pub available: Option<Vec<(String, String)>>,
}

// ------------------------------------------------------------------ the tree

/// One option at a point in a command: a word to type (or a `<placeholder>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opt {
    pub word: String,
    pub about: String,
}
fn opt(word: &str, about: &str) -> Opt {
    Opt { word: word.into(), about: about.into() }
}
fn placeholder(o: &Opt) -> bool {
    o.word.starts_with('<') || o.word.starts_with('+') || o.word.starts_with('-')
}

pub const VERBS: [(&str, &str); 22] = [
    ("help", "What every command does"),
    ("version", "The Awl Flow version running"),
    ("releases", "Versions you can install"),
    ("install", "Swap to another version: awl install 1.16"),
    ("update", "Install the newest version"),
    ("config", "Read or change a setting"),
    ("extension", "List, install, remove and set up extensions"),
    ("media", "Control what's playing"),
    ("play", "Find a song and play it"),
    ("volume", "The system volume"),
    ("brightness", "The screen brightness"),
    ("wifi", "Wi-Fi on or off"),
    ("bluetooth", "Bluetooth on or off"),
    ("hotspot", "Mobile hotspot on or off"),
    ("cellular", "Mobile data on or off"),
    ("lyrics", "Lyrics on the desktop on or off"),
    ("island", "The island always on, or off"),
    ("open", "Show a tab of this panel"),
    ("compress", "Shrink a file: awl compress clip.mp4 10mb"),
    ("convert", "Convert an image: awl convert photo.png jpg"),
    ("capture", "Open Awl Capture"),
    ("quit", "Close Awl Flow"),
];
pub const EXT_VERBS: [(&str, &str); 9] = [
    ("list", "Installed extensions"),
    ("available", "Extensions you can install"),
    ("install", "Install one: awl extension install <id>"),
    ("remove", "Delete one"),
    ("enable", "Turn one on"),
    ("disable", "Turn one off"),
    ("config", "Its settings: awl extension config <id> [<key> [<value>]]"),
    ("reset", "Put its settings back"),
    ("info", "What it is and what it can be set to"),
];
pub const MEDIA_VERBS: [(&str, &str); 11] = [
    ("status", "What's playing"),
    ("play", "Play (or awl play <song> to find one)"),
    ("pause", "Pause"),
    ("toggle", "Play or pause"),
    ("next", "Next song"),
    ("previous", "Previous song"),
    ("stop", "Stop and close the song"),
    ("seek", "Jump to a time: awl media seek 1:30"),
    ("loop", "off, song or queue"),
    ("search", "Search songs in the Media tab"),
    ("volume", "The playing app's volume: awl media volume 40"),
];
pub const TABS: [(&str, &str); 5] = [
    ("dashboard", "Clock, calendar and weather"),
    ("media", "What's playing"),
    ("performance", "CPU, GPU, memory, storage"),
    ("extensions", "Installed extensions"),
    ("terminal", "This tab"),
];

/// A setting the terminal can read and change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KeyKind {
    Switch,
    Number(f64, f64),
    Text,
}
pub const CONFIG: [(&str, KeyKind, &str); 16] = [
    ("hide_from_recordings", KeyKind::Switch, "Hide Awl from screenshots and recordings"),
    ("print_screen_capture", KeyKind::Switch, "Print Screen opens Awl Capture"),
    ("recent_apps", KeyKind::Switch, "The dock's Recent apps"),
    ("start_with_windows", KeyKind::Switch, "Start Awl Flow when you sign in"),
    ("frost", KeyKind::Number(0.2, 1.), "Border frost"),
    ("element_contrast", KeyKind::Number(0.5, 2.), "Element contrast"),
    ("animation_speed", KeyKind::Number(0.5, 2.), "Animation speed"),
    ("springiness", KeyKind::Number(0., 1.), "Springiness"),
    ("border_outset", KeyKind::Number(6., 48.), "Border thickness"),
    ("weather_location", KeyKind::Text, "The Dashboard's weather place"),
    ("desktop_lyrics", KeyKind::Switch, "Lyrics on the desktop"),
    ("island_always_on", KeyKind::Switch, "The island stays up"),
    ("island_above_fullscreen", KeyKind::Switch, "The island over fullscreen apps"),
    ("capture_quality", KeyKind::Number(360., 2160.), "Recording height in pixels"),
    ("capture_microphone", KeyKind::Switch, "Record the microphone"),
    ("christmas_lights", KeyKind::Switch, "Christmas lights, 1 December to 1 January"),
];
pub fn config_kind(key: &str) -> Option<KeyKind> {
    CONFIG.iter().find(|c| c.0 == key).map(|c| c.1)
}

fn verb(word: &str) -> String {
    let w = word.to_ascii_lowercase();
    match w.as_str() {
        "ext" | "extensions" | "ext." => "extension".into(),
        "prev" | "back" => "previous".into(),
        "bt" => "bluetooth".into(),
        "vol" => "volume".into(),
        "settings" | "set" => "config".into(),
        "uninstall" | "delete" => "remove".into(),
        _ => w,
    }
}
fn on_off() -> Vec<Opt> {
    vec![opt("on", "Turn it on"), opt("off", "Turn it off")]
}
fn ext_of<'a>(ctx: &'a Context, id: &str) -> Option<&'a ExtInfo> {
    ctx.installed.iter().find(|e| e.id.eq_ignore_ascii_case(id))
}
fn setting_values(s: &SettingInfo) -> Vec<Opt> {
    if s.toggle {
        on_off()
    } else if let Some((lo, hi)) = s.range {
        vec![opt(&format!("<{}–{}>", num(lo), num(hi)), &s.label)]
    } else {
        s.choices.iter().map(|c| opt(&quote(c), &s.label)).collect()
    }
}
/// The options after `path` (words already typed, `awl` first).
pub fn options(path: &[String], ctx: &Context) -> Vec<Opt> {
    let p: Vec<String> = path.iter().map(|w| verb(w)).collect();
    let p: Vec<&str> = p.iter().map(String::as_str).collect();
    let installed = |about: &str| -> Vec<Opt> {
        ctx.installed.iter().map(|e| opt(&e.id, &format!("{} ({about})", e.name))).collect()
    };
    match p.as_slice() {
        [] => vec![
            opt("awl", "Awl Flow's commands (awl ? lists them)"),
            opt("help", "What every command does"),
            opt("clear", "Clear the screen"),
            opt("cd", "Change folder for other commands"),
        ],
        ["awl"] => VERBS.iter().map(|(w, a)| opt(w, a)).collect(),
        ["awl", "help"] => VERBS.iter().map(|(w, a)| opt(w, a)).collect(),
        ["awl", "install"] => vec![opt("latest", "The newest release"), opt("<version>", "Like 1.16 or 1.16.2")],
        ["awl", "config"] => CONFIG.iter().map(|(k, _, a)| opt(k, a)).collect(),
        ["awl", "config", key] => match config_kind(key) {
            Some(KeyKind::Switch) => on_off(),
            Some(KeyKind::Number(lo, hi)) => vec![opt(&format!("<{}–{}>", num(lo), num(hi)), "A number")],
            Some(KeyKind::Text) => vec![opt("<text>", "A place, or \"\" to clear it")],
            None => Vec::new(),
        },
        ["awl", "extension"] => EXT_VERBS.iter().map(|(w, a)| opt(w, a)).collect(),
        ["awl", "extension", "install"] => match &ctx.available {
            Some(list) => list
                .iter()
                .filter(|(id, _)| ext_of(ctx, id).is_none())
                .map(|(id, name)| opt(id, name))
                .collect(),
            None => vec![opt("<id>", "Run awl extension available to read the list")],
        },
        ["awl", "extension", "remove" | "reset" | "info"] => installed("installed"),
        ["awl", "extension", "enable"] => ctx
            .installed
            .iter()
            .filter(|e| !e.enabled)
            .map(|e| opt(&e.id, &e.name))
            .collect(),
        ["awl", "extension", "disable"] => ctx
            .installed
            .iter()
            .filter(|e| e.enabled)
            .map(|e| opt(&e.id, &e.name))
            .collect(),
        ["awl", "extension", "config"] => ctx
            .installed
            .iter()
            .filter(|e| !e.settings.is_empty())
            .map(|e| opt(&e.id, &format!("{} ({} settings)", e.name, e.settings.len())))
            .collect(),
        ["awl", "extension", "config", id] => ext_of(ctx, id)
            .map(|e| {
                e.settings
                    .iter()
                    .map(|s| opt(&s.key, &format!("{} (now {})", s.label, s.value)))
                    .collect()
            })
            .unwrap_or_default(),
        ["awl", "extension", "config", id, key] => ext_of(ctx, id)
            .and_then(|e| e.settings.iter().find(|s| s.key.eq_ignore_ascii_case(key)))
            .map(setting_values)
            .unwrap_or_default(),
        ["awl", "media"] => MEDIA_VERBS.iter().map(|(w, a)| opt(w, a)).collect(),
        ["awl", "media", "loop"] => vec![
            opt("off", "Don't repeat"),
            opt("song", "Repeat this song"),
            opt("queue", "Repeat the queue"),
        ],
        ["awl", "media", "seek"] => vec![opt("<time>", "Like 1:30 or 90")],
        ["awl", "media", "search"] | ["awl", "play"] => vec![opt("<words>", "A song or artist")],
        ["awl", "media", "volume"] | ["awl", "volume" | "brightness"] => vec![
            opt("<0–100>", "Set it"),
            opt("+<n>", "Raise it"),
            opt("-<n>", "Lower it"),
        ],
        ["awl", "wifi" | "bluetooth" | "hotspot" | "cellular" | "lyrics" | "island"] => on_off(),
        ["awl", "open"] => TABS.iter().map(|(w, a)| opt(w, a)).collect(),
        ["awl", "compress"] | ["awl", "convert"] => vec![opt("<file>", "A path; quote it if it has spaces")],
        ["awl", "compress", _] => vec![
            opt("<size>", "Like 500kb or 10mb (videos, images); leave out for the default"),
        ],
        ["awl", "convert", _] => ["png", "jpg", "bmp", "tiff"].iter().map(|f| opt(f, "Image format")).collect(),
        _ => Vec::new(),
    }
}
fn num(v: f64) -> String {
    if v.fract() == 0. {
        format!("{}", v as i64)
    } else {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

// ------------------------------------------------------------------ commands

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VersionSpec {
    Latest,
    Major(u32),
    Minor(u32, u32),
    Exact(u32, u32, u32),
}
pub fn version_spec(s: &str) -> Option<VersionSpec> {
    let s = s.trim().trim_start_matches(['v', 'V']);
    if s.eq_ignore_ascii_case("latest") {
        return Some(VersionSpec::Latest);
    }
    let parts: Vec<u32> = s.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    match parts.as_slice() {
        [a] => Some(VersionSpec::Major(*a)),
        [a, b] => Some(VersionSpec::Minor(*a, *b)),
        [a, b, c] => Some(VersionSpec::Exact(*a, *b, *c)),
        _ => None,
    }
}
/// The newest release `spec` names.
pub fn pick(spec: VersionSpec, releases: &[(u32, u32, u32)]) -> Option<(u32, u32, u32)> {
    releases
        .iter()
        .copied()
        .filter(|v| match spec {
            VersionSpec::Latest => true,
            VersionSpec::Major(a) => v.0 == a,
            VersionSpec::Minor(a, b) => (v.0, v.1) == (a, b),
            VersionSpec::Exact(a, b, c) => *v == (a, b, c),
        })
        .max()
}
/// `500kb`, `2mb`, `1.5 MB`, `800000` (bytes); K = 1024.
pub fn size(s: &str) -> Option<u64> {
    let t = s.trim().to_ascii_lowercase().replace(' ', "");
    let digits = t.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(t.len());
    let (n, unit) = t.split_at(digits);
    let n: f64 = n.parse().ok()?;
    let mul = match unit {
        "" | "b" => 1.,
        "k" | "kb" | "kib" => 1024.,
        "m" | "mb" | "mib" => 1024. * 1024.,
        "g" | "gb" | "gib" => 1024. * 1024. * 1024.,
        _ => return None,
    };
    let v = n * mul;
    (v.is_finite() && v >= 1.).then_some(v.round() as u64)
}
/// `90`, `1:30`, `1:02:03` → seconds.
pub fn time(s: &str) -> Option<f64> {
    let mut total = 0.;
    let parts: Vec<&str> = s.trim().split(':').collect();
    if parts.len() > 3 {
        return None;
    }
    for p in parts {
        let v: f64 = p.parse().ok()?;
        if !v.is_finite() || v < 0. {
            return None;
        }
        total = total * 60. + v;
    }
    Some(total)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Get,
    Set(u8),
    Add(i16),
}
impl Level {
    pub fn apply(self, now: u8) -> u8 {
        match self {
            Level::Get => now,
            Level::Set(v) => v.min(100),
            Level::Add(d) => (i16::from(now) + d).clamp(0, 100) as u8,
        }
    }
}
fn level(w: Option<&str>) -> Result<Level, String> {
    let Some(w) = w else { return Ok(Level::Get) };
    let w = w.trim_end_matches('%');
    let bad = || format!("Use a number 0–100, or +10 / -10 (not {w})");
    if let Some(d) = w.strip_prefix('+') {
        return d.parse::<u8>().ok().filter(|d| *d <= 100).map(|d| Level::Add(i16::from(d))).ok_or_else(bad);
    }
    if let Some(d) = w.strip_prefix('-') {
        return d.parse::<u8>().ok().filter(|d| *d <= 100).map(|d| Level::Add(-i16::from(d))).ok_or_else(bad);
    }
    w.parse::<u8>().ok().filter(|v| *v <= 100).map(Level::Set).ok_or_else(bad)
}
fn switch(w: Option<&str>) -> Result<Option<bool>, String> {
    match w.map(|w| w.to_ascii_lowercase()).as_deref() {
        None => Ok(None),
        Some("on" | "true" | "yes" | "1") => Ok(Some(true)),
        Some("off" | "false" | "no" | "0") => Ok(Some(false)),
        Some(w) => Err(format!("Say on or off (not {w})")),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Radio {
    Wifi,
    Bluetooth,
    Hotspot,
    Cellular,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loop {
    Off,
    Song,
    Queue,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Media {
    Status,
    Play,
    Pause,
    Toggle,
    Next,
    Previous,
    Stop,
    Seek(f64),
    Loop(Loop),
    Search(String),
    Volume(Level),
}
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    Help,
    Version,
    Releases,
    Install(VersionSpec),
    ConfigList,
    ConfigGet(String),
    ConfigSet(String, String),
    ExtList,
    ExtAvailable,
    ExtInstall(String),
    ExtRemove(String),
    /// `allow`: grant what it asks for too.
    ExtEnable(String, bool),
    ExtDisable(String),
    ExtReset(String),
    ExtInfo(String),
    ExtConfig(String, Option<String>, Option<String>),
    Media(Media),
    Play(String),
    Volume(Level),
    Brightness(Level),
    Radio(Radio, Option<bool>),
    Lyrics(Option<bool>),
    Island(Option<bool>),
    Open(crate::dashboard::Tab),
    Compress(String, Option<u64>),
    Convert(String, String),
    Capture,
    Quit,
}
fn arity(w: &[String], min: usize, max: usize, usage: &str) -> Result<(), String> {
    if w.len() < min || w.len() > max {
        Err(format!("Usage: {usage}"))
    } else {
        Ok(())
    }
}
/// Parse the words after `awl`.
pub fn parse(w: &[String]) -> Result<Cmd, String> {
    let Some(first) = w.first() else {
        return Ok(Cmd::Help);
    };
    let v = verb(first);
    let rest = &w[1..];
    let one = |usage: &str| -> Result<String, String> {
        arity(rest, 1, 1, usage)?;
        Ok(rest[0].clone())
    };
    Ok(match v.as_str() {
        "help" => Cmd::Help,
        "version" | "--version" | "-v" => Cmd::Version,
        "releases" | "versions" => Cmd::Releases,
        "update" | "upgrade" => {
            arity(rest, 0, 0, "awl update")?;
            Cmd::Install(VersionSpec::Latest)
        }
        "install" => {
            let s = one("awl install <version|latest>")?;
            Cmd::Install(version_spec(&s).ok_or_else(|| format!("{s} isn't a version (try 1.16 or latest)"))?)
        }
        "config" => match rest {
            [] => Cmd::ConfigList,
            [k] => {
                let k = k.to_ascii_lowercase();
                config_kind(&k).ok_or_else(|| format!("No setting {k} (awl config ? lists them)"))?;
                Cmd::ConfigGet(k)
            }
            [k, value @ ..] => {
                let k = k.to_ascii_lowercase();
                let kind = config_kind(&k).ok_or_else(|| format!("No setting {k} (awl config ? lists them)"))?;
                let value = value.join(" ");
                match kind {
                    KeyKind::Switch => {
                        switch(Some(&value))?;
                    }
                    KeyKind::Number(lo, hi) => {
                        let n: f64 = value.parse().map_err(|_| format!("{k} takes a number {}–{}", num(lo), num(hi)))?;
                        if !(n.is_finite() && n >= lo - 1e-9 && n <= hi + 1e-9) {
                            return Err(format!("{k} takes a number {}–{}", num(lo), num(hi)));
                        }
                    }
                    KeyKind::Text => {}
                }
                Cmd::ConfigSet(k, value)
            }
        },
        "extension" => {
            let Some(sub) = rest.first() else {
                return Ok(Cmd::ExtList);
            };
            let args = &rest[1..];
            let id = |usage: &str| -> Result<String, String> {
                arity(args, 1, 1, usage)?;
                Ok(args[0].to_ascii_lowercase())
            };
            match verb(sub).as_str() {
                "list" => Cmd::ExtList,
                "available" | "browse" => Cmd::ExtAvailable,
                "install" => Cmd::ExtInstall(id("awl extension install <id>")?),
                "remove" => Cmd::ExtRemove(id("awl extension remove <id>")?),
                "enable" | "on" => {
                    arity(args, 1, 2, "awl extension enable <id> [allow]")?;
                    let allow = match args.get(1).map(|a| a.to_ascii_lowercase()) {
                        None => false,
                        Some(a) if a == "allow" => true,
                        Some(a) => return Err(format!("awl extension enable <id> allow (not {a})")),
                    };
                    Cmd::ExtEnable(args[0].to_ascii_lowercase(), allow)
                }
                "disable" | "off" => Cmd::ExtDisable(id("awl extension disable <id>")?),
                "reset" => Cmd::ExtReset(id("awl extension reset <id>")?),
                "info" => Cmd::ExtInfo(id("awl extension info <id>")?),
                "config" => {
                    if args.is_empty() {
                        return Err("Usage: awl extension config <id> [<key> [<value>]]".into());
                    }
                    let value = (args.len() > 2).then(|| args[2..].join(" "));
                    Cmd::ExtConfig(args[0].to_ascii_lowercase(), args.get(1).cloned(), value)
                }
                s => return Err(format!("awl extension {s}? Try: list, available, install, remove, enable, disable, config, reset, info")),
            }
        }
        "media" => {
            let sub = rest.first().map(|s| verb(s));
            let args = rest.get(1..).unwrap_or(&[]);
            let none = |m: Media| -> Result<Cmd, String> {
                arity(args, 0, 0, "awl media <command>")?;
                Ok(Cmd::Media(m))
            };
            return match sub.as_deref() {
                None | Some("status") => none(Media::Status),
                Some("play") if !args.is_empty() => Ok(Cmd::Play(args.join(" "))),
                Some("play") => none(Media::Play),
                Some("pause") => none(Media::Pause),
                Some("toggle") => none(Media::Toggle),
                Some("next" | "skip") => none(Media::Next),
                Some("previous") => none(Media::Previous),
                Some("stop") => none(Media::Stop),
                Some("seek") => {
                    arity(args, 1, 1, "awl media seek <time>")?;
                    let t = time(&args[0]).ok_or_else(|| format!("{} isn't a time (try 1:30)", args[0]))?;
                    Ok(Cmd::Media(Media::Seek(t)))
                }
                Some("loop" | "repeat") => {
                    arity(args, 1, 1, "awl media loop <off|song|queue>")?;
                    Ok(Cmd::Media(Media::Loop(match args[0].to_ascii_lowercase().as_str() {
                        "off" | "none" => Loop::Off,
                        "song" | "track" | "one" => Loop::Song,
                        "queue" | "all" => Loop::Queue,
                        o => return Err(format!("Loop off, song or queue (not {o})")),
                    })))
                }
                Some("search") if !args.is_empty() => Ok(Cmd::Media(Media::Search(args.join(" ")))),
                Some("search") => Err("Usage: awl media search <words>".into()),
                Some("volume") => {
                    arity(args, 0, 1, "awl media volume [<0–100>|+n|-n]")?;
                    Ok(Cmd::Media(Media::Volume(level(args.first().map(String::as_str))?)))
                }
                Some(s) => Err(format!("awl media {s}? Try: awl media ?")),
            };
        }
        "play" => {
            if rest.is_empty() {
                Cmd::Media(Media::Play)
            } else {
                Cmd::Play(rest.join(" "))
            }
        }
        "pause" => Cmd::Media(Media::Pause),
        "next" => Cmd::Media(Media::Next),
        "previous" => Cmd::Media(Media::Previous),
        "stop" => Cmd::Media(Media::Stop),
        "volume" => {
            arity(rest, 0, 1, "awl volume [<0–100>|+n|-n]")?;
            Cmd::Volume(level(rest.first().map(String::as_str))?)
        }
        "brightness" => {
            arity(rest, 0, 1, "awl brightness [<0–100>|+n|-n]")?;
            Cmd::Brightness(level(rest.first().map(String::as_str))?)
        }
        r @ ("wifi" | "bluetooth" | "hotspot" | "cellular") => {
            arity(rest, 0, 1, &format!("awl {r} [on|off]"))?;
            let radio = match r {
                "wifi" => Radio::Wifi,
                "bluetooth" => Radio::Bluetooth,
                "hotspot" => Radio::Hotspot,
                _ => Radio::Cellular,
            };
            Cmd::Radio(radio, switch(rest.first().map(String::as_str))?)
        }
        "lyrics" => {
            arity(rest, 0, 1, "awl lyrics [on|off]")?;
            Cmd::Lyrics(switch(rest.first().map(String::as_str))?)
        }
        "island" => {
            arity(rest, 0, 1, "awl island [on|off]")?;
            Cmd::Island(switch(rest.first().map(String::as_str))?)
        }
        "open" | "tab" => {
            let t = one("awl open <tab>")?;
            use crate::dashboard::Tab;
            Cmd::Open(match verb(&t).as_str() {
                "dashboard" | "home" => Tab::Dashboard,
                "media" | "music" => Tab::Media,
                "performance" | "perf" => Tab::Performance,
                "extension" => Tab::Extensions,
                "terminal" => Tab::Terminal,
                o => return Err(format!("No tab {o} (dashboard, media, performance, extensions, terminal)")),
            })
        }
        "compress" | "zip" => {
            arity(rest, 1, 2, "awl compress <file> [<size>]")?;
            let target = match rest.get(1) {
                Some(s) => Some(size(s).ok_or_else(|| format!("{s} isn't a size (try 500kb or 2mb)"))?),
                None => None,
            };
            Cmd::Compress(rest[0].clone(), target)
        }
        "convert" => {
            arity(rest, 2, 2, "awl convert <file> <png|jpg|bmp|tiff>")?;
            let f = rest[1].to_ascii_lowercase().trim_start_matches('.').to_string();
            let f = if f == "jpeg" { "jpg".to_string() } else { f };
            if !["png", "jpg", "bmp", "tiff"].contains(&f.as_str()) {
                return Err(format!("Convert to png, jpg, bmp or tiff (not {f})"));
            }
            Cmd::Convert(rest[0].clone(), f)
        }
        "capture" | "screenshot" => Cmd::Capture,
        "quit" | "exit" => Cmd::Quit,
        o => return Err(format!("awl {o}? Type awl ? to see the commands")),
    })
}

/// What a line typed at the prompt means.
#[derive(Clone, Debug, PartialEq)]
pub enum Interp {
    /// Lines to print (help, `?`, errors).
    Print(Vec<(Kind, String)>),
    Clear,
    Cd(String),
    Run(Cmd),
    Shell(String),
}
fn help_lines() -> Vec<(Kind, String)> {
    let mut out = vec![(Kind::Head, "Awl Flow commands (end any command with ? to see its options)".into())];
    for (w, a) in VERBS {
        out.push((Kind::Out, format!("  awl {w:<11} {a}")));
    }
    out.push((Kind::Dim, "  help, clear, cd <folder>; anything else runs in Command Prompt".into()));
    out.push((Kind::Dim, "  Tab completes · ↑↓ history · Ctrl+C stops · Ctrl+L clears".into()));
    out
}
/// The help text (the ? button prints it too).
pub fn help() -> Vec<(Kind, String)> {
    help_lines()
}
pub fn interpret(line: &str, ctx: &Context) -> Interp {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Interp::Print(Vec::new());
    }
    // `?` at the end: the options at that point; never runs anything.
    if let Some(before) = trimmed.strip_suffix('?') {
        let ws = match words(before) {
            Ok(w) => w,
            Err(e) => return Interp::Print(vec![(Kind::Err, e)]),
        };
        let path: Vec<String> = ws;
        let opts = options(&path, ctx);
        if opts.is_empty() {
            let msg = if path.first().is_some_and(|w| w.eq_ignore_ascii_case("awl")) {
                "Nothing more to add here; press Enter to run it"
            } else {
                "No options here (awl ? lists Awl's commands)"
            };
            return Interp::Print(vec![(Kind::Dim, msg.into())]);
        }
        let width = opts.iter().map(|o| o.word.chars().count()).max().unwrap_or(0).min(24);
        return Interp::Print(
            opts.into_iter()
                .map(|o| (Kind::Out, format!("  {:<width$}  {}", o.word, o.about)))
                .collect(),
        );
    }
    let ws = match words(trimmed) {
        Ok(w) => w,
        Err(e) => return Interp::Print(vec![(Kind::Err, e)]),
    };
    let head = ws[0].to_ascii_lowercase();
    match head.as_str() {
        "help" if ws.len() == 1 => Interp::Print(help_lines()),
        "clear" | "cls" if ws.len() == 1 => Interp::Clear,
        "cd" | "chdir" if ws.len() <= 2 => Interp::Cd(ws.get(1).cloned().unwrap_or_default()),
        "awl" => match parse(&ws[1..]) {
            Ok(Cmd::Help) => Interp::Print(help_lines()),
            Ok(c) => Interp::Run(c),
            Err(e) => Interp::Print(vec![(Kind::Err, e)]),
        },
        _ => Interp::Shell(trimmed.to_string()),
    }
}

/// Tab on `input`: the new input, and options to print when several fit.
pub fn complete(input: &str, ctx: &Context) -> (String, Vec<Opt>) {
    let Ok(ws) = words(input) else {
        return (input.to_string(), Vec::new());
    };
    let ends_space = input.ends_with(char::is_whitespace) || input.is_empty();
    let (path, partial) = if ends_space || ws.is_empty() {
        (ws.clone(), String::new())
    } else {
        (ws[..ws.len() - 1].to_vec(), ws[ws.len() - 1].clone())
    };
    let opts: Vec<Opt> = options(&path, ctx).into_iter().filter(|o| !placeholder(o)).collect();
    let lower = partial.to_ascii_lowercase();
    let fits: Vec<Opt> = opts
        .into_iter()
        .filter(|o| o.word.trim_matches('"').to_ascii_lowercase().starts_with(&lower))
        .collect();
    let base: String = {
        let mut b: String = path.iter().map(|w| quote(w)).collect::<Vec<_>>().join(" ");
        if !b.is_empty() {
            b.push(' ');
        }
        b
    };
    match fits.len() {
        0 => (input.to_string(), Vec::new()),
        1 => (format!("{base}{} ", fits[0].word), Vec::new()),
        _ => {
            let words: Vec<Vec<char>> = fits.iter().map(|o| o.word.chars().collect()).collect();
            let mut common = words[0].len();
            for w in &words[1..] {
                common = common.min(w.iter().zip(&words[0]).take_while(|(a, b)| a.eq_ignore_ascii_case(b)).count());
            }
            let prefix: String = words[0][..common].iter().collect();
            let new = if prefix.chars().count() > partial.chars().count() {
                format!("{base}{prefix}")
            } else {
                input.to_string()
            };
            (new, fits)
        }
    }
}

// ------------------------------------------------------------------ screen

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The prompt and what was typed.
    Input,
    Out,
    Ok,
    Err,
    Dim,
    Head,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub kind: Kind,
    pub text: String,
}
/// What a key did that the app must act on.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    None,
    Run(String),
    Complete,
    /// Ctrl+C while a job runs.
    Stop,
    Copy(String),
    Paste,
}
#[derive(Clone, Debug, Default)]
pub struct Terminal {
    pub lines: VecDeque<Line>,
    pub input: String,
    caret: crate::text_edit::Caret,
    pub history: Vec<String>,
    walk: Option<usize>,
    draft: String,
    /// Rows scrolled up from the bottom.
    pub scroll: usize,
    /// The running job's label (Ctrl+C stops it).
    pub busy: Option<String>,
    /// The current folder's name for the prompt.
    pub folder: String,
    pub help_hover: bool,
    high: Option<u16>,
    /// Bumped on every change (the view is rebuilt).
    pub revision: u64,
}
impl Terminal {
    pub fn prompt(&self) -> String {
        if self.folder.is_empty() {
            "awl ›".into()
        } else {
            format!("{} ›", self.folder)
        }
    }
    pub fn push(&mut self, kind: Kind, text: &str) {
        for part in text.split('\n') {
            let part = part.trim_end_matches('\r').replace('\t', "    ");
            self.lines.push_back(Line { kind, text: part });
            while self.lines.len() > MAX_LINES {
                self.lines.pop_front();
            }
        }
        self.scroll = 0;
        self.revision += 1;
    }
    pub fn print(&mut self, lines: Vec<(Kind, String)>) {
        for (k, t) in lines {
            self.push(k, &t);
        }
    }
    pub fn clear(&mut self) {
        self.lines.clear();
        self.scroll = 0;
        self.revision += 1;
    }
    fn editing(&mut self) -> (&mut String, &mut crate::text_edit::Caret) {
        self.caret.focus(1, &self.input);
        (&mut self.input, &mut self.caret)
    }
    pub fn mark(&self) -> crate::text_edit::Mark {
        let mut c = self.caret;
        c.focus(1, &self.input);
        c.mark(&self.input)
    }
    pub fn paste(&mut self, text: &str) {
        let one_line = text.replace(['\r', '\n'], " ");
        let (field, caret) = self.editing();
        caret.insert(field, &one_line, INPUT_MAX, |c| !c.is_control());
        self.revision += 1;
    }
    /// Set the whole line (Tab completion, history); the caret goes to the end.
    pub fn set_input(&mut self, text: String) {
        self.input = text.chars().take(INPUT_MAX).collect();
        self.caret = crate::text_edit::Caret::end(&self.input);
        self.revision += 1;
    }
    pub fn char(&mut self, unit: u16) {
        if (0xd800..=0xdbff).contains(&unit) {
            self.high = Some(unit);
            return;
        }
        let text = match self.high.take() {
            Some(h) => String::from_utf16_lossy(&[h, unit]),
            None => String::from_utf16_lossy(&[unit]),
        };
        if text.chars().any(char::is_control) {
            return;
        }
        self.paste(&text);
    }
    pub fn key(&mut self, vk: u16, ctrl: bool, shift: bool) -> Out {
        use crate::text_edit::Key;
        // Ctrl+C with nothing selected stops the job or drops the line.
        if ctrl && vk == 0x43 && self.mark().selection.is_none() {
            if self.busy.is_some() {
                return Out::Stop;
            }
            if !self.input.is_empty() {
                let line = format!("{} {}^C", self.prompt(), self.input);
                self.push(Kind::Input, &line);
                self.set_input(String::new());
            }
            return Out::None;
        }
        if ctrl && vk == 0x4C {
            self.clear();
            return Out::None;
        }
        match vk {
            0x0D => {
                let line = std::mem::take(&mut self.input);
                self.caret = crate::text_edit::Caret::default();
                self.walk = None;
                let shown = format!("{} {line}", self.prompt());
                self.push(Kind::Input, &shown);
                let t = line.trim();
                if !t.is_empty() && self.history.last().map(String::as_str) != Some(t) {
                    self.history.push(t.to_string());
                    if self.history.len() > HISTORY_MAX {
                        self.history.remove(0);
                    }
                }
                return Out::Run(line);
            }
            0x09 => return Out::Complete,
            0x26 => {
                if self.history.is_empty() {
                    return Out::None;
                }
                let at = match self.walk {
                    None => {
                        self.draft = self.input.clone();
                        self.history.len() - 1
                    }
                    Some(i) => i.saturating_sub(1),
                };
                self.walk = Some(at);
                self.set_input(self.history[at].clone());
                return Out::None;
            }
            0x28 => {
                if let Some(i) = self.walk {
                    if i + 1 < self.history.len() {
                        self.walk = Some(i + 1);
                        self.set_input(self.history[i + 1].clone());
                    } else {
                        self.walk = None;
                        let d = std::mem::take(&mut self.draft);
                        self.set_input(d);
                    }
                }
                return Out::None;
            }
            0x21 => {
                self.scroll += 5;
                self.revision += 1;
                return Out::None;
            }
            0x22 => {
                self.scroll = self.scroll.saturating_sub(5);
                self.revision += 1;
                return Out::None;
            }
            _ => {}
        }
        let (field, caret) = self.editing();
        let r = match caret.key(field, vk, ctrl, shift) {
            Key::Handled { .. } => Out::None,
            Key::Copy(t) => Out::Copy(t),
            Key::Paste => Out::Paste,
            Key::Unhandled => Out::None,
        };
        self.revision += 1;
        r
    }
    pub fn wheel(&mut self, notches: f64) {
        let rows = (notches * 3.).round() as i64;
        self.scroll = (self.scroll as i64 + rows).max(0) as usize;
        self.revision += 1;
    }
}

/// Wrap `text` at `cols` characters (hard wrap; monospace).
pub fn wrap(text: &str, cols: usize) -> Vec<String> {
    let cols = cols.max(8);
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return vec![String::new()];
    }
    chars.chunks(cols).map(|c| c.iter().collect()).collect()
}

// ------------------------------------------------------------------ layout and view

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub card: [f64; 4],
    pub help: [f64; 4],
    pub output: [f64; 4],
    pub prompt: [f64; 4],
}
pub fn layout(area: [f64; 4]) -> Layout {
    let [l, t, r, b] = area;
    Layout {
        card: area,
        help: [r - 40., t + 8., r - 10., t + 38.],
        output: [l + 16., t + 12., r - 48., b - 50.],
        prompt: [l + 8., b - 44., r - 8., b - 8.],
    }
}
pub fn columns(l: &Layout) -> usize {
    (((l.output[2] - l.output[0]) / (FONT * ADVANCE)).floor() as usize).max(8)
}
pub fn rows(l: &Layout) -> usize {
    (((l.output[3] - l.output[1]) / LINE_H).floor() as usize).max(1)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Help,
    Card,
}
pub fn hit(l: &Layout, x: f64, y: f64) -> Option<Hit> {
    let inside = |r: [f64; 4]| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
    if inside(l.help) {
        Some(Hit::Help)
    } else if inside(l.card) {
        Some(Hit::Card)
    } else {
        None
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub card: [f32; 4],
    pub help: [f32; 4],
    pub help_hover: bool,
    pub prompt_box: [f32; 4],
    pub prompt: String,
    pub input: String,
    pub mark: crate::text_edit::Mark,
    /// (top-left y, kind, text) of each visible row.
    pub rows: Vec<(f32, Kind, String)>,
    pub left: f32,
    pub font: f32,
    pub line_h: f32,
    pub busy: Option<String>,
    /// Rows hidden below (scrolled up).
    pub below: usize,
}
/// The visible rows (scrolled) and the clamped scroll.
pub fn visible(t: &Terminal, l: &Layout) -> (Vec<(Kind, String)>, usize) {
    let cols = columns(l);
    let mut all: Vec<(Kind, String)> = Vec::new();
    for line in &t.lines {
        for w in wrap(&line.text, cols) {
            all.push((line.kind, w));
        }
    }
    let n = rows(l);
    let max_scroll = all.len().saturating_sub(n);
    let scroll = t.scroll.min(max_scroll);
    let end = all.len() - scroll;
    let start = end.saturating_sub(n);
    (all[start..end].to_vec(), scroll)
}
pub fn view(t: &Terminal, l: &Layout, s: f64) -> View {
    let px = |r: [f64; 4]| r.map(|v| (v * s) as f32);
    let (shown, below) = visible(t, l);
    // Rows sit at the bottom of the output, newest last.
    let n = rows(l);
    let top = l.output[1] + (n - shown.len()) as f64 * LINE_H;
    View {
        card: px(l.card),
        help: px(l.help),
        help_hover: t.help_hover,
        prompt_box: px(l.prompt),
        prompt: t.prompt(),
        input: t.input.clone(),
        mark: t.mark(),
        rows: shown
            .into_iter()
            .enumerate()
            .map(|(i, (k, text))| (((top + i as f64 * LINE_H) * s) as f32, k, text))
            .collect(),
        left: (l.output[0] * s) as f32,
        font: (FONT * s) as f32,
        line_h: (LINE_H * s) as f32,
        busy: t.busy.clone(),
        below,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn w(s: &str) -> Vec<String> {
        words(s).unwrap()
    }
    fn ctx() -> Context {
        Context {
            installed: vec![
                ExtInfo {
                    id: "desktop-lyrics".into(),
                    name: "Desktop Lyrics".into(),
                    enabled: true,
                    settings: vec![
                        SettingInfo {
                            key: "order".into(),
                            label: "Coming lines".into(),
                            choices: vec!["Below".into(), "Above".into(), "None".into()],
                            value: "Below".into(),
                            ..Default::default()
                        },
                        SettingInfo {
                            key: "padding".into(),
                            label: "Padding".into(),
                            range: Some((0., 48.)),
                            value: "20".into(),
                            ..Default::default()
                        },
                        SettingInfo {
                            key: "glow".into(),
                            label: "Glow".into(),
                            toggle: true,
                            value: "on".into(),
                            ..Default::default()
                        },
                    ],
                },
                ExtInfo { id: "coin-catch".into(), name: "Coin Catch".into(), enabled: false, settings: vec![] },
            ],
            available: Some(vec![
                ("desktop-lyrics".into(), "Desktop Lyrics".into()),
                ("karaoke-bar".into(), "Karaoke Bar".into()),
                ("pulse".into(), "Pulse".into()),
            ]),
        }
    }

    #[test]
    fn t1_words() {
        assert_eq!(w("awl  config frost 0.5"), ["awl", "config", "frost", "0.5"]);
        assert_eq!(w(r#"awl compress "C:\My Files\a b.png" 500kb"#), ["awl", "compress", r"C:\My Files\a b.png", "500kb"]);
        assert_eq!(w(r#"x "" y"#), ["x", "", "y"]);
        assert_eq!(w(r"cd C:\Users"), ["cd", r"C:\Users"]);
        assert!(words(r#"awl "open"#).is_err());
        assert!(w("   ").is_empty());
    }

    #[test]
    fn t2_parse() {
        use crate::dashboard::Tab;
        let p = |s: &str| parse(&w(s));
        assert_eq!(p("install 1.16"), Ok(Cmd::Install(VersionSpec::Minor(1, 16))));
        assert_eq!(p("install v1.16.2"), Ok(Cmd::Install(VersionSpec::Exact(1, 16, 2))));
        assert_eq!(p("install latest"), Ok(Cmd::Install(VersionSpec::Latest)));
        assert_eq!(p("update"), Ok(Cmd::Install(VersionSpec::Latest)));
        assert!(p("install").unwrap_err().contains("Usage"));
        assert!(p("install banana").is_err());
        assert_eq!(p("config"), Ok(Cmd::ConfigList));
        assert_eq!(p("config frost"), Ok(Cmd::ConfigGet("frost".into())));
        assert_eq!(p("config frost 0.5"), Ok(Cmd::ConfigSet("frost".into(), "0.5".into())));
        assert!(p("config frost 7").is_err());
        assert!(p("config recent_apps maybe").is_err());
        assert!(p("config nope 1").unwrap_err().contains("awl config ?"));
        assert_eq!(p("config weather_location Lagos Nigeria"), Ok(Cmd::ConfigSet("weather_location".into(), "Lagos Nigeria".into())));
        assert_eq!(p("extension install Pulse"), Ok(Cmd::ExtInstall("pulse".into())));
        assert_eq!(p("ext list"), Ok(Cmd::ExtList));
        assert_eq!(p("ext enable pulse"), Ok(Cmd::ExtEnable("pulse".into(), false)));
        assert_eq!(p("ext enable pulse allow"), Ok(Cmd::ExtEnable("pulse".into(), true)));
        assert!(p("ext enable pulse please").is_err());
        assert_eq!(p("extension"), Ok(Cmd::ExtList));
        assert_eq!(p("extension uninstall pulse"), Ok(Cmd::ExtRemove("pulse".into())));
        assert_eq!(
            p("extension config desktop-lyrics order Above"),
            Ok(Cmd::ExtConfig("desktop-lyrics".into(), Some("order".into()), Some("Above".into())))
        );
        assert_eq!(p("extension config desktop-lyrics"), Ok(Cmd::ExtConfig("desktop-lyrics".into(), None, None)));
        assert!(p("extension config").is_err());
        assert!(p("extension frob x").is_err());
        assert_eq!(p("media"), Ok(Cmd::Media(Media::Status)));
        assert_eq!(p("media next"), Ok(Cmd::Media(Media::Next)));
        assert_eq!(p("media prev"), Ok(Cmd::Media(Media::Previous)));
        assert_eq!(p("media seek 1:30"), Ok(Cmd::Media(Media::Seek(90.))));
        assert_eq!(p("media loop song"), Ok(Cmd::Media(Media::Loop(Loop::Song))));
        assert!(p("media loop twice").is_err());
        assert_eq!(p("media volume -10"), Ok(Cmd::Media(Media::Volume(Level::Add(-10)))));
        assert_eq!(p("media search daft punk"), Ok(Cmd::Media(Media::Search("daft punk".into()))));
        assert_eq!(p("play daft punk"), Ok(Cmd::Play("daft punk".into())));
        assert_eq!(p("play"), Ok(Cmd::Media(Media::Play)));
        assert_eq!(p("volume"), Ok(Cmd::Volume(Level::Get)));
        assert_eq!(p("volume 40"), Ok(Cmd::Volume(Level::Set(40))));
        assert_eq!(p("volume +5"), Ok(Cmd::Volume(Level::Add(5))));
        assert!(p("volume 140").is_err());
        assert!(p("volume loud").is_err());
        assert_eq!(p("brightness 70%"), Ok(Cmd::Brightness(Level::Set(70))));
        assert_eq!(p("wifi off"), Ok(Cmd::Radio(Radio::Wifi, Some(false))));
        assert_eq!(p("bt"), Ok(Cmd::Radio(Radio::Bluetooth, None)));
        assert!(p("wifi sideways").is_err());
        assert_eq!(p("lyrics on"), Ok(Cmd::Lyrics(Some(true))));
        assert_eq!(p("island"), Ok(Cmd::Island(None)));
        assert_eq!(p("open media"), Ok(Cmd::Open(Tab::Media)));
        assert_eq!(p("open extensions"), Ok(Cmd::Open(Tab::Extensions)));
        assert!(p("open kitchen").is_err());
        assert_eq!(p(r#"compress "a b.png" 500kb"#), Ok(Cmd::Compress("a b.png".into(), Some(512_000))));
        assert_eq!(p("compress notes.txt"), Ok(Cmd::Compress("notes.txt".into(), None)));
        assert!(p("compress a.png huge").is_err());
        assert_eq!(p("convert a.png JPEG"), Ok(Cmd::Convert("a.png".into(), "jpg".into())));
        assert!(p("convert a.png gif").is_err());
        assert_eq!(p("quit"), Ok(Cmd::Quit));
        assert_eq!(p("capture"), Ok(Cmd::Capture));
        assert!(p("dance").unwrap_err().contains("awl ?"));
        let c = ctx();
        assert_eq!(interpret("dir /b", &c), Interp::Shell("dir /b".into()));
        assert_eq!(interpret("cls", &c), Interp::Clear);
        assert_eq!(interpret("cd ..", &c), Interp::Cd("..".into()));
        assert!(matches!(interpret("help", &c), Interp::Print(l) if l.len() > 10));
        assert!(matches!(interpret("awl", &c), Interp::Print(l) if l.len() > 10));
        assert_eq!(interpret("awl version", &c), Interp::Run(Cmd::Version));
        assert!(matches!(interpret("awl dance", &c), Interp::Print(l) if l[0].0 == Kind::Err));
    }

    fn words_of(i: Interp) -> Vec<String> {
        match i {
            Interp::Print(l) => l.into_iter().map(|(_, t)| t.split_whitespace().next().unwrap_or("").to_string()).collect(),
            o => panic!("not printed: {o:?}"),
        }
    }
    #[test]
    fn t3_options() {
        let c = ctx();
        let top = words_of(interpret("awl ?", &c));
        assert_eq!(top.len(), VERBS.len());
        assert!(top.contains(&"install".into()) && top.contains(&"extension".into()));
        assert_eq!(words_of(interpret("awl extension ?", &c)).len(), EXT_VERBS.len());
        assert!(words_of(interpret("awl media ?", &c)).contains(&"seek".into()));
        assert_eq!(words_of(interpret("awl config ?", &c)).len(), CONFIG.len());
        assert_eq!(words_of(interpret("awl config frost ?", &c)), ["<0.2–1>"]);
        assert_eq!(words_of(interpret("awl config recent_apps?", &c)), ["on", "off"]);
        assert_eq!(words_of(interpret("awl extension config desktop-lyrics ?", &c)), ["order", "padding", "glow"]);
        assert_eq!(words_of(interpret("awl extension config desktop-lyrics order ?", &c)), ["Below", "Above", "None"]);
        assert_eq!(words_of(interpret("awl extension config desktop-lyrics padding ?", &c)), ["<0–48>"]);
        assert_eq!(words_of(interpret("awl extension config desktop-lyrics glow ?", &c)), ["on", "off"]);
        // Only those not installed can be installed; only off ones enabled.
        assert_eq!(words_of(interpret("awl extension install ?", &c)), ["karaoke-bar", "pulse"]);
        assert_eq!(words_of(interpret("awl extension enable ?", &c)), ["coin-catch"]);
        assert_eq!(words_of(interpret("awl ext disable ?", &c)), ["desktop-lyrics"]);
        assert_eq!(words_of(interpret("awl media loop ?", &c)), ["off", "song", "queue"]);
        assert_eq!(words_of(interpret("awl open ?", &c)).len(), 5);
        assert_eq!(words_of(interpret("awl convert a.png ?", &c)), ["png", "jpg", "bmp", "tiff"]);
        // Nothing past a full command; never a Run.
        assert!(matches!(interpret("awl version ?", &c), Interp::Print(l) if l[0].0 == Kind::Dim));
        assert!(matches!(interpret("awl quit?", &c), Interp::Print(_)));
        assert!(matches!(interpret("?", &c), Interp::Print(l) if l.len() == 4));
    }

    #[test]
    fn t4_complete() {
        let c = ctx();
        assert_eq!(complete("aw", &c).0, "awl ");
        assert_eq!(complete("awl ext", &c).0, "awl extension ");
        let (s, opts) = complete("awl c", &c);
        assert_eq!(s, "awl c");
        assert_eq!(opts.iter().map(|o| o.word.as_str()).collect::<Vec<_>>(), ["config", "cellular", "compress", "convert", "capture"]);
        let (s, opts) = complete("awl co", &c);
        assert_eq!(s, "awl co");
        assert_eq!(opts.len(), 3);
        assert_eq!(complete("awl conf", &c).0, "awl config ");
        assert_eq!(complete("awl config spr", &c).0, "awl config springiness ");
        let (s, o) = complete("awl config island_a", &c);
        assert_eq!((s.as_str(), o.len()), ("awl config island_a", 2));
        assert_eq!(complete("awl config island_al", &c).0, "awl config island_always_on ");
        assert_eq!(complete("awl config isl", &c).0, "awl config island_a");
        assert_eq!(complete("awl extension config desktop-lyrics order a", &c).0, "awl extension config desktop-lyrics order Above ");
        assert_eq!(complete("awl zz", &c), ("awl zz".to_string(), Vec::new()));
        // Placeholders never complete.
        assert_eq!(complete("awl volume ", &c), ("awl volume ".to_string(), Vec::new()));
        assert_eq!(complete("", &c).1.len(), 4);
    }

    #[test]
    fn t5_screen() {
        let mut t = Terminal::default();
        for i in 0..(MAX_LINES + 20) {
            t.push(Kind::Out, &format!("line {i}"));
        }
        assert_eq!(t.lines.len(), MAX_LINES);
        assert_eq!(t.lines.front().unwrap().text, "line 20");
        assert_eq!(wrap("abcdefghij", 8), ["abcdefgh", "ij"]);
        assert_eq!(wrap("", 8), [""]);
        // History: no repeats in a row, capped, Up/Down restore the draft.
        for s in ["awl version", "awl version", "dir"] {
            t.set_input(s.into());
            assert_eq!(t.key(0x0D, false, false), Out::Run(s.into()));
        }
        assert_eq!(t.history, ["awl version", "dir"]);
        t.set_input("draft".into());
        t.key(0x26, false, false);
        assert_eq!(t.input, "dir");
        t.key(0x26, false, false);
        assert_eq!(t.input, "awl version");
        t.key(0x26, false, false);
        assert_eq!(t.input, "awl version");
        t.key(0x28, false, false);
        t.key(0x28, false, false);
        assert_eq!(t.input, "draft");
        for i in 0..(HISTORY_MAX + 5) {
            t.set_input(format!("c{i}"));
            t.key(0x0D, false, false);
        }
        assert_eq!(t.history.len(), HISTORY_MAX);
        // Typing: control characters are dropped.
        t.set_input(String::new());
        for u in "awl ?".encode_utf16().chain([0x09u16, 0x0D]) {
            t.char(u);
        }
        assert_eq!(t.input, "awl ?");
        // Ctrl+C: stops a job, else drops the line.
        t.busy = Some("dir".into());
        assert_eq!(t.key(0x43, true, false), Out::Stop);
        t.busy = None;
        assert_eq!(t.key(0x43, true, false), Out::None);
        assert_eq!(t.input, "");
        assert!(t.lines.back().unwrap().text.ends_with("^C"));
        // Scroll clamps to what there is.
        let l = layout([0., 0., 700., 280.]);
        t.scroll = 100_000;
        let (shown, scroll) = visible(&t, &l);
        assert_eq!(shown.len(), rows(&l));
        assert_eq!(scroll, MAX_LINES - rows(&l));
        t.wheel(-1e6);
        assert_eq!(t.scroll, 0);
        t.key(0x4C, true, false);
        assert!(t.lines.is_empty());
        let v = view(&t, &l, 1.5);
        assert!(v.rows.is_empty() && v.prompt == "awl ›");
    }

    #[test]
    fn t6_sizes_versions() {
        assert_eq!(size("500kb"), Some(512_000));
        assert_eq!(size("2mb"), Some(2 * 1024 * 1024));
        assert_eq!(size("1.5 MB"), Some(1_572_864));
        assert_eq!(size("800000"), Some(800_000));
        assert_eq!(size("0"), None);
        assert_eq!(size("5 parsecs"), None);
        let list = [(1, 0, 0), (1, 15, 0), (1, 16, 0), (1, 16, 2), (2, 0, 0)];
        assert_eq!(pick(VersionSpec::Minor(1, 16), &list), Some((1, 16, 2)));
        assert_eq!(pick(VersionSpec::Exact(1, 16, 0), &list), Some((1, 16, 0)));
        assert_eq!(pick(VersionSpec::Exact(1, 16, 1), &list), None);
        assert_eq!(pick(VersionSpec::Major(1), &list), Some((1, 16, 2)));
        assert_eq!(pick(VersionSpec::Latest, &list), Some((2, 0, 0)));
        assert_eq!(pick(VersionSpec::Minor(1, 17), &list), None);
        assert_eq!(time("1:02:03"), Some(3723.));
        assert_eq!(time("x"), None);
        assert_eq!(Level::Add(-30).apply(20), 0);
        assert_eq!(Level::Add(30).apply(90), 100);
    }
}
