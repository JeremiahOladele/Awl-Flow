//! App-search controller; catalog and keyboard hook have process lifetime.
use awl_core::{
    Rect,
    app_search::{self, Action, Command, Highlight, OpenOrigin, RowMotion, State, View},
};
use awl_platform::{
    Overlay,
    app_search::{self as input, Event},
    pointer::Kind,
};
use awl_render::{DockIcon, Renderer};
use std::sync::Arc;
pub const DOCK_FAVORITE_LIMIT: usize = 128;
pub struct Search {
    pub states: Vec<State>,
    pub views: Vec<Option<View>>,
    origins: Vec<Option<OpenOrigin>>,
    names: Arc<Vec<String>>,
    icons: Arc<Vec<DockIcon>>,
    descriptions: Arc<Vec<Option<String>>>,
    apps: Vec<awl_platform::app_catalog::App>,
    worker: Option<awl_platform::app_catalog::Worker>,
    _input: Option<input::Input>,
    edge_dwell: app_search::EdgeDwell,
    edge_clock: std::time::Instant,
    edge_timer: Option<usize>,
    edge_suppressed_epoch: Option<u64>,
    ready: bool,
    dock_favorites_dirty: bool,
    revision: Option<u64>,
    pressed: Vec<Option<(u64, Action)>>,
    preferences: super::search_preferences::Preferences,
    preference_path: Option<std::path::PathBuf>,
    preference_error: bool,
    description_error: bool,
    hidden_view: Vec<bool>,
    highlights: Vec<Highlight>,
    row_motion: Vec<RowMotion>,
    mode_motion: Vec<awl_core::ui_motion::Ease>,
    high: Option<u16>,
    matches_cache: Vec<std::cell::RefCell<Option<(String, u64, Vec<usize>)>>>,
    /// Per monitor: was the last frame in command mode (resets row motion).
    command_mode: Vec<bool>,
    /// The last command run. Commands are stubs for now (APP_SEARCH_COMMANDS.md).
    pub(crate) ran: Option<Command>,
}

