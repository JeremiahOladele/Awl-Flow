//! Recently opened apps (AWL_110.md): the last seven apps whose windows
//! appeared while Awl runs, newest first. An app is an executable path or a
//! packaged app ID, the two kinds a dock pin has, so the dock shows, names,
//! launches and focuses them with the pin code.
use awl_config::DockPin;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub const LIMIT: usize = 7;
const FILE_LIMIT: u64 = 16 * 1024;
const PACKAGED: &str = "shell:AppsFolder\\";

/// Same app: exe paths and app IDs compare case-insensitively.
pub fn same(a: &DockPin, b: &DockPin) -> bool {
    match (a, b) {
        (DockPin::Exe(a), DockPin::Exe(b)) | (DockPin::Packaged(a), DockPin::Packaged(b)) => {
            a.eq_ignore_ascii_case(b)
        }
        _ => false,
    }
}

/// The app behind a dock identity (an exe path, or `shell:AppsFolder\<id>`).
pub fn from_identity(identity: &str) -> Option<DockPin> {
    let identity = identity.trim();
    if identity.len() > PACKAGED.len()
        && identity.is_char_boundary(PACKAGED.len())
        && identity[..PACKAGED.len()].eq_ignore_ascii_case(PACKAGED)
    {
        return Some(DockPin::Packaged(identity[PACKAGED.len()..].to_string()));
    }
    let path = Path::new(identity);
    (path.is_absolute()
        && path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("exe")))
    .then(|| DockPin::Exe(identity.to_string()))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recent {
    pub apps: Vec<DockPin>,
}

