//! AWL_157: the Terminal's slow work, one job at a time on a worker:
//! Command Prompt lines, version installs, the release list, compress and
//! convert. Each job sends lines back and wakes the overlay loop (at most
//! once until the loop takes them; no polling). Logs name the job only,
//! never what was typed or printed.
use awl_core::terminal::Kind;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

pub enum Msg {
    Line(Kind, String),
    Done,
}
/// Lines one Command Prompt job may print before the rest is dropped.
pub const SHELL_LINES: usize = 5000;
const RELEASES: &str = "https://api.github.com/repos/JeremiahOladele/Awl-Flow/releases?per_page=100";

#[derive(Clone)]
struct Out {
    tx: Sender<Msg>,
    wake: u32,
    pending: Arc<AtomicBool>,
}
impl Out {
    fn send(&self, m: Msg) {
        let _ = self.tx.send(m);
        if !self.pending.swap(true, Ordering::AcqRel) {
            awl_platform::wake_thread(self.wake);
        }
    }
    fn line(&self, k: Kind, t: impl Into<String>) {
        self.send(Msg::Line(k, t.into()));
    }
}

pub struct Jobs {
    out: Out,
    rx: Receiver<Msg>,
    running: Option<String>,
    pid: Arc<AtomicU32>,
    stop: Arc<AtomicBool>,
}
impl Jobs {
    pub fn new(wake: u32) -> Self {
        let (tx, rx) = channel();
        Self {
            out: Out { tx, wake, pending: Arc::new(AtomicBool::new(false)) },
            rx,
            running: None,
            pid: Arc::new(AtomicU32::new(0)),
            stop: Arc::new(AtomicBool::new(false)),
        }
    }
    pub fn busy(&self) -> Option<&str> {
        self.running.as_deref()
    }
    /// Lines since the last call; a finished job frees the slot.
    pub fn take(&mut self) -> Vec<(Kind, String)> {
        self.out.pending.store(false, Ordering::Release);
        let mut lines = Vec::new();
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Line(k, t) => lines.push((k, t)),
                Msg::Done => {
                    self.running = None;
                    self.pid.store(0, Ordering::Release);
                }
            }
        }
        lines
    }
    /// Ctrl+C: end the Command Prompt job's process tree, or keep a
    /// download from starting its setup.
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Release);
        let pid = self.pid.load(Ordering::Acquire);
        if pid != 0 {
            let _ = hidden("taskkill.exe").args(["/PID", &pid.to_string(), "/T", "/F"]).spawn();
        }
    }
    fn begin(&mut self, label: &str) -> Out {
        self.running = Some(label.to_string());
        self.stop.store(false, Ordering::Release);
        self.out.clone()
    }
    /// One Command Prompt line in `cwd`.
    pub fn shell(&mut self, line: &str, cwd: &Path) {
        let out = self.begin(line.split_whitespace().next().unwrap_or("cmd"));
        let pid = self.pid.clone();
        let (line, cwd) = (line.to_string(), cwd.to_path_buf());
        std::thread::spawn(move || {
            use std::os::windows::process::CommandExt;
            use std::process::Stdio;
            let mut cmd = hidden("cmd.exe");
            // UTF-8 output; /s keeps the line as typed inside the quotes.
            cmd.raw_arg(format!("/d /s /c \"chcp 65001>nul & {line}\""))
                .current_dir(&cwd)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            let mut child = match cmd.spawn() {
                Ok(c) => c,
                Err(e) => {
                    out.line(Kind::Err, format!("Couldn't start Command Prompt: {e}"));
                    out.send(Msg::Done);
                    return;
                }
            };
            pid.store(child.id(), Ordering::Release);
            let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let readers: Vec<_> = [
                child.stdout.take().map(|s| (Box::new(s) as Box<dyn std::io::Read + Send>, Kind::Out)),
                child.stderr.take().map(|s| (Box::new(s) as Box<dyn std::io::Read + Send>, Kind::Err)),
            ]
            .into_iter()
            .flatten()
            .map(|(stream, kind)| {
                let (out, count) = (out.clone(), count.clone());
                std::thread::spawn(move || {
                    use std::io::BufRead;
                    let mut r = std::io::BufReader::new(stream);
                    let mut buf = Vec::new();
                    loop {
                        buf.clear();
                        match r.read_until(b'\n', &mut buf) {
                            Ok(0) | Err(_) => break,
                            Ok(_) => {
                                let n = count.fetch_add(1, Ordering::AcqRel);
                                if n < SHELL_LINES {
                                    let text = String::from_utf8_lossy(&buf);
                                    out.line(kind, text.trim_end_matches(['\r', '\n']));
                                } else if n == SHELL_LINES {
                                    out.line(Kind::Dim, "(more output not shown)");
                                }
                            }
                        }
                    }
                })
            })
            .collect();
            for r in readers {
                let _ = r.join();
            }
            match child.wait() {
                Ok(s) if !s.success() => {
                    out.line(Kind::Dim, format!("exit code {}", s.code().unwrap_or(-1)));
                }
                _ => {}
            }
            out.send(Msg::Done);
        });
    }
    /// Versions on GitHub, newest first.
    pub fn releases(&mut self) {
        let out = self.begin("releases");
        std::thread::spawn(move || {
            match fetch_releases() {
                Ok(list) if list.is_empty() => out.line(Kind::Dim, "No releases yet"),
                Ok(list) => {
                    let now = crate::updater::current();
                    for (v, _) in list {
                        let mark = if v == now { "  (running)" } else { "" };
                        out.line(Kind::Out, format!("  {}{mark}", crate::updater::text(v)));
                    }
                }
                Err(e) => out.line(Kind::Err, e),
            }
            out.send(Msg::Done);
        });
    }
    /// Download the release `spec` names and start its setup, which closes
    /// Awl Flow and starts that version.
    pub fn install(&mut self, spec: awl_core::terminal::VersionSpec) {
        let out = self.begin("install");
        let stop = self.stop.clone();
        std::thread::spawn(move || {
            let result = (|| -> Result<String, String> {
                let list = fetch_releases()?;
                let versions: Vec<_> = list.iter().map(|(v, _)| *v).collect();
                let Some(v) = awl_core::terminal::pick(spec, &versions) else {
                    let have: Vec<String> = versions.iter().map(|v| crate::updater::text(*v)).collect();
                    return Err(format!("No such release. Versions: {}", have.join(", ")));
                };
                if v == crate::updater::current() {
                    return Ok(format!("Awl Flow {} is already running", crate::updater::text(v)));
                }
                let json = &list.iter().find(|(x, _)| *x == v).ok_or("No such release")?.1;
                let release = crate::updater::parse_release(json)?.ok_or("That release has no setup to download")?;
                out.line(Kind::Dim, format!("Downloading Awl Flow {}…", crate::updater::text(v)));
                if stop.load(Ordering::Acquire) {
                    return Err("Stopped".into());
                }
                crate::updater::install(&release)?;
                Ok(format!("Installing Awl Flow {}: Awl Flow closes and that version starts", crate::updater::text(v)))
            })();
            match result {
                Ok(t) => out.line(Kind::Ok, t),
                Err(e) => out.line(Kind::Err, e),
            }
            out.send(Msg::Done);
        });
    }
    /// Images with a size: a JPEG under it; otherwise a zip beside the file.
    pub fn compress(&mut self, src: PathBuf, target: Option<u64>) {
        let out = self.begin("compress");
        let stop = self.stop.clone();
        std::thread::spawn(move || {
            let result = compress(&src, target, &stop);
            match result {
                Ok(t) => out.line(Kind::Ok, t),
                Err(e) => out.line(Kind::Err, e),
            }
            out.send(Msg::Done);
        });
    }
    pub fn convert(&mut self, src: PathBuf, format: &str) {
        let out = self.begin("convert");
        let format = format.to_string();
        std::thread::spawn(move || {
            use awl_core::tools::ImageFormat;
            let f = match format.as_str() {
                "png" => ImageFormat::Png,
                "jpg" => ImageFormat::Jpeg,
                "bmp" => ImageFormat::Bmp,
                _ => ImageFormat::Tiff,
            };
            let folder = src.parent().unwrap_or(Path::new(".")).to_path_buf();
            let stem = src.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "image".into());
            let dst = awl_core::tools::unique_path(&folder, &stem, f.extension(), |p| p.exists());
            match awl_platform::image_convert::convert(&src, &dst, f) {
                Ok((w, h, bytes)) => out.line(
                    Kind::Ok,
                    format!("Saved {} ({w}×{h}, {})", dst.display(), awl_core::tools::format_size(bytes)),
                ),
                Err(e) => out.line(Kind::Err, e),
            }
            out.send(Msg::Done);
        });
    }
}

