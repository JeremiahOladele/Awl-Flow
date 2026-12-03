//! Event-driven still wallpaper worker. GPU blur contexts stay on this thread.
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicU64, Ordering},
    mpsc,
};
pub type Texture = Arc<awl_render::wallpaper_blur::BlurredWallpaper>;
/// The running Wallpaper Engine's active project preview for this monitor,
/// resolved exactly as the theme worker does. None when not running.
fn engine_preview_for(m: &awl_platform::Monitor, index: usize) -> Option<std::path::PathBuf> {
    use super::wallpaper_theme as wt;
    let exe = wt::engine().filter(|_| wt::engine_running())?;
    wt::configured_wallpaper(&exe.parent()?.join("config.json"), m, index)
        .filter(|p| p.is_file())
        .or_else(|| wt::engine_wallpaper(&exe, index))
        .and_then(|p| wt::engine_preview(&p))
        .filter(|p| p.is_file())
}
#[cfg(test)]
pub(crate) fn pick_source_for_tests(
    preview: Option<std::path::PathBuf>,
    bounds: awl_core::Rect,
    windows: impl FnOnce() -> Result<awl_core::wallpaper_blur::Still, awl_platform::NativeError>,
) -> Result<awl_core::wallpaper_blur::Still, awl_platform::NativeError> {
    pick_source(preview, bounds, windows)
}
/// A Wallpaper Engine preview fills the monitor; otherwise the Windows still.
fn pick_source(
    preview: Option<std::path::PathBuf>,
    bounds: awl_core::Rect,
    windows: impl FnOnce() -> Result<awl_core::wallpaper_blur::Still, awl_platform::NativeError>,
) -> Result<awl_core::wallpaper_blur::Still, awl_platform::NativeError> {
    match preview {
        Some(path) => Ok(awl_core::wallpaper_blur::Still {
            path: Some(path),
            monitor: bounds,
            desktop: bounds,
            position: awl_core::wallpaper_blur::Position::Fill,
            background: [0.03, 0.03, 0.03, 1.],
        }),
        None => windows(),
    }
}
/// Debounced per-monitor snapshot requests, shared with the UI thread. A
/// later request replaces an earlier one, so a burst captures once.
#[derive(Debug, Default)]
pub(crate) struct SnapshotQueue {
    due: Vec<Option<std::time::Instant>>,
}
impl SnapshotQueue {
    pub(crate) fn new(monitors: usize) -> Self {
        Self {
            due: vec![None; monitors],
        }
    }
    pub(crate) fn request(&mut self, monitor: usize, at: std::time::Instant) {
        if let Some(due) = self.due.get_mut(monitor) {
            *due = Some(at);
        }
    }
    pub(crate) fn next(&self) -> Option<std::time::Instant> {
        self.due.iter().flatten().min().copied()
    }
    pub(crate) fn take_due(&mut self, now: std::time::Instant) -> Vec<bool> {
        self.due
            .iter_mut()
            .map(|d| d.take_if(|at| *at <= now).is_some())
            .collect()
    }
}
pub(crate) type CaptureFn =
    Box<dyn FnMut(awl_core::Rect) -> Result<awl_core::wallpaper_blur::Image, String> + Send>;
