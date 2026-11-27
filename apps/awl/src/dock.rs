use awl_config::DockPin;
use awl_platform::{dock, tracking::Tracker};
use awl_render::DockIcon;

#[derive(Clone, Copy)]
enum Target {
    Window(usize),
    Pin(usize),
    Taskbar(usize),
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
    taskbar: Vec<awl_platform::taskbar_pins::Pin>,
    pin_watcher: Option<awl_platform::taskbar_pins::Watcher>,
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
            taskbar: Vec::new(),
            pin_watcher: None,
        }
    }

    pub fn refresh(&mut self, tracker: &Tracker) -> bool {
        let mut pins_changed = false;
        if let Some(pins) = self.pin_watcher.as_ref().and_then(|w| w.take()) {
            pins_changed = self.taskbar != pins;
            self.taskbar = pins;
        }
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
                    .take(dock::LIMIT.saturating_sub(self.taskbar.len() + self.pins.len()))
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
            .chain(self.taskbar.iter().map(|pin| dock::Request {
                window: 0,
                minimized: false,
                pid: 0,
                born: 0,
                pinned_path: Some(pin.shortcut.clone()),
                size: self.size,
                theme: self.theme,
            }))
            .collect();
        let changed = pins_changed || requests != self.requests;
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

    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn name(&self, slot: usize) -> Option<String> {
        let (index, target) = self.entries().nth(slot)?;
        let path = match target {
            Target::Taskbar(pin) => Some(self.taskbar[pin].shortcut.as_str()),
            _ => self.icons[index].path.as_deref(),
        };
        let name = path.and_then(awl_platform::dock::display_name).or_else(|| {
            path.and_then(|p| std::path::Path::new(p).file_stem())
                .map(|s| s.to_string_lossy().into_owned())
        });
        Some(clean_app_name(
            &name.unwrap_or_else(|| "Application".into()),
        ))
    }
    pub fn has_completion(&self) -> bool {
        self.worker.has_completion()
            || self
                .pin_watcher
                .as_ref()
                .is_some_and(|w| w.has_completion())
    }
    pub fn enable_taskbar_pins(&mut self) -> std::io::Result<()> {
        self.pin_watcher = Some(awl_platform::taskbar_pins::Watcher::new()?);
        Ok(())
    }

    // A pin takes the first matching window's slot in pin order. Additional
    // windows for the same executable remain independently clickable.
    fn entries(&self) -> impl Iterator<Item = (usize, Target)> + '_ {
        let running_end = self.requests.len().saturating_sub(self.taskbar.len());
        let matches = self
            .pins
            .iter()
            .map(|pin| match pin {
                DockPin::Exe(exe) => self
                    .icons
                    .iter()
                    .enumerate()
                    .skip(self.pins.len())
                    .take(running_end.saturating_sub(self.pins.len()))
                    .find(|(_, icon)| icon.path.as_deref().is_some_and(|p| dock::same_exe(p, exe)))
                    .map(|(index, _)| index),
                DockPin::Packaged(aumid) => {
                    let path = dock::packaged_path(aumid);
                    self.icons
                        .iter()
                        .enumerate()
                        .skip(self.pins.len())
                        .take(running_end.saturating_sub(self.pins.len()))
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
                (self.pins.len()..running_end)
                    .filter(move |index| !running.contains(index))
                    .map(|index| (index, Target::Window(index))),
            )
            .chain(
                (0..self.taskbar.len()).map(move |pin| (running_end + pin, Target::Taskbar(pin))),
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

    /// Same global entry order as icons()/click(); no title or content heuristics.
    pub fn categories(&self) -> Vec<awl_core::home_dock::Category> {
        self.entries()
            .map(|(index, target)| {
                if matches!(target, Target::Taskbar(_)) {
                    awl_core::home_dock::Category::Pinned
                } else {
                    awl_core::app_categories::classify(self.icons[index].path.as_deref())
                }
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
            Target::Taskbar(pin) => {
                let pin = &self.taskbar[pin];
                if let Some(identity) = &pin.identity {
                    if let Some(index) = (self.pins.len()..self.requests.len() - self.taskbar.len())
                        .find(|i| {
                            self.icons[*i]
                                .path
                                .as_deref()
                                .is_some_and(|p| p.eq_ignore_ascii_case(identity))
                        })
                    {
                        return window(index).map(|w| dock::activate(&w));
                    }
                    if let Some(id) = identity.strip_prefix("shell:AppsFolder\\") {
                        if let Some(record) = tracker
                            .records
                            .values()
                            .filter(|w| dock::running(w))
                            .find(|w| dock::matches_window_aumid(w.hwnd, id))
                        {
                            return tracker
                                .current_dock_window(record)
                                .map(|w| dock::activate(&w));
                        }
                    }
                }
                if let Some(identity) = pin.identity.as_deref().filter(|s| !s.starts_with("shell:"))
                {
                    if let Some(record) = tracker
                        .records
                        .values()
                        .filter(|w| dock::running(w) && dock::is_exe(w, identity))
                        .min_by_key(|w| w.order)
                    {
                        return tracker
                            .current_dock_window(record)
                            .map(|w| dock::activate(&w));
                    }
                }
                Some(awl_platform::taskbar_pins::launch(pin))
            }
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

fn clean_app_name(name: &str) -> String {
    let name = name.trim();
    let length = name.len();
    let clean = if name
        .get(length.saturating_sub(4)..)
        .is_some_and(|tail| tail.eq_ignore_ascii_case(".exe"))
    {
        &name[..length - 4]
    } else {
        name
    };
    if clean.is_empty() {
        "Application".into()
    } else {
        clean.into()
    }
}

#[cfg(test)]
mod label_tests {
    use super::*;
    #[test]
    fn removes_only_terminal_executable_extension() {
        for (source, expected) in [
            ("Editor.exe", "Editor"),
            ("Editor.EXE", "Editor"),
            ("Example.exe Viewer", "Example.exe Viewer"),
            ("Calculator", "Calculator"),
            (".exe", "Application"),
        ] {
            assert_eq!(clean_app_name(source), expected);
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
