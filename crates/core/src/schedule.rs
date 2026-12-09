//! AWL_151: the schedule ability. An extension lists times of day, each
//! with actions (a wallpaper, an event for its script); the owner can edit
//! the times and pick wallpapers from their own library. Pure: parsing,
//! the slot that's on now, the next boundary, and the editing steps.
use serde_json::{Map, Value, json};

pub const MAX_SLOTS: usize = 12;
pub const MAX_IMAGES: usize = 12;
pub const DAY: u16 = 24 * 60;
/// The owner's slots live in the extension's config under this key.
pub const CONFIG_KEY: &str = "schedule.slots";
const PATH_MAX: usize = 520;

/// A wallpaper a slot applies.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Wallpaper {
    /// A PNG/JPG in the extension's folder.
    Image(String),
    /// From the owner's wallpaper library (owner slots only).
    Local(String),
    Engine(String),
    Workshop(u64),
}
impl Wallpaper {
    pub fn to_json(&self) -> Value {
        match self {
            Self::Image(f) => json!({ "image": f }),
            Self::Local(p) => json!({ "local": p }),
            Self::Engine(p) => json!({ "engine": p }),
            Self::Workshop(n) => json!({ "workshop": n }),
        }
    }
    fn parse(v: &Value, owner: bool) -> Result<Self, String> {
        let o = v.as_object().ok_or("wallpaper must be an object")?;
        if o.len() != 1 {
            return Err("wallpaper takes one of image, local, engine, workshop".into());
        }
        let (k, val) = o.iter().next().ok_or("wallpaper is empty")?;
        let path = |val: &Value| -> Result<String, String> {
            let s = val.as_str().ok_or("wallpaper path must be text")?;
            let absolute = s.len() > 3 && s.as_bytes()[1] == b':' && matches!(s.as_bytes()[2], b'\\' | b'/');
            if s.is_empty() || s.len() > PATH_MAX || !absolute || s.contains('\0') {
                return Err("wallpaper path must be a full path".into());
            }
            Ok(s.to_owned())
        };
        match k.as_str() {
            "image" => {
                let f = val.as_str().ok_or("image must be a file name")?;
                image_path(f)?;
                Ok(Self::Image(f.to_owned()))
            }
            "local" | "engine" | "workshop" if !owner => {
                Err("an extension's own slots can only use its images".into())
            }
            "local" => Ok(Self::Local(path(val)?)),
            "engine" => Ok(Self::Engine(path(val)?)),
            "workshop" => match val.as_u64() {
                Some(n) if n > 0 => Ok(Self::Workshop(n)),
                _ => Err("workshop must be an item id".into()),
            },
            _ => Err(format!("unknown wallpaper {k:?}")),
        }
    }
}
fn image_path(f: &str) -> Result<(), String> {
    crate::extensions::check_path(f)?;
    let ext = f.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    if !matches!(ext.as_str(), "png" | "jpg" | "jpeg") {
        return Err(format!("{f:?} must be png or jpg"));
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    /// Minutes after midnight.
    pub at: u16,
    pub wallpaper: Option<Wallpaper>,
    pub event: Option<String>,
}
impl Slot {
    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        m.insert("at".into(), Value::String(time_text(self.at)));
        if let Some(w) = &self.wallpaper {
            m.insert("wallpaper".into(), w.to_json());
        }
        if let Some(e) = &self.event {
            m.insert("event".into(), Value::String(e.clone()));
        }
        Value::Object(m)
    }
}
/// A picture the extension offers, with its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub file: String,
    pub name: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schedule {
    /// Sorted by time, unique, 1..=MAX_SLOTS.
    pub slots: Vec<Slot>,
    pub images: Vec<Picture>,
    pub editable: bool,
}
impl Schedule {
    pub fn has_wallpaper(&self) -> bool {
        self.slots.iter().any(|s| s.wallpaper.is_some())
    }
}