/// Worker-thread cache of the last snapshot per monitor. Captures only when a
/// snapshot is due; every other pass reuses the cached pixels.
pub(crate) struct Snapshots {
    capture: CaptureFn,
    images: Vec<Option<(u64, Arc<awl_core::wallpaper_blur::Image>)>>,
    serial: u64,
    pub(crate) captures: u64,
    /// Capture failures since the last completion (error text only).
    pub(crate) errors: Vec<String>,
    /// Off while Awl is visible to capture (SEARCH_CONFIG.md): no capture,
    /// and the wallpaper is the blur source.
    pub(crate) enabled: bool,
}
impl Snapshots {
    pub(crate) fn new(monitors: usize, capture: CaptureFn) -> Self {
        Self {
            capture,
            images: vec![None; monitors],
            serial: 0,
            captures: 0,
            errors: Vec::new(),
            enabled: true,
        }
    }
    /// The snapshot source for a monitor, or None to fall back to the
    /// wallpaper (never captured). A failed capture keeps the previous one.
    pub(crate) fn source(
        &mut self,
        monitor: usize,
        bounds: awl_core::Rect,
        due: bool,
    ) -> Option<(
        awl_core::wallpaper_blur::Still,
        Arc<awl_core::wallpaper_blur::Image>,
        u64,
    )> {
        if !self.enabled {
            return None;
        }
        if due && monitor < self.images.len() {
            self.captures += 1;
            match (self.capture)(bounds) {
                Ok(image) => {
                    self.serial += 1;
                    self.images[monitor] = Some((self.serial, Arc::new(image)));
                }
                Err(e) => self.errors.push(format!("monitor={monitor} {e}")),
            }
        }
        let (serial, image) = self.images.get(monitor)?.clone()?;
        Some((
            awl_core::wallpaper_blur::Still {
                path: None,
                monitor: bounds,
                desktop: bounds,
                position: awl_core::wallpaper_blur::Position::Stretch,
                background: [0., 0., 0., 1.],
            },
            image,
            serial,
        ))
    }
}
pub struct Completion {
    pub textures: Vec<Option<Result<Texture, String>>>,
    /// Snapshot capture failures in this pass (error text only, no pixels).
    pub snapshot_errors: Vec<String>,
    pub generation: u64,
    pub elapsed_ms: u128,
}
type Next = Arc<Mutex<Option<(usize, std::path::PathBuf)>>>;
type NextDone = Arc<Mutex<Option<(usize, Result<Texture, String>)>>>;
pub struct Worker {
    snapshots_on: Arc<AtomicBool>,
    next: Next,
    next_done: NextDone,
    sender: Option<mpsc::SyncSender<()>>,
    generation: Arc<AtomicU64>,
    force: Arc<AtomicBool>,
    requested: Arc<AtomicBool>,
    snapshots: Option<Arc<Mutex<SnapshotQueue>>>,
    latest: Arc<Mutex<Option<Completion>>>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Worker {
    /// Frosted border (owner, 2026-12-02): a running Wallpaper Engine's active
    /// project preview is the blur source; otherwise the Windows still image.
    /// With `snapshot`, a one-shot screen snapshot replaces them once taken.
    pub fn with_engine(
        monitors: Vec<(awl_platform::Monitor, u32)>,
        radius: f32,
        snapshot: bool,
    ) -> std::io::Result<Self> {
        let capture: Option<CaptureFn> = snapshot.then(|| {
            Box::new(|bounds| {
                awl_platform::screen_snapshot::capture(bounds).map_err(|e| e.to_string())
            }) as CaptureFn
        });
        Self::start(
            monitors
                .into_iter()
                .map(|(m, d)| (m.bounds, d, Some(m)))
                .collect(),
            radius,
            capture,
        )
    }
    fn start(
        monitors: Vec<(awl_core::Rect, u32, Option<awl_platform::Monitor>)>,
        radius: f32,
        capture: Option<CaptureFn>,
    ) -> std::io::Result<Self> {
        let (sender, receiver) = mpsc::sync_channel(1);
        let requested = Arc::new(AtomicBool::new(false));
        let asked = requested.clone();
        let queue = capture
            .is_some()
            .then(|| Arc::new(Mutex::new(SnapshotQueue::new(monitors.len()))));
        let pending = queue.clone();
        let mut snaps = capture.map(|c| Snapshots::new(monitors.len(), c));
        let generation = Arc::new(AtomicU64::new(0));
        let current = generation.clone();
        let force = Arc::new(AtomicBool::new(false));
        let forced = force.clone();
        let latest = Arc::new(Mutex::new(None));
        let result = latest.clone();
        let wake = awl_platform::wallpaper::thread_id();
        let snapshots_on = Arc::new(AtomicBool::new(true));
        let snapshots_enabled = snapshots_on.clone();
        let next: Next = Arc::new(Mutex::new(None));
        let next_job = next.clone();
        let next_done: NextDone = Arc::new(Mutex::new(None));
        let next_result = next_done.clone();
        let thread = std::thread::Builder::new()
            .name("awl-wallpaper-blur".into())
            .spawn(move || {
                let _apartment = awl_platform::Apartment::new().ok();
                let mut fingerprints = vec![String::new(); monitors.len()];
                let mut maker = None;
                loop {
                    // Sleep until a request or the next settled snapshot; no
                    // timer runs while nothing is queued.
                    let next = pending.as_ref().and_then(|q| q.lock().unwrap().next());
                    let message = match next {
                        None => receiver
                            .recv()
                            .map_err(|_| mpsc::RecvTimeoutError::Disconnected),
                        Some(at) => receiver
                            .recv_timeout(at.saturating_duration_since(std::time::Instant::now())),
                    };
                    if message == Err(mpsc::RecvTimeoutError::Disconnected) {
                        break;
                    }
                    // A switch target: blur it with the monitor's fit mode,
                    // separately from the current backdrop.
                    let job = next_job.lock().unwrap().take();
                    if let Some((i, (bounds, dpi, _))) =
                        job.and_then(|(i, p)| Some(((i, p), monitors.get(i)?)))
                    {
                        let (i, path) = i;
                        let result = (|| {
                            let mut still = awl_platform::wallpaper_still::current(*bounds)
                                .unwrap_or(awl_core::wallpaper_blur::Still {
                                    path: None,
                                    monitor: *bounds,
                                    desktop: *bounds,
                                    position: awl_core::wallpaper_blur::Position::Fill,
                                    background: [0.03, 0.03, 0.03, 1.],
                                });
                            still.path = Some(path.clone());
                            let image = awl_platform::wallpaper_still::decode(&path)
                                .map_err(|e| e.to_string())?;
                            if maker.is_none() {
                                maker = Some(
                                    awl_render::wallpaper_blur::BlurMaker::new()
                                        .map_err(|e| e.to_string())?,
                                );
                            }
                            maker
                                .as_ref()
                                .unwrap()
                                .prepare(&still, Some(&image), radius, *dpi)
                                .map_err(|e| e.to_string())
                        })();
                        if result.is_err() {
                            maker = None;
                        }
                        *next_result.lock().unwrap() = Some((i, result));
                        awl_platform::wallpaper::wake(wake);
                    }
                    let due = pending.as_ref().map_or_else(
                        || vec![false; monitors.len()],
                        |q| q.lock().unwrap().take_due(std::time::Instant::now()),
                    );
                    if !asked.swap(false, Ordering::AcqRel) && !due.contains(&true) {
                        continue;
                    }
                    if let Some(s) = snaps.as_mut() {
                        s.enabled = snapshots_enabled.load(Ordering::Acquire);
                    }
                    let job = current.load(Ordering::Acquire);
                    let force = forced.swap(false, Ordering::AcqRel);
                    if force {
                        maker = None;
                    }
                    let started = std::time::Instant::now();
                    let mut any = false;
                    let textures = monitors
                        .iter()
                        .enumerate()
                        .map(|(i, (bounds, dpi, engine_monitor))| {
                            let snapshot =
                                snaps.as_mut().and_then(|s| s.source(i, *bounds, due[i]));
                            let (source, snapshot, signature) = match snapshot {
                                Some((still, image, serial)) => (
                                    still,
                                    Some(image),
                                    format!("snapshot:{serial}:{radius}:{dpi}"),
                                ),
                                None => {
                                    let preview = engine_monitor
                                        .as_ref()
                                        .and_then(|m| engine_preview_for(m, i));
                                    let source = pick_source(preview, *bounds, || {
                                        awl_platform::wallpaper_still::current(*bounds)
                                    });
                                    let source = match source {
                                        Ok(s) => s,
                                        Err(e) => {
                                            any = true;
                                            return Some(Err(e.to_string()));
                                        }
                                    };
                                    let stamp = source
                                        .path
                                        .as_ref()
                                        .and_then(|p| std::fs::metadata(p).ok())
                                        .map(|m| (m.len(), m.modified().ok()));
                                    let signature = format!("{source:?}:{stamp:?}:{radius}:{dpi}");
                                    (source, None, signature)
                                }
                            };
                            if !force && fingerprints[i] == signature {
                                return None;
                            }
                            any = true;
                            let prepared = (|| {
                                let decoded = match &snapshot {
                                    Some(_) => None,
                                    None => source
                                        .path
                                        .as_ref()
                                        .map(|p| awl_platform::wallpaper_still::decode(p))
                                        .transpose()
                                        .map_err(|e| e.to_string())?,
                                };
                                let image = snapshot.as_deref().or(decoded.as_ref());
                                if maker.is_none() {
                                    maker = Some(
                                        awl_render::wallpaper_blur::BlurMaker::new()
                                            .map_err(|e| e.to_string())?,
                                    );
                                }
                                maker
                                    .as_ref()
                                    .unwrap()
                                    .prepare(&source, image, radius, *dpi)
                                    .map_err(|e| e.to_string())
                            })();
                            if prepared.is_ok() {
                                fingerprints[i] = signature;
                            } else {
                                fingerprints[i].clear();
                                maker = None;
                            }
                            Some(prepared)
                        })
                        .collect();
                    let snapshot_errors = snaps
                        .as_mut()
                        .map(|s| std::mem::take(&mut s.errors))
                        .unwrap_or_default();
                    let any = any || !snapshot_errors.is_empty();
                    let mut packet = result.lock().unwrap();
                    if any && job == current.load(Ordering::Acquire) {
                        *packet = Some(Completion {
                            snapshot_errors,
                            textures,
                            generation: job,
                            elapsed_ms: started.elapsed().as_millis(),
                        });
                        awl_platform::wallpaper::wake(wake);
                    } else if job != current.load(Ordering::Acquire) {
                        // A discarded generation must not mark an unconsumed
                        // texture as cached; the queued latest request rebuilds it.
                        fingerprints.fill(String::new());
                    }
                }
            })?;
        let value = Self {
            snapshots_on,
            next,
            next_done,
            sender: Some(sender),
            generation,
            force,
            requested,
            snapshots: queue,
            latest,
            thread: Some(thread),
        };
        value.request(true);
        Ok(value)
    }
    pub fn request(&self, force: bool) {
        // Serialize generation changes with publication. If a ready texture is
        // superseded before UI consumption, it cannot count as an applied cache.
        let mut packet = self.latest.lock().unwrap();
        let superseded = packet.take().is_some();
        if force || superseded {
            self.force.store(true, Ordering::Release);
        }
        self.generation.fetch_add(1, Ordering::AcqRel);
        self.requested.store(true, Ordering::Release);
        if let Some(s) = &self.sender {
            let _ = s.try_send(());
        }
    }
    /// Snapshot mode: retake monitor `monitor` after `delay_ms` of quiet. A
    /// newer request replaces a pending one. No-op in wallpaper mode.
    pub fn snapshot(&self, monitor: usize, delay_ms: u32) {
        let Some(queue) = &self.snapshots else {
            return;
        };
        queue.lock().unwrap().request(
            monitor,
            std::time::Instant::now() + std::time::Duration::from_millis(delay_ms.into()),
        );
        if let Some(s) = &self.sender {
            let _ = s.try_send(());
        }
    }
    /// Snapshot mode only: stop (blur the wallpaper) or resume snapshots.
    pub fn set_snapshots(&self, on: bool) {
        if self.snapshots.is_some() && self.snapshots_on.swap(on, Ordering::AcqRel) != on {
            self.request(true);
        }
    }
    /// Blur the image a switch on `monitor` is heading to (see `take_next`).
    pub fn prepare_next(&self, monitor: usize, path: std::path::PathBuf) {
        *self.next.lock().unwrap() = Some((monitor, path));
        self.next_done.lock().unwrap().take();
        if let Some(s) = &self.sender {
            let _ = s.try_send(());
        }
    }
    pub fn take_next(&self) -> Option<(usize, Result<Texture, String>)> {
        self.next_done.lock().unwrap().take()
    }
    pub fn take(&self) -> Option<Completion> {
        self.latest
            .lock()
            .unwrap()
            .take()
            .filter(|v| v.generation == self.generation.load(Ordering::Acquire))
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.sender.take();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
