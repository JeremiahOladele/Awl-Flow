//! Compressor and Converter (AWL_130.md): per-monitor tool state, the zip
//! writer and estimate, currency rates, and the workers. Workers wake the
//! overlay thread only with a result, or once per whole percent while
//! compressing. Source files are only read; outputs never overwrite.
use awl_core::tools::{
    self as core, Category, Focus, IMAGE_FORMATS, Rates, RowKind, Tab, Tool, ToolHit, ToolKind,
    ToolView, Typed,
};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

// ---------------------------------------------------------------- zip

fn options(
    level: u32,
    size: u64,
    modified: Option<std::time::SystemTime>,
) -> zip::write::SimpleFileOptions {
    let mut o = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(i64::from(
            level.clamp(core::LEVEL_MIN, core::LEVEL_MAX),
        )))
        .large_file(size >= 0xFFFF_FFFF);
    if let Some(t) = modified.and_then(dos_time) {
        o = o.last_modified_time(t);
    }
    o
}
/// A file time as a zip (DOS) time, UTC.
fn dos_time(t: std::time::SystemTime) -> Option<zip::DateTime> {
    let secs = t.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    // Days since 1970-01-01 → civil date (Howard Hinnant's algorithm).
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    zip::DateTime::from_date_and_time(
        u16::try_from(y).ok()?,
        m as u8,
        d as u8,
        (rem / 3600) as u8,
        (rem % 3600 / 60) as u8,
        (rem % 60) as u8,
    )
    .ok()
}
fn entry_name(src: &Path) -> String {
    src.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".into())
}
/// The zip written for `src`: `<file name>.zip` beside it, never an
/// existing name.
pub fn zip_path(src: &Path) -> PathBuf {
    let folder = src.parent().unwrap_or(Path::new("."));
    core::unique_path(folder, &entry_name(src), "zip", |p| p.exists())
}
/// Write `src` into a new zip at `dst` (which must not exist). `progress`
/// gets each new whole percent. A set `cancel` stops the job; a stopped or
/// failed job removes its output. Returns the zip's size.
pub fn compress_file(
    src: &Path,
    dst: &Path,
    level: u32,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u32),
) -> Result<u64, String> {
    let mut input = std::fs::File::open(src).map_err(|e| format!("Can't read the file: {e}"))?;
    let meta = input.metadata().map_err(|e| e.to_string())?;
    let size = meta.len();
    let out = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dst)
        .map_err(|e| format!("Can't write {}: {e}", dst.display()))?;
    let result = (|| {
        let mut zip = zip::ZipWriter::new(std::io::BufWriter::new(out));
        zip.start_file(entry_name(src), options(level, size, meta.modified().ok()))
            .map_err(|e| e.to_string())?;
        let mut buf = vec![0u8; 1 << 20];
        let (mut done, mut shown) = (0u64, 0u32);
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("Cancelled".to_string());
            }
            let n = input
                .read(&mut buf)
                .map_err(|e| format!("Can't read the file: {e}"))?;
            if n == 0 {
                break;
            }
            zip.write_all(&buf[..n])
                .map_err(|e| format!("Can't write the zip: {e}"))?;
            done += n as u64;
            let pct = if size == 0 {
                100
            } else {
                (done.min(size) * 100 / size) as u32
            };
            if pct > shown {
                shown = pct;
                progress(pct);
            }
        }
        let mut w = zip
            .finish()
            .map_err(|e| format!("Can't write the zip: {e}"))?;
        w.flush().map_err(|e| e.to_string())?;
        drop(w);
        std::fs::metadata(dst)
            .map(|m| m.len())
            .map_err(|e| e.to_string())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(dst);
    }
    result
}
fn extension(src: &Path) -> String {
    src.extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}