impl Recent {
    /// Move `app` to the front (no duplicates, at most LIMIT). True when the
    /// list changed.
    pub fn push(&mut self, app: DockPin) -> bool {
        if self.apps.first().is_some_and(|first| same(first, &app)) {
            return false;
        }
        self.apps.retain(|a| !same(a, &app));
        self.apps.insert(0, app);
        self.apps.truncate(LIMIT);
        true
    }
    /// One app per line: `exe\t<path>` or `app\t<id>`; other lines are skipped.
    pub fn parse(text: &str) -> Self {
        let mut recent = Self::default();
        for line in text.lines().rev() {
            let app = match line.split_once('\t') {
                Some(("exe", path)) => from_identity(path).filter(|a| matches!(a, DockPin::Exe(_))),
                Some(("app", id)) if !id.trim().is_empty() && !id.contains(['\\', '/']) => {
                    Some(DockPin::Packaged(id.trim().to_string()))
                }
                _ => None,
            };
            if let Some(app) = app {
                recent.push(app);
            }
        }
        recent
    }
    pub fn text(&self) -> String {
        self.apps
            .iter()
            .map(|a| match a {
                DockPin::Exe(path) => format!("exe\t{path}\n"),
                DockPin::Packaged(id) => format!("app\t{id}\n"),
            })
            .collect()
    }
    pub fn path() -> Option<PathBuf> {
        std::env::var_os("LOCALAPPDATA")
            .map(|p| awl_core::product::data_path(Path::new(&p), "recent-apps.txt"))
    }
    /// A missing or unreadable file is an empty list.
    pub fn load(path: &Path) -> Self {
        use std::io::Read;
        let mut text = String::new();
        match std::fs::File::open(path).map(|file| file.take(FILE_LIMIT).read_to_string(&mut text))
        {
            Ok(Ok(_)) => Self::parse(&text),
            _ => Self::default(),
        }
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, self.text())
    }
    pub fn remove(path: &Path) -> std::io::Result<()> {
        match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

/// Which app windows are new. The first observation is the baseline (apps
/// already open when Awl starts are not "opened"); later, a process not seen
/// before counts once its identity is known.
#[derive(Debug, Default)]
pub struct Recorder {
    seen: HashSet<(u32, u64)>,
    started: bool,
}

impl Recorder {
    /// `windows`: each running window's process (pid, creation time) and
    /// its resolved identity, in dock order. Returns newly opened apps,
    /// oldest first.
    pub fn observe<'a>(
        &mut self,
        windows: impl IntoIterator<Item = ((u32, u64), Option<&'a str>)>,
    ) -> Vec<DockPin> {
        let windows: Vec<_> = windows.into_iter().collect();
        let present: HashSet<_> = windows.iter().map(|(k, _)| *k).collect();
        self.seen.retain(|k| present.contains(k));
        if !self.started {
            self.started = true;
            self.seen = present;
            return Vec::new();
        }
        let mut opened = Vec::new();
        for (key, identity) in windows {
            if self.seen.contains(&key) {
                continue;
            }
            let Some(identity) = identity else { continue };
            self.seen.insert(key);
            if let Some(app) = from_identity(identity) {
                opened.push(app);
            }
        }
        opened
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn exe(p: &str) -> DockPin {
        DockPin::Exe(p.into())
    }

    /// AWL_110 R1.
    #[test]
    fn r1_newest_first_limit_dedupe_and_file() {
        let mut r = Recent::default();
        for n in 0..9 {
            assert!(r.push(exe(&format!(r"C:\Apps\a{n}.exe"))));
        }
        assert_eq!(r.apps.len(), LIMIT);
        assert_eq!(r.apps[0], exe(r"C:\Apps\a8.exe"));
        assert_eq!(r.apps[6], exe(r"C:\Apps\a2.exe"));
        // Re-opening moves to the front without a duplicate, any case.
        assert!(r.push(exe(r"c:\apps\A5.EXE")));
        assert_eq!(r.apps.len(), LIMIT);
        assert!(same(&r.apps[0], &exe(r"C:\Apps\a5.exe")));
        assert_eq!(
            r.apps
                .iter()
                .filter(|a| same(a, &exe(r"C:\Apps\a5.exe")))
                .count(),
            1
        );
        assert!(!r.push(exe(r"C:\APPS\a5.exe")), "already newest");
        assert!(r.push(DockPin::Packaged(
            "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App".into()
        )));
        let back = Recent::parse(&r.text());
        assert_eq!(back.apps.len(), r.apps.len());
        assert!(back.apps.iter().zip(&r.apps).all(|(a, b)| same(a, b)));
        // Bad lines are skipped; the good ones keep their order.
        let text = "exe\tC:\\One\\one.exe\njunk\napp\t\nexe\trelative.exe\nexe\tC:\\x.txt\napp\tbad\\id\napp\tPkg!App\n";
        let parsed = Recent::parse(text);
        assert_eq!(
            parsed.apps,
            vec![exe(r"C:\One\one.exe"), DockPin::Packaged("Pkg!App".into())]
        );
        // File round trip, missing file = empty, remove is idempotent.
        let dir = std::env::temp_dir().join(format!("awl-recent-{}", std::process::id()));
        let path = dir.join("Awl-Flow").join("recent-apps.txt");
        assert_eq!(Recent::load(&path), Recent::default());
        back.save(&path).unwrap();
        assert_eq!(Recent::load(&path).apps.len(), back.apps.len());
        Recent::remove(&path).unwrap();
        Recent::remove(&path).unwrap();
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn r1_identities() {
        assert_eq!(
            from_identity(r"C:\Windows\notepad.exe"),
            Some(exe(r"C:\Windows\notepad.exe"))
        );
        assert_eq!(
            from_identity(r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
            Some(DockPin::Packaged(
                "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App".into()
            ))
        );
        for bad in ["", "notepad.exe", r"C:\file.txt", r"shell:AppsFolder\"] {
            assert_eq!(from_identity(bad), None, "{bad}");
        }
    }

    /// AWL_110 R2.
    #[test]
    fn r2_baseline_new_process_and_resolution() {
        let mut rec = Recorder::default();
        let a = r"C:\Apps\a.exe";
        let b = r"C:\Apps\b.exe";
        // Baseline: open at start, never recorded, even once resolved.
        assert!(
            rec.observe([((1, 10), Some(a)), ((2, 20), None)])
                .is_empty()
        );
        assert!(
            rec.observe([((1, 10), Some(a)), ((2, 20), Some(b))])
                .is_empty()
        );
        // A new process: waits for its identity, then counts once.
        assert!(
            rec.observe([((1, 10), Some(a)), ((3, 30), None)])
                .is_empty()
        );
        assert_eq!(
            rec.observe([((1, 10), Some(a)), ((3, 30), Some(b))]),
            vec![exe(b)]
        );
        assert!(
            rec.observe([((1, 10), Some(a)), ((3, 30), Some(b))])
                .is_empty()
        );
        // A second window of the same process doesn't count again.
        assert!(
            rec.observe([((3, 30), Some(b)), ((3, 30), Some(b))])
                .is_empty()
        );
        // Closed and reopened (new process) counts again.
        assert!(rec.observe([]).is_empty());
        assert_eq!(rec.observe([((4, 40), Some(a))]), vec![exe(a)]);
        // Unknown identities are marked seen but not recorded.
        assert!(
            rec.observe([((4, 40), Some(a)), ((5, 50), Some("weird"))])
                .is_empty()
        );
    }
}