impl Drop for Search {
    fn drop(&mut self) {
        // Unhook before the catalog worker can block during field destruction.
        self._input.take();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn favorite_snapshot_count_is_bounded_and_bad_preferences_hide_category() {
        let mut search = Search::new(1, false).unwrap();
        search.apps = (0..200)
            .map(|i| awl_platform::app_catalog::App {
                name: format!("Fixture {i}"),
                description: None,
                target: format!("generated-{i}"),
                aumid: None,
                icon: awl_platform::dock::generic(32, 0),
            })
            .collect();
        for app in &search.apps {
            search
                .preferences
                .toggle_favorite(super::super::search_preferences::identity(app));
        }
        assert_eq!(
            search.take_dock_favorites().unwrap().len(),
            DOCK_FAVORITE_LIMIT
        );
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/favorites-final-load");
        std::fs::create_dir_all(&dir).unwrap();
        for (filename, bytes) in [("bad", b"bad".to_vec()), ("large", vec![b' '; 1_048_577])] {
            let path = dir.join(filename);
            std::fs::write(&path, bytes).unwrap();
            search.preferences =
                super::super::search_preferences::Preferences::load(&path).unwrap_or_default();
            search.dock_favorites_dirty = true;
            assert!(search.take_dock_favorites().unwrap().is_empty());
        }
    }
    #[test]
    fn dock_favorites_follow_saved_order_hide_and_save_failure() {
        let mut search = Search::new(1, false).unwrap();
        search.preferences = super::super::search_preferences::Preferences::default();
        search.preference_path = Some(
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/favorite-dock-fixture/preferences.json"),
        );
        search.apps = [
            ("A", "{generated}\\Exact App.exe"),
            ("B", "Fixture.Package!App"),
            ("C", "Generated Unicode \u{03A9} (app)"),
        ]
        .into_iter()
        .map(|(name, target)| awl_platform::app_catalog::App {
            name: name.into(),
            description: None,
            target: target.into(),
            aumid: None,
            icon: awl_platform::dock::generic(32, 0),
        })
        .collect();
        search.names = Arc::new(search.apps.iter().map(|a| a.name.clone()).collect());
        assert!(search.take_dock_favorites().unwrap().is_empty());
        assert!(search.take_dock_favorites().is_none());
        search.action(0, Action::Favorite(2), &[]);
        search.action(0, Action::Favorite(0), &[]);
        let rows = search.take_dock_favorites().unwrap();
        assert_eq!(
            rows.iter().map(|a| a.target.as_str()).collect::<Vec<_>>(),
            vec![
                search.apps[2].target.as_str(),
                search.apps[0].target.as_str()
            ]
        );
        search.action(0, Action::Hide(2), &[]);
        assert_eq!(search.take_dock_favorites().unwrap().len(), 1);
        let loaded = super::super::search_preferences::Preferences::load(
            search.preference_path.as_ref().unwrap(),
        )
        .unwrap();
        assert!(loaded == search.preferences);
        search.preference_path = None;
        search.action(0, Action::Favorite(1), &[]);
        assert!(search.take_dock_favorites().is_none());
        assert!(
            !search
                .preferences
                .favorites
                .contains(&super::super::search_preferences::identity(&search.apps[1]))
        );
    }
    #[test]
    fn warm_reopen_clears_query_and_restores_favorite_then_alphabetical_list() {
        let mut search = Search::new(1, false).unwrap();
        search.apps = ["Alpha", "Beta", "Zeta"]
            .into_iter()
            .map(|name| awl_platform::app_catalog::App {
                name: name.into(),
                description: None,
                target: format!("generated-{name}"),
                aumid: None,
                icon: awl_platform::dock::generic(32, 0),
            })
            .collect();
        search.names = Arc::new(search.apps.iter().map(|app| app.name.clone()).collect());
        search.ready = true;
        search
            .preferences
            .toggle_favorite(super::super::search_preferences::identity(&search.apps[2]));
        search.states[0].show();
        search.states[0].text("not present");
        assert!(search.matches(0).is_empty());
        search.close();
        search.states[0].show();
        search.invalidate_matches();
        assert_eq!(search.matches(0), vec![2, 0, 1]);
    }
    #[test]
    fn command_mode_replaces_apps_and_runs_stub_commands() {
        let mut search = Search::new(1, false).unwrap();
        search.apps = ["Alpha", "Beta"]
            .into_iter()
            .map(|name| awl_platform::app_catalog::App {
                name: name.into(),
                description: None,
                target: format!("generated-{name}"),
                aumid: None,
                icon: awl_platform::dock::generic(32, 0),
            })
            .collect();
        search.names = Arc::new(search.apps.iter().map(|a| a.name.clone()).collect());
        search.ready = true;
        search
            .preferences
            .toggle_favorite(super::super::search_preferences::identity(&search.apps[1]));
        let before = search.preferences.clone();
        search.states[0].show();
        assert_eq!(search.matches(0), vec![1, 0]);
        search.states[0].text(">");
        assert_eq!(search.matches(0), vec![0, 1, 2, 3]);
        search.states[0].text("wall");
        assert_eq!(search.matches(0), vec![3]);
        // Enter runs the selected command; search stays open, nothing launches.
        search.states[0].selected = 0;
        let rows = search.matches(0);
        search.action(0, Action::Command(rows[0]), &[]);
        assert_eq!(search.ran, Some(Command::Wallpaper));
        assert!(search.states[0].open);
        assert!(search.states[0].error.is_none());
        search.action(0, Action::Command(0), &[]);
        assert_eq!(search.ran, Some(Command::Calculator));
        search.action(0, Action::Command(99), &[]);
        assert_eq!(search.ran, Some(Command::Calculator));
        // Backspace past the prefix returns to the app list.
        for _ in 0..5 {
            search.states[0].backspace();
        }
        assert_eq!(search.states[0].query, "");
        assert_eq!(search.matches(0), vec![1, 0]);
        assert!(before == search.preferences);
        assert!(!search.hidden_view[0]);
    }
    #[test]
    fn favorite_hide_restore_and_failed_save_preserve_choices() {
        let mut search = Search::new(1, false).unwrap();
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/search-actions-fixture/preferences.json");
        search.preference_path = Some(path.clone());
        search.apps = [("Alpha", "generated-alpha"), ("Beta", "generated-beta")]
            .into_iter()
            .map(|(name, target)| awl_platform::app_catalog::App {
                name: name.into(),
                description: None,
                target: target.into(),
                aumid: None,
                icon: awl_platform::dock::generic(32, 0),
            })
            .collect();
        search.names = Arc::new(search.apps.iter().map(|a| a.name.clone()).collect());
        search.states[0].show();
        search.action(0, Action::Favorite(1), &[]);
        assert_eq!(search.matches(0), vec![1, 0]);
        search.action(0, Action::Hide(1), &[]);
        assert_eq!(search.matches(0), vec![0]);
        search.states[0].text("Beta");
        assert!(search.matches(0).is_empty());
        search.launch(0, 1, &[]);
        assert!(search.states[0].open);
        search.action(0, Action::HiddenView, &[]);
        assert_eq!(search.matches(0), vec![1]);
        search.action(0, Action::Hide(1), &[]);
        assert!(search.matches(0).is_empty());
        search.action(0, Action::HiddenView, &[]);
        assert_eq!(search.matches(0), vec![1, 0]);
        assert!(
            super::super::search_preferences::Preferences::load(&path).unwrap()
                == search.preferences
        );
        let before = search.preferences.clone();
        search.preference_path = Some(path.join("not-a-directory.json"));
        search.action(0, Action::Hide(0), &[]);
        assert!(before == search.preferences);
        assert!(search.states[0].error.is_some());
    }
}
impl Search {
    #[cfg(test)]
    pub fn new(count: usize, enabled: bool) -> Result<Self, Box<dyn std::error::Error>> {
        Self::with_descriptions(count, enabled, "config/app-descriptions.json".into())
    }
    pub fn with_descriptions(
        count: usize,
        enabled: bool,
        description_path: std::path::PathBuf,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let preference_path = enabled
            .then(super::search_preferences::Preferences::path)
            .flatten();
        let loaded = preference_path
            .as_ref()
            .map(|p| super::search_preferences::Preferences::load(p))
            .unwrap_or_else(|| Ok(Default::default()));
        let preference_error = loaded.is_err();
        Ok(Self {
            edge_dwell: Default::default(),
            edge_clock: std::time::Instant::now(),
            edge_timer: None,
            edge_suppressed_epoch: None,
            descriptions: Arc::new(Vec::new()),
            row_motion: (0..count).map(|_| RowMotion::default()).collect(),
            mode_motion: (0..count)
                .map(|_| awl_core::ui_motion::Ease::new(0., 0.16))
                .collect(),
            preferences: loaded.unwrap_or_default(),
            preference_path,
            preference_error,
            description_error: false,
            hidden_view: vec![false; count],
            highlights: (0..count).map(|_| Highlight::default()).collect(),
            states: (0..count).map(|_| State::default()).collect(),
            views: vec![None; count],
            origins: vec![None; count],
            names: Arc::new(Vec::new()),
            icons: Arc::new(Vec::new()),
            apps: Vec::new(),
            worker: if enabled {
                Some(awl_platform::app_catalog::Worker::new_with_transform(
                    move |catalog| {
                        super::search_descriptions::apply_from(&description_path, catalog);
                    },
                )?)
            } else {
                None
            },
            _input: if enabled {
                Some(input::Input::new(true)?)
            } else {
                None
            },
            ready: false,
            dock_favorites_dirty: true,
            revision: None,
            pressed: vec![None; count],
            high: None,
            matches_cache: (0..count).map(|_| std::cell::RefCell::new(None)).collect(),
            command_mode: vec![false; count],
            ran: None,
        })
    }
    pub fn take_dock_favorites(&mut self) -> Option<Vec<awl_platform::app_catalog::App>> {
        if !std::mem::take(&mut self.dock_favorites_dirty) {
            return None;
        }
        let mut rows: Vec<_> = self
            .apps
            .iter()
            .filter(|app| {
                let key = super::search_preferences::identity(app);
                self.preferences.favorites.contains(&key) && !self.preferences.hidden.contains(&key)
            })
            .cloned()
            .collect();
        rows.sort_by_key(|app| {
            self.preferences
                .favorite_order
                .iter()
                .position(|key| *key == super::search_preferences::identity(app))
                .unwrap_or(usize::MAX)
        });
        rows.truncate(DOCK_FAVORITE_LIMIT);
        Some(rows)
    }
    pub fn visible(&self, i: usize) -> bool {
        self.states[i].open || self.states[i].growth.value > 0.
    }
    pub fn any_open(&self) -> bool {
        self.states.iter().any(|s| s.open)
    }
    pub fn suspend_input(&mut self, overlays: &[Overlay]) {
        self.close();
        if let Some(i) = self.edge_timer.take() {
            input::edge_deadline(overlays[i].hwnd, None);
        }
        self.edge_dwell.observe(None, 0, 0);
        self._input.take();
    }
    pub fn resume_input(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.worker.is_some() && self._input.is_none() {
            self._input = Some(input::Input::new(true)?);
        }
        Ok(())
    }
    pub fn observe_edge(
        &mut self,
        overlays: &[Overlay],
        tracker: &awl_platform::tracking::Tracker,
    ) -> bool {
        let (contact, epoch) = awl_platform::edge_reveal::search_contact();
        let candidate = app_search::edge_candidate(contact, overlays.len(), self.any_open())
            .filter(|_| self.edge_suppressed_epoch != Some(epoch))
            .filter(|i| {
                awl_platform::pointer::position().is_some_and(|point| {
                    let o = &overlays[*i];
                    let r = app_search::trigger(o.monitor.bounds, o.dpi);
                    point[0] >= r.x
                        && point[0] < r.right()
                        && point[1] >= r.y
                        && point[1] < r.bottom()
                        && !tracker.search_edge_blocked(o.monitor.bounds, point)
                })
            });
        let (delay, opening) = self.edge_dwell.observe(
            candidate,
            epoch,
            self.edge_clock.elapsed().as_millis() as u64,
        );
        if let Some(old) = self.edge_timer.take() {
            input::edge_deadline(overlays[old].hwnd, None);
        }
        if let (Some(ms), Some(i)) = (delay, candidate) {
            if input::edge_deadline(overlays[i].hwnd, Some(ms)) {
                self.edge_timer = Some(i);
            } else {
                self.edge_dwell.observe(None, epoch, 0);
            }
        }
        if let Some(i) = opening {
            self.open(i, overlays, OpenOrigin::Edge);
            return true;
        }
        false
    }
    pub fn depth_ratio(&self, i: usize, b: Rect, dpi: u32) -> f32 {
        let scale = dpi as f32 / 96.;
        let max =
            app_search::dimensions(b.width as f32 / scale, b.height as f32 / scale)[1] * scale;
        self.views[i]
            .as_ref()
            .map(|v| ((b.height as f32 - v.bounds[1]) / max).clamp(0., 1.))
            .unwrap_or(0.)
    }
    fn retention_bounds(&self, i: usize, overlays: &[Overlay]) -> [f32; 4] {
        let b = overlays[i].monitor.bounds;
        self.views[i]
            .as_ref()
            .map(|v| {
                [
                    b.x as f32 + v.bounds[0],
                    b.y as f32 + v.bounds[1],
                    b.x as f32 + v.bounds[2],
                    b.bottom() as f32,
                ]
            })
            .unwrap_or_else(|| app_search::panel_bounds(b, overlays[i].dpi))
    }
    pub fn close(&mut self) {
        for s in &mut self.states {
            s.close();
        }
        self.pressed.fill(None);
        self.high = None;
        self.origins.fill(None);
        input::end();
    }
    fn open(&mut self, i: usize, overlays: &[Overlay], origin: OpenOrigin) {
        self.close();
        self.edge_suppressed_epoch = Some(awl_platform::edge_reveal::search_contact().1);
        for o in overlays {
            if awl_platform::pointer::owns_capture(o.hwnd.0 as usize) {
                awl_platform::pointer::release(o.hwnd.0 as usize);
            }
        }
        self.states[i].show();
        self.origins[i] = Some(origin);
        self.hidden_view[i] = false;
        self.invalidate_matches();
        if self.preference_error {
            self.states[i].error = Some("Search preferences couldn't be loaded".into());
        } else if self.description_error {
            self.states[i].error = Some(super::search_descriptions::WARNING.into());
        }
        if !input::begin(overlays[i].hwnd) && !self.preference_error {
            self.states[i].error = Some("Click search to type".into());
        }
        if let Some(w) = &self.worker {
            w.refresh();
        }
    }
    fn matches(&self, i: usize) -> Vec<usize> {
        // Command mode lists commands, never apps (APP_SEARCH_COMMANDS.md).
        if let Some(filter) = app_search::command_filter(&self.states[i].query) {
            return app_search::rank_commands(filter);
        }
        let revision = self.revision.unwrap_or(0);
        let mut cache = self.matches_cache[i].borrow_mut();
        if cache
            .as_ref()
            .is_none_or(|(q, r, _)| q != &self.states[i].query || *r != revision)
        {
            *cache = Some((self.states[i].query.clone(), revision, {
                let mut rows = app_search::rank_flags(
                    &self.names,
                    &self.states[i].query,
                    &self
                        .apps
                        .iter()
                        .map(|a| {
                            self.preferences
                                .favorites
                                .contains(&super::search_preferences::identity(a))
                        })
                        .collect::<Vec<_>>(),
                    &self
                        .apps
                        .iter()
                        .map(|a| {
                            self.preferences
                                .hidden
                                .contains(&super::search_preferences::identity(a))
                        })
                        .collect::<Vec<_>>(),
                    self.hidden_view[i],
                );
                rows.sort_by_key(|index| {
                    self.preferences
                        .favorite_order
                        .iter()
                        .position(|key| {
                            *key == super::search_preferences::identity(&self.apps[*index])
                        })
                        .unwrap_or(usize::MAX)
                });
                rows
            }));
        }
        cache.as_ref().unwrap().2.clone()
    }
    fn invalidate_matches(&mut self) {
        for c in &self.matches_cache {
            *c.borrow_mut() = None;
        }
        self.pressed.fill(None);
    }
    fn action(&mut self, i: usize, action: Action, overlays: &[Overlay]) {
        match action {
            Action::Launch(index) => {
                if !self.hidden_view[i] {
                    self.launch(i, index, overlays);
                }
            }
            Action::Command(index) => {
                if let Some(command) = app_search::COMMANDS.get(index) {
                    self.run_command(i, *command);
                }
            }
            Action::HiddenView => {
                self.states[i].reset_scroll();
                self.hidden_view[i] = !self.hidden_view[i];
                self.states[i].query.clear();
                self.states[i].selected = 0;
                self.invalidate_matches();
            }
            Action::Favorite(index) | Action::Hide(index) => {
                if self.preference_error {
                    self.states[i].error = Some("Search preferences are unavailable".into());
                    return;
                }
                let Some(app) = self.apps.get(index) else {
                    return;
                };
                let key = super::search_preferences::identity(app);
                let old = self.preferences.clone();
                if matches!(action, Action::Favorite(_)) {
                    self.preferences.toggle_favorite(key);
                } else {
                    super::search_preferences::Preferences::toggle(
                        &mut self.preferences.hidden,
                        key,
                    );
                }
                let result = self
                    .preference_path
                    .as_ref()
                    .map(|p| self.preferences.save(p))
                    .unwrap_or_else(|| Err(std::io::Error::other("preferences unavailable")));
                if result.is_err() {
                    self.preferences = old;
                    self.states[i].error = Some("Couldn't save search preferences".into());
                } else {
                    let hidden = matches!(action, Action::Hide(_)).then(|| {
                        self.preferences
                            .hidden
                            .contains(&super::search_preferences::identity(&self.apps[index]))
                    });
                    self.dock_favorites_dirty = true;
                    self.row_motion[i].click(index, hidden);
                }
                self.invalidate_matches();
                self.states[i].selected = self.states[i]
                    .selected
                    .min(self.matches(i).len().saturating_sub(1));
            }
        }
    }
    /// Each command's behaviour is a later slice; for now running one only
    /// records it and leaves search open.
    fn run_command(&mut self, _i: usize, command: Command) {
        self.ran = Some(command);
    }
    fn launch(&mut self, i: usize, index: usize, overlays: &[Overlay]) {
        if self.apps.get(index).is_some_and(|a| {
            self.preferences
                .hidden
                .contains(&super::search_preferences::identity(a))
        }) {
            return;
        }
        input::end();
        if let Some(app) = self.apps.get(index) {
            match awl_platform::app_catalog::launch(app) {
                Ok(()) => self.close(),
                Err(_) => {
                    self.states[i].error = Some("Couldn't open this application".into());
                    input::begin(overlays[i].hwnd);
                }
            }
        }
    }
    pub fn poll(&mut self, overlays: &[Overlay], _entries: u32) -> bool {
        let mut changed = false;
        if let Some(result) = self.worker.as_ref().and_then(|w| w.take()) {
            self.ready = true;
            match result {
                Ok(c) => {
                    self.description_error = c.warning.is_some();
                    for s in &mut self.states {
                        if s.error.is_none()
                            || s.error.as_deref() == Some(super::search_descriptions::WARNING)
                        {
                            let next = c.warning.map(String::from);
                            changed |= s.open && s.error != next;
                            s.error = next;
                        }
                    }
                    if self.revision != Some(c.revision) {
                        self.revision = Some(c.revision);
                        self.names = Arc::new(c.apps.iter().map(|a| a.name.clone()).collect());
                        self.descriptions =
                            Arc::new(c.apps.iter().map(|a| a.description.clone()).collect());
                        self.row_motion =
                            (0..overlays.len()).map(|_| RowMotion::default()).collect();
                        self.icons = Arc::new(
                            c.apps
                                .iter()
                                .map(|a| DockIcon {
                                    pixels: a.icon.clone(),
                                    size: 32,
                                    active: false,
                                    running: false,
                                })
                                .collect(),
                        );
                        self.apps = c.apps;
                        self.dock_favorites_dirty = true;
                        self.pressed.fill(None);
                        changed |= self.any_open();
                    }
                }
                Err(_) => {
                    for s in &mut self.states {
                        s.error = Some("Applications couldn't be loaded".into());
                    }
                    changed |= self.any_open();
                }
            }
        }
        for event in input::take() {
            match event {
                Event::Toggle => {
                    if self.any_open() {
                        self.close();
                    } else {
                        let p = awl_platform::pointer::position();
                        let i = overlays
                            .iter()
                            .position(|o| {
                                p.is_some_and(|p| {
                                    p[0] >= o.monitor.bounds.x
                                        && p[0] < o.monitor.bounds.right()
                                        && p[1] >= o.monitor.bounds.y
                                        && p[1] < o.monitor.bounds.bottom()
                                })
                            })
                            .unwrap_or(0);
                        self.open(i, overlays, OpenOrigin::Keyboard);
                    }
                    changed = true;
                }
                Event::Shortcut => {
                    self.close();
                    changed = true;
                }
                Event::Close(hwnd) => {
                    if overlays
                        .iter()
                        .enumerate()
                        .any(|(i, o)| o.hwnd.0 as usize == hwnd && self.states[i].open)
                    {
                        self.close();
                        changed = true;
                    }
                }
                Event::Scroll(hwnd, x, y, delta) => {
                    if let Some(i) = overlays
                        .iter()
                        .position(|o| o.hwnd.0 as usize == hwnd)
                        .filter(|i| self.states[*i].open)
                    {
                        if let Some(view) = &self.views[i] {
                            if app_search::contains(view.bounds, x as f32, y as f32) {
                                let count = self.matches(i).len();
                                self.states[i].scroll(delta, count, view.rows.len().max(1));
                                self.pressed[i] = None;
                                changed = true;
                            }
                        }
                    }
                }
                Event::FocusLost(hwnd, session) => {
                    if input::settled_focus_loss(hwnd, session) {
                        self.close();
                        changed = true;
                    }
                }
                Event::Focused(hwnd, session, focused) => {
                    if !input::current_session(hwnd, session) {
                        continue;
                    }
                    if let Some(i) = overlays
                        .iter()
                        .position(|o| o.hwnd.0 as usize == hwnd)
                        .filter(|i| self.states[*i].open)
                    {
                        if focused
                            && self.states[i].error.as_deref() == Some("Click search to type")
                        {
                            self.states[i].error = self
                                .description_error
                                .then(|| super::search_descriptions::WARNING.into());
                        } else if !focused && self.states[i].error.is_none() {
                            self.states[i].error = Some("Click search to type".into());
                        }
                        changed = true;
                    }
                }
                Event::Key(hwnd, key, ctrl) => {
                    if let Some(i) = overlays
                        .iter()
                        .position(|o| o.hwnd.0 as usize == hwnd)
                        .filter(|i| self.states[*i].open)
                    {
                        let count = self.matches(i).len();
                        match key {
                            0x1b => self.close(),
                            0x08 => {
                                if ctrl {
                                    self.states[i].reset_scroll();
                                    self.states[i].query.clear();
                                    self.states[i].selected = 0;
                                } else {
                                    self.states[i].backspace();
                                }
                            }
                            0x26 => self.states[i].navigate(-1, count),
                            0x28 | 0x09 => self.states[i].navigate(1, count),
                            0x21 => self.states[i].navigate(-7, count),
                            0x22 => self.states[i].navigate(7, count),
                            0x0d => {
                                let rows = self.matches(i);
                                if let Some(index) = rows
                                    .get(self.states[i].selected.min(rows.len().saturating_sub(1)))
                                {
                                    if app_search::command_filter(&self.states[i].query).is_some() {
                                        self.action(i, Action::Command(*index), overlays);
                                    } else {
                                        self.launch(i, *index, overlays);
                                    }
                                }
                            }
                            _ => {}
                        }
                        changed = true;
                    }
                }
                Event::Char(hwnd, value) => {
                    if let Some(i) = overlays
                        .iter()
                        .position(|o| o.hwnd.0 as usize == hwnd)
                        .filter(|i| self.states[*i].open)
                    {
                        if (0xd800..=0xdbff).contains(&value) {
                            self.high = Some(value);
                        } else {
                            let text = if let Some(high) = self.high.take() {
                                String::from_utf16_lossy(&[high, value])
                            } else {
                                String::from_utf16_lossy(&[value])
                            };
                            self.states[i].text(&text);
                        }
                        changed = true;
                    }
                }
            }
        }
        changed |= self.close_on_pointer_exit(overlays);
        changed
    }
    fn close_on_pointer_exit(&mut self, overlays: &[Overlay]) -> bool {
        let Some(i) = self.states.iter().position(|s| s.open) else {
            return false;
        };
        if self.origins[i] != Some(OpenOrigin::Edge) {
            return false;
        }
        let Some(point) = awl_platform::pointer::position() else {
            return false;
        };
        if OpenOrigin::Edge.closes_on_leave(
            self.retention_bounds(i, overlays),
            [point[0] as f32, point[1] as f32],
        ) {
            self.close();
            true
        } else {
            false
        }
    }
    pub fn outside(&mut self, overlays: &[Overlay], points: &[[i32; 2]]) -> bool {
        for p in points {
            if let Some(i) = self.states.iter().position(|s| s.open) {
                let r = self.retention_bounds(i, overlays);
                if !app_search::contains(r, p[0] as f32, p[1] as f32) {
                    self.close();
                    return true;
                }
            }
        }
        false
    }
    pub fn pointer(
        &mut self,
        i: usize,
        event: awl_platform::pointer::Event,
        overlays: &[Overlay],
    ) -> bool {
        if self.close_on_pointer_exit(overlays) {
            return true;
        }
        let Some(view) = &self.views[i] else {
            return false;
        };
        let (x, y) = (event.x as f32, event.y as f32);
        let inside = app_search::contains(view.bounds, x, y);
        let hit = view.hit(x, y);
        let action = view.action(x, y);
        if !inside {
            return false;
        }
        if !self.states[i].open {
            return true;
        }
        match event.kind {
            Kind::Down => {
                if input::begin(overlays[i].hwnd)
                    && self.states[i].error.as_deref() == Some("Click search to type")
                {
                    self.states[i].error = None;
                }
                if let Some(index) = hit {
                    if let Some(row) = self.matches(i).iter().position(|j| *j == index) {
                        self.states[i].selected = row;
                    }
                }
                self.pressed[i] = action.map(|j| (self.revision.unwrap_or(0), j));
            }
            Kind::Up => {
                if let Some((version, pressed)) = self.pressed[i].take() {
                    if action == Some(pressed) && self.revision == Some(version) {
                        self.action(i, pressed, overlays);
                    }
                }
            }
            Kind::Hover | Kind::Move => {
                if let Some(index) = hit {
                    if let Some(row) = self.matches(i).iter().position(|j| *j == index) {
                        self.states[i].selected = row;
                    }
                }
            }
            Kind::Cancel => {
                self.pressed[i] = None;
            }
            _ => {}
        }
        true
    }
    pub fn frame(
        &mut self,
        i: usize,
        b: Rect,
        dpi: u32,
        dt: f64,
        hwnd: usize,
        renderer: &mut Renderer,
    ) -> (bool, bool) {
        let mut active = self.states[i].growth.advance(dt);
        let scale = dpi as f32 / 96.;
        let commands = app_search::command_filter(&self.states[i].query).is_some();
        if self.command_mode[i] != commands {
            // Rows switch between apps and commands: no motion across lists.
            self.command_mode[i] = commands;
            self.row_motion[i] = RowMotion::default();
            self.highlights[i] = Highlight::default();
            self.pressed[i] = None;
        }
        let rows = if self.states[i].growth.value > 0. {
            self.matches(i)
        } else {
            Vec::new()
        };
        let mut view = self.states[i].view(
            b.width as f32 / scale,
            b.height as f32 / scale,
            scale,
            &rows,
            !self.ready && !commands,
        );
        if let Some(v) = &mut view {
            v.catalog_revision = self.revision.unwrap_or(0);
            v.focused = self.states[i].open && input::focused(hwnd);
            v.hidden_view = self.hidden_view[i] && !commands;
            v.favorites = if commands {
                Vec::new()
            } else {
                v.rows
                    .iter()
                    .filter_map(|(index, _)| {
                        self.apps
                            .get(*index)
                            .filter(|a| {
                                self.preferences
                                    .favorites
                                    .contains(&super::search_preferences::identity(a))
                            })
                            .map(|_| *index)
                    })
                    .collect()
            };
            self.mode_motion[i].target(if v.hidden_view { 1. } else { 0. });
            active |= self.mode_motion[i].advance(dt);
            v.hidden_mix = Some(self.mode_motion[i].value);
            active |= self.row_motion[i].update(v, dt);
        } else {
            self.row_motion[i] = RowMotion::default();
            self.mode_motion[i] = awl_core::ui_motion::Ease::new(0., 0.16);
        }
        let target = view.as_ref().and_then(|v| {
            v.rows
                .iter()
                .find(|(index, _)| v.selected == Some(*index))
                .map(|(_, r)| *r)
        });
        let (highlight, moving) = self.highlights[i].update(target, scale, dt);
        active |= moving;
        if let Some(v) = &mut view {
            v.highlight = highlight;
        }
        let changed = self.views[i] != view;
        self.views[i] = view;
        if changed {
            renderer.invalidate_dock();
        }
        self.sync(i, renderer);
        (changed, active)
    }
    pub fn sync(&self, i: usize, renderer: &mut Renderer) {
        renderer.app_search = self.views[i].clone();
        renderer.app_search_names = self.names.clone();
        renderer.app_search_icons = self.icons.clone();
        renderer.app_search_descriptions = self.descriptions.clone();
    }
}