/// AWL_159: what Compress does with `src`.
pub fn kind_of(src: &Path) -> core::MediaKind {
    core::media_kind(&extension(src))
}
/// AWL_159: `<name> (compressed).<ext>` beside `src`, never an existing
/// name.
pub fn output_path(src: &Path, ext: &str) -> PathBuf {
    let folder = src.parent().unwrap_or(Path::new("."));
    let stem = src
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".into());
    core::unique_path(folder, &format!("{stem} (compressed)"), ext, |p| p.exists())
}
/// The video plan for `info` at `level`, `bytes` being the source's size.
fn video_plan(level: u32, info: &awl_platform::media_compress::VideoInfo, bytes: u64) -> core::VideoPlan {
    let sound = if info.audio { 128_000. } else { 0. };
    let source = core::source_video_bps(bytes, info.duration, sound);
    core::video_plan(level, info.size[0], info.size[1], source)
}
/// A finished re-encode that isn't smaller is removed and reported.
fn smaller(dst: PathBuf, bytes: u64, original: u64, level: u32) -> Result<(PathBuf, u64), String> {
    if bytes < original {
        return Ok((dst, bytes));
    }
    let _ = std::fs::remove_file(&dst);
    Err(if level < core::LEVEL_MAX {
        format!(
            "Strength {level} can't make this smaller ({} → {}); try a higher strength",
            core::format_size(original),
            core::format_size(bytes)
        )
    } else {
        format!(
            "This file is already as small as Awl can make it ({} → {})",
            core::format_size(original),
            core::format_size(bytes)
        )
    })
}
/// AWL_159: compress `src` at `level`: a video is re-encoded as a smaller
/// MP4 (H.264 + AAC), a picture as a smaller JPEG (PNG when it has
/// see-through pixels), anything else zipped. The output goes beside the
/// source and never overwrites. Returns it and its size.
pub fn compress_chosen(
    src: &Path,
    level: u32,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u32),
) -> Result<(PathBuf, u64), String> {
    let original = std::fs::metadata(src)
        .map_err(|e| format!("Can't read the file: {e}"))?
        .len();
    match kind_of(src) {
        core::MediaKind::Video => {
            let dst = output_path(src, "mp4");
            let bytes = awl_platform::media_compress::compress_video(
                src,
                &dst,
                |info| video_plan(level, info, original),
                cancel,
                progress,
            )?;
            smaller(dst, bytes, original, level)
        }
        core::MediaKind::Image => {
            let (quality, side) = core::image_plan(level);
            let (dst, _, _, bytes) = awl_platform::image_convert::compress_image(
                src,
                quality,
                side,
                |ext| output_path(src, ext),
            )?;
            if cancel.load(Ordering::Relaxed) {
                let _ = std::fs::remove_file(&dst);
                return Err("Cancelled".into());
            }
            progress(100);
            smaller(dst, bytes, original, level)
        }
        core::MediaKind::Other => {
            let dst = zip_path(src);
            compress_file(src, &dst, level, cancel, progress).map(|b| (dst, b))
        }
    }
}
/// AWL_159: the size Compress should give `src` at `level`, and what it
/// will do ("1280×720 at 2.1 Mbit/s").
pub fn estimate_chosen(src: &Path, level: u32, id: u64) -> Result<(u64, String), String> {
    match kind_of(src) {
        core::MediaKind::Video => {
            let original = std::fs::metadata(src).map_err(|e| e.to_string())?.len();
            let info = awl_platform::media_compress::inspect(src)?;
            let plan = video_plan(level, &info, original);
            Ok((
                core::video_estimate(plan, info.duration, info.audio),
                format!(
                    "{}×{} at {:.1} Mbit/s, MP4",
                    plan.width,
                    plan.height,
                    plan.video_bps as f64 / 1e6
                ),
            ))
        }
        core::MediaKind::Image => {
            // Pictures are quick: compress into a scratch folder and measure.
            let dir = std::env::temp_dir().join(format!(
                "awl-estimate-{}-{id}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let (quality, side) = core::image_plan(level);
            let result = awl_platform::image_convert::compress_image(src, quality, side, |ext| {
                dir.join(format!("estimate.{ext}"))
            });
            let _ = std::fs::remove_dir_all(&dir);
            let (dst, w, h, bytes) = result?;
            let what = if extension(&dst) == "png" {
                "PNG (it has see-through parts)".to_string()
            } else {
                format!("JPEG quality {}", (quality * 100.).round())
            };
            Ok((bytes, format!("{w}×{h}, {what}")))
        }
        core::MediaKind::Other => {
            let size = std::fs::metadata(src).map_err(|e| e.to_string())?.len();
            estimate_file(src, level).map(|b| {
                let from = if size <= core::SAMPLE_WHOLE { "the whole file" } else { "a sample" };
                (b, format!("zipped, estimated from {from}"))
            })
        }
    }
}
/// The zip size `src` should give at `level` (AWL_130.md): the whole file
/// when small, otherwise evenly spread slices scaled up.
pub fn estimate_file(src: &Path, level: u32) -> Result<u64, String> {
    let mut file = std::fs::File::open(src).map_err(|e| format!("Can't read the file: {e}"))?;
    let size = file.metadata().map_err(|e| e.to_string())?.len();
    let name = entry_name(src);
    let slices = core::sample_slices(size);
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let mut buf = Vec::new();
    for (n, (offset, len)) in slices.iter().enumerate() {
        file.seek(SeekFrom::Start(*offset))
            .map_err(|e| e.to_string())?;
        buf.resize(*len as usize, 0);
        file.read_exact(&mut buf)
            .map_err(|e| format!("Can't read the file: {e}"))?;
        let entry = if size <= core::SAMPLE_WHOLE {
            name.clone()
        } else {
            n.to_string()
        };
        zip.start_file(entry, options(level, size, None))
            .map_err(|e| e.to_string())?;
        zip.write_all(&buf).map_err(|e| e.to_string())?;
    }
    let cursor = zip.finish().map_err(|e| e.to_string())?;
    if size <= core::SAMPLE_WHOLE {
        // The whole file: this zip is what Compress writes.
        return Ok(cursor.get_ref().len() as u64);
    }
    let mut archive = zip::ZipArchive::new(cursor).map_err(|e| e.to_string())?;
    let (mut raw, mut packed) = (0u64, 0u64);
    for n in 0..archive.len() {
        let f = archive.by_index_raw(n).map_err(|e| e.to_string())?;
        raw += f.size();
        packed += f.compressed_size();
    }
    Ok(core::estimate(
        size,
        raw,
        packed,
        core::zip_overhead(name.len() as u64),
    ))
}

// ---------------------------------------------------------------- rates

/// An ExchangeRate-API response (AWL_134); None unless it succeeded, is
/// EUR-based, has a date and two rates.
pub fn parse_rates(json: &[u8]) -> Option<Rates> {
    let v: serde_json::Value = serde_json::from_slice(json).ok()?;
    if v.get("result")?.as_str()? != "success" || v.get("base_code")?.as_str()? != "EUR" {
        return None;
    }
    let date = rfc1123_day(v.get("time_last_update_utc")?.as_str()?)?;
    let rates = v
        .get("rates")?
        .as_object()?
        .iter()
        .filter_map(|(k, r)| Some((k.to_ascii_uppercase(), r.as_f64()?)))
        .collect();
    let r = Rates::new(date, rates);
    (r.rates.len() >= 2).then_some(r)
}
/// "Tue, 08 Dec 2026 00:02:31 +0000" → "2026-12-08".
fn rfc1123_day(s: &str) -> Option<String> {
    let mut parts = s.split_whitespace().skip(1);
    let day: u32 = parts.next()?.parse().ok()?;
    let name = parts.next()?;
    let month = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
        .iter()
        .position(|m| *m == name)?
        + 1;
    let year: u32 = parts.next()?.parse().ok()?;
    (1..=31).contains(&day).then(|| format!("{year:04}-{month:02}-{day:02}"))
}
#[derive(Clone, Debug, PartialEq)]
pub enum RatesState {
    Missing,
    Loading,
    Ready(Rates),
    Failed,
}
/// The currency rates shared by every monitor.
pub struct RatesCache {
    pub state: RatesState,
    fetched: Option<u64>,
    rx: Option<mpsc::Receiver<Option<Rates>>>,
}
impl Default for RatesCache {
    fn default() -> Self {
        Self {
            state: RatesState::Missing,
            fetched: None,
            rx: None,
        }
    }
}
impl RatesCache {
    /// The Currency tab is showing: fetch when missing or stale and none
    /// is in flight. True when a fetch started.
    pub fn wanted(&mut self, wake: u32) -> bool {
        let now = super::weather::now();
        if self.rx.is_some() || !core::rates_stale(self.fetched, now) {
            return false;
        }
        self.fetched = Some(now);
        if !matches!(self.state, RatesState::Ready(_)) {
            self.state = RatesState::Loading;
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        std::thread::spawn(move || {
            let rates = awl_platform::http::get(core::RATES_URL, "application/json", 64 * 1024)
                .ok()
                .and_then(|b| parse_rates(&b));
            let _ = tx.send(rates);
            awl_platform::wake_thread(wake);
        });
        true
    }
    /// A finished fetch, once. A failure keeps older rates and lets the
    /// next showing try again.
    pub fn take(&mut self) -> bool {
        let Some(result) = self.rx.as_ref().and_then(|rx| rx.try_recv().ok()) else {
            return false;
        };
        self.rx = None;
        match result {
            Some(r) => self.state = RatesState::Ready(r),
            None => {
                self.fetched = None;
                if !matches!(self.state, RatesState::Ready(_)) {
                    self.state = RatesState::Failed;
                }
            }
        }
        true
    }
    #[cfg(test)]
    pub fn set(&mut self, rates: Rates) {
        self.state = RatesState::Ready(rates);
        self.fetched = Some(super::weather::now());
    }
}

// ---------------------------------------------------------------- tool state

#[derive(Clone, Debug, PartialEq)]
pub enum Estimate {
    None,
    Working,
    Ready(u64),
    Failed(String),
}
pub enum Msg {
    Estimate(u64, Result<(u64, String), String>),
    Progress(u64, u32),
    Done(u64, Result<(PathBuf, u64), String>),
}
struct Job {
    id: u64,
    cancel: Arc<AtomicBool>,
    progress: u32,
}
/// A chosen file: its path and size.
#[derive(Clone, Debug, PartialEq)]
pub struct Chosen {
    pub path: PathBuf,
    pub size: u64,
}
impl Chosen {
    pub fn new(path: PathBuf) -> Result<Self, String> {
        let meta = std::fs::metadata(&path).map_err(|e| format!("Can't read the file: {e}"))?;
        if !meta.is_file() {
            return Err("Not a file".into());
        }
        Ok(Self {
            path,
            size: meta.len(),
        })
    }
    pub fn name(&self) -> String {
        entry_name(&self.path)
    }
}
/// One monitor's open tool.
pub struct Tools {
    pub wake: u32,
    /// Typed amount (Units and Currency).
    pub text: String,
    pub focus: usize,
    pub pressed: Option<ToolHit>,
    pub dragging: bool,
    pub hovered: Option<ToolHit>,
    // Compressor
    pub file: Option<Chosen>,
    pub level: u32,
    pub estimate: Estimate,
    /// AWL_159: what Compress will do ("1280×720 at 2.1 Mbit/s, MP4").
    pub estimate_note: String,
    estimate_id: u64,
    // Converter
    pub category: usize,
    pub unit_from: usize,
    pub unit_to: usize,
    pub currency_from: String,
    pub currency_to: String,
    pub image: Option<Chosen>,
    pub format: usize,
    // Jobs (compress or convert) and their outcome.
    job: Option<Job>,
    next_id: u64,
    /// The last job's message: Ok("Saved …") or Err(problem).
    pub outcome: Option<Result<(PathBuf, u64), String>>,
    tx: mpsc::Sender<Msg>,
    rx: mpsc::Receiver<Msg>,
    /// Messages received (T8 counts them).
    pub received: usize,
    /// Type to find (AWL_131.md): the row being searched, and the last
    /// click on a Choice row (for the double-click).
    pub search: Option<FieldSearch>,
    last_click: Option<(usize, std::time::Instant)>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct FieldSearch {
    pub row: usize,
    pub text: String,
    pub selected: usize,
}
impl Tools {
    pub fn new(wake: u32) -> Self {
        let (tx, rx) = mpsc::channel();
        let (a, b) = Category::Length.defaults();
        Self {
            wake,
            text: String::new(),
            focus: 0,
            pressed: None,
            dragging: false,
            hovered: None,
            file: None,
            level: core::LEVEL_DEFAULT,
            estimate: Estimate::None,
            estimate_note: String::new(),
            estimate_id: 0,
            category: 0,
            unit_from: a,
            unit_to: b,
            currency_from: "USD".into(),
            currency_to: "EUR".into(),
            image: None,
            format: 1,
            job: None,
            next_id: 1,
            outcome: None,
            tx,
            rx,
            received: 0,
            search: None,
            last_click: None,
        }
    }
    /// Stop any running job (its output is removed by the worker).
    pub fn cancel(&mut self) {
        if let Some(job) = self.job.take() {
            job.cancel.store(true, Ordering::Relaxed);
        }
    }
    /// Fresh state for a newly opened tool, keeping the wake target.
    pub fn reset(&mut self) {
        self.cancel();
        *self = Self::new(self.wake);
    }
    pub fn busy(&self) -> bool {
        self.job.is_some()
    }
    fn id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }
    pub fn category(&self) -> Category {
        core::CATEGORIES[self.category]
    }
    // ------------------------------------------------ compressor
    pub fn set_file(&mut self, path: PathBuf) {
        self.outcome = None;
        match Chosen::new(path) {
            Ok(c) => {
                self.file = Some(c);
                self.start_estimate();
            }
            Err(e) => self.outcome = Some(Err(e)),
        }
    }
    pub fn set_level(&mut self, level: u32) {
        let level = level.clamp(core::LEVEL_MIN, core::LEVEL_MAX);
        if level != self.level {
            self.level = level;
            self.outcome = None;
            self.start_estimate();
        }
    }
    /// The slider moves while dragged; the estimate follows on release.
    pub fn drag_level(&mut self, _row: usize, level: u32) {
        let level = level.clamp(core::LEVEL_MIN, core::LEVEL_MAX);
        if level != self.level {
            self.level = level;
            self.outcome = None;
        }
    }
    pub fn start_estimate(&mut self) {
        let Some(file) = self.file.clone() else {
            return;
        };
        let id = self.id();
        self.estimate_id = id;
        self.estimate = Estimate::Working;
        let (tx, wake, level) = (self.tx.clone(), self.wake, self.level);
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Estimate(id, estimate_chosen(&file.path, level, id)));
            awl_platform::wake_thread(wake);
        });
    }
    /// Compress the chosen file. False when there is no file or a job is
    /// already running.
    pub fn start_compress(&mut self) -> bool {
        let Some(file) = self.file.clone() else {
            return false;
        };
        if self.job.is_some() {
            return false;
        }
        let id = self.id();
        let cancel = Arc::new(AtomicBool::new(false));
        self.job = Some(Job {
            id,
            cancel: cancel.clone(),
            progress: 0,
        });
        self.outcome = None;
        let (tx, wake, level) = (self.tx.clone(), self.wake, self.level);
        std::thread::spawn(move || {
            let result = compress_chosen(&file.path, level, &cancel, |pct| {
                let _ = tx.send(Msg::Progress(id, pct));
                awl_platform::wake_thread(wake);
            });
            let _ = tx.send(Msg::Done(id, result));
            awl_platform::wake_thread(wake);
        });
        true
    }
    // ------------------------------------------------ converter
    pub fn set_image(&mut self, path: PathBuf) {
        self.outcome = None;
        match Chosen::new(path) {
            Ok(c) => self.image = Some(c),
            Err(e) => self.outcome = Some(Err(e)),
        }
    }
    pub fn start_convert(&mut self) -> bool {
        let Some(image) = self.image.clone() else {
            return false;
        };
        if self.job.is_some() {
            return false;
        }
        let id = self.id();
        let cancel = Arc::new(AtomicBool::new(false));
        self.job = Some(Job {
            id,
            cancel,
            progress: 0,
        });
        self.outcome = None;
        let format = IMAGE_FORMATS[self.format];
        let (tx, wake) = (self.tx.clone(), self.wake);
        std::thread::spawn(move || {
            let folder = image.path.parent().unwrap_or(Path::new(".")).to_path_buf();
            let stem = image
                .path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "image".into());
            let dst = core::unique_path(&folder, &stem, format.extension(), |p| p.exists());
            let result = awl_platform::image_convert::convert(&image.path, &dst, format)
                .map(|(_, _, bytes)| (dst, bytes));
            let _ = tx.send(Msg::Done(id, result));
            awl_platform::wake_thread(wake);
        });
        true
    }
    /// Typing in the Units tab can set the units ("5 km to mi").
    #[cfg_attr(not(test), allow(dead_code))] // AWL_148: Search types at the caret.
    pub fn type_text(&mut self, tool: Tool, text: &str) {
        if self.search_text(text) || !tool.takes_text() {
            return;
        }
        for c in text.chars().filter(|c| !c.is_control()) {
            if self.text.chars().count() < 64 {
                self.text.push(c);
            }
        }
        self.text_changed(tool);
    }
    /// Backspace: true when there was text to delete.
    pub fn backspace(&mut self, tool: Tool) -> bool {
        if !tool.takes_text() || self.text.pop().is_none() {
            return false;
        }
        self.text_changed(tool);
        true
    }
    pub fn text_changed(&mut self, tool: Tool) {
        if tool.tab != Tab::Units {
            return;
        }
        if let Typed::Units {
            category, from, to, ..
        } = core::parse_units(&self.text)
        {
            let c = core::CATEGORIES
                .iter()
                .position(|c| *c == category)
                .unwrap_or(0);
            if c != self.category {
                self.category = c;
                self.unit_to = category.defaults().1;
            }
            self.unit_from = from;
            if let Some(to) = to {
                self.unit_to = to;
            }
            if self.unit_to == self.unit_from {
                self.unit_to = category.defaults().1;
            }
        }
    }
    /// Step a Choice row's value by `delta`.
    pub fn step(&mut self, tool: Tool, row: usize, delta: i32, rates: &RatesCache) {
        let wrap =
            |v: usize, n: usize| (v as i64 + i64::from(delta)).rem_euclid(n.max(1) as i64) as usize;
        match (tool.kind, tool.tab, row) {
            (ToolKind::Compressor, _, 1) => {
                self.set_level((self.level as i32 + delta).max(0) as u32)
            }
            (ToolKind::Converter, Tab::Units, 0) => {
                self.category = wrap(self.category, core::CATEGORIES.len());
                (self.unit_from, self.unit_to) = self.category().defaults();
            }
            (ToolKind::Converter, Tab::Units, 1) => {
                self.unit_from = wrap(self.unit_from, self.category().units().len())
            }
            (ToolKind::Converter, Tab::Units, 2) => {
                self.unit_to = wrap(self.unit_to, self.category().units().len())
            }
            (ToolKind::Converter, Tab::Currency, r) => {
                if let RatesState::Ready(rates) = &rates.state {
                    let code = if r == 0 {
                        &mut self.currency_from
                    } else {
                        &mut self.currency_to
                    };
                    let at = rates.index(code).unwrap_or(0);
                    *code = rates.rates[wrap(at, rates.rates.len())].0.clone();
                }
            }
            (ToolKind::Converter, Tab::Images, 1) => {
                self.format = wrap(self.format, IMAGE_FORMATS.len());
                self.outcome = None;
            }
            _ => {}
        }
    }
    // ------------------------------------------------ type to find
    /// The options of Choice row `row`, if it has any to search.
    pub fn options(&self, tool: Tool, row: usize, rates: &RatesCache) -> Vec<core::Choice> {
        match (tool.kind, tool.tab, row) {
            (ToolKind::Converter, Tab::Units, 0) => core::category_choices(),
            (ToolKind::Converter, Tab::Units, 1 | 2) => core::unit_choices(self.category()),
            (ToolKind::Converter, Tab::Currency, 0 | 1) => match &rates.state {
                RatesState::Ready(r) => core::currency_choices(r),
                _ => Vec::new(),
            },
            (ToolKind::Converter, Tab::Images, 1) => core::format_choices(),
            _ => Vec::new(),
        }
    }
    /// The current matches (indices into `options`), at most MATCHES.
    pub fn matches(&self, tool: Tool, rates: &RatesCache) -> Vec<usize> {
        let Some(f) = &self.search else {
            return Vec::new();
        };
        let options = self.options(tool, f.row, rates);
        let mut m = core::rank_options(&f.text, &options);
        m.truncate(core::MATCHES);
        m
    }
    /// A click on Choice row `row` (not its arrows): the second within the
    /// double-click time starts type-to-find. True when it started.
    pub fn row_click(&mut self, tool: Tool, row: usize, rates: &RatesCache, interval: f64) -> bool {
        let now = std::time::Instant::now();
        let double = self
            .last_click
            .is_some_and(|(r, t)| r == row && now.duration_since(t).as_secs_f64() <= interval);
        if double {
            self.last_click = None;
            return self.start_search(tool, row, rates);
        }
        self.last_click = Some((row, now));
        false
    }
    pub fn start_search(&mut self, tool: Tool, row: usize, rates: &RatesCache) -> bool {
        if tool.rows().get(row) != Some(&RowKind::Choice)
            || self.options(tool, row, rates).is_empty()
        {
            return false;
        }
        self.search = Some(FieldSearch {
            row,
            text: String::new(),
            selected: 0,
        });
        self.focus_row(tool, row);
        true
    }
    /// Choose match `k` of the list: the row takes that option.
    pub fn choose_match(&mut self, tool: Tool, k: usize, rates: &RatesCache) {
        let Some(row) = self.search.as_ref().map(|f| f.row) else {
            return;
        };
        let matches = self.matches(tool, rates);
        self.search = None;
        let Some(&option) = matches.get(k) else {
            return;
        };
        match (tool.kind, tool.tab, row) {
            (ToolKind::Converter, Tab::Units, 0) => {
                if option != self.category {
                    self.category = option;
                    (self.unit_from, self.unit_to) = self.category().defaults();
                }
            }
            (ToolKind::Converter, Tab::Units, 1) => self.unit_from = option,
            (ToolKind::Converter, Tab::Units, 2) => self.unit_to = option,
            (ToolKind::Converter, Tab::Currency, r) => {
                if let RatesState::Ready(rates) = &rates.state {
                    let code = rates.rates[option].0.clone();
                    if r == 0 {
                        self.currency_from = code;
                    } else {
                        self.currency_to = code;
                    }
                }
            }
            (ToolKind::Converter, Tab::Images, 1) => {
                self.format = option;
                self.outcome = None;
            }
            _ => {}
        }
    }
    /// Keys while searching; true when the key was used.
    pub fn search_key(&mut self, tool: Tool, key: u16, rates: &RatesCache) -> bool {
        let count = self.matches(tool, rates).len();
        let Some(f) = self.search.as_mut() else {
            return false;
        };
        match key {
            0x1b => self.search = None,
            0x08 => {
                if f.text.pop().is_none() {
                    self.search = None;
                } else {
                    f.selected = 0;
                }
            }
            0x26 => f.selected = f.selected.saturating_sub(1),
            0x28 | 0x09 => f.selected = (f.selected + 1).min(count.saturating_sub(1)),
            0x0d => {
                let k = f.selected;
                if count > 0 {
                    self.choose_match(tool, k, rates);
                } else {
                    self.search = None;
                }
            }
            _ => {}
        }
        true
    }
    /// Typing while searching goes to the field.
    #[cfg_attr(not(test), allow(dead_code))] // AWL_148: Search types at the caret.
    pub fn search_text(&mut self, text: &str) -> bool {
        let Some(f) = self.search.as_mut() else {
            return false;
        };
        for c in text.chars().filter(|c| !c.is_control()) {
            if f.text.chars().count() < 32 {
                f.text.push(c);
            }
        }
        f.selected = 0;
        true
    }
    /// Take worker messages; true when anything changed.
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        while let Ok(msg) = self.rx.try_recv() {
            self.received += 1;
            match msg {
                Msg::Estimate(id, result) if id == self.estimate_id => {
                    self.estimate = match result {
                        Ok((b, note)) => {
                            self.estimate_note = note;
                            Estimate::Ready(b)
                        }
                        Err(e) => Estimate::Failed(e),
                    };
                    changed = true;
                }
                Msg::Progress(id, pct) => {
                    if let Some(job) = self.job.as_mut().filter(|j| j.id == id) {
                        job.progress = pct;
                        changed = true;
                    }
                }
                Msg::Done(id, result) => {
                    if self.job.as_ref().is_some_and(|j| j.id == id) {
                        self.job = None;
                        self.outcome = Some(result);
                        changed = true;
                    }
                }
                _ => {}
            }
        }
        changed
    }
    /// Focus stop `focus` as an item of `tool`.
    pub fn focus_item(&self, tool: Tool) -> Focus {
        let items = tool.focus_items();
        items[self.focus.min(items.len() - 1)]
    }
    pub fn move_focus(&mut self, tool: Tool, delta: i32) {
        let n = tool.focus_items().len() as i32;
        self.focus = (self.focus as i32 + delta).clamp(0, n - 1) as usize;
    }
    /// The focus stop of row `row`.
    pub fn focus_row(&mut self, tool: Tool, row: usize) {
        if let Some(at) = tool
            .focus_items()
            .iter()
            .position(|f| *f == Focus::Row(row))
        {
            self.focus = at;
        }
    }

    // ------------------------------------------------ view texts
    /// Fill in the texts of `view` (laid out by core).
    pub fn fill(&self, view: &mut ToolView, rates: &RatesCache) -> String {
        let hint = self.fill_tool(view, rates);
        let Some(f) = &self.search else {
            return hint;
        };
        // Type to find: the matches replace the result display.
        let tool = view.tool;
        let options = self.options(tool, f.row, rates);
        let matches = self.matches(tool, rates);
        let rects = core::match_rects(view.display, matches.len(), view_scale(view));
        view.searching = Some(f.row);
        view.match_selected = f.selected.min(matches.len().saturating_sub(1));
        view.matches = matches
            .iter()
            .zip(rects)
            .map(|(&m, r)| (options[m].0.clone(), r))
            .collect();
        view.headline.clear();
        view.detail = if matches.is_empty() {
            view.warning = true;
            "No match".into()
        } else {
            view.warning = false;
            String::new()
        };
        if let Some(row) = view.rows.get_mut(f.row) {
            row.value = if f.text.is_empty() {
                "Type to find…".into()
            } else {
                f.text.clone()
            };
        }
        "Type to find — Up/Down pick, Enter chooses, Esc cancels".into()
    }
    fn fill_tool(&self, view: &mut ToolView, rates: &RatesCache) -> String {
        let tool = view.tool;
        view.focus = self.focus_item(tool);
        view.hovered = self.hovered;
        view.progress = self.job.as_ref().map(|j| j.progress as f32 / 100.);
        let set = |view: &mut ToolView, n: usize, label: &str, value: String| {
            if let Some(r) = view.rows.get_mut(n) {
                r.label = label.into();
                r.value = value;
            }
        };
        let outcome_texts = |view: &mut ToolView, original: Option<u64>| -> bool {
            match &self.outcome {
                Some(Ok((path, bytes))) => {
                    view.headline = format!("Saved {}", entry_name(path));
                    view.detail = match original.filter(|o| *o > 0) {
                        Some(o) => format!(
                            "{} ({}% of the original), in the same folder",
                            core::format_size(*bytes),
                            (*bytes as f64 * 100. / o as f64).round()
                        ),
                        None => format!("{}, in the same folder", core::format_size(*bytes)),
                    };
                    true
                }
                Some(Err(e)) => {
                    view.detail = e.clone();
                    view.warning = true;
                    false
                }
                None => false,
            }
        };
        match (tool.kind, tool.tab) {
            (ToolKind::Compressor, _) => {
                set(
                    view,
                    0,
                    "File",
                    self.file.as_ref().map_or("Choose a file…".into(), |f| {
                        format!("{} — {}", f.name(), core::format_size(f.size))
                    }),
                );
                set(view, 1, "Strength", core::level_text(self.level));
                if let Some(r) = view.rows.get_mut(1) {
                    r.fraction = core::level_fraction(self.level);
                }
                view.button_text = match (&self.file, &self.job) {
                    (None, _) => "Choose a file".into(),
                    (_, Some(j)) => format!("Compressing… {}% — click to cancel", j.progress),
                    _ => "Compress".into(),
                };
                match &self.file {
                    None => {
                        view.headline = "Pick a file to compress".into();
                        view.detail = "Videos and pictures are re-encoded smaller; other files are zipped".into();
                    }
                    Some(f) => {
                        let size = core::format_size(f.size);
                        match &self.estimate {
                            Estimate::Ready(e) => {
                                view.headline = format!("{size} → about {}", core::format_size(*e));
                                view.detail = format!(
                                    "About {}% of the original — {}",
                                    (*e as f64 * 100. / f.size.max(1) as f64).round(),
                                    self.estimate_note
                                );
                            }
                            Estimate::Working => {
                                view.headline = format!("{size} → estimating…");
                                view.detail.clear();
                            }
                            Estimate::Failed(e) => {
                                view.headline = size;
                                view.detail = e.clone();
                                view.warning = true;
                            }
                            Estimate::None => view.headline = size,
                        }
                        let ext = f
                            .path
                            .extension()
                            .map(|e| e.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        if core::already_compressed(&ext)
                            && core::media_kind(&ext) == core::MediaKind::Other
                            && !view.warning
                        {
                            view.detail = format!(
                                "Already compressed (.{}): expect little saving",
                                ext.to_lowercase()
                            );
                            view.warning = true;
                        }
                        outcome_texts(view, Some(f.size));
                    }
                }
                "Backspace to go back".into()
            }
            (_, Tab::Units) => {
                let c = self.category();
                let (a, b) = (c.units()[self.unit_from], c.units()[self.unit_to]);
                set(view, 0, "Category", c.name().into());
                set(view, 1, "From", format!("{} ({})", a.name, a.symbol));
                set(view, 2, "To", format!("{} ({})", b.name, b.symbol));
                let amount = match core::parse_units(&self.text) {
                    Typed::Empty => Some(1.),
                    Typed::Amount(v) | Typed::Units { amount: v, .. } => Some(v),
                    Typed::Mismatch(m) => {
                        view.detail = m;
                        view.warning = true;
                        None
                    }
                    Typed::Invalid => {
                        view.detail = "Type a number, or like 5 km to mi".into();
                        view.warning = true;
                        None
                    }
                };
                if let Some(v) = amount {
                    let r = core::convert(c, v, self.unit_from, self.unit_to);
                    view.headline = format!(
                        "{} {} = {} {}",
                        core::format_amount(v),
                        a.symbol,
                        core::format_amount(r),
                        b.symbol
                    );
                    if !view.warning {
                        view.detail = format!("{} → {}", a.name, b.name);
                    }
                }
                "Type an amount, like 5 or 5 km to mi — Backspace to go back".into()
            }
            (_, Tab::Currency) => {
                let label = |code: &str| {
                    let name = core::currency_name(code);
                    if name.is_empty() {
                        code.to_string()
                    } else {
                        format!("{code} · {name}")
                    }
                };
                set(view, 0, "From", label(&self.currency_from));
                set(view, 1, "To", label(&self.currency_to));
                match &rates.state {
                    RatesState::Ready(r) => {
                        let amount = match core::leading_number(&self.text) {
                            Some((v, rest)) if rest.trim().is_empty() => Some(v),
                            None if self.text.trim().is_empty() => Some(1.),
                            _ => None,
                        };
                        match (
                            amount,
                            r.index(&self.currency_from),
                            r.index(&self.currency_to),
                        ) {
                            (Some(v), Some(f), Some(t)) => {
                                let out = r.convert(v, f, t).unwrap_or(f64::NAN);
                                view.headline = format!(
                                    "{} {} = {} {}",
                                    core::format_money(v),
                                    self.currency_from,
                                    core::format_money(out),
                                    self.currency_to
                                );
                                view.detail = format!("Rates of {} · {}", r.date, core::RATES_CREDIT);
                            }
                            (None, ..) => {
                                view.detail = "Type an amount, like 25 or 1,250.50".into();
                                view.warning = true;
                            }
                            _ => {
                                view.detail = "That currency isn't in the rate list".into();
                                view.warning = true;
                            }
                        }
                    }
                    RatesState::Failed => {
                        view.headline = "Rates unavailable".into();
                        view.detail = "Check your connection, then open this tab again".into();
                        view.warning = true;
                    }
                    _ => {
                        view.headline = "Getting today's rates…".into();
                        view.detail = core::RATES_CREDIT.into();
                    }
                }
                "Type an amount — Backspace to go back".into()
            }
            (_, Tab::Images) => {
                set(
                    view,
                    0,
                    "Image",
                    self.image.as_ref().map_or("Choose an image…".into(), |f| {
                        format!("{} — {}", f.name(), core::format_size(f.size))
                    }),
                );
                let format = IMAGE_FORMATS[self.format];
                set(view, 1, "Convert to", format.name().into());
                view.button_text = match (&self.image, &self.job) {
                    (None, _) => "Choose an image".into(),
                    (_, Some(_)) => "Converting…".into(),
                    _ => format!("Convert to {}", format.name()),
                };
                match &self.image {
                    None => {
                        view.headline = "Pick an image to convert".into();
                        view.detail = "PNG, JPEG, BMP, GIF, TIFF, WebP and more in; PNG, JPEG, BMP or TIFF out".into();
                    }
                    Some(f) => {
                        let stem = f
                            .path
                            .file_stem()
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        view.headline = format!("{} → {stem}.{}", f.name(), format.extension());
                        view.detail = if format.alpha() {
                            "Saved next to the original; the original is kept".into()
                        } else {
                            format!(
                                "{} has no transparency: see-through parts turn white",
                                format.name()
                            )
                        };
                        outcome_texts(view, None);
                    }
                }
                "Backspace to go back".into()
            }
        }
    }
}
/// The view's scale: the display band is TOOL_DISPLAY - 4 DIP tall at
/// full size (an estimate is enough for the match rows' padding).
fn view_scale(view: &ToolView) -> f32 {
    ((view.display[3] - view.display[1]) / (core::TOOL_DISPLAY - 4.)).max(0.5)
}
/// Whether `hit` acts on release over the same target as `pressed`.
pub fn same_target(pressed: ToolHit, hit: Option<ToolHit>) -> bool {
    match (pressed, hit) {
        (ToolHit::Track(a, _), Some(ToolHit::Track(b, _))) => a == b,
        (a, Some(b)) => a == b,
        _ => false,
    }
}
/// The rows of `tool` that are File rows.
pub fn is_file_row(tool: Tool, row: usize) -> bool {
    tool.rows().get(row) == Some(&RowKind::File)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    /// A fresh folder in the temp directory for test files only.
    pub(crate) fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("awl-tools-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
    /// Deterministic test data: repetitive text, pseudo-random bytes.
    pub(crate) fn text(len: usize) -> Vec<u8> {
        let words = [
            "awl ", "flow ", "shell ", "border ", "section ", "dock ", "search ", "tool ",
        ];
        let mut out = Vec::with_capacity(len);
        let mut s = 7u64;
        while out.len() < len {
            s = s
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            out.extend_from_slice(words[(s >> 61) as usize].as_bytes());
            if s >> 58 & 7 == 0 {
                out.extend_from_slice(format!("{}\n", s % 1000).as_bytes());
            }
        }
        out.truncate(len);
        out
    }
    pub(crate) fn noise(len: usize) -> Vec<u8> {
        let mut s = 0x9E3779B97F4A7C15u64;
        (0..len)
            .map(|_| {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                (s >> 24) as u8
            })
            .collect()
    }
    fn unzip(path: &Path) -> Vec<u8> {
        let mut a = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
        assert_eq!(a.len(), 1);
        let mut f = a.by_index(0).unwrap();
        let mut out = Vec::new();
        f.read_to_end(&mut out).unwrap();
        out
    }
    /// AWL_130 T5: real zips at levels 1/6/9 hold the input exactly; the
    /// source is unchanged; no overwrite; cancel leaves nothing.
    #[test]
    fn t5_compression_writes_valid_zips() {
        let dir = scratch("t5");
        let src = dir.join("notes.txt");
        let data = text(3 * 1024 * 1024 + 12345);
        std::fs::write(&src, &data).unwrap();
        // An existing zip is never overwritten.
        std::fs::write(dir.join("notes.txt.zip"), b"keep me").unwrap();
        let mut sizes = Vec::new();
        for level in [1, 6, 9] {
            let dst = zip_path(&src);
            assert_ne!(dst, dir.join("notes.txt.zip"));
            let mut percents = Vec::new();
            let bytes = compress_file(&src, &dst, level, &AtomicBool::new(false), |p| {
                percents.push(p)
            })
            .unwrap();
            assert_eq!(bytes, std::fs::metadata(&dst).unwrap().len());
            assert_eq!(unzip(&dst), data, "level {level}");
            assert!(percents.windows(2).all(|w| w[0] < w[1]) && percents.last() == Some(&100));
            assert!(percents.len() <= 100, "T8: at most one message per percent");
            sizes.push(bytes);
        }
        assert!(
            sizes[2] <= sizes[0],
            "level 9 {} > level 1 {}",
            sizes[2],
            sizes[0]
        );
        assert!(sizes[2] < data.len() as u64 / 2, "text compresses");
        assert_eq!(
            std::fs::read(dir.join("notes.txt.zip")).unwrap(),
            b"keep me"
        );
        assert!(dir.join("notes.txt (2).zip").exists() && dir.join("notes.txt (4).zip").exists());
        assert_eq!(std::fs::read(&src).unwrap(), data, "source unchanged");
        // Cancelled: no output left.
        let dst = zip_path(&src);
        let cancel = AtomicBool::new(true);
        assert_eq!(
            compress_file(&src, &dst, 6, &cancel, |_| {}),
            Err("Cancelled".into())
        );
        assert!(!dst.exists());
        // Writing onto an existing name is refused.
        assert!(
            compress_file(
                &src,
                &dir.join("notes.txt.zip"),
                6,
                &AtomicBool::new(false),
                |_| {}
            )
            .is_err()
        );
        assert_eq!(
            std::fs::read(dir.join("notes.txt.zip")).unwrap(),
            b"keep me"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
    /// AWL_130 T6: estimates within ±15% (8 MiB files) and ±1% (1 MiB).
    #[test]
    fn t6_estimate_matches_real_size() {
        let dir = scratch("t6");
        let big = 8 * 1024 * 1024;
        let mut mixed = text(big / 2);
        mixed.extend(noise(big / 2));
        let files = [
            ("text.log", text(big)),
            ("random.bin", noise(big)),
            ("mixed.dat", mixed),
        ];
        for (name, data) in &files {
            let src = dir.join(name);
            std::fs::write(&src, data).unwrap();
            for level in [1, 6, 9] {
                let estimate = estimate_file(&src, level).unwrap();
                let dst = zip_path(&src);
                let real =
                    compress_file(&src, &dst, level, &AtomicBool::new(false), |_| {}).unwrap();
                std::fs::remove_file(&dst).unwrap();
                let error = (estimate as f64 - real as f64).abs() / real as f64;
                eprintln!(
                    "T6 {name} level {level}: estimate {estimate} real {real} error {:.2}%",
                    error * 100.
                );
                assert!(
                    error <= 0.15,
                    "{name} level {level}: estimate {estimate} real {real} ({:.1}%)",
                    error * 100.
                );
            }
        }
        let src = dir.join("small.txt");
        std::fs::write(&src, text(1024 * 1024)).unwrap();
        for level in [1, 6, 9] {
            let estimate = estimate_file(&src, level).unwrap();
            let dst = zip_path(&src);
            let real = compress_file(&src, &dst, level, &AtomicBool::new(false), |_| {}).unwrap();
            std::fs::remove_file(&dst).unwrap();
            let error = (estimate as f64 - real as f64).abs() / real as f64;
            assert!(error <= 0.01, "1 MiB level {level}: {estimate} vs {real}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
    /// AWL_159 V1: a generated test video (never a user file) really
    /// shrinks: a playable MP4 well under the source, same length and
    /// picture shape, sound kept; the source is untouched.
    #[test]
    fn v1_video_really_shrinks() {
        use awl_platform::recorder::{AudioFormat, Mp4Writer, probe};
        let dir = scratch("v1");
        let src = dir.join("clip.mp4");
        let (w, h) = (640u32, 360u32);
        let audio = AudioFormat { rate: 48_000, channels: 2 };
        {
            let writer = Mp4Writer::create(&src, [w, h], Some(audio)).unwrap();
            let mut seed = 0x2545_F491_4F6C_DD1Du64;
            let frames = 120i64;
            for f in 0..frames {
                let mut nv12 = vec![128u8; (w * h * 3 / 2) as usize];
                for y in 0..h {
                    for x in 0..w {
                        seed ^= seed << 13;
                        seed ^= seed >> 7;
                        seed ^= seed << 17;
                        let v = ((x + y + f as u32 * 6) % 256) as u8 / 2 + (seed & 0x7f) as u8;
                        nv12[(y * w + x) as usize] = v;
                    }
                }
                let t = f * 10_000_000 / 30;
                writer.video(&nv12, t).unwrap();
                let pcm: Vec<i16> = (0..1600 * 2)
                    .map(|i| ((((f * 1600 + i / 2) as f64) * 0.0573).sin() * 8000.) as i16)
                    .collect();
                writer.audio(&pcm, t).unwrap();
            }
            writer.finish().unwrap();
        }
        let before = std::fs::read(&src).unwrap();
        let source = probe(&src).unwrap();
        // Cancelled: nothing left behind.
        assert_eq!(
            compress_chosen(&src, 6, &AtomicBool::new(true), |_| {}),
            Err("Cancelled".into())
        );
        assert!(!dir.join("clip (compressed).mp4").exists());
        let (estimate, note) = estimate_chosen(&src, 6, 1).unwrap();
        let mut percents = Vec::new();
        let (dst, bytes) =
            compress_chosen(&src, 6, &AtomicBool::new(false), |p| percents.push(p)).unwrap();
        eprintln!(
            "V1 source {} -> {} bytes, estimate {estimate} ({note})",
            before.len(),
            bytes
        );
        assert_eq!(dst, dir.join("clip (compressed).mp4"));
        assert!(percents.windows(2).all(|w| w[0] < w[1]) && percents.last() == Some(&100));
        let error = (estimate as f64 - bytes as f64).abs() / bytes as f64;
        assert!(error <= 0.3, "estimate {estimate} vs {bytes}");
        assert_eq!(bytes, std::fs::metadata(&dst).unwrap().len());
        assert!(
            bytes * 100 < before.len() as u64 * 60,
            "video only went from {} to {bytes}",
            before.len()
        );
        let out = probe(&dst).unwrap();
        assert_eq!(out.size, source.size, "level 6 keeps 640x360");
        assert!((out.duration - source.duration).abs() < 1_000_000, "same length");
        assert!(out.frames.len() >= 100);
        assert_eq!(out.audio.map(|a| a.channels), Some(2), "sound kept");
        assert_eq!(std::fs::read(&src).unwrap(), before, "source untouched");
        std::fs::remove_dir_all(&dir).unwrap();
    }
    /// AWL_159 V3: generated test pictures (never user files): an opaque
    /// one becomes a smaller JPEG at the same size, a see-through one
    /// stays PNG; strength 9 shrinks a big picture; the source is untouched.
    #[test]
    fn v3_pictures_really_shrink() {
        use awl_platform::image_convert::{load, Pixels};
        let dir = scratch("v3");
        let make = |name: &str, w: u32, h: u32, clear: bool| -> PathBuf {
            let mut bgra = vec![0u8; (w * h * 4) as usize];
            let mut seed = 0x9E37_79B9_7F4A_7C15u64;
            for (i, p) in bgra.chunks_exact_mut(4).enumerate() {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                let (x, y) = (i as u32 % w, i as u32 / w);
                p[0] = (x / 3) as u8 ^ (seed & 0x0f) as u8;
                p[1] = (y / 3) as u8 ^ (seed >> 8 & 0x0f) as u8;
                p[2] = ((x + y) / 5) as u8;
                p[3] = if clear && x < w / 4 { 0 } else { 255 };
            }
            let tmp = dir.join(format!("{name}.tmp.png"));
            awl_platform::image_convert::write_png_for_tests(&Pixels { width: w, height: h, bgra }, &tmp).unwrap();
            let src = dir.join(format!("{name}.png"));
            std::fs::rename(&tmp, &src).unwrap();
            src
        };
        let photo = make("photo", 2400, 1600, false);
        let before = std::fs::read(&photo).unwrap();
        let (estimate, note) = estimate_chosen(&photo, 6, 2).unwrap();
        let (dst, bytes) = compress_chosen(&photo, 6, &AtomicBool::new(false), |_| {}).unwrap();
        eprintln!("V3 photo {} -> {bytes} ({note})", before.len());
        assert_eq!(dst, dir.join("photo (compressed).jpg"));
        assert_eq!(estimate, bytes, "pictures are measured, not guessed");
        assert!(bytes * 2 < before.len() as u64, "{} -> {bytes}", before.len());
        let back = load(&dst).unwrap();
        assert_eq!((back.width, back.height), (2400, 1600));
        let (dst9, _) = compress_chosen(&photo, 9, &AtomicBool::new(false), |_| {}).unwrap();
        assert_eq!(dst9, dir.join("photo (compressed) (2).jpg"));
        let back = load(&dst9).unwrap();
        assert_eq!((back.width, back.height), (1920, 1280));
        assert_eq!(std::fs::read(&photo).unwrap(), before, "source untouched");
        let clear = make("logo", 3000, 2000, true);
        let (dst, _) = compress_chosen(&clear, 9, &AtomicBool::new(false), |_| {}).unwrap();
        assert_eq!(dst, dir.join("logo (compressed).png"), "keeps transparency");
        assert_eq!(load(&dst).unwrap().bgra[3], 0);
        // A file that won't get smaller is reported, and nothing is left.
        let small = make("dot", 8, 8, false);
        let got = compress_chosen(&small, 1, &AtomicBool::new(false), |_| {});
        assert!(got.as_ref().is_err_and(|e| e.contains("can't make this smaller")), "{got:?}");
        assert!(!dir.join("dot (compressed).jpg").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
    /// AWL_134 K1/K2: ExchangeRate-API parsing (a saved sample, no network).
    #[test]
    fn t4_rates_parse() {
        let json = br#"{"result":"success","provider":"https://www.exchangerate-api.com","time_last_update_unix":1796688151,"time_last_update_utc":"Tue, 08 Dec 2026 00:02:31 +0000","base_code":"EUR","rates":{"EUR":1,"GBP":0.8367,"NGN":1712.5,"USD":1.0865}}"#;
        let r = parse_rates(json).unwrap();
        assert_eq!(r.date, "2026-12-08");
        assert_eq!(r.rates.len(), 4);
        assert_eq!(r.rates[r.index("EUR").unwrap()].1, 1.);
        let got = r
            .convert(1., r.index("USD").unwrap(), r.index("NGN").unwrap())
            .unwrap();
        assert!((got - 1712.5 / 1.0865).abs() < 1e-9, "USD -> NGN");
        assert!(parse_rates(b"not json").is_none());
        let s = String::from_utf8(json.to_vec()).unwrap();
        let bad = |from: &str, to: &str| parse_rates(s.replace(from, to).as_bytes());
        assert!(bad("\"success\"", "\"error\"").is_none(), "failed result");
        assert!(bad("\"base_code\":\"EUR\"", "\"base_code\":\"USD\"").is_none(), "other base");
        assert!(bad("Tue, 08 Dec 2026", "someday").is_none(), "no date");
        assert!(parse_rates(br#"{"result":"success","time_last_update_utc":"Tue, 08 Dec 2026 00:00:00 +0000","base_code":"EUR","rates":{"EUR":1}}"#).is_none(), "one rate");
    }
}
