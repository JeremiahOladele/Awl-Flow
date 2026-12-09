//! AWL_152: core-extension scripts. Each enabled extension with a script
//! runs it in a sandboxed Rhai engine on its own thread. The UI thread
//! sends events and takes back widget trees without waiting. Host
//! functions are checked against the granted permissions. Logs record
//! only counts and error kinds.
use awl_core::core_extension::Permission;
use rhai::{CallFnOptions, Dynamic, Engine, EvalAltResult, Map, Scope, AST};
use serde_json::Value;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc},
    time::{Duration, Instant},
};

pub const MAX_OPERATIONS: u64 = 500_000;
pub const MAX_ERRORS: u32 = 5;
pub const FILE_MAX: u64 = 1024 * 1024;
pub const FOLDER_MAX: u64 = 5 * 1024 * 1024;
const TIMER_MIN: i64 = 250;
const TIMER_MAX: i64 = 24 * 60 * 60 * 1000;

/// Awl's latest readings, handed to scripts with `device`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Device {
    pub battery: Option<(f64, bool)>,
    pub cpu: f64,
    /// Used and total GB.
    pub memory: (f64, f64),
    pub connected: bool,
    pub wifi: String,
    /// Title, artist, playing.
    pub media: Option<(String, String, bool)>,
    pub volume: f64,
}
/// The local time, as scripts see it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Now {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
    pub weekday: i64,
}

enum ToScript {
    Event(Value),
    Picked(PathBuf),
}
/// What a script asks of Awl.
#[derive(Clone, Debug, PartialEq)]
pub enum FromScript {
    /// A section's new widget tree.
    Tree(String, Value),
    /// Open the file dialog for it.
    PickFile,
    /// The script stopped; the error's kind (never its text).
    Stopped(String),
}

struct Ctx {
    perms: Vec<Permission>,
    data: PathBuf,
    timer: Option<Option<Duration>>,
    pick: bool,
    picked: HashMap<String, PathBuf>,
}
fn denied(p: Permission) -> Box<EvalAltResult> {
    format!("needs permission: {}", p.key()).into()
}
fn need(ctx: &Arc<Mutex<Ctx>>, p: Permission) -> Result<(), Box<EvalAltResult>> {
    if ctx.lock().map(|c| c.perms.contains(&p)).unwrap_or(false) { Ok(()) } else { Err(denied(p)) }
}
/// A data-folder file name: `[A-Za-z0-9._-]`, 1–64, not `.`/`..`.
pub fn valid_name(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 64
        && n != "."
        && n != ".."
        && n.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}
fn folder_size(dir: &Path, except: &str) -> u64 {
    std::fs::read_dir(dir)
        .map(|r| {
            r.flatten()
                .filter(|e| e.file_name().to_str() != Some(except))
                .filter_map(|e| e.metadata().ok())
                .filter(|m| m.is_file())
                .map(|m| m.len())
                .sum()
        })
        .unwrap_or(0)
}
fn read_text(path: &Path) -> Result<String, Box<EvalAltResult>> {
    use std::io::Read;
    let f = std::fs::File::open(path).map_err(|_| "file not found")?;
    let mut bytes = Vec::new();
    f.take(FILE_MAX).read_to_end(&mut bytes).map_err(|_| "couldn't read the file")?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}
fn map(pairs: Vec<(&str, Dynamic)>) -> Dynamic {
    let mut m = Map::new();
    for (k, v) in pairs {
        m.insert(k.into(), v);
    }
    Dynamic::from_map(m)
}

