use awl_config::DockPin;
use awl_platform::{dock, tracking::Tracker};
use awl_render::DockIcon;

#[derive(Clone, Copy)]
enum Target {
    Window(usize),
    Pin(usize),
    Taskbar(usize),
    Favorite(usize),
    /// Recently opened app n (AWL_110.md).
    Recent(usize),
}

pub struct RunningDock {
    /// Favorites, then (from `favorite_count`) the apps pinned in Awl, which
    /// open and show the same way (AWL_158).
    favorites: Vec<awl_platform::app_catalog::App>,
    favorite_count: usize,
    /// Every Windows taskbar pin (`taskbar` leaves out those unpinned in
    /// Awl), whether Search has them yet, and the unpinned ones.
    taskbar_all: Vec<awl_platform::taskbar_pins::Pin>,
    taskbar_news: bool,
    unpinned: std::collections::BTreeSet<String>,
    unpinned_changed: bool,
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
    /// Recently opened apps (AWL_110.md): the list, whether it's shown,
    /// the apps in the current requests, the new-window recorder and an
    /// unsaved change.
    recent: crate::recent::Recent,
    recent_on: bool,
    recent_built: Vec<DockPin>,
    recorder: crate::recent::Recorder,
    recent_changed: bool,
}

impl RunningDock {
    pub fn new(worker: dock::Icons, dpi: u32, color: [f32; 4], pins: Vec<DockPin>) -> Self {
        let size = (dpi / 3).clamp(1, 64);
        let theme = color[..3]
            .iter()
            .fold(0, |key, c| (key << 8) | (c * 255.).round() as u32);
        Self {
            favorites: Vec::new(),
            favorite_count: 0,
            taskbar_all: Vec::new(),
            taskbar_news: false,
            unpinned: Default::default(),
            unpinned_changed: false,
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
            recent: Default::default(),
            recent_on: false,
            recent_built: Vec::new(),
            recorder: Default::default(),
            recent_changed: false,
        }
    }

    pub fn refresh(&mut self, tracker: &Tracker) -> bool {
        let mut pins_changed = false;
        if let Some(pins) = self.pin_watcher.as_ref().and_then(|w| w.take()) {
            self.taskbar_news |= self.taskbar_all != pins;
            self.taskbar_all = pins;
            self.unpinned_changed = true;
        }
        if std::mem::take(&mut self.unpinned_changed) {
            let shown: Vec<_> = self
                .taskbar_all
                .iter()
                .filter(|p| !self.unpinned.contains(&crate::search_preferences::shortcut_key(&p.shortcut)))
                .cloned()
                .collect();
            pins_changed = self.taskbar != shown;
            self.taskbar = shown;
        }
        let foreground = dock::foreground();
        let mut windows: Vec<_> = tracker
            .records
            .values()
            .filter(|w| dock::running(w))
            .collect();
        windows.sort_unstable_by_key(|w| w.order);
        let recent = if self.recent_on {
            self.recent.apps.clone()
        } else {
            Vec::new()
        };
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
            .chain(recent.iter().map(|app| dock::Request {
                window: 0,
                minimized: false,
                pid: 0,
                born: 0,
                pinned_path: Some(pin_path(app)),
                size: self.size,
                theme: self.theme,
            }))
            .collect();
        let changed = pins_changed || requests != self.requests || recent != self.recent_built;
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
            self.recent_built = recent;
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
        if self.recent_on && self.record_opened() {
            // The new app needs its own icon request: rebuild once (the
            // recorder doesn't report the same process twice).
            self.refresh(tracker);
            return true;
        }
        changed
            || active_changed
            || icon_changed
            || favorite_changed
            || (foreground_changed && self.favorite_windows.iter().any(Option::is_some))
    }

    /// Windows of processes that appeared since the last look, by their
    /// resolved identity (AWL_110 R2). True when the list changed.
    fn record_opened(&mut self) -> bool {
        let end = self.running_end();
        let windows = (self.pins.len()..end).map(|i| {
            let r = &self.requests[i];
            (
                (r.pid, r.born),
                self.icons.get(i).and_then(|icon| icon.path.as_deref()),
            )
        });
        let opened = self.recorder.observe(windows);
        let mut changed = false;
        for app in opened {
            changed |= self.recent.push(app);
        }
        self.recent_changed |= changed;
        changed
    }
    /// Show (or hide) the Recent category with this list (AWL_110.md).
    pub fn set_recent(&mut self, on: bool, list: crate::recent::Recent) {
        if on != self.recent_on {
            self.recorder = Default::default();
        }
        self.recent_on = on;
        self.recent = list;
        self.recent_changed = false;
        self.layout_revision = self.layout_revision.wrapping_add(1);
    }
    /// The list after new apps were recorded, once (main saves it).
    pub fn take_recent_change(&mut self) -> Option<crate::recent::Recent> {
        std::mem::take(&mut self.recent_changed).then(|| self.recent.clone())
    }
    /// Where the running windows end and the taskbar pins begin.
    fn running_end(&self) -> usize {
        self.requests
            .len()
            .saturating_sub(self.taskbar.len() + self.recent_built.len())
    }
    /// A running window (request index) of a pinned or recent app.
    fn pin_window(&self, pin: &DockPin) -> Option<usize> {
        let end = self.running_end();
        (self.pins.len()..end).find(|i| {
            self.icons[*i].path.as_deref().is_some_and(|p| match pin {
                DockPin::Exe(exe) => dock::same_exe(p, exe),
                DockPin::Packaged(aumid) => p.eq_ignore_ascii_case(&dock::packaged_path(aumid)),
            })
        })
    }