/// "HH:MM" → minutes; two digits each, 00:00–23:59.
pub fn parse_time(s: &str) -> Option<u16> {
    let b = s.as_bytes();
    if b.len() != 5 || b[2] != b':' || ![0, 1, 3, 4].iter().all(|&i| b[i].is_ascii_digit()) {
        return None;
    }
    let h = u16::from(b[0] - b'0') * 10 + u16::from(b[1] - b'0');
    let m = u16::from(b[3] - b'0') * 10 + u16::from(b[4] - b'0');
    (h < 24 && m < 60).then_some(h * 60 + m)
}
pub fn time_text(at: u16) -> String {
    format!("{:02}:{:02}", at / 60 % 24, at % 60)
}
fn slot(v: &Value, owner: bool) -> Result<Slot, String> {
    let o = v.as_object().ok_or("each slot must be an object")?;
    let at = o
        .get("at")
        .and_then(Value::as_str)
        .and_then(parse_time)
        .ok_or("slot times must be HH:MM")?;
    for k in o.keys() {
        if !matches!(k.as_str(), "at" | "wallpaper" | "event") {
            return Err(format!("unknown slot field {k:?}"));
        }
    }
    let wallpaper = match o.get("wallpaper") {
        None | Some(Value::Null) => None,
        Some(w) => Some(Wallpaper::parse(w, owner)?),
    };
    let event = match o.get("event") {
        None | Some(Value::Null) => None,
        Some(Value::String(e)) if !e.is_empty() && e.chars().count() <= 40 => Some(e.clone()),
        Some(_) => return Err("event must be a name of up to 40 characters".into()),
    };
    if wallpaper.is_none() && event.is_none() {
        return Err(format!("the {} slot does nothing", time_text(at)));
    }
    Ok(Slot { at, wallpaper, event })
}
/// Slots from JSON: sorted, unique times, 1..=MAX_SLOTS.
pub fn parse_slots(v: &Value, owner: bool) -> Result<Vec<Slot>, String> {
    let list = v.as_array().ok_or("slots must be a list")?;
    if list.is_empty() || list.len() > MAX_SLOTS {
        return Err(format!("a schedule has 1 to {MAX_SLOTS} times"));
    }
    let mut slots = list.iter().map(|s| slot(s, owner)).collect::<Result<Vec<_>, _>>()?;
    slots.sort_by_key(|s| s.at);
    if slots.windows(2).any(|w| w[0].at == w[1].at) {
        return Err("two slots share a time".into());
    }
    Ok(slots)
}
pub fn slots_json(slots: &[Slot]) -> Value {
    Value::Array(slots.iter().map(Slot::to_json).collect())
}
/// The manifest's `schedule` section; `owner` = the owner's slots, which
/// replace the extension's own.
pub fn parse(v: &Value, owner: Option<&Value>) -> Result<Schedule, String> {
    let o = v.as_object().ok_or("schedule must be an object")?;
    let mut images = Vec::new();
    if let Some(list) = o.get("images") {
        let list = list.as_array().ok_or("images must be a list")?;
        if list.len() > MAX_IMAGES {
            return Err(format!("at most {MAX_IMAGES} images"));
        }
        for i in list {
            let file = i.get("file").and_then(Value::as_str).ok_or("each image needs a file")?;
            image_path(file)?;
            let name = i.get("name").and_then(Value::as_str).unwrap_or(file);
            if name.is_empty() || name.chars().count() > 40 {
                return Err("image names are 1 to 40 characters".into());
            }
            images.push(Picture { file: file.to_owned(), name: name.to_owned() });
        }
    }
    let editable = o.get("editable").map_or(Ok(true), |e| e.as_bool().ok_or("editable must be true or false"))?;
    let own = parse_slots(o.get("slots").ok_or("schedule needs slots")?, false)?;
    let slots = match owner {
        Some(s) if editable => parse_slots(s, true)?,
        _ => own,
    };
    Ok(Schedule { slots, images, editable })
}

/// The slot on at `minute` (0..1440): the last one at or before it, else
/// the last of the day (still on from yesterday).
pub fn current(slots: &[Slot], minute: u16) -> usize {
    slots.iter().rposition(|s| s.at <= minute).unwrap_or(slots.len().saturating_sub(1))
}
/// Minutes from `minute_of_day` (fractional) to the next slot boundary;
/// a single slot never changes, so 24 h.
pub fn until_next(slots: &[Slot], minute_of_day: f64) -> f64 {
    let day = f64::from(DAY);
    if slots.len() < 2 {
        return day;
    }
    slots
        .iter()
        .map(|s| {
            let d = f64::from(s.at) - minute_of_day;
            if d > 1e-9 { d } else { d + day }
        })
        .fold(day, f64::min)
}
/// Days since 1970-01-01 for a civil date.
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::from(m);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}
/// Which occurrence of the slot on now: its id, start day and contents.
/// Applying is done once per key.
pub fn occurrence(id: &str, slots: &[Slot], day: i64, minute: u16) -> Option<(usize, String)> {
    if slots.is_empty() {
        return None;
    }
    let i = current(slots, minute);
    let start = if slots[i].at <= minute { day } else { day - 1 };
    Some((i, format!("{id}|{start}|{}", slots[i].to_json())))
}