/// The sandboxed engine with Awl's host functions.
/// Fresh CPU and memory readings, taken when a script asks for them.
pub type Probe = Arc<dyn Fn(&mut Device) + Send + Sync>;
fn engine(ctx: Arc<Mutex<Ctx>>, device: Arc<Mutex<Device>>, now: Arc<dyn Fn() -> Now + Send + Sync>, probe: Option<Probe>) -> Engine {
    let mut e = Engine::new();
    e.set_max_operations(MAX_OPERATIONS);
    e.set_max_call_levels(32);
    e.set_max_expr_depths(64, 32);
    e.set_max_string_size(FILE_MAX as usize);
    e.set_max_array_size(10_000);
    e.set_max_map_size(10_000);
    e.disable_symbol("eval");
    e.on_print(|_| {});
    e.on_debug(|_, _, _| {});
    e.register_fn("now", move || {
        let n = now();
        map(vec![
            ("year", n.year.into()),
            ("month", n.month.into()),
            ("day", n.day.into()),
            ("hour", n.hour.into()),
            ("minute", n.minute.into()),
            ("second", n.second.into()),
            ("weekday", n.weekday.into()),
        ])
    });
    let c = ctx.clone();
    e.register_fn("set_timer", move |ms: i64| -> Result<(), Box<EvalAltResult>> {
        if !(TIMER_MIN..=TIMER_MAX).contains(&ms) {
            return Err("set_timer takes 250 ms to 24 h".into());
        }
        if let Ok(mut c) = c.lock() {
            c.timer = Some(Some(Duration::from_millis(ms as u64)));
        }
        Ok(())
    });
    let c = ctx.clone();
    e.register_fn("clear_timer", move || {
        if let Ok(mut c) = c.lock() {
            c.timer = Some(None);
        }
    });
    // device
    let dev = |name: &str, e: &mut Engine, f: fn(&Device) -> Dynamic| {
        let (c, d) = (ctx.clone(), device.clone());
        let probe = probe.clone().filter(|_| matches!(name, "cpu" | "memory"));
        e.register_fn(name, move || -> Result<Dynamic, Box<EvalAltResult>> {
            need(&c, Permission::Device)?;
            Ok(d.lock()
                .map(|mut d| {
                    if let Some(p) = &probe {
                        p(&mut d);
                    }
                    f(&d)
                })
                .unwrap_or(Dynamic::UNIT))
        });
    };
    dev("battery", &mut e, |d| match d.battery {
        Some((p, c)) => map(vec![("percent", p.into()), ("charging", c.into())]),
        None => Dynamic::UNIT,
    });
    dev("cpu", &mut e, |d| d.cpu.into());
    dev("memory", &mut e, |d| {
        let (u, t) = d.memory;
        let pct = if t > 0. { u / t * 100. } else { 0. };
        map(vec![("used_gb", u.into()), ("total_gb", t.into()), ("percent", pct.into())])
    });
    dev("network", &mut e, |d| map(vec![("connected", d.connected.into()), ("wifi", d.wifi.clone().into())]));
    dev("media", &mut e, |d| match &d.media {
        Some((t, a, p)) => map(vec![("title", t.clone().into()), ("artist", a.clone().into()), ("playing", (*p).into())]),
        None => Dynamic::UNIT,
    });
    dev("volume", &mut e, |d| d.volume.into());
    // files
    let c = ctx.clone();
    e.register_fn("file_read", move |name: &str| -> Result<String, Box<EvalAltResult>> {
        need(&c, Permission::Files)?;
        if !valid_name(name) {
            return Err("bad file name".into());
        }
        let dir = c.lock().map(|c| c.data.clone()).map_err(|_| "busy")?;
        read_text(&dir.join(name))
    });
    let c = ctx.clone();
    e.register_fn("file_write", move |name: &str, text: &str| -> Result<(), Box<EvalAltResult>> {
        need(&c, Permission::Files)?;
        if !valid_name(name) {
            return Err("bad file name".into());
        }
        let len = text.len() as u64;
        if len > FILE_MAX {
            return Err("files are at most 1 MB".into());
        }
        let dir = c.lock().map(|c| c.data.clone()).map_err(|_| "busy")?;
        if folder_size(&dir, name) + len > FOLDER_MAX {
            return Err("the extension's files are at most 5 MB".into());
        }
        std::fs::create_dir_all(&dir).map_err(|_| "couldn't make the data folder")?;
        std::fs::write(dir.join(name), text).map_err(|_| "couldn't write the file".into())
    });
    let c = ctx.clone();
    e.register_fn("file_list", move || -> Result<rhai::Array, Box<EvalAltResult>> {
        need(&c, Permission::Files)?;
        let dir = c.lock().map(|c| c.data.clone()).map_err(|_| "busy")?;
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .map(|r| r.flatten().filter_map(|e| e.file_name().to_str().map(str::to_owned)).collect())
            .unwrap_or_default();
        names.sort();
        Ok(names.into_iter().map(Dynamic::from).collect())
    });
    let c = ctx.clone();
    e.register_fn("file_delete", move |name: &str| -> Result<(), Box<EvalAltResult>> {
        need(&c, Permission::Files)?;
        if !valid_name(name) {
            return Err("bad file name".into());
        }
        let dir = c.lock().map(|c| c.data.clone()).map_err(|_| "busy")?;
        let _ = std::fs::remove_file(dir.join(name));
        Ok(())
    });
    let c = ctx.clone();
    e.register_fn("pick_file", move || -> Result<(), Box<EvalAltResult>> {
        need(&c, Permission::Files)?;
        if let Ok(mut c) = c.lock() {
            c.pick = true;
        }
        Ok(())
    });
    let c = ctx;
    e.register_fn("picked_read", move |handle: &str| -> Result<String, Box<EvalAltResult>> {
        need(&c, Permission::Files)?;
        let path = c.lock().ok().and_then(|c| c.picked.get(handle).cloned()).ok_or("not a picked file")?;
        read_text(&path)
    });
    e
}

