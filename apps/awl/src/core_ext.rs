//! AWL_152: running core extensions. Starts and stops each enabled core
//! extension's script, keeps its latest widget trees, and hands its
//! sections to the top panel, the drawer and the border. Presses come
//! back as events for the script. Logs: ids, counts and error kinds.
use super::scripts::{self, Device, FromScript, Runtime};
use awl_core::core_extension::{Act, Core, Permission, Place, SectionDef, SectionState};
use awl_core::extensions::Sprite;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

struct Run {
    id: String,
    core: Core,
    perms: Vec<Permission>,
    runtime: Option<Runtime>,
}
/// What changed for the app to show.
#[derive(Clone, Debug, PartialEq)]
pub enum Update {
    Tree(String, String, Value),
    Stopped(String, String),
    /// The extension asked for the file dialog.
    Pick(String),
}
#[derive(Default)]
pub struct Cores {
    runs: Vec<Run>,
    pub device: Arc<Mutex<Device>>,
    /// Pictures widgets may show, by "<id>/<file>".
    pub images: HashMap<String, Sprite>,
    /// The latest trees and stops, to seed sections made later.
    trees: HashMap<(String, String), Value>,
    stopped: HashMap<String, String>,
}
/// `%LOCALAPPDATA%\Awl-Flow\extension-data\<id>`.
pub fn data_dir(id: &str) -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(|p| awl_core::product::data_path(Path::new(&p), "extension-data"))
        .unwrap_or_else(std::env::temp_dir)
        .join(id)
}
fn now() -> scripts::Now {
    let (y, mo, d, h, mi, s, _, wd) = awl_platform::clock::local_now();
    scripts::Now {
        year: i64::from(y),
        month: i64::from(mo),
        day: i64::from(d),
        hour: i64::from(h),
        minute: i64::from(mi),
        second: i64::from(s),
        weekday: i64::from(wd),
    }
}
/// CPU and memory read on the script's thread when it asks (no sampling
/// in between).
fn probe() -> scripts::Probe {
    let prev = Mutex::new(None);
    Arc::new(move |d: &mut Device| {
        let Ok(mut prev) = prev.lock() else { return };
        let (cpu, memory) = awl_platform::performance::cpu_memory(&mut prev);
        if let Some(c) = cpu {
            d.cpu = f64::from(c);
        }
        if let Some((used, total)) = memory {
            let gb = |b: u64| (b as f64 / 1e9 * 10.).round() / 10.;
            d.memory = (gb(used), gb(total));
        }
    })
}
impl Cores {
    /// Match the running scripts to the enabled core extensions (with
    /// what each was granted). Returns whether the sections changed.
    pub fn sync(
        &mut self,
        active: &[(String, Core)],
        granted: impl Fn(&str) -> Vec<Permission>,
        folder: impl Fn(&str) -> Option<PathBuf>,
        wake: u32,
        log: &mut impl std::io::Write,
    ) -> bool {
        let before: Vec<(String, Core, Vec<Permission>)> =
            self.runs.iter().map(|r| (r.id.clone(), r.core.clone(), r.perms.clone())).collect();
        let wanted: Vec<(String, Core, Vec<Permission>)> =
            active.iter().map(|(id, c)| (id.clone(), c.clone(), granted(id))).collect();
        if before == wanted {
            return false;
        }
        // Stop what changed or went away; start what's new.
        let mut keep = Vec::new();
        for r in std::mem::take(&mut self.runs) {
            if wanted.iter().any(|(id, c, p)| *id == r.id && *c == r.core && *p == r.perms) {
                keep.push(r);
            } else {
                let _ = writeln!(log, "extension script stop id={}", r.id);
                self.trees.retain(|(id, _), _| *id != r.id);
                self.stopped.remove(&r.id);
                self.images.retain(|k, _| !k.starts_with(&format!("{}/", r.id)));
            }
        }
        for (id, core, perms) in wanted {
            if keep.iter().any(|r: &Run| r.id == id) {
                continue;
            }
            let dir = folder(&id);
            let runtime = core.script.as_ref().and_then(|file| {
                let path = dir.as_ref()?.join(file);
                let size = std::fs::metadata(&path).ok()?.len();
                if size > awl_core::core_extension::SCRIPT_MAX {
                    self.stopped.insert(id.clone(), "script too large".into());
                    return None;
                }
                let source = std::fs::read_to_string(&path).ok()?;
                let _ = writeln!(log, "extension script start id={id} sections={} permissions={}", core.sections.len(), perms.len());
                Some(Runtime::start(scripts::Setup {
                    source,
                    sections: core.sections.iter().map(|s| s.id.clone()).collect(),
                    perms: perms.clone(),
                    data: data_dir(&id),
                    device: self.device.clone(),
                    now: Arc::new(now),
                    wake: Arc::new(move || awl_platform::wake_thread(wake)),
                    probe: Some(probe()),
                }))
            });
            if let Some(dir) = &dir {
                self.load_images(&id, dir);
            }
            keep.push(Run { id, core, perms, runtime });
        }
        // Keep the order of `active` (installed names).
        keep.sort_by_key(|r| active.iter().position(|(id, _)| *id == r.id));
        self.runs = keep;
        true
    }
    /// The extension's PNGs, decoded once for `image` widgets.
    fn load_images(&mut self, id: &str, dir: &Path) {
        let Ok(list) = std::fs::read_dir(dir) else { return };
        for e in list.flatten().take(64) {
            let name = e.file_name().to_string_lossy().into_owned();
            if !name.to_ascii_lowercase().ends_with(".png") {
                continue;
            }
            if let Some(sp) = std::fs::read(e.path()).ok().and_then(|b| super::extensions::decode(&b, 160)) {
                self.images.insert(format!("{id}/{name}"), sp);
            }
        }
    }
    /// Every placed section, in order: (extension, section, may type).
    pub fn sections(&self) -> Vec<(String, SectionDef, bool)> {
        self.runs
            .iter()
            .flat_map(|r| {
                let keys = r.perms.contains(&Permission::Input);
                r.core.sections.iter().map(move |s| (r.id.clone(), s.clone(), keys))
            })
            .collect()
    }
    /// New section states for one place, seeded with the latest trees.
    pub fn states(&self, place: impl Fn(&Place) -> bool, limit: usize) -> Vec<SectionState> {
        self.sections()
            .into_iter()
            .filter(|(_, d, _)| place(&d.place))
            .take(limit)
            .map(|(id, d, keys)| {
                let mut s = SectionState::new(&id, &d, keys);
                if let Some(t) = self.trees.get(&(id.clone(), d.id.clone())) {
                    s.set_tree(t);
                }
                s.stopped = self.stopped.get(&id).cloned();
                if self.runs.iter().any(|r| r.id == id && r.runtime.is_none()) && s.stopped.is_none() {
                    s.stopped = Some("no script".into());
                }
                s
            })
            .collect()
    }
    /// What the scripts sent (never waits).
    pub fn poll(&mut self, log: &mut impl std::io::Write) -> Vec<Update> {
        let mut out = Vec::new();
        for r in &self.runs {
            let Some(rt) = &r.runtime else { continue };
            for m in rt.take() {
                match m {
                    FromScript::Tree(section, tree) => {
                        self.trees.insert((r.id.clone(), section.clone()), tree.clone());
                        out.push(Update::Tree(r.id.clone(), section, tree));
                    }
                    FromScript::Stopped(kind) => {
                        let _ = writeln!(log, "extension script stopped id={} kind={kind}", r.id);
                        self.stopped.insert(r.id.clone(), kind.clone());
                        out.push(Update::Stopped(r.id.clone(), kind));
                    }
                    FromScript::PickFile => out.push(Update::Pick(r.id.clone())),
                }
            }
        }
        out
    }
    fn runtime(&self, id: &str) -> Option<&Runtime> {
        self.runs.iter().find(|r| r.id == id)?.runtime.as_ref()
    }
    /// A press, toggle, submit or key in a section.
    pub fn act(&self, id: &str, section: &str, act: &Act) {
        if let Some(rt) = self.runtime(id) {
            rt.event(act.event(section));
        }
    }
    /// A schedule slot with an event came on (AWL_151).
    pub fn schedule_event(&self, id: &str, name: &str) {
        if let Some(rt) = self.runtime(id) {
            rt.event(awl_core::core_extension::event("schedule", &[("name", Value::String(name.into()))]));
        }
    }
    /// The owner picked a file for `id`.
    pub fn picked(&self, id: &str, path: PathBuf) {
        if let Some(rt) = self.runtime(id) {
            rt.picked(path);
        }
    }
    /// Whether any running extension may read device data.
    pub fn wants_device(&self) -> bool {
        self.runs.iter().any(|r| r.runtime.is_some() && r.perms.contains(&Permission::Device))
    }
}
/// Apply updates to section states (any placement, any monitor).
pub fn apply(states: &mut [SectionState], updates: &[Update]) -> bool {
    let mut changed = false;
    for u in updates {
        for s in states.iter_mut() {
            match u {
                Update::Tree(id, section, tree) if *id == s.ext && *section == s.section => {
                    s.set_tree(tree);
                    changed = true;
                }
                Update::Stopped(id, kind) if *id == s.ext => {
                    s.stopped = Some(kind.clone());
                    s.focus = None;
                    changed = true;
                }
                _ => {}
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use awl_core::core_extension::{self as ce, Target};
    use serde_json::json;
    /// AWL_152 C5: with a script on a temp folder, a tab, a drawer page and
    /// a left border section all show their trees; a click reaches the
    /// script and its new tree comes back. The border section joins the
    /// overlay's section list.
    #[test]
    fn c5_sections_are_placed_and_clicks_reach_the_script() {
        let dir = std::env::temp_dir().join(format!("awl-c5-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("main.rhai"),
            r#"fn on_event(e) { if e.kind == "start" { this.n = 0; } if e.kind == "click" { this.n += 1; } }
               fn render(s) { [ #{ type: "text", text: `${s} ${this.n}` }, #{ type: "button", id: "add", label: "Add" } ] }"#,
        )
        .unwrap();
        let core = ce::parse(&json!({ "script": "main.rhai", "sections": [
            { "id": "tab", "title": "Tab", "place": "tab" },
            { "id": "page", "title": "Page", "place": "drawer" },
            { "id": "pill", "title": "Pill", "place": "border", "side": "left", "at": 0.5, "length": 200, "depth": 120 } ] }))
        .unwrap();
        let mut cores = Cores::default();
        let mut log = Vec::new();
        let d = dir.clone();
        assert!(cores.sync(&[("focus".into(), core.clone())], |_| Vec::new(), move |_| Some(d.clone()), 0, &mut log));
        let d = dir.clone();
        assert!(!cores.sync(&[("focus".into(), core.clone())], |_| Vec::new(), move |_| Some(d.clone()), 0, &mut log), "nothing changed");
        let mut tabs = cores.states(|p| *p == Place::Tab, ce::MAX_TABS);
        let mut pages = cores.states(|p| *p == Place::Drawer, ce::MAX_PAGES);
        let mut borders = cores.states(|p| matches!(p, Place::Border { .. }), ce::MAX_SECTIONS);
        assert_eq!((tabs.len(), pages.len(), borders.len()), (1, 1, 1));
        let wait = |cores: &mut Cores, log: &mut Vec<u8>, n: usize| {
            let mut got = Vec::new();
            for _ in 0..500 {
                got.extend(cores.poll(log));
                if got.len() >= n {
                    return got;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            panic!("timed out: {got:?}");
        };
        let ups = wait(&mut cores, &mut log, 3);
        for states in [&mut tabs, &mut pages, &mut borders] {
            assert!(apply(states, &ups));
        }
        let area = [0., 0., 300., 200.];
        let text = |s: &SectionState| match &s.layout(area).pieces[0] {
            ce::Piece::Text { text, .. } => text.clone(),
            p => panic!("{p:?}"),
        };
        assert_eq!((text(&tabs[0]), text(&pages[0]), text(&borders[0])), ("tab 0".into(), "page 0".into(), "pill 0".into()));
        // A click on the border section's button reaches the script.
        let b = borders[0].layout(area).pieces[1].rect();
        assert_eq!(borders[0].layout(area).hit(b[0] + 1., b[1] + 1., area), Some(Target::Click("add".into())));
        assert!(borders[0].press(area, b[0] + 1., b[1] + 1.));
        for a in std::mem::take(&mut borders[0].acts) {
            cores.act(&borders[0].ext, &borders[0].section, &a);
        }
        let ups = wait(&mut cores, &mut log, 3);
        apply(&mut tabs, &ups);
        assert_eq!(text(&tabs[0]), "tab 1", "every placement shows the new tree");
        // The border section on a 1600×900 monitor.
        let (_, def, _) = cores.sections().into_iter().find(|(_, d, _)| d.id == "pill").unwrap();
        let s = ce::border_section("focus", &def, 1600., 900.).unwrap();
        let mut nominal: Vec<awl_core::Section> = Vec::new();
        nominal.insert(0, s.clone());
        assert_eq!(nominal[0].edge, awl_core::Edge::Left);
        assert_eq!((s.from, s.to, s.depth), (350., 550., 120.));
        // Turned off: no scripts left.
        let d = dir.clone();
        assert!(cores.sync(&[], |_| Vec::new(), move |_| Some(d.clone()), 0, &mut log));
        assert!(cores.sections().is_empty());
        let text = String::from_utf8(log).unwrap();
        assert!(!text.contains("this.n") && !text.contains("tab 1"), "logs hold no script text or values");
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// AWL_152: the repo's example scripts run and draw without errors.
    #[test]
    fn example_scripts_run() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions");
        for (id, events) in [
            ("pulse", vec![json!({ "kind": "click", "id": "pause", "section": "tab" })]),
            ("quick-notes", vec![
                json!({ "kind": "submit", "id": "new", "value": "  buy milk  ", "section": "notes" }),
                json!({ "kind": "click", "id": "del-5", "section": "notes" }),
            ]),
        ] {
            let manifest: Value = serde_json::from_str(&std::fs::read_to_string(root.join(id).join("extension.json")).unwrap()).unwrap();
            let core = ce::parse(&manifest["core"]).unwrap();
            let data = std::env::temp_dir().join(format!("awl-example-{id}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&data);
            let device = Arc::new(Mutex::new(Device { battery: Some((64., true)), cpu: 12., memory: (6.1, 16.), ..Device::default() }));
            let rt = Runtime::start(scripts::Setup {
                source: std::fs::read_to_string(root.join(id).join(core.script.as_ref().unwrap())).unwrap(),
                sections: core.sections.iter().map(|s| s.id.clone()).collect(),
                perms: core.permissions.clone(),
                data: data.clone(),
                device,
                now: Arc::new(now),
                wake: Arc::new(|| {}),
                probe: None,
            });
            let mut trees = Vec::new();
            let mut collect = |rt: &Runtime, n: usize| {
                for _ in 0..500 {
                    for m in rt.take() {
                        match m {
                            FromScript::Tree(_, t) => trees.push(t),
                            FromScript::Stopped(k) => panic!("{id} stopped: {k}"),
                            FromScript::PickFile => {}
                        }
                    }
                    if trees.len() >= n {
                        return;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                panic!("{id}: no trees");
            };
            collect(&rt, core.sections.len());
            for e in events {
                rt.event(e);
            }
            collect(&rt, core.sections.len() * 2);
            for t in &trees {
                let (w, cut) = ce::widgets(t);
                assert!(!cut, "{id} fits the limits");
                let mut st = SectionState::new(id, &core.sections[0], true);
                st.set_tree(t);
                assert!(!st.layout([0., 0., 320., 400.]).pieces.is_empty(), "{id} draws something: {w:?}");
            }
            drop(rt);
            if id == "quick-notes" {
                let saved = std::fs::read_to_string(data.join("notes.txt")).unwrap();
                assert_eq!(saved, "buy milk\n", "the note is trimmed and saved; a bad delete is ignored");
            }
            let _ = std::fs::remove_dir_all(&data);
        }
    }
    /// AWL_151/152 G2: nothing on → no scripts and no alarm; a script with
    /// no timer wakes Awl only for its first drawing, then never while
    /// nothing happens.
    #[test]
    fn g2_idle() {
        let mut cores = Cores::default();
        let mut log = Vec::new();
        assert!(!cores.sync(&[], |_| Vec::new(), |_| None, 0, &mut log), "nothing to start");
        assert!(cores.runs.is_empty() && cores.poll(&mut log).is_empty());
        assert_eq!(super::super::timed::next_wait(&[], 600.), None, "no schedule, no alarm");
        let wakes = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let w = wakes.clone();
        let rt = Runtime::start(scripts::Setup {
            source: r#"fn on_event(e) { } fn render(s) { "still" }"#.into(),
            sections: vec!["main".into()],
            perms: Vec::new(),
            data: std::env::temp_dir().join("awl-g2-unused"),
            device: Arc::default(),
            now: Arc::new(now),
            wake: Arc::new(move || {
                w.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }),
            probe: None,
        });
        for _ in 0..300 {
            if !rt.take().is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let first = wakes.load(std::sync::atomic::Ordering::SeqCst);
        assert!(first >= 1, "the first drawing wakes Awl");
        std::thread::sleep(std::time::Duration::from_millis(1500));
        assert_eq!(wakes.load(std::sync::atomic::Ordering::SeqCst), first, "no wakes while nothing happens");
        assert!(rt.take().is_empty());
    }
}