// Editing (AWL_151 W3). Each returns the new slot list, or None when the
// step isn't possible.
/// Move slot `i` by `delta` minutes, wrapping round the day and skipping
/// over times already taken.
pub fn step_time(slots: &[Slot], i: usize, delta: i32) -> Option<Vec<Slot>> {
    let s = slots.get(i)?;
    let day = i32::from(DAY);
    let mut at = i32::from(s.at);
    for _ in 0..(day / delta.abs().max(1)) {
        at = (at + delta).rem_euclid(day);
        if !slots.iter().enumerate().any(|(j, o)| j != i && i32::from(o.at) == at) {
            let mut out = slots.to_vec();
            out[i].at = at as u16;
            out.sort_by_key(|s| s.at);
            return Some(out);
        }
    }
    None
}
/// Slot `i`'s wallpaper moved `dir` places through `choices` (wrapping);
/// one not among them goes to the first.
pub fn cycle(slots: &[Slot], i: usize, choices: &[Wallpaper], dir: i32) -> Option<Vec<Slot>> {
    let s = slots.get(i)?;
    if choices.is_empty() {
        return None;
    }
    let n = choices.len() as i32;
    let next = match s.wallpaper.as_ref().and_then(|w| choices.iter().position(|c| c == w)) {
        Some(p) => (p as i32 + dir).rem_euclid(n) as usize,
        None => 0,
    };
    let mut out = slots.to_vec();
    out[i].wallpaper = Some(choices[next].clone());
    Some(out)
}
pub fn remove(slots: &[Slot], i: usize) -> Option<Vec<Slot>> {
    if slots.len() < 2 || i >= slots.len() {
        return None;
    }
    let mut out = slots.to_vec();
    out.remove(i);
    Some(out)
}
/// A new slot three hours after the last (or the next free quarter hour),
/// showing `wallpaper`.
pub fn add(slots: &[Slot], wallpaper: Option<Wallpaper>) -> Option<Vec<Slot>> {
    if slots.len() >= MAX_SLOTS {
        return None;
    }
    let start = slots.last().map_or(9 * 60, |s| (s.at + 180) % DAY);
    let mut at = start - start % 15;
    for _ in 0..96 {
        if !slots.iter().any(|s| s.at == at) {
            let mut out = slots.to_vec();
            out.push(Slot { at, wallpaper, event: None });
            out.sort_by_key(|s| s.at);
            return Some(out);
        }
        at = (at + 15) % DAY;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    fn four() -> Vec<Slot> {
        ["06:00", "12:00", "18:00", "22:00"]
            .iter()
            .map(|t| Slot { at: parse_time(t).unwrap(), wallpaper: Some(Wallpaper::Image(format!("{}.png", &t[..2]))), event: None })
            .collect()
    }
    #[test]
    fn w1_schedules_parse_and_bad_ones_are_refused() {
        let good = json!({ "images": [{ "file": "dawn.png", "name": "Dawn" }],
            "slots": [{ "at": "18:00", "wallpaper": { "image": "dusk.jpg" } }, { "at": "06:07", "wallpaper": { "image": "dawn.png" }, "event": "morning" }] });
        let s = parse(&good, None).unwrap();
        assert_eq!(s.slots.iter().map(|s| s.at).collect::<Vec<_>>(), vec![367, 1080]);
        assert!(s.editable && s.has_wallpaper());
        assert_eq!(s.images[0].name, "Dawn");
        let slot = |at: &str| json!({ "slots": [{ "at": at, "event": "x" }] });
        for t in ["24:00", "6:00", "ab:cd", "12:60", ""] {
            assert!(parse(&slot(t), None).is_err(), "{t}");
        }
        let dup = json!({ "slots": [{ "at": "06:00", "event": "a" }, { "at": "06:00", "event": "b" }] });
        assert!(parse(&dup, None).is_err());
        assert!(parse(&json!({ "slots": [] }), None).is_err());
        let many: Vec<Value> = (0..13).map(|h| json!({ "at": format!("{h:02}:00"), "event": "e" })).collect();
        assert!(parse(&json!({ "slots": many }), None).is_err());
        assert!(parse(&json!({ "slots": [{ "at": "06:00" }] }), None).is_err(), "no action");
        for bad in ["../x.png", "C:/x.png", "x.exe", "/x.png", "a\\b.png"] {
            let v = json!({ "slots": [{ "at": "06:00", "wallpaper": { "image": bad } }] });
            assert!(parse(&v, None).is_err(), "{bad}");
        }
        for w in [json!({ "local": "C:\\w\\a.jpg" }), json!({ "engine": "D:\\p\\project.json" }), json!({ "workshop": 12 })] {
            let manifest = json!({ "slots": [{ "at": "06:00", "wallpaper": w.clone() }] });
            assert!(parse(&manifest, None).is_err(), "manifest may not use {w}");
            let owner = json!([{ "at": "07:30", "wallpaper": w }]);
            let s = parse(&good, Some(&owner)).unwrap();
            assert_eq!(s.slots.len(), 1, "owner slots replace the extension's");
            assert_eq!(s.slots[0].at, 450);
        }
        assert!(parse(&good, Some(&json!([{ "at": "07:30", "wallpaper": { "local": "relative.jpg" } }]))).is_err());
        let fixed = json!({ "editable": false, "slots": [{ "at": "06:00", "event": "a" }] });
        assert_eq!(parse(&fixed, Some(&json!([{ "at": "09:00", "event": "b" }]))).unwrap().slots[0].at, 360);
    }
    #[test]
    fn w2_current_slot_and_next_boundary() {
        let s = four();
        assert_eq!(current(&s, 0), 3);
        assert_eq!(current(&s, 360), 0);
        assert_eq!(current(&s, 719), 0);
        assert_eq!(current(&s, 1439), 3);
        assert_eq!(until_next(&s, 0.), 360.);
        assert_eq!(until_next(&s, 360.), 360.);
        assert_eq!(until_next(&s, 1319.5), 0.5);
        assert_eq!(until_next(&s, 1350.), 450.);
        assert_eq!(until_next(&s[..1], 100.), 1440.);
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2026, 12, 9) - days_from_civil(2026, 11, 30), 9);
        assert_eq!(days_from_civil(2025, 3, 1) - days_from_civil(2025, 2, 28), 1);
        let (i, early) = occurrence("t", &s, 100, 30).unwrap();
        assert_eq!(i, 3);
        assert!(early.starts_with("t|99|"), "00:30 is yesterday's 22:00 slot");
        assert_eq!(occurrence("t", &s, 99, 1330).unwrap().1, early);
        assert_ne!(occurrence("t", &s, 100, 361).unwrap().1, early);
    }
    #[test]
    fn w3_editing_steps() {
        let s = four();
        let up = step_time(&s, 3, 60).unwrap();
        assert_eq!(up[3].at, 23 * 60);
        let wrap = step_time(&up, 3, 60).unwrap();
        assert_eq!(wrap[0].at, 0, "23:00 + 1 h wraps to 00:00 and sorts first");
        let skip = step_time(&s, 0, 6 * 60).unwrap();
        assert_eq!(skip.iter().map(|s| s.at).collect::<Vec<_>>(), vec![0, 720, 1080, 1320], "12:00 and 18:00 are taken");
        let back = step_time(&s, 0, -15).unwrap();
        assert_eq!(back[0].at, 345);
        let choices = [Wallpaper::Image("a.png".into()), Wallpaper::Local(r"C:\w\b.jpg".into())];
        let c = cycle(&s, 1, &choices, 1).unwrap();
        assert_eq!(c[1].wallpaper, Some(choices[0].clone()), "not among the choices: the first");
        let c = cycle(&c, 1, &choices, 1).unwrap();
        assert_eq!(c[1].wallpaper, Some(choices[1].clone()));
        let c = cycle(&c, 1, &choices, 1).unwrap();
        assert_eq!(c[1].wallpaper, Some(choices[0].clone()), "wraps");
        let c = cycle(&c, 1, &choices, -1).unwrap();
        assert_eq!(c[1].wallpaper, Some(choices[1].clone()), "wraps back");
        let one = remove(&remove(&remove(&s, 0).unwrap(), 0).unwrap(), 0).unwrap();
        assert_eq!(one.len(), 1);
        assert!(remove(&one, 0).is_none(), "the last slot stays");
        let mut grown = one.clone();
        while let Some(g) = add(&grown, Some(choices[0].clone())) {
            grown = g;
        }
        assert_eq!(grown.len(), MAX_SLOTS, "add stops at 12");
        assert!(grown.windows(2).all(|w| w[0].at < w[1].at));
        let json = slots_json(&grown);
        assert_eq!(parse_slots(&json, true).unwrap(), grown, "round-trips");
    }
}
