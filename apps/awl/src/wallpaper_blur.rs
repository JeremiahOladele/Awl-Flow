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
pub struct Completion {
    pub textures: Vec<Option<Result<Texture, String>>>,
    pub generation: u64,
    pub elapsed_ms: u128,
}
pub struct Worker {
    sender: Option<mpsc::SyncSender<()>>,
    generation: Arc<AtomicU64>,
    force: Arc<AtomicBool>,
    latest: Arc<Mutex<Option<Completion>>>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Worker {
    /// Frosted border (owner, 2026-12-02): a running Wallpaper Engine's active
    /// project preview is the blur source; otherwise the Windows still image.
    pub fn with_engine(
        monitors: Vec<(awl_platform::Monitor, u32)>,
        radius: f32,
    ) -> std::io::Result<Self> {
        Self::start(
            monitors
                .into_iter()
                .map(|(m, d)| (m.bounds, d, Some(m)))
                .collect(),
            radius,
        )
    }
    fn start(
        monitors: Vec<(awl_core::Rect, u32, Option<awl_platform::Monitor>)>,
        radius: f32,
    ) -> std::io::Result<Self> {
        let (sender, receiver) = mpsc::sync_channel(1);
        let generation = Arc::new(AtomicU64::new(0));
        let current = generation.clone();
        let force = Arc::new(AtomicBool::new(false));
        let forced = force.clone();
        let latest = Arc::new(Mutex::new(None));
        let result = latest.clone();
        let wake = awl_platform::wallpaper::thread_id();
        let thread = std::thread::Builder::new()
            .name("awl-wallpaper-blur".into())
            .spawn(move || {
                let _apartment = awl_platform::Apartment::new().ok();
                let mut fingerprints = vec![String::new(); monitors.len()];
                let mut maker = None;
                while receiver.recv().is_ok() {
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
                            if !force && fingerprints[i] == signature {
                                return None;
                            }
                            any = true;
                            let prepared = (|| {
                                let image = source
                                    .path
                                    .as_ref()
                                    .map(|p| awl_platform::wallpaper_still::decode(p))
                                    .transpose()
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
                                    .prepare(&source, image.as_ref(), radius, *dpi)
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
                    let mut packet = result.lock().unwrap();
                    if any && job == current.load(Ordering::Acquire) {
                        *packet = Some(Completion {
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
            sender: Some(sender),
            generation,
            force,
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
        if let Some(s) = &self.sender {
            let _ = s.try_send(());
        }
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
