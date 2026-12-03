use awl_config::DockPin;
use awl_platform::{dock, tracking::Tracker};
use awl_render::DockIcon;

#[derive(Clone, Copy)]
enum Target {
    Window(usize),
    Pin(usize),
    Taskbar(usize),
    Favorite(usize),
}

pub struct RunningDock {
    favorites: Vec<awl_platform::app_catalog::App>,
    favorite_executables: Vec<Option<String>>,
    favorite_windows: Vec<Option<awl_platform::tracking::TrackedWindow>>,
    favorites_changed: bool,
    layout_revision: u64,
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
            favorites: Vec::new(),
            favorite_executables: Vec::new(),
            favorite_windows: Vec::new(),
            favorites_changed: false,
            layout_revision: 0,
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
        let foreground_changed = foreground != self.foreground;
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
        let favorite_changed = self.favorites_changed || changed || icon_changed;
        if favorite_changed {
            self.favorite_windows = (0..self.favorites.len())
                .map(|i| self.find_favorite_window(i, tracker))
                .collect();
            self.favorites_changed = false;
        }
        if changed || icon_changed || favorite_changed {
            self.layout_revision = self.layout_revision.wrapping_add(1);
        }
        changed
            || active_changed
            || icon_changed
            || favorite_changed
            || (foreground_changed && self.favorite_windows.iter().any(Option::is_some))
    }

    pub fn set_favorites(&mut self, apps: Vec<awl_platform::app_catalog::App>) {
        self.favorite_executables = apps
            .iter()
            .map(awl_platform::app_catalog::matching_executable)
            .collect();
        self.favorite_windows = vec![None; apps.len()];
        self.favorites_changed = true;
        self.favorites = apps;
        self.layout_revision = self.layout_revision.wrapping_add(1);
    }
    fn find_favorite_window(
        &self,
        index: usize,
        tracker: &Tracker,
    ) -> Option<awl_platform::tracking::TrackedWindow> {
        let app = self.favorites.get(index)?;
        tracker
            .records
            .values()
            .filter(|w| dock::running(w))
            .filter(|w| {
                let id = app
                    .aumid
                    .as_deref()
                    .or_else(|| app.target.contains('!').then_some(app.target.as_str()));
                id.is_some_and(|id| dock::matches_window_aumid(w.hwnd, id))
                    // Path fallback only for windows that do not declare a
                    // different app ID (Android apps share one host executable).
                    || (!id.is_some_and(|id| dock::window_declares_other_aumid(w.hwnd, id))
                        && self
                            .favorite_executables
                            .get(index)
                            .and_then(|p| p.as_deref())
                            .is_some_and(|p| dock::is_exe(w, p)))
            })
            .min_by_key(|w| w.order)
            .and_then(|w| tracker.current_dock_window(w))
    }
    pub fn revision(&self) -> u64 {
        self.layout_revision
    }
    pub fn name(&self, slot: usize) -> Option<String> {
        let (index, target) = self.entries().nth(slot)?;
        if let Target::Favorite(i) = target {
            return Some(self.favorites[i].name.clone());
        }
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
            .chain((0..self.favorites.len()).map(|i| (i, Target::Favorite(i))))
    }

    pub fn icons(&self) -> Vec<DockIcon> {
        self.entries()
            .map(|(index, target)| {
                if let Target::Favorite(i) = target {
                    DockIcon {
                        pixels: self.favorites[i].icon.clone(),
                        size: 32,
                        running: self
                            .favorite_windows
                            .get(i)
                            .and_then(|w| w.as_ref())
                            .is_some(),
                        active: self
                            .favorite_windows
                            .get(i)
                            .and_then(|w| w.as_ref())
                            .is_some_and(|w| w.hwnd == self.foreground),
                    }
                } else {
                    DockIcon {
                        pixels: self.icons[index].pixels.clone(),
                        size: self.size,
                        running: matches!(target, Target::Window(_)),
                        active: matches!(target, Target::Window(_))
                            && self.requests[index].window == self.foreground,
                    }
                }
            })
            .collect()
    }

    /// Same global entry order as icons()/click(); no title or content heuristics.
    pub fn categories(&self) -> Vec<awl_core::home_dock::Category> {
        self.entries()
            .map(|(index, target)| {
                if matches!(target, Target::Favorite(_)) {
                    awl_core::home_dock::Category::Favorites
                } else if matches!(target, Target::Taskbar(_)) {
                    awl_core::home_dock::Category::Pinned
                } else {
                    awl_core::app_categories::classify(self.icons[index].path.as_deref())
                }
            })
            .collect()
    }

    /// Resolve a live owning process without launching or inspecting window text.
    pub fn detail_window(
        &self,
        slot: usize,
        tracker: &Tracker,
    ) -> Option<awl_platform::tracking::TrackedWindow> {
        self.resolve_detail_window(slot, tracker)
    }
    pub fn usage_target(
        &self,
        slot: usize,
        tracker: &Tracker,
    ) -> Option<awl_platform::usage::Target> {
        let window = self.resolve_detail_window(slot, tracker)?;
        Some(awl_platform::usage::Target {
            pid: window.identity.pid,
            born: window.identity.process_created,
        })
    }
    fn resolve_detail_window(
        &self,
        slot: usize,
        tracker: &Tracker,
    ) -> Option<awl_platform::tracking::TrackedWindow> {
        let (index, target) = self.entries().nth(slot)?;
        let window = match target {
            Target::Favorite(i) => self.find_favorite_window(i, tracker),
            Target::Window(i) => {
                let r = &self.requests[i];
                tracker
                    .records
                    .get(&r.window)
                    .filter(|w| w.identity.pid == r.pid && w.identity.process_created == r.born)
                    .and_then(|w| tracker.current_dock_window(w))
            }
            Target::Pin(_) | Target::Taskbar(_) => {
                let identity = self.icons.get(index)?.path.as_deref()?;
                tracker
                    .records
                    .values()
                    .filter(|w| dock::running(w))
                    .filter(|w| {
                        if let Some(id) = identity.strip_prefix("shell:AppsFolder\\") {
                            dock::matches_window_aumid(w.hwnd, id)
                        } else {
                            dock::is_exe(w, identity)
                        }
                    })
                    .min_by_key(|w| w.order)
                    .and_then(|w| tracker.current_dock_window(w))
            }
        }?;
        Some(window)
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
            Target::Favorite(i) => {
                if let Some(window) = self.find_favorite_window(i, tracker) {
                    Some(dock::activate(&window))
                } else {
                    Some(awl_platform::app_catalog::launch(&self.favorites[i]).is_ok())
                }
            }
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

#[cfg(test)]
mod favorite_tests {
    use super::*;
    #[test]
    fn favorites_slots_icons_names_and_exact_targets_stay_aligned() {
        let worker = dock::Icons::new().unwrap();
        let mut d = RunningDock::new(worker, 96, [0., 0., 0., 1.], vec![]);
        let apps = ["{Generated}\\Exact App.exe", "Fixture.Package!App"]
            .into_iter()
            .enumerate()
            .map(|(i, target)| awl_platform::app_catalog::App {
                name: format!("Fixture {i}"),
                target: target.into(),
                aumid: None,
                description: None,
                icon: dock::generic(32, 0),
            })
            .collect();
        d.set_favorites(apps);
        assert_eq!(
            d.categories(),
            vec![awl_core::home_dock::Category::Favorites; 2]
        );
        assert_eq!(d.icons().len(), 2);
        assert_eq!(d.name(1).as_deref(), Some("Fixture 1"));
        let entries = d.entries().collect::<Vec<_>>();
        assert!(matches!(entries[1], (1, Target::Favorite(1))));
        assert_eq!(d.favorites[0].target, "{Generated}\\Exact App.exe");
        let revision = d.revision();
        d.set_favorites(vec![]);
        assert!(d.revision() != revision);
        assert_eq!(d.entries().count(), 0);
    }
}

/// Shared current attached overflow geometry, in monitor-local DIP.
pub fn overflow_geometry(
    view: &awl_core::home_dock::Layout,
    scale: f64,
) -> Option<([f64; 4], f32)> {
    view.tabs.iter().find_map(|tab| {
        tab.panel.map(|p| {
            (
                [
                    0.,
                    p[1] as f64 / scale,
                    p[2] as f64 / scale,
                    p[3] as f64 / scale,
                ],
                tab.selection,
            )
        })
    })
}