fn hidden(exe: &str) -> std::process::Command {
    use std::os::windows::process::CommandExt;
    let mut c = std::process::Command::new(exe);
    c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    c
}

/// Published (not draft, not prerelease) versions with their JSON.
fn fetch_releases() -> Result<Vec<((u32, u32, u32), Vec<u8>)>, String> {
    let bytes = awl_platform::http::get(RELEASES, "application/vnd.github+json", 4 << 20)
        .map_err(|_| "Couldn't reach GitHub".to_string())?;
    releases_from(&bytes)
}
pub fn releases_from(bytes: &[u8]) -> Result<Vec<((u32, u32, u32), Vec<u8>)>, String> {
    let v: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let mut out: Vec<_> = v
        .as_array()
        .ok_or("Unexpected answer from GitHub")?
        .iter()
        .filter(|r| r["draft"].as_bool() != Some(true) && r["prerelease"].as_bool() != Some(true))
        .filter_map(|r| {
            let v = crate::updater::parse_version(r["tag_name"].as_str()?)?;
            Some((v, serde_json::to_vec(r).ok()?))
        })
        .collect();
    out.sort_by(|a, b| b.0.cmp(&a.0));
    out.dedup_by(|a, b| a.0 == b.0);
    Ok(out)
}

const IMAGES: [&str; 10] = ["png", "jpg", "jpeg", "bmp", "gif", "tif", "tiff", "webp", "heic", "ico"];
fn compress(src: &Path, target: Option<u64>, stop: &AtomicBool) -> Result<String, String> {
    let meta = std::fs::metadata(src).map_err(|_| format!("No file {}", src.display()))?;
    if meta.is_dir() {
        return Err("That's a folder; give a file".into());
    }
    let ext = src.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let folder = src.parent().unwrap_or(Path::new(".")).to_path_buf();
    let stem = src.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "file".into());
    let size = awl_core::tools::format_size;
    if let (Some(target), true) = (target, IMAGES.contains(&ext.as_str())) {
        if meta.len() <= target {
            return Ok(format!("{} is already {} (under {})", src.display(), size(meta.len()), size(target)));
        }
        let dst = awl_core::tools::unique_path(&folder, &format!("{stem}-small"), "jpg", |p| p.exists());
        let (w, h, bytes, fits) = awl_platform::image_convert::compress_to(src, &dst, target)?;
        return Ok(if fits {
            format!("Saved {} ({w}×{h}, {} from {})", dst.display(), size(bytes), size(meta.len()))
        } else {
            format!("Saved {} ({w}×{h}, {}); it can't get under {}", dst.display(), size(bytes), size(target))
        });
    }
    // AWL_159: videos re-encode smaller (to a size when one is given),
    // pictures without a size re-encode at the default strength.
    let kind = awl_core::tools::media_kind(&ext);
    if kind == awl_core::tools::MediaKind::Video {
        let dst = crate::tools::output_path(src, "mp4");
        let original = meta.len();
        let bytes = match target {
            Some(t) if t >= original => {
                return Ok(format!("{} is already {} (under {})", src.display(), size(original), size(t)));
            }
            Some(t) => awl_platform::media_compress::compress_video(
                src,
                &dst,
                |info| awl_core::tools::video_plan_for_size(info.size[0], info.size[1], t, info.duration, info.audio),
                stop,
                |_| {},
            )?,
            None => {
                return crate::tools::compress_chosen(src, awl_core::tools::LEVEL_DEFAULT, stop, |_| {})
                    .map(|(dst, bytes)| format!("Saved {} ({} from {})", dst.display(), size(bytes), size(original)));
            }
        };
        let mut text = format!("Saved {} ({} from {})", dst.display(), size(bytes), size(original));
        if let Some(t) = target.filter(|t| bytes > *t) {
            text.push_str(&format!("; still above {}", size(t)));
        }
        return Ok(text);
    }
    if target.is_none() && kind == awl_core::tools::MediaKind::Image {
        return crate::tools::compress_chosen(src, awl_core::tools::LEVEL_DEFAULT, stop, |_| {})
            .map(|(dst, bytes)| format!("Saved {} ({} from {})", dst.display(), size(bytes), size(meta.len())));
    }
    let dst = crate::tools::zip_path(src);
    let bytes = crate::tools::compress_file(src, &dst, awl_core::tools::LEVEL_MAX, stop, |_| {})?;
    let mut text = format!("Zipped to {} ({} from {})", dst.display(), size(bytes), size(meta.len()));
    if let Some(t) = target.filter(|t| bytes > *t) {
        text.push_str(&format!("; still above {}", size(t)));
    }
    Ok(text)
}