    pub fn set_favorites(&mut self, apps: Vec<awl_platform::app_catalog::App>) {
        let pinned = self.favorites.split_off(self.favorite_count);
        self.favorite_count = apps.len();
        self.set_launchers(apps.into_iter().chain(pinned).collect());
    }
    /// The apps pinned in Awl, and the Windows taskbar pins unpinned in Awl
    /// (shortcut keys); the latter apply at the next refresh (AWL_158).
    pub fn set_pins(
        &mut self,
        apps: Vec<awl_platform::app_catalog::App>,
        unpinned: std::collections::BTreeSet<String>,
    ) {
        self.unpinned_changed |= self.unpinned != unpinned;
        self.unpinned = unpinned;
        let mut all = std::mem::take(&mut self.favorites);
        all.truncate(self.favorite_count);
        all.extend(apps);
        self.set_launchers(all);
    }
    /// The Windows taskbar pins when they changed, once (for Search).
    pub fn take_taskbar_pins(&mut self) -> Option<Vec<awl_platform::taskbar_pins::Pin>> {
        std::mem::take(&mut self.taskbar_news).then(|| self.taskbar_all.clone())
    }
    fn set_launchers(&mut self, apps: Vec<awl_platform::app_catalog::App>) {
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
        let recent_path = match target {
            Target::Recent(r) => Some(pin_path(&self.recent_built[r])),
            _ => None,
        };
        let path = match target {
            Target::Taskbar(pin) => Some(self.taskbar[pin].shortcut.as_str()),
            Target::Recent(_) => recent_path.as_deref(),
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
        let running_end = self.running_end();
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
            .chain(
                (0..self.recent_built.len())
                    .map(move |r| (running_end + self.taskbar.len() + r, Target::Recent(r))),
            )
    }

    pub fn icons(&self) -> Vec<DockIcon> {
        self.entries()
            .map(|(index, target)| {
                if let Target::Recent(r) = target {
                    let window = self.pin_window(&self.recent_built[r]);
                    DockIcon {
                        pixels: self.icons[index].pixels.clone(),
                        size: self.size,
                        running: window.is_some(),
                        active: window.is_some_and(|w| self.requests[w].window == self.foreground),
                    }
                } else if let Target::Favorite(i) = target {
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
                if matches!(target, Target::Recent(_)) {
                    awl_core::home_dock::Category::Recent
                } else if matches!(target, Target::Favorite(i) if i < self.favorite_count) {
                    awl_core::home_dock::Category::Favorites
                } else if matches!(target, Target::Favorite(_)) {
                    awl_core::home_dock::Category::Pinned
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
            Target::Recent(r) => {
                let w = self.pin_window(&self.recent_built[r])?;
                let request = &self.requests[w];
                tracker
                    .records
                    .get(&request.window)
                    .filter(|t| {
                        t.identity.pid == request.pid && t.identity.process_created == request.born
                    })
                    .and_then(|t| tracker.current_dock_window(t))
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
                    if let Some(index) = (self.pins.len()..self.running_end()).find(|i| {
                        self.icons[*i]
                            .path
                            .as_deref()
                            .is_some_and(|p| p.eq_ignore_ascii_case(identity))
                    }) {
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
            Target::Recent(r) => open_pin(&self.recent_built[r], tracker),
            Target::Pin(pin) => open_pin(&self.pins[pin], tracker),
        }
    }
}

/// The dock identity a pin's icon is resolved from.
fn pin_path(pin: &DockPin) -> String {
    match pin {
        DockPin::Exe(path) => path.clone(),
        DockPin::Packaged(aumid) => dock::packaged_path(aumid),
    }
}

/// Focus the pinned (or recent) app's window, or start it.
fn open_pin(pin: &DockPin, tracker: &Tracker) -> Option<bool> {
    match pin {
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
            Some(std::process::Command::new(exe).spawn().is_ok())
        }
        DockPin::Packaged(aumid) => Some(dock::launch_packaged(aumid).is_ok()),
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

    /// AWL_110 R3: Recent entries follow the list, after the other entries,
    /// aligned across icons/categories/names, and vanish when off. Uses an
    /// empty tracker (no real windows) and fixture paths that are never
    /// launched.
    #[test]
    fn r3_recent_entries_align_and_switch_off() {
        use awl_core::home_dock::Category;
        let worker = dock::Icons::new().unwrap();
        let mut d = RunningDock::new(worker, 96, [0., 0., 0., 1.], vec![]);
        let tracker = Tracker::new();
        let mut list = crate::recent::Recent::default();
        list.push(DockPin::Exe(r"C:\Fixture\Older App.exe".into()));
        list.push(DockPin::Packaged("Fixture.Package_x!App".into()));
        d.set_recent(true, list.clone());
        assert!(d.refresh(&tracker), "the new requests change the dock");
        let categories = d.categories();
        let recent: Vec<_> = categories
            .iter()
            .enumerate()
            .filter(|(_, c)| **c == Category::Recent)
            .map(|(slot, _)| slot)
            .collect();
        assert_eq!(recent.len(), 2);
        assert_eq!(d.icons().len(), categories.len());
        assert!(d.icons()[recent[0]..].iter().all(|i| !i.running));
        // Newest first; names come from the identities.
        assert!(matches!(
            d.entries().nth(recent[0]),
            Some((_, Target::Recent(0)))
        ));
        assert_eq!(d.name(recent[1]).as_deref(), Some("Older App"));
        // The groups show a Recent tab for these entries.
        let mut groups = awl_core::home_dock::Groups::default();
        groups.selected = Some(Category::Recent);
        let layout = groups.layout(41., 900., 1., &categories).unwrap();
        assert!(layout.tabs.iter().any(|t| t.category == Category::Recent));
        assert!(
            layout.tabs.iter().all(|t| t.category != Category::Home
                || !t.slots.iter().any(|slot| recent.contains(slot)))
        );
        let tab = layout
            .tabs
            .iter()
            .find(|t| t.category == Category::Recent)
            .unwrap();
        assert_eq!(
            tab.slots, recent,
            "the selected Recent tab lists them in order"
        );
        // Nothing recorded from an empty desktop.
        assert!(d.take_recent_change().is_none());
        // Off: no Recent entries, no tab.
        d.set_recent(false, list);
        assert!(d.refresh(&tracker));
        assert!(!d.categories().contains(&Category::Recent));
        let layout = groups.layout(41., 900., 1., &d.categories()).unwrap();
        assert!(layout.tabs.iter().all(|t| t.category != Category::Recent));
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

#[cfg(test)]
mod pin_tests {
    use super::*;
    use awl_core::home_dock::Category;
    fn app(name: &str) -> awl_platform::app_catalog::App {
        awl_platform::app_catalog::App {
            name: name.into(),
            description: None,
            target: format!("generated-{name}"),
            aumid: None,
            icon: dock::generic(32, 0),
        }
    }
    /// P1 (AWL_158): apps pinned in Awl show under Pinned beside the Windows
    /// taskbar pins; a taskbar pin unpinned in Awl leaves, and comes back.
    #[test]
    fn pins_show_under_pinned_and_leave_when_unpinned() {
        let tracker = Tracker::new();
        let mut d = RunningDock::new(dock::Icons::new().unwrap(), 96, [1.; 4], Vec::new());
        d.taskbar_all = ["One", "Two"]
            .map(|n| awl_platform::taskbar_pins::Pin {
                shortcut: format!(r"C:\Pins\{n}.lnk"),
                identity: None,
                target: None,
            })
            .to_vec();
        d.unpinned_changed = true;
        d.set_favorites(vec![app("Heart")]);
        d.set_pins(vec![app("Alpha")], Default::default());
        d.refresh(&tracker);
        let pinned = |d: &RunningDock| d.categories().iter().filter(|c| **c == Category::Pinned).count();
        let hearts = |d: &RunningDock| d.categories().iter().filter(|c| **c == Category::Favorites).count();
        assert_eq!((pinned(&d), hearts(&d), d.icons().len()), (3, 1, 4));
        d.set_pins(Vec::new(), ["one.lnk".to_string()].into());
        d.refresh(&tracker);
        assert_eq!((pinned(&d), hearts(&d)), (1, 1));
        assert!(d.taskbar[0].shortcut.ends_with("Two.lnk"));
        // Favorites and pins don't disturb each other.
        d.set_pins(vec![app("Alpha"), app("Beta")], Default::default());
        d.set_favorites(Vec::new());
        d.refresh(&tracker);
        assert_eq!((pinned(&d), hearts(&d), d.icons().len()), (4, 0, 4));
    }
    /// The real catalog and taskbar pins, read only: every pin belongs to an
    /// app Search lists, so it can be unpinned. Prints counts, no names.
    #[test]
    #[ignore = "reads the installed catalog and taskbar pins"]
    fn native_every_taskbar_pin_has_an_app() {
        let _a = awl_platform::Apartment::new().unwrap();
        let folder = std::path::Path::new(&std::env::var_os("APPDATA").unwrap())
            .join("Microsoft/Internet Explorer/Quick Launch/User Pinned/TaskBar");
        let pins = awl_platform::taskbar_pins::read(&folder);
        let apps = awl_platform::app_catalog::scan().unwrap().apps;
        let matched = pins
            .iter()
            .filter(|p| {
                apps.iter().any(|a| {
                    let path = awl_platform::tray::resolve_path(&a.target);
                    crate::app_search::pins_app(p, a, path.as_deref())
                })
            })
            .count();
        println!("taskbar_pins={} matched={matched} apps={}", pins.len(), apps.len());
        assert_eq!(matched, pins.len());
    }
}
