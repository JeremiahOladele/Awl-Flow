//! AWL_151: running schedules. Works out which slot each enabled schedule
//! is in, which occurrences haven't been applied yet, and how long until
//! the next boundary (one alarm, no polling). Wallpapers resolve to the
//! wallpaper library's sources; the extension's own pictures live in its
//! folder.
use super::wallpaper_library::Source;
use awl_core::schedule::{self as sc, Schedule, Wallpaper};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Where a schedule's wallpaper is.
pub fn to_source(w: &Wallpaper, folder: &Path) -> Source {
    match w {
        Wallpaper::Image(f) => Source::Local(f.split('/').fold(folder.to_path_buf(), |p, part| p.join(part))),
        Wallpaper::Local(p) => Source::Local(PathBuf::from(p)),
        Wallpaper::Engine(p) => Source::Engine(PathBuf::from(p)),
        Wallpaper::Workshop(n) => Source::Workshop(*n),
    }
}
/// A library wallpaper as a schedule choice.
pub fn from_source(s: &Source) -> Wallpaper {
    match s {
        Source::Local(p) => Wallpaper::Local(p.to_string_lossy().into_owned()),
        Source::Engine(p) => Wallpaper::Engine(p.to_string_lossy().into_owned()),
        Source::Workshop(n) => Wallpaper::Workshop(*n),
    }
}
/// A slot that has just come on.
#[derive(Clone, Debug, PartialEq)]
pub struct Due {
    pub id: String,
    pub wallpaper: Option<Wallpaper>,
    pub event: Option<String>,
}
/// The occurrences applied so far (kept in settings).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Runner {
    pub applied: Vec<String>,
}
impl Runner {
    /// Slots on at `day`/`minute` not applied yet; afterwards they are.
    /// Keys of schedules no longer on are forgotten.
    pub fn due(&mut self, schedules: &[(String, Schedule)], day: i64, minute: u16) -> Vec<Due> {
        let mut out = Vec::new();
        let mut keys = Vec::new();
        for (id, s) in schedules {
            let Some((i, key)) = sc::occurrence(id, &s.slots, day, minute) else { continue };
            if !self.applied.contains(&key) {
                let slot = &s.slots[i];
                out.push(Due { id: id.clone(), wallpaper: slot.wallpaper.clone(), event: slot.event.clone() });
            }
            keys.push(key);
        }
        self.applied = keys;
        out
    }
}
/// How long until the next boundary of any schedule (None: no schedule,
/// so no alarm). A little past it, so the check lands inside the slot.
pub fn next_wait(schedules: &[(String, Schedule)], minute_of_day: f64) -> Option<Duration> {
    schedules
        .iter()
        .map(|(_, s)| sc::until_next(&s.slots, minute_of_day))
        .reduce(f64::min)
        .map(|m| Duration::from_secs_f64(m * 60. + 0.5))
}
/// The local day number and minute of day (with its fraction) now.
pub fn now() -> (i64, u16, f64) {
    let (y, mo, d, h, mi, s, ms, _) = awl_platform::clock::local_now();
    let day = sc::days_from_civil(i64::from(y), u32::from(mo), u32::from(d));
    let minute = h * 60 + mi;
    (day, minute, f64::from(minute) + (f64::from(s) + f64::from(ms) / 1000.) / 60.)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wallpaper_library::{Library, tests::Fake};
    use serde_json::json;
    fn schedule() -> Schedule {
        sc::parse(
            &json!({ "slots": [
                { "at": "06:00", "wallpaper": { "image": "pics/dawn.png" } },
                { "at": "18:00", "wallpaper": { "image": "dusk.jpg" }, "event": "evening" } ] }),
            None,
        )
        .unwrap()
    }
    /// AWL_151 W4 (with a fake backend; no real wallpaper changes).
    #[test]
    fn w4_schedules_apply_once_per_occurrence() {
        let schedules = vec![("timed".to_string(), schedule())];
        let mut r = Runner::default();
        let due = r.due(&schedules, 100, 7 * 60);
        assert_eq!(due, vec![Due { id: "timed".into(), wallpaper: Some(Wallpaper::Image("pics/dawn.png".into())), event: None }]);
        assert!(r.due(&schedules, 100, 7 * 60 + 30).is_empty(), "the same occurrence isn't applied twice");
        let restarted = Runner { applied: r.applied.clone() };
        assert!(restarted.clone().due(&schedules, 100, 17 * 60).is_empty(), "nor after a restart");
        let due = r.due(&schedules, 100, 18 * 60);
        assert_eq!(due[0].event.as_deref(), Some("evening"), "crossing a boundary applies the next slot");
        assert!(r.due(&schedules, 101, 60).is_empty(), "01:00 is still yesterday's 18:00 slot");
        assert_eq!(r.due(&schedules, 101, 6 * 60).len(), 1);
        // Editing the slot on now applies it.
        let mut edited = schedule();
        edited.slots[0].wallpaper = Some(Wallpaper::Local(r"C:\w\lake.jpg".into()));
        let edited = vec![("timed".to_string(), edited)];
        assert_eq!(r.due(&edited, 101, 6 * 60 + 1)[0].wallpaper, Some(Wallpaper::Local(r"C:\w\lake.jpg".into())));
        // Turned off and on again: applies again.
        assert!(r.due(&[], 101, 7 * 60).is_empty());
        assert_eq!(r.due(&edited, 101, 7 * 60).len(), 1);
        // The next boundary.
        assert_eq!(next_wait(&schedules, 17. * 60.), Some(Duration::from_secs_f64(3600.5)));
        assert_eq!(next_wait(&[], 0.), None, "no schedule, no alarm");
        // Resolving: the extension's pictures in its folder; library sources.
        let folder = Path::new(r"C:\ext\timed");
        assert_eq!(to_source(&Wallpaper::Image("pics/dawn.png".into()), folder), Source::Local(folder.join("pics").join("dawn.png")));
        for s in [Source::Local(r"C:\w\a.jpg".into()), Source::Engine(r"D:\p\project.json".into()), Source::Workshop(7)] {
            assert_eq!(to_source(&from_source(&s), folder), s);
        }
        // Applying on every monitor goes through the backend, in a batch.
        let dir = std::env::temp_dir().join(format!("awl-w4-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("pics")).unwrap();
        std::fs::write(dir.join("pics").join("dawn.png"), b"png").unwrap();
        let mut library = Library::new(None, Vec::new(), false);
        let mut fake = Fake::default();
        let source = to_source(&Wallpaper::Image("pics/dawn.png".into()), &dir);
        for m in 0..2 {
            library.apply_source(&source, m, &mut fake).unwrap();
        }
        assert_eq!(fake.calls.len(), 2);
        assert!(fake.calls.iter().enumerate().all(|(m, c)| c.0 == "local" && c.2 == m && c.1 == dir.join("pics").join("dawn.png")));
        assert!(library.apply_source(&Source::Local(dir.join("missing.png")), 0, &mut fake).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