/// Resolve a typed path against the terminal's folder (`~` = home).
pub fn resolve(cwd: &Path, typed: &str) -> PathBuf {
    let t = typed.trim();
    if let Some(rest) = t.strip_prefix('~') {
        if let Some(home) = std::env::var_os("USERPROFILE") {
            return PathBuf::from(home).join(rest.trim_start_matches(['\\', '/']));
        }
    }
    let p = PathBuf::from(t);
    if p.is_absolute() { p } else { cwd.join(p) }
}
/// The folder's name for the prompt (a drive shows as `C:`).
pub fn folder_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.to_string_lossy().trim_end_matches(['\\', '/']).to_string())
}
/// `cd`: the new folder, or why not.
pub fn change_dir(cwd: &Path, typed: &str) -> Result<PathBuf, String> {
    if typed.trim().is_empty() {
        return Ok(cwd.to_path_buf());
    }
    let p = resolve(cwd, typed);
    let p = std::fs::canonicalize(&p).map_err(|_| format!("No folder {typed}"))?;
    if !p.is_dir() {
        return Err(format!("{typed} isn't a folder"));
    }
    // Plain paths (no \\?\ prefix) for Command Prompt.
    let s = p.to_string_lossy();
    Ok(PathBuf::from(s.strip_prefix(r"\\?\").unwrap_or(&s)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn awl157_t6_release_list() {
        let json = br#"[
            {"tag_name":"v1.16.0","draft":false,"prerelease":false,"assets":[]},
            {"tag_name":"v1.16.2","draft":false,"prerelease":false,"assets":[]},
            {"tag_name":"v1.17.0","draft":false,"prerelease":true,"assets":[]},
            {"tag_name":"v1.18.0","draft":true,"prerelease":false,"assets":[]},
            {"tag_name":"nightly","draft":false,"prerelease":false,"assets":[]},
            {"tag_name":"v1.15.0","draft":false,"prerelease":false,"assets":[]}
        ]"#;
        let list = releases_from(json).unwrap();
        let v: Vec<_> = list.iter().map(|(v, _)| *v).collect();
        assert_eq!(v, [(1, 16, 2), (1, 16, 0), (1, 15, 0)]);
        use awl_core::terminal::{VersionSpec, pick};
        assert_eq!(pick(VersionSpec::Minor(1, 16), &v), Some((1, 16, 2)));
        assert_eq!(pick(VersionSpec::Minor(1, 17), &v), None, "prereleases are skipped");
        assert!(releases_from(b"{}").is_err());
    }
    #[test]
    fn awl157_paths() {
        let base = std::env::temp_dir().join(format!("awl-157-cd-{}", std::process::id()));
        std::fs::create_dir_all(base.join("inner folder")).unwrap();
        assert_eq!(resolve(&base, "a.png"), base.join("a.png"));
        assert_eq!(resolve(&base, r"C:\x\a.png"), PathBuf::from(r"C:\x\a.png"));
        let inner = change_dir(&base, "inner folder").unwrap();
        assert_eq!(folder_name(&inner), "inner folder");
        assert!(!inner.to_string_lossy().starts_with(r"\\?\"));
        assert_eq!(change_dir(&inner, "..").unwrap(), change_dir(&base, ".").unwrap());
        assert!(change_dir(&base, "missing").is_err());
        assert_eq!(folder_name(Path::new(r"C:\")), "C:");
        let _ = std::fs::remove_dir_all(&base);
    }
    /// AWL_157: a Command Prompt line streams its output and ends; Ctrl+C
    /// ends a long one. Only `echo` and `ping` to localhost (no changes).
    #[test]
    fn awl157_shell_job() {
        let mut jobs = Jobs::new(0);
        let dir = std::env::temp_dir();
        jobs.shell("echo awl-terminal-test & echo second 1>&2", &dir);
        let mut lines = Vec::new();
        let t0 = std::time::Instant::now();
        while jobs.busy().is_some() && t0.elapsed().as_secs() < 20 {
            lines.extend(jobs.take());
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        lines.extend(jobs.take());
        assert!(jobs.busy().is_none());
        assert!(lines.iter().any(|(k, t)| *k == Kind::Out && t.trim() == "awl-terminal-test"), "{lines:?}");
        assert!(lines.iter().any(|(k, t)| *k == Kind::Err && t.trim() == "second"), "{lines:?}");
        jobs.shell("ping -n 30 127.0.0.1", &dir);
        std::thread::sleep(std::time::Duration::from_millis(600));
        jobs.stop();
        let t0 = std::time::Instant::now();
        while jobs.busy().is_some() && t0.elapsed().as_secs() < 10 {
            jobs.take();
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(jobs.busy().is_none(), "Ctrl+C ended it");
    }
}