/// The error's kind, for the section and the log (never the text).
fn kind(e: &EvalAltResult) -> (&'static str, bool) {
    match e {
        EvalAltResult::ErrorTooManyOperations(_) => ("too slow", true),
        EvalAltResult::ErrorStackOverflow(_) => ("too deep", true),
        EvalAltResult::ErrorDataTooLarge(..) => ("too much data", true),
        EvalAltResult::ErrorTerminated(..) => ("stopped", true),
        EvalAltResult::ErrorRuntime(v, _) if v.to_string().starts_with("needs permission") => ("needs permission", false),
        _ => ("error", false),
    }
}

pub struct Runtime {
    send: Option<mpsc::Sender<ToScript>>,
    recv: mpsc::Receiver<FromScript>,
    thread: Option<std::thread::JoinHandle<()>>,
}
pub struct Setup {
    pub source: String,
    pub sections: Vec<String>,
    pub perms: Vec<Permission>,
    /// `%LOCALAPPDATA%\Awl-Flow\extension-data\<id>`.
    pub data: PathBuf,
    pub device: Arc<Mutex<Device>>,
    pub now: Arc<dyn Fn() -> Now + Send + Sync>,
    /// Wakes the UI thread when there's something to take.
    pub wake: Arc<dyn Fn() + Send + Sync>,
    /// Fresh CPU and memory for `cpu()` and `memory()` (None in tests).
    pub probe: Option<Probe>,
}
impl Runtime {
    /// Start the script: compile, `start`, then render every section.
    pub fn start(setup: Setup) -> Self {
        let (send, inbox) = mpsc::channel();
        let (outbox, recv) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("awl-extension-script".into())
            .spawn(move || run(setup, inbox, outbox))
            .ok();
        Self { send: Some(send), recv, thread }
    }
    pub fn event(&self, event: Value) {
        if let Some(s) = &self.send {
            let _ = s.send(ToScript::Event(event));
        }
    }
    /// A file the owner picked for it.
    pub fn picked(&self, path: PathBuf) {
        if let Some(s) = &self.send {
            let _ = s.send(ToScript::Picked(path));
        }
    }
    /// Everything it has sent so far (never waits).
    pub fn take(&self) -> Vec<FromScript> {
        self.recv.try_iter().collect()
    }
    #[cfg(test)]
    pub fn wait(&self, timeout: Duration) -> Option<FromScript> {
        self.recv.recv_timeout(timeout).ok()
    }
}
impl Drop for Runtime {
    fn drop(&mut self) {
        self.send = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn run(setup: Setup, inbox: mpsc::Receiver<ToScript>, out: mpsc::Sender<FromScript>) {
    let ctx = Arc::new(Mutex::new(Ctx {
        perms: setup.perms.clone(),
        data: setup.data.clone(),
        timer: None,
        pick: false,
        picked: HashMap::new(),
    }));
    let engine = engine(ctx.clone(), setup.device.clone(), setup.now.clone(), setup.probe.clone());
    let send = |m: FromScript| {
        let _ = out.send(m);
        (setup.wake)();
    };
    let ast: AST = match engine.compile(&setup.source) {
        Ok(a) => a,
        Err(_) => {
            send(FromScript::Stopped("syntax".into()));
            return;
        }
    };
    let has = |name: &str| ast.iter_functions().any(|f| f.name == name);
    let (on_event, render) = (has("on_event"), has("render"));
    let mut this = Dynamic::from_map(Map::new());
    let mut scope = Scope::new();
    let mut errors = 0u32;
    let mut deadline: Option<Instant> = None;
    let mut picks = 0u32;
    // Returns false when the script must stop.
    let call = |this: &mut Dynamic, scope: &mut Scope, name: &str, arg: Dynamic| -> Result<Dynamic, (String, bool)> {
        let options = CallFnOptions::new().eval_ast(false).rewind_scope(true).bind_this_ptr(this);
        engine.call_fn_with_options::<Dynamic>(options, scope, &ast, name, (arg,)).map_err(|e| {
            let (k, fatal) = kind(&e);
            (k.to_string(), fatal)
        })
    };
    let mut queue: Vec<Value> = vec![awl_core::core_extension::event("start", &[])];
    loop {
        for event in std::mem::take(&mut queue) {
            let mut failed = None;
            if on_event {
                match rhai::serde::to_dynamic(&event) {
                    Ok(d) => {
                        if let Err(e) = call(&mut this, &mut scope, "on_event", d) {
                            failed = Some(e);
                        }
                    }
                    Err(_) => failed = Some(("error".into(), false)),
                }
            }
            if render && failed.is_none() {
                for s in &setup.sections {
                    match call(&mut this, &mut scope, "render", Dynamic::from(s.clone())) {
                        Ok(tree) => {
                            let tree = rhai::serde::from_dynamic::<Value>(&tree).unwrap_or(Value::Null);
                            send(FromScript::Tree(s.clone(), tree));
                        }
                        Err(e) => {
                            failed = Some(e);
                            break;
                        }
                    }
                }
            }
            match failed {
                Some((k, fatal)) => {
                    errors += 1;
                    if fatal || errors >= MAX_ERRORS {
                        send(FromScript::Stopped(k));
                        return;
                    }
                }
                None => errors = 0,
            }
            let (timer, pick) = match ctx.lock() {
                Ok(mut c) => (c.timer.take(), std::mem::take(&mut c.pick)),
                Err(_) => (None, false),
            };
            if let Some(t) = timer {
                deadline = t.map(|d| Instant::now() + d);
            }
            if pick {
                send(FromScript::PickFile);
            }
        }
        let message = match deadline {
            None => inbox.recv().map_err(|_| mpsc::RecvTimeoutError::Disconnected),
            Some(d) => inbox.recv_timeout(d.saturating_duration_since(Instant::now())),
        };
        match message {
            Ok(ToScript::Event(e)) => queue.push(e),
            Ok(ToScript::Picked(path)) => {
                picks += 1;
                let handle = format!("pick-{picks}");
                if let Ok(mut c) = ctx.lock() {
                    c.picked.insert(handle.clone(), path);
                }
                queue.push(awl_core::core_extension::event("picked", &[("file", Value::String(handle))]));
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                deadline = None;
                queue.push(awl_core::core_extension::event("timer", &[]));
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("awl-scripts-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }
    fn start(src: &str, perms: &[Permission], data: &Path, device: Device) -> Runtime {
        Runtime::start(Setup {
            source: src.into(),
            sections: vec!["main".into()],
            perms: perms.to_vec(),
            data: data.into(),
            device: Arc::new(Mutex::new(device)),
            now: Arc::new(|| Now { year: 2026, month: 12, day: 9, hour: 21, minute: 5, second: 0, weekday: 3 }),
            wake: Arc::new(|| {}),
            probe: None,
        })
    }
    const WAIT: Duration = Duration::from_secs(10);
    fn tree(rt: &Runtime) -> Value {
        match rt.wait(WAIT) {
            Some(FromScript::Tree(_, t)) => t,
            other => panic!("{other:?}"),
        }
    }
    #[test]
    fn c2_sandbox_limits_and_permissions() {
        let dir = temp("c2");
        // An endless loop stops at the operation limit; the caller never waits.
        let t = Instant::now();
        let rt = start("fn on_event(e) { loop { } }", &[], &dir, Device::default());
        assert!(t.elapsed() < Duration::from_millis(200), "start doesn't wait for the script");
        assert!(rt.take().len() <= 1);
        assert_eq!(rt.wait(WAIT), Some(FromScript::Stopped("too slow".into())));
        // eval is off.
        let rt = start(r#"fn render(s) { eval("1") }"#, &[], &dir, Device::default());
        assert_eq!(rt.wait(WAIT), Some(FromScript::Stopped("syntax".into())));
        // Five errors in a row stop it.
        let rt = start(r#"fn on_event(e) { throw "x"; }"#, &[], &dir, Device::default());
        for _ in 0..4 {
            rt.event(json!({ "kind": "click" }));
        }
        assert_eq!(rt.wait(WAIT), Some(FromScript::Stopped("error".into())));
        // No permission: device and file functions fail; with it they work.
        let src = r#"
            fn on_event(e) { this.r = "denied"; try { this.r = `${cpu()}`; } catch { } }
            fn render(s) { #{ type: "text", text: this.r } }"#;
        let rt = start(src, &[], &dir, Device { cpu: 42., ..Default::default() });
        assert_eq!(tree(&rt)["text"], "denied");
        let rt = start(src, &[Permission::Device], &dir, Device { cpu: 42., ..Default::default() });
        assert_eq!(tree(&rt)["text"], "42.0");
        // Files can't leave the folder.
        let src = r#"
            fn on_event(e) {
                this.out = [];
                for n in ["../x.txt", "C:\\x.txt", "a/b.txt", ".."] {
                    let r = "refused";
                    try { file_write(n, "x"); r = "wrote"; } catch { }
                    this.out.push(r);
                }
            }
            fn render(s) { #{ type: "text", text: this.out.reduce(|sum, v| sum + v + " ", "") } }"#;
        let rt = start(src, &[Permission::Files], &dir, Device::default());
        assert_eq!(tree(&rt)["text"], "refused refused refused refused ");
        assert!(!dir.join("..").join("x.txt").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn c3_events_render_and_timers() {
        let dir = temp("c3");
        let src = r#"
            fn on_event(e) {
                if e.kind == "start" { this.n = 0; set_timer(250); }
                if e.kind == "click" && e.id == "add" { this.n += 1; }
                if e.kind == "timer" { this.ticked = true; }
            }
            fn render(s) {
                #{ type: "column", children: [
                    #{ type: "text", text: `${s}: ${this.n} ${this.ticked ?? false} ${now().hour}` },
                    #{ type: "button", id: "add", label: "Add" } ] }
            }"#;
        let rt = start(src, &[], &dir, Device::default());
        assert_eq!(tree(&rt)["children"][0]["text"], "main: 0 false 21");
        rt.event(awl_core::core_extension::event("click", &[("section", json!("main")), ("id", json!("add"))]));
        assert_eq!(tree(&rt)["children"][0]["text"], "main: 1 false 21");
        assert_eq!(tree(&rt)["children"][0]["text"], "main: 1 true 21", "the timer fired by itself");
        let (w, _) = awl_core::core_extension::widgets(&json!({ "type": "button", "id": "add", "label": "Add" }));
        assert!(matches!(w, awl_core::core_extension::Widget::Button { .. }));
    }
    #[test]
    fn c6_device_values_and_files() {
        let dir = temp("c6");
        let device = Device {
            battery: Some((80., true)),
            cpu: 12.5,
            memory: (8., 16.),
            connected: true,
            wifi: "TestNet".into(),
            media: Some(("Song".into(), "Band".into(), true)),
            volume: 40.,
        };
        let src = r#"
            fn on_event(e) {
                if e.kind == "start" {
                    let b = battery(); let m = memory(); let n = network(); let p = media();
                    this.d = `${b.percent} ${b.charging} ${cpu()} ${m.percent} ${n.wifi} ${p.title} ${volume()}`;
                    file_write("notes.txt", "hello");
                    this.f = file_read("notes.txt") + " " + file_list().len();
                    let big = "x";
                    big.pad(1048576, 'x');
                    this.big = "refused";
                    try { file_write("big.txt", big); this.big = "wrote"; } catch { }
                    file_delete("notes.txt");
                    file_delete("big.txt");
                    this.after = file_list().len();
                    pick_file();
                }
                if e.kind == "picked" {
                    this.picked = picked_read(e.file);
                    this.fake = "no";
                    try { this.fake = picked_read("pick-99"); } catch { }
                }
            }
            fn render(s) { #{ type: "text", text: `${this.d}|${this.f}|${this.big}|${this.after}|${this.picked ?? ""}|${this.fake ?? ""}` } }"#;
        let rt = start(src, &[Permission::Device, Permission::Files], &dir, device);
        let first = tree(&rt);
        assert_eq!(first["text"], "80.0 true 12.5 50.0 TestNet Song 40.0|hello 1|wrote|0||");
        assert_eq!(rt.wait(WAIT), Some(FromScript::PickFile));
        let outside = temp("c6-picked");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("chosen.txt"), "picked text").unwrap();
        rt.picked(outside.join("chosen.txt"));
        assert_eq!(tree(&rt)["text"].as_str().unwrap().rsplit('|').take(2).collect::<Vec<_>>(), vec!["no", "picked text"]);
        // The 5 MB folder cap.
        let src = r#"
            fn on_event(e) {
                let chunk = "x";
                chunk.pad(1000000, 'x');
                this.n = 0;
                for i in 0..8 { try { file_write(`f${i}.txt`, chunk); this.n += 1; } catch (err) { } }
            }
            fn render(s) { #{ type: "text", text: `${this.n}` } }"#;
        let capped = temp("c6-cap");
        let rt = start(src, &[Permission::Files], &capped, Device::default());
        assert_eq!(tree(&rt)["text"], "5");
        for d in [dir, outside, capped] {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}
