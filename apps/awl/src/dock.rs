use awl_config::DockPin;
use awl_platform::{dock, tracking::Tracker};
use awl_render::DockIcon;

#[derive(Clone, Copy)]
enum Target {
    Window(usize),
    Pin(usize),
}

pub struct RunningDock {
    worker: dock::Icons,
    requests: Vec<dock::Request>,
    revision: u64,
    icons: Vec<dock::ResolvedIcon>,
    fallback: dock::Pixels,
    foreground: usize,
    size: u32,
    theme: u32,
    pins: Vec<DockPin>,
}

impl RunningDock {
    pub fn new(worker: dock::Icons, dpi: u32, color: [f32; 4], pins: Vec<DockPin>) -> Self {
        let size = (dpi / 3).clamp(1, 64);
        let theme = color[..3]
            .iter()
            .fold(0, |key, c| (key << 8) | (c * 255.).round() as u32);
        Self {
            worker,
            requests: Vec::new(),
            revision: 0,
            icons: Vec::new(),
            fallback: dock::generic(size, theme),
            foreground: 0,
            size,
            theme,
            pins,
        }
    }

    pub fn refresh(&mut self, tracker: &Tracker) -> bool {
        let foreground = dock::foreground();
        let mut windows: Vec<_> = tracker
            .records
            .values()
            .filter(|w| dock::running(w))
            .collect();
        windows.sort_unstable_by_key(|w| w.order);
        let requests: Vec<_> = self
            .pins
            .iter()
            .map(|pin| dock::Request {
                window: 0,
                minimized: false,
                pid: 0,
                born: 0,
                pinned_path: match pin {
                    DockPin::Exe(path) => Some(path.clone()),
                    DockPin::Packaged(aumid) => Some(dock::packaged_path(aumid)),
                },
                size: self.size,
                theme: self.theme,
            })
            .chain(
                windows
                    .into_iter()
                    .take(dock::LIMIT)
                    .map(|w| dock::Request {
                        window: w.hwnd,
                        minimized: w.minimized,
                        pid: w.identity.pid,
                        born: w.identity.process_created,
                        pinned_path: None,
                        size: self.size,
                        theme: self.theme,
                    }),
            )
            .collect();
        let changed = requests != self.requests;
        let active_changed = foreground != self.foreground
            && requests
                .iter()
                .any(|r| r.window != 0 && (r.window == foreground || r.window == self.foreground));
        self.foreground = foreground;
        if changed {
            let icons = requests
                .iter()
                .map(|request| {
                    self.requests
                        .iter()
                        .position(|old| old == request)
                        .map(|i| self.icons[i].clone())
                        .unwrap_or_else(|| dock::ResolvedIcon {
                            path: None,
                            pixels: self.fallback.clone(),
                        })
                })
                .collect();
            self.revision = self.worker.submit(requests.clone());
            self.requests = requests;
            self.icons = icons;
        }
        let mut icon_changed = false;
        if let Some((revision, icons)) = self.worker.take()
            && revision == self.revision
            && icons != self.icons
        {
            self.icons = icons;
            icon_changed = true;
        }
        changed || active_changed || icon_changed
    }

    pub fn has_completion(&self) -> bool {
        self.worker.has_completion()
    }

    // A pin takes the first matching window's slot in pin order. Additional
    // windows for the same executable remain independently clickable.
    fn entries(&self) -> impl Iterator<Item = (usize, Target)> + '_ {
        let matches = self
            .pins
            .iter()
            .map(|pin| match pin {
                DockPin::Exe(exe) => self
                    .icons
                    .iter()
                    .enumerate()
                    .skip(self.pins.len())
                    .find(|(_, icon)| icon.path.as_deref().is_some_and(|p| dock::same_exe(p, exe)))
                    .map(|(index, _)| index),
                DockPin::Packaged(aumid) => {
                    let path = dock::packaged_path(aumid);
                    self.icons
                        .iter()
                        .enumerate()
                        .skip(self.pins.len())
                        .find(|(_, icon)| {
                            icon.path
                                .as_deref()
                                .is_some_and(|p| p.eq_ignore_ascii_case(&path))
                        })
                        .map(|(index, _)| index)
                }
            })
            .collect::<Vec<_>>();
        let running = matches.iter().copied().flatten().collect::<Vec<_>>();
        matches
            .into_iter()
            .enumerate()
            .map(|(pin, matched)| match matched {
                Some(window) => (window, Target::Window(window)),
                None => (pin, Target::Pin(pin)),
            })
            .chain(
                (self.pins.len()..self.requests.len())
                    .filter(move |index| !running.contains(index))
                    .map(|index| (index, Target::Window(index))),
            )
            .take(dock::LIMIT)
    }

    pub fn icons(&self) -> Vec<DockIcon> {
        self.entries()
            .map(|(index, target)| DockIcon {
                pixels: self.icons[index].pixels.clone(),
                size: self.size,
                running: matches!(target, Target::Window(_)),
                active: matches!(target, Target::Window(_))
                    && self.requests[index].window == self.foreground,
            })
            .collect()
    }

    pub fn click(&self, slot: usize, tracker: &Tracker) -> Option<bool> {
        let (_, target) = self.entries().nth(slot)?;
        let window = |index: usize| {
            let request = &self.requests[index];
            let record = tracker.records.get(&request.window)?;
            if record.identity.pid != request.pid || record.identity.process_created != request.born
            {
                return None;
            }
            tracker.current_dock_window(record)
        };
        match target {
            Target::Window(index) => window(index).map(|w| dock::activate(&w)),
            Target::Pin(pin) => Some(match &self.pins[pin] {
                DockPin::Exe(exe) => {
                    // The icon worker can still be resolving the identity when
                    // the user clicks. Consult live tracked windows before launch.
                    if let Some(record) = tracker
                        .records
                        .values()
                        .filter(|w| dock::running(w) && dock::is_exe(w, exe))
                        .min_by_key(|w| w.order)
                    {
                        return tracker
                            .current_dock_window(record)
                            .map(|w| dock::activate(&w));
                    }
                    std::process::Command::new(exe).spawn().is_ok()
                }
                DockPin::Packaged(aumid) => dock::launch_packaged(aumid).is_ok(),
            }),
        }
    }
}

pub fn layout(field: &awl_core::ShaderField, count: usize) -> Option<awl_render::DockLayout> {
    let label = field
        .labels
        .iter()
        .find(|label| label.dock_horizontal.is_some())?;
    awl_render::DockLayout::new(
        label.bounds_physical,
        label.dock_horizontal?,
        field.dpi as f32 / 96.,
        count,
    )
}
