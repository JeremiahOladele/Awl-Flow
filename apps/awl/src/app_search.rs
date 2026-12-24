//! App-search controller; catalog and keyboard hook have process lifetime.
use super::wallpaper_library::{self as library, Backend, Library};
use awl_core::app_search::Foreground;
use awl_core::{
    Rect,
    app_search::{self, Action, Command, Highlight, OpenOrigin, RowMotion, State, View},
    wallpaper_picker::{self as picker, Activate, AddSheet, AddTarget, Picker},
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
    /// Windows' taskbar pins, and for each app the keys of its own (AWL_158).
    taskbar_pins: Vec<awl_platform::taskbar_pins::Pin>,
    app_shortcuts: Vec<Vec<String>>,
    dock_pins_dirty: bool,
    revision: Option<u64>,
    pressed: Vec<Option<(u64, Action)>>,
    preferences: super::search_preferences::Preferences,
    preference_path: Option<std::path::PathBuf>,
    preference_error: bool,
    description_error: bool,
    highlights: Vec<Highlight>,
    row_motion: Vec<RowMotion>,
    high: Option<u16>,
    /// AWL_148: each monitor's caret, in whichever box has the keyboard.
    carets: Vec<awl_core::text_edit::Caret>,
    /// AWL_132: the drawer's Wi-Fi password field holds the keyboard on this
    /// overlay (hwnd). Its keys go to `drawer_keys`, never to search.
    pub drawer_typing: Option<usize>,
    pub drawer_keys: Vec<DrawerKey>,
    matches_cache: Vec<std::cell::RefCell<Option<(String, u64, Vec<usize>)>>>,
    /// Per monitor: was the last frame in command mode (resets row motion).
    command_mode: Vec<bool>,
    /// The last command run. Commands are stubs for now (APP_SEARCH_COMMANDS.md).
    pub(crate) ran: Option<Command>,
    /// Quit Awl was run; main closes the app (QUIT_COMMAND.md).
    quit: bool,
    /// Wallpaper picker (WALLPAPER_PICKER.md): saved list, per-monitor
    /// carousel, the press on an add-sheet target, and the apply backend.
    pub(crate) library: Library,
    pickers: Vec<Picker>,
    add_pressed: Vec<Option<Option<AddTarget>>>,
    /// Per monitor: the wallpaper entry applied last, and one whose apply
    /// failed (not retried until the row settles somewhere else).
    applied: Vec<Option<usize>>,
    failed: Vec<Option<usize>>,
    pub(crate) backend: Box<dyn Backend>,
    /// Config view (SEARCH_CONFIG.md): hide Awl from recordings, the saved
    /// choice, where it is saved, whether loading failed, the change main
    /// has not applied yet, and a press on the switch row per monitor.
    hide_recordings: bool,
    settings: super::settings::Settings,
    settings_path: Option<std::path::PathBuf>,
    settings_error: bool,
    recording_change: Option<bool>,
    /// Print Screen opens Awl Capture (AWL_CAPTURE_SCREENSHOTS.md).
    print_screen: bool,
    print_screen_change: Option<bool>,
    /// "Show recent apps" (AWL_110.md) and a flip not yet applied by main.
    recent_on: bool,
    /// AWL_160: the Christmas switch flipped, not yet applied by main.
    christmas_change: bool,
    /// AWL_138: an island switch flipped (main re-reads the settings).
    island_change: bool,
    recent_change: Option<bool>,
    /// AWL_120 D5: the place being typed on the Weather location row
    /// (None = not editing) and a saved change for main.
    weather_edit: Option<String>,
    weather_change: Option<String>,
    /// Print Screen was pressed (hook event) since main last asked.
    capture_request: bool,
    /// Appearance sliders (CONFIG_SLIDERS.md): current values, the change
    /// main has not applied yet, the highlighted row and a running drag.
    appearance: awl_core::appearance::Appearance,
    appearance_change: Option<awl_core::appearance::Appearance>,
    settings_focus: Vec<usize>,
    slider_drag: Vec<Option<usize>>,
    settings_pressed: Vec<Option<usize>>,
    /// Auto start (AWL_070.md H7): the store (the user's Run key in the app,
    /// memory in tests), the value's name and command, and the shown state.
    pub(crate) autostart: Box<dyn awl_platform::autostart::Store>,
    autostart_name: String,
    autostart_command: String,
    autostart_on: bool,
    /// Update Awl (AWL_100.md): the updater and the monitor that asked.
    pub(crate) updates: Box<dyn Updates>,
    update_monitor: Option<usize>,
    /// Calculator (AWL_070.md): the key under the pointer and the pressed key.
    calc_hover: Vec<Option<awl_core::calculator::Key>>,
    calc_pressed: Vec<Option<awl_core::calculator::Key>>,
    /// Compressor and Converter (AWL_130.md): per-monitor tool state and the
    /// shared currency rates.
    pub(crate) tools: Vec<super::tools::Tools>,
    pub(crate) rates: super::tools::RatesCache,
    /// Quick Browse (AWL_147.md): one look-up shared by all monitors.
    pub(crate) quick: super::browse::Quick,
    /// Quick Browse lines for the log (drained by main).
    quick_log: Vec<u8>,
    /// The monitor Quick Browse was last used on.
    browse_monitor: usize,
    /// AWL_149: the extension manager (main sets it).
    pub(crate) exts: Option<super::extensions::Manager>,
    /// Awl Capture is picking: Search stays shut (the screen is frozen).
    frozen: bool,
}
/// Backend for builds without the shell (tests): never touches the desktop.
struct Unavailable;
impl Backend for Unavailable {
    fn engine(&mut self, _: &std::path::Path, _: usize) -> Result<(), String> {
        Err("Wallpapers are unavailable".into())
    }
    fn local(&mut self, _: &std::path::Path, _: usize) -> Result<(), String> {
        Err("Wallpapers are unavailable".into())
    }
}

/// Whether a Windows taskbar pin is a pin of `app`; `path` is its target as
/// a plain path. The app ID decides when the pin has one; otherwise its
/// program, or its name (apps that start through an updater).
pub(crate) fn pins_app(
    pin: &awl_platform::taskbar_pins::Pin,
    app: &awl_platform::app_catalog::App,
    path: Option<&str>,
) -> bool {
    let same = |a: &str, b: &str| a.to_lowercase() == b.to_lowercase();
    if let Some(id) = pin.identity.as_deref().and_then(|i| i.strip_prefix("shell:AppsFolder\\"))
        && (app.aumid.as_deref().is_some_and(|a| same(a, id)) || same(&app.target, id))
    {
        return true;
    }
    let stem = std::path::Path::new(&pin.shortcut).file_stem().map(|s| s.to_string_lossy().into_owned());
    stem.is_some_and(|s| same(s.trim(), app.name.trim()))
        || pin
            .target
            .as_deref()
            .zip(path)
            .is_some_and(|(a, b)| awl_platform::dock::same_exe(a, b))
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
    fn dock_favorites_follow_saved_order_and_save_failure() {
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
        search.action(0, Action::Favorite(2), &[]);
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
    /// SEARCH_CONFIG.md gate 3. Search is built without the shell, so the
    /// settings file is not written and no capture setting is applied: the
    /// change is only reported.
    #[test]
    fn config_view_toggles_recording_once_per_input_and_leaves_cleanly() {
        let mut search = Search::new(1, false).unwrap();
        assert!(search.recording_default(true));
        assert_eq!(search.take_recording_change(), None);
        search.states[0].show();
        search.states[0].text(">conf");
        assert_eq!(search.matches(0), vec![5]);
        search.action(0, Action::Command(5), &[]);
        assert_eq!(search.ran, Some(Command::Config));
        assert!(search.states[0].open && search.states[0].settings);
        // Enter, Space and a click on the row each flip it once.
        let mut expected = true;
        for input in ["enter", "space", "click"] {
            match input {
                "enter" => search.settings_key(0, 0x0d),
                "space" => search.settings_key(0, 0x20),
                _ => {
                    search.settings_pointer(0, Kind::Down, true);
                    search.settings_pointer(0, Kind::Up, true);
                }
            }
            expected = !expected;
            assert_eq!(search.take_recording_change(), Some(expected), "{input}");
            assert_eq!(search.take_recording_change(), None, "{input} reports once");
        }
        // A press that leaves the row, or a cancel, does not flip it.
        search.settings_pointer(0, Kind::Down, true);
        search.settings_pointer(0, Kind::Up, false);
        search.settings_pointer(0, Kind::Down, true);
        search.settings_pointer(0, Kind::Cancel, true);
        search.settings_pointer(0, Kind::Up, true);
        assert_eq!(search.take_recording_change(), None);
        // Typing does nothing here.
        search.type_text(0, "abc");
        assert_eq!(search.states[0].query, ">conf");
        // Backspace returns to the command list, Esc closes.
        search.settings_key(0, 0x08);
        assert!(search.states[0].open && !search.states[0].settings);
        assert_eq!(search.matches(0), vec![5]);
        search.action(0, Action::Command(5), &[]);
        search.settings_key(0, 0x1b);
        assert!(!search.states[0].open);
        // A saved choice overrides the default.
        search.settings.hide_from_recordings = Some(false);
        assert!(!search.recording_default(true));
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
        assert_eq!(search.matches(0), vec![0, 1, 2, 3, 4, 5, 6, 7, 8]);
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
        // QUIT_COMMAND.md gate Q2: only Quit Awl requests a quit, once.
        assert!(!search.take_quit(), "other commands never quit");
        // GLASS_HOVER_AND_UPDATE.md G2: Update Awl never quits by itself.
        // AWL_149: Extensions without a manager says so.
        search.action(0, Action::Command(6), &[]);
        assert_eq!(search.ran, Some(Command::Extensions));
        assert!(!search.states[0].extensions);
        assert_eq!(search.states[0].error.as_deref(), Some("Extensions aren't available"));
        search.states[0].error = None;
        search.action(0, Action::Command(7), &[]);
        assert_eq!(search.ran, Some(Command::Update));
        // AWL_100.md U4: it checks for updates (no updater in this test).
        assert!(search.states[0].open);
        assert_eq!(
            search.states[0].error.as_deref(),
            Some("Already checking for updates…")
        );
        assert!(!search.take_quit());
        search.action(0, Action::Command(8), &[]);
        assert_eq!(search.ran, Some(Command::Quit));
        assert!(search.take_quit());
        assert!(!search.take_quit(), "reported once");
        // Quick Browse was a stub (QUICK_BROWSE_AND_SLIDER_ICONS.md gate
        // 2); AWL_147.md builds it: it opens browse mode with an empty box.
        search.action(0, Action::Command(4), &[]);
        assert_eq!(search.ran, Some(Command::QuickBrowse));
        assert!(search.states[0].open && !search.states[0].settings);
        assert!(search.states[0].browse && search.states[0].error.is_none());
        search.states[0].set_browse(false);
        search.states[0].query = ">".into();
        // Backspace past the prefix returns to the app list.
        for _ in 0..5 {
            search.states[0].backspace();
        }
        assert_eq!(search.states[0].query, "");
        assert_eq!(search.matches(0), vec![1, 0]);
        assert!(before == search.preferences);
    }
    type Calls = std::rc::Rc<std::cell::RefCell<Vec<(String, std::path::PathBuf, usize)>>>;
    struct Recorder(Calls);
    impl Backend for Recorder {
        fn engine(&mut self, p: &std::path::Path, m: usize) -> Result<(), String> {
            self.0.borrow_mut().push(("engine".into(), p.to_owned(), m));
            Ok(())
        }
        fn local(&mut self, p: &std::path::Path, m: usize) -> Result<(), String> {
            self.0.borrow_mut().push(("local".into(), p.to_owned(), m));
            Ok(())
        }
    }
    /// AWL_131.md A4: records which monitors were asked to prepare.
    struct Preparer(std::rc::Rc<std::cell::RefCell<Vec<usize>>>);
    impl Backend for Preparer {
        fn engine(&mut self, _: &std::path::Path, _: usize) -> Result<(), String> {
            Ok(())
        }
        fn local(&mut self, _: &std::path::Path, _: usize) -> Result<(), String> {
            Ok(())
        }
        fn prepare(&mut self, m: usize) {
            self.0.borrow_mut().push(m);
        }
    }
    #[test]
    fn a4_opening_the_picker_prepares_that_monitor_once() {
        let asked = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut search = Search::new(2, false).unwrap();
        search.backend = Box::new(Preparer(asked.clone()));
        search.states[1].show();
        search.states[1].text(">wall");
        search.action(1, Action::Command(3), &[]);
        assert!(search.states[1].picker);
        assert_eq!(*asked.borrow(), vec![1]);
        // Other commands ask nothing.
        search.states[0].show();
        search.states[0].text(">calc");
        let calc = search.matches(0)[0];
        search.action(0, Action::Command(calc), &[]);
        assert_eq!(*asked.borrow(), vec![1]);
    }
    /// Let the row come to rest, checking nothing applies while it moves.
    fn settle(search: &mut Search) -> bool {
        while search.pickers[0].advance(1. / 60.) {
            assert!(!search.auto_apply(0), "nothing applies while moving");
        }
        search.auto_apply(0)
    }
    #[test]
    fn wallpaper_command_opens_picker_adds_links_and_applies_through_backend() {
        use super::super::wallpaper_library::{self as lib, tests as fx};
        use std::{cell::RefCell, rc::Rc};
        let dir = fx::fixture("controller");
        let steam = fx::steam(&dir, 42);
        let store = dir.join("wallpapers.json");
        let calls = Rc::new(RefCell::new(Vec::new()));
        let mut search = Search::new(1, false).unwrap();
        search.library = Library::new(Some(store.clone()), vec![steam], false);
        search.backend = Box::new(Recorder(calls.clone()));
        search.states[0].show();
        search.states[0].text(">wall");
        assert_eq!(search.matches(0), vec![3]);
        search.action(0, Action::Command(3), &[]);
        assert!(search.states[0].picker && search.states[0].open);
        while search.states[0].wide.advance(1. / 60.) {}
        assert_eq!(search.states[0].wide.value, 1.);
        // Empty library: Enter on the "+" card opens the add sheet.
        search.picker_key(0, 0x0d, false, &[]);
        assert!(search.pickers[0].adding.is_some());
        search.picker_text(0, "not a link");
        search.picker_key(0, 0x0d, false, &[]);
        assert!(search.pickers[0].adding.as_ref().unwrap().error.is_some());
        assert_eq!(search.library.count(), 0);
        search.picker_key(0, 0x08, true, &[]);
        search.picker_text(
            0,
            "https://steamcommunity.com/sharedfiles/filedetails/?id=42",
        );
        search.picker_key(0, 0x0d, false, &[]);
        assert!(search.pickers[0].adding.is_none());
        assert_eq!(search.library.count(), 1);
        assert_eq!(search.pickers[0].selected, 0);
        assert_eq!(lib::load(&store).unwrap(), search.library.entries);
        // Arrows move between the wallpaper and "+"; Esc closes only the sheet.
        search.picker_key(0, 0x27, false, &[]);
        assert_eq!(search.pickers[0].selected, 1);
        search.picker_key(0, 0x0d, false, &[]);
        search.picker_text(0, "43");
        search.picker_key(0, 0x0d, false, &[]);
        assert_eq!(search.library.count(), 2);
        assert_eq!(search.pickers[0].selected, 1);
        // Not subscribed: an error, no backend call, search stays open.
        search.picker_key(0, 0x0d, false, &[]);
        assert_eq!(search.states[0].error.as_deref(), Some(lib::NOT_SUBSCRIBED));
        assert!(calls.borrow().is_empty() && search.states[0].open);
        // Subscribed: one engine call with its project; search stays open.
        search.picker_key(0, 0x25, false, &[]);
        search.picker_key(0, 0x0d, false, &[]);
        assert_eq!(calls.borrow().len(), 1);
        assert!(calls.borrow()[0].1.ends_with("42/project.json"));
        assert!(search.states[0].open && search.states[0].error.is_none());
        // Settling there afterwards does not apply it again.
        assert!(!settle(&mut search));
        assert_eq!(calls.borrow().len(), 1);
        // Backspace returns to the command list; Esc closes search.
        search.states[0].query.clear();
        search.states[0].text(">wall");
        search.action(0, Action::Command(3), &[]);
        search.picker_key(0, 0x08, false, &[]);
        assert!(!search.states[0].picker);
        while search.states[0].wide.advance(1. / 60.) {}
        assert_eq!(search.states[0].wide.value, 0.);
        assert_eq!(search.matches(0), vec![3]);
        search.action(0, Action::Command(3), &[]);
        search.picker_key(0, 0x1b, false, &[]);
        assert!(!search.states[0].open);
    }
    #[test]
    fn wallpapers_switch_when_the_row_settles_and_names_can_be_edited() {
        use super::super::wallpaper_library::{self as lib, Source, tests as fx};
        use std::{cell::RefCell, rc::Rc};
        let dir = fx::fixture("auto-apply");
        let steam = fx::steam(&dir, 42);
        fx::steam(&dir, 44);
        let image = dir.join("generated.png");
        std::fs::write(&image, b"generated").unwrap();
        let store = dir.join("wallpapers.json");
        lib::save_list(
            &store,
            &lib::List {
                entries: vec![
                    Source::Workshop(42),
                    Source::Workshop(44),
                    Source::Local(image.clone()),
                    Source::Workshop(43),
                ],
                names: vec![None; 4],
                current: Some(1),
            },
        )
        .unwrap();
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let mut search = Search::new(1, false).unwrap();
        search.library = Library::new(Some(store.clone()), vec![steam], false);
        search.backend = Box::new(Recorder(calls.clone()));
        search.states[0].show();
        search.states[0].text(">wall");
        search.action(0, Action::Command(3), &[]);
        // Opening selects the wallpaper applied last, without a call.
        assert_eq!(search.pickers[0].selected, 1);
        assert!(!settle(&mut search));
        assert!(calls.borrow().is_empty());
        // One arrow, then rest: exactly one call, for the new wallpaper.
        search.picker_key(0, 0x27, false, &[]);
        assert!(calls.borrow().is_empty(), "nothing before it settles");
        assert!(settle(&mut search));
        assert_eq!(*calls.borrow(), vec![("local".into(), image.clone(), 0)]);
        assert!(search.states[0].open);
        assert_eq!(lib::load_list(&store).unwrap().current, Some(2));
        // Three quick arrows, then rest: one call, for the final one.
        for key in [0x25, 0x25, 0x25] {
            search.picker_key(0, key, false, &[]);
            search.pickers[0].advance(0.03);
            assert!(!search.auto_apply(0));
        }
        assert!(settle(&mut search));
        assert_eq!(calls.borrow().len(), 2);
        assert!(calls.borrow()[1].1.ends_with("42/project.json"));
        // Landing on "+" makes no call.
        search.picker_key(0, 0x23, false, &[]);
        assert!(!settle(&mut search));
        assert_eq!(calls.borrow().len(), 2);
        // Not subscribed: an error and no call, and no retry while it stays.
        search.picker_key(0, 0x25, false, &[]);
        assert!(settle(&mut search));
        assert_eq!(search.states[0].error.as_deref(), Some(lib::NOT_SUBSCRIBED));
        assert!(!search.auto_apply(0) && !settle(&mut search));
        assert_eq!(calls.borrow().len(), 2);
        // Rename the local wallpaper: F2, type, Enter.
        search.picker_key(0, 0x25, false, &[]);
        assert!(settle(&mut search));
        assert_eq!(calls.borrow().len(), 3);
        assert!(search.states[0].error.is_none());
        search.picker_key(0, 0x71, false, &[]);
        assert_eq!(search.pickers[0].renaming.as_deref(), Some("generated"));
        search.picker_key(0, 0x08, true, &[]);
        search.picker_text(0, "Beach");
        // Arrows while typing do not move the row.
        search.picker_key(0, 0x27, false, &[]);
        assert_eq!(search.pickers[0].selected, 2);
        search.picker_key(0, 0x0d, false, &[]);
        assert!(search.pickers[0].renaming.is_none());
        assert_eq!(search.library.titles[2], "Beach");
        assert_eq!(
            lib::load_list(&store).unwrap().names[2].as_deref(),
            Some("Beach")
        );
        // Esc cancels an edit.
        search.picker_key(0, 0x71, false, &[]);
        search.picker_text(0, " more");
        search.picker_key(0, 0x1b, false, &[]);
        assert!(search.pickers[0].renaming.is_none() && search.states[0].open);
        assert_eq!(search.library.titles[2], "Beach");
        assert_eq!(calls.borrow().len(), 3, "renaming never applies");
        // Reopening starts on the wallpaper applied last.
        search.states[0].set_picker(false);
        search.action(0, Action::Command(3), &[]);
        assert_eq!(search.pickers[0].selected, 2);
        assert!(!settle(&mut search));
        assert_eq!(calls.borrow().len(), 3);
    }
    /// WALLPAPER_DELETE.md gate W3.
    #[test]
    fn delete_removes_the_middle_wallpaper_and_applies_its_neighbour() {
        use super::super::wallpaper_library::{self as lib, Source, tests as fx};
        use std::{cell::RefCell, rc::Rc};
        let dir = fx::fixture("delete");
        let steam = fx::steam(&dir, 42);
        fx::steam(&dir, 44);
        let image = dir.join("generated.png");
        std::fs::write(&image, b"generated").unwrap();
        let store = dir.join("wallpapers.json");
        lib::save_list(
            &store,
            &lib::List {
                entries: vec![
                    Source::Workshop(42),
                    Source::Workshop(44),
                    Source::Local(image.clone()),
                ],
                names: vec![None; 3],
                current: Some(1),
            },
        )
        .unwrap();
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let mut search = Search::new(1, false).unwrap();
        search.library = Library::new(Some(store.clone()), vec![steam], false);
        search.backend = Box::new(Recorder(calls.clone()));
        search.states[0].show();
        search.states[0].text(">wall");
        search.action(0, Action::Command(3), &[]);
        assert_eq!(search.pickers[0].selected, 1);
        assert!(!settle(&mut search));
        // Pretend 44 was applied by the picker, as when the row settled on it.
        search.applied[0] = Some(1);
        // Delete while renaming edits the name; nothing is removed.
        search.picker_key(0, 0x71, false, &[]);
        search.picker_key(0, 0x2e, false, &[]);
        assert_eq!(search.library.count(), 3);
        search.picker_key(0, 0x1b, false, &[]);
        assert!(search.pickers[0].renaming.is_none() && search.states[0].open);
        // Delete: 44 goes, the image on its right is selected and applied once.
        search.picker_key(0, 0x2e, false, &[]);
        assert_eq!(search.library.count(), 2);
        assert_eq!(
            lib::load_list(&store).unwrap().entries,
            vec![Source::Workshop(42), Source::Local(image.clone())]
        );
        assert_eq!(search.pickers[0].selected, 1);
        assert!(settle(&mut search));
        assert_eq!(*calls.borrow(), vec![("local".into(), image.clone(), 0)]);
        assert!(!settle(&mut search), "applied once");
        assert!(image.exists(), "the file stays on disk");
        // Delete the last one: the left neighbour (42) is selected and applied.
        search.picker_key(0, 0x2e, false, &[]);
        assert_eq!(search.library.count(), 1);
        assert_eq!(search.pickers[0].selected, 0);
        assert!(settle(&mut search));
        assert_eq!(calls.borrow().len(), 2);
        assert!(calls.borrow()[1].1.ends_with("42/project.json"));
        // Delete the only one: the "+" card, no call.
        search.picker_key(0, 0x2e, false, &[]);
        assert_eq!(search.library.count(), 0);
        assert!(!settle(&mut search));
        assert_eq!(calls.borrow().len(), 2);
        assert!(search.states[0].open && search.states[0].error.is_none());
    }
    /// AWL_133.md gate S3: the name filter, under a recording fake.
    #[test]
    fn s3_name_filter_keeps_or_applies_once_and_maps_entries() {
        use super::super::wallpaper_library::{self as lib, Source, tests as fx};
        use std::{cell::RefCell, rc::Rc};
        let dir = fx::fixture("filter");
        let files: Vec<_> = ["beach", "waveA", "waveB", "forest"]
            .iter()
            .map(|n| {
                let p = dir.join(format!("{n}.png"));
                std::fs::write(&p, b"generated").unwrap();
                p
            })
            .collect();
        let store = dir.join("wallpapers.json");
        lib::save_list(
            &store,
            &lib::List {
                entries: files.iter().cloned().map(Source::Local).collect(),
                names: vec![None; 4],
                current: Some(1),
            },
        )
        .unwrap();
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let mut search = Search::new(1, false).unwrap();
        search.library = Library::new(Some(store.clone()), Vec::new(), false);
        search.backend = Box::new(Recorder(calls.clone()));
        search.states[0].show();
        search.states[0].text(">wall");
        search.action(0, Action::Command(3), &[]);
        assert!(search.pickers[0].filter.is_empty(), "starts empty");
        assert_eq!(search.pickers[0].selected, 1);
        assert!(!settle(&mut search));
        // Case-insensitive: the applied waveA still shows, nothing applies.
        search.picker_text(0, "WAVE");
        assert_eq!(search.shown(0), vec![1, 2]);
        assert_eq!(search.cards(0), 3);
        assert_eq!(search.pickers[0].selected, 0);
        assert!(!settle(&mut search));
        assert!(calls.borrow().is_empty());
        // Two terms: only waveB shows; it is applied exactly once.
        search.picker_text(0, " b");
        assert_eq!(search.shown(0), vec![2]);
        assert!(settle(&mut search));
        assert_eq!(*calls.borrow(), vec![("local".into(), files[2].clone(), 0)]);
        assert!(!settle(&mut search));
        // Ctrl+Backspace clears: all show, the row stays on waveB.
        search.picker_key(0, 0x08, true, &[]);
        assert!(search.pickers[0].filter.is_empty() && search.states[0].picker);
        assert_eq!(search.pickers[0].selected, 2);
        assert!(!settle(&mut search));
        // Delete under a filter removes the right library entry.
        search.picker_text(0, "wave");
        assert_eq!(search.pickers[0].selected, 1);
        search.picker_key(0, 0x2e, false, &[]);
        assert_eq!(
            lib::load_list(&store).unwrap().entries,
            vec![
                Source::Local(files[0].clone()),
                Source::Local(files[1].clone()),
                Source::Local(files[3].clone())
            ]
        );
        assert_eq!(search.shown(0), vec![1]);
        assert_eq!(search.pickers[0].selected, 0);
        assert!(settle(&mut search));
        assert_eq!(calls.borrow().len(), 2);
        assert_eq!(calls.borrow()[1].1, files[1]);
        // Rename under a filter: the right entry; no match any more clears
        // the filter and the row stays on it, with no apply.
        search.picker_key(0, 0x71, false, &[]);
        assert_eq!(search.pickers[0].renaming.as_deref(), Some("waveA"));
        search.picker_key(0, 0x08, true, &[]);
        search.picker_text(0, "Surf");
        search.picker_key(0, 0x0d, false, &[]);
        assert_eq!(search.library.titles[1], "Surf");
        assert!(search.pickers[0].filter.is_empty());
        assert_eq!(search.pickers[0].selected, 1);
        assert!(!settle(&mut search));
        assert_eq!(calls.borrow().len(), 2);
        // No match: only "+", nothing applies.
        search.picker_text(0, "zzz");
        assert!(search.shown(0).is_empty());
        assert_eq!(search.cards(0), 1);
        assert!(!settle(&mut search));
        // X clears the filter, then goes back to the command list.
        search.clear_filter(0);
        assert!(search.pickers[0].filter.is_empty() && search.states[0].picker);
        assert_eq!(search.pickers[0].selected, 1);
        search.clear_filter(0);
        assert!(!search.states[0].picker);
        // Backspace edits the filter; on an empty filter it goes back.
        search.action(0, Action::Command(3), &[]);
        search.picker_text(0, "ab");
        search.picker_key(0, 0x08, false, &[]);
        assert_eq!(search.pickers[0].filter, "a");
        search.picker_key(0, 0x08, false, &[]);
        assert!(search.pickers[0].filter.is_empty() && search.states[0].picker);
        search.picker_key(0, 0x08, false, &[]);
        assert!(!search.states[0].picker);
        // Adding a wallpaper clears the filter so it shows.
        search.action(0, Action::Command(3), &[]);
        search.picker_text(0, "zzz");
        search.added(0, Ok(2));
        assert!(search.pickers[0].filter.is_empty());
        assert_eq!(search.pickers[0].selected, 2);
        assert_eq!(calls.borrow().len(), 2, "only the two applies above");
    }
    #[test]
    fn picker_stays_open_when_its_own_switch_moves_focus_to_the_desktop_or_engine() {
        let mut search = Search::new(1, false).unwrap();
        search.states[0].show();
        search.states[0].text(">wall");
        search.action(0, Action::Command(3), &[]);
        for foreground in [Foreground::Desktop, Foreground::Engine] {
            search.focus_lost(0, foreground, &[]);
            assert!(
                search.states[0].open && search.states[0].picker,
                "{foreground:?} keeps the picker open"
            );
        }
        search.focus_lost(0, Foreground::Other, &[]);
        assert!(!search.states[0].open, "another app closes it");
        // Without the picker, every focus loss closes search as before.
        for foreground in [Foreground::Desktop, Foreground::Engine, Foreground::Other] {
            search.states[0].show();
            search.focus_lost(0, foreground, &[]);
            assert!(!search.states[0].open, "{foreground:?} closes search");
        }
    }
    /// P1 (AWL_158): the pin button pins and unpins, for apps pinned in Awl
    /// and for Windows taskbar pins; saved; a failed save changes nothing.
    #[test]
    fn pin_button_pins_unpins_and_survives_failed_save() {
        let mut search = Search::new(1, false).unwrap();
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/search-pins-fixture/preferences.json");
        let _ = std::fs::remove_file(&path);
        search.preferences = Default::default();
        search.preference_path = Some(path.clone());
        search.apps = [
            ("Alpha", r"C:\Apps\alpha.exe"),
            ("Beta", r"C:\Apps\beta.exe"),
            ("Gamma", "Generated.Gamma!App"),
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
        let pin = |file: &str, identity: Option<&str>, target: Option<&str>| awl_platform::taskbar_pins::Pin {
            shortcut: format!(r"C:\Pins\{file}.lnk"),
            identity: identity.map(Into::into),
            target: target.map(Into::into),
        };
        // Beta by its program (with arguments, so no identity), Gamma by ID.
        search.set_taskbar_pins(vec![
            pin("Work profile", None, Some(r"c:\apps\BETA.exe")),
            pin("Other name", Some("shell:AppsFolder\\generated.gamma!app"), None),
        ]);
        search.states[0].show();
        assert_eq!([0, 1, 2].map(|i| search.pinned(i)), [false, true, true]);
        let (apps, unpinned) = search.take_dock_pins().unwrap();
        assert!(apps.is_empty() && unpinned.is_empty());
        for index in [0, 1, 2] {
            search.action(0, Action::Pin(index), &[]);
        }
        assert_eq!([0, 1, 2].map(|i| search.pinned(i)), [true, false, false]);
        let (apps, unpinned) = search.take_dock_pins().unwrap();
        assert_eq!(apps.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["Alpha"]);
        assert_eq!(unpinned.iter().map(String::as_str).collect::<Vec<_>>(), ["other name.lnk", "work profile.lnk"]);
        assert!(search.take_dock_pins().is_none());
        // Every app stays listed and can be opened; pins don't reorder them.
        assert_eq!(search.matches(0), vec![0, 1, 2]);
        let saved = super::super::search_preferences::Preferences::load(&path).unwrap();
        assert!(saved == search.preferences);
        search.action(0, Action::Pin(1), &[]);
        assert!(search.pinned(1) && search.take_dock_pins().unwrap().1.len() == 1);
        let before = search.preferences.clone();
        search.preference_path = Some(path.join("not-a-directory.json"));
        search.action(0, Action::Pin(0), &[]);
        assert!(before == search.preferences && search.pinned(0));
        assert!(search.take_dock_pins().is_none());
        assert!(search.states[0].error.is_some());
    }
}

/// The updater behind Update Awl (AWL_100.md): `start` begins one check
/// (false if one is running); `take` drains the statuses reported since.
pub trait Updates {
    fn start(&mut self) -> bool;
    fn take(&mut self) -> Vec<crate::updater::Status>;
}
/// No updater (tests, and before `main` installs the real one).
pub struct NoUpdates;
impl Updates for NoUpdates {
    fn start(&mut self) -> bool {
        false
    }
    fn take(&mut self) -> Vec<crate::updater::Status> {
        Vec::new()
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
        let settings_path = enabled.then(super::settings::Settings::path).flatten();
        let settings = settings_path
            .as_ref()
            .map(|p| super::settings::Settings::load(p))
            .unwrap_or_else(|| Ok(Default::default()));
        Ok(Self {
            hide_recordings: false,
            settings_error: settings.is_err(),
            settings: settings.unwrap_or_default(),
            settings_path,
            recording_change: None,
            print_screen: true,
            print_screen_change: None,
            recent_on: false,
            christmas_change: false,
            island_change: false,
            recent_change: None,
            weather_edit: None,
            weather_change: None,
            capture_request: false,
            appearance: awl_core::appearance::Appearance::defaults(1.),
            appearance_change: None,
            settings_focus: vec![0; count],
            slider_drag: vec![None; count],
            settings_pressed: vec![None; count],
            autostart: Box::new(awl_platform::autostart::Memory::default()),
            autostart_name: awl_core::product::DATA_DIR.into(),
            autostart_command: String::new(),
            autostart_on: false,
            updates: Box::new(NoUpdates),
            update_monitor: None,
            calc_hover: vec![None; count],
            calc_pressed: vec![None; count],
            tools: (0..count).map(|_| super::tools::Tools::new(0)).collect(),
            rates: Default::default(),
            quick: Default::default(),
            quick_log: Vec::new(),
            browse_monitor: 0,
            exts: None,
            frozen: false,
            edge_dwell: Default::default(),
            edge_clock: std::time::Instant::now(),
            edge_timer: None,
            edge_suppressed_epoch: None,
            descriptions: Arc::new(Vec::new()),
            row_motion: (0..count).map(|_| RowMotion::default()).collect(),
            preferences: loaded.unwrap_or_default(),
            preference_path,
            preference_error,
            description_error: false,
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
            taskbar_pins: Vec::new(),
            app_shortcuts: Vec::new(),
            dock_pins_dirty: true,
            revision: None,
            pressed: vec![None; count],
            high: None,
            carets: vec![Default::default(); count],
            drawer_typing: None,
            drawer_keys: Vec::new(),
            matches_cache: (0..count).map(|_| std::cell::RefCell::new(None)).collect(),
            command_mode: vec![false; count],
            ran: None,
            quit: false,
            library: Library::new(
                enabled.then(library::store_path).flatten(),
                if enabled {
                    super::wallpaper_theme::steam_libraries()
                } else {
                    Vec::new()
                },
                enabled,
            ),
            pickers: (0..count).map(|_| Picker::default()).collect(),
            add_pressed: vec![None; count],
            applied: vec![None; count],
            failed: vec![None; count],
            backend: if enabled {
                Box::new(library::Desktop::default())
            } else {
                Box::new(Unavailable)
            },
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
                self.preferences.favorites.contains(&key)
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
    /// Windows' taskbar pins changed.
    pub fn set_taskbar_pins(&mut self, pins: Vec<awl_platform::taskbar_pins::Pin>) {
        self.taskbar_pins = pins;
        self.match_pins();
    }
    /// Which taskbar pins belong to which app.
    fn match_pins(&mut self) {
        self.app_shortcuts = self
            .apps
            .iter()
            .map(|app| {
                let target = awl_platform::tray::resolve_path(&app.target);
                self.taskbar_pins
                    .iter()
                    .filter(|pin| pins_app(pin, app, target.as_deref()))
                    .map(|pin| super::search_preferences::shortcut_key(&pin.shortcut))
                    .collect()
            })
            .collect();
        self.dock_pins_dirty = true;
    }
    fn shortcuts(&self, index: usize) -> &[String] {
        self.app_shortcuts.get(index).map_or(&[], Vec::as_slice)
    }
    fn pinned(&self, index: usize) -> bool {
        self.apps.get(index).is_some_and(|a| {
            self.preferences
                .is_pinned(&super::search_preferences::identity(a), self.shortcuts(index))
        })
    }
    /// The apps pinned in Awl (those also on the taskbar show as that pin)
    /// and the taskbar pins unpinned in Awl, when they changed.
    pub fn take_dock_pins(
        &mut self,
    ) -> Option<(Vec<awl_platform::app_catalog::App>, std::collections::BTreeSet<String>)> {
        if !std::mem::take(&mut self.dock_pins_dirty) {
            return None;
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut rows: Vec<_> = self
            .apps
            .iter()
            .enumerate()
            .filter_map(|(i, app)| {
                let key = super::search_preferences::identity(app);
                let order = self.preferences.pinned.iter().position(|k| *k == key)?;
                let shown = self.shortcuts(i).iter().any(|s| !self.preferences.unpinned.contains(s));
                (!shown && seen.insert(key)).then(|| (order, app.clone()))
            })
            .collect();
        rows.sort_by_key(|(order, _)| *order);
        rows.truncate(DOCK_FAVORITE_LIMIT);
        Some((rows.into_iter().map(|(_, app)| app).collect(), self.preferences.unpinned.clone()))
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
        if self.frozen {
            return false;
        }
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
                        && !tracker.fullscreen(o.monitor.bounds)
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
            .map(|v| {
                ((b.height as f32 - v.bounds[1]) / max)
                    .clamp(0., 1. + awl_core::OVERSHOOT_ROOM as f32)
            })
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
        // AWL_130.md: closing search cancels a running tool job.
        for t in &mut self.tools {
            t.cancel();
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
                self.launch(i, index, overlays);
            }
            Action::Command(index) => {
                if let Some(command) = app_search::COMMANDS.get(index) {
                    self.run_command(i, *command);
                }
            }
            Action::Favorite(index) | Action::Pin(index) => {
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
                    let shortcuts = self.shortcuts(index).to_vec();
                    self.preferences.toggle_pin(key, &shortcuts);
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
                    self.dock_favorites_dirty |= matches!(action, Action::Favorite(_));
                    self.dock_pins_dirty |= matches!(action, Action::Pin(_));
                    self.row_motion[i].click(index);
                }
                self.invalidate_matches();
                self.states[i].selected = self.states[i]
                    .selected
                    .min(self.matches(i).len().saturating_sub(1));
            }
        }
    }
    /// The effective "hide from recordings" choice: the saved one, else
    /// `default` (from the frost source). Main applies it at startup.
    pub fn recording_default(&mut self, default: bool) -> bool {
        self.hide_recordings = self.settings.hide_from_recordings.unwrap_or(default);
        self.hide_recordings
    }
    /// The effective appearance: saved values over the defaults (`config_frost`
    /// is the config file's border tint). Main applies it at startup.
    #[cfg(test)]
    pub fn appearance_default(&mut self, config_frost: f32) -> awl_core::appearance::Appearance {
        self.appearance_default_with(config_frost, awl_core::appearance::OUTSET_DEFAULT)
    }
    /// As `appearance_default`, with the config file's border thickness as
    /// the outset default (AWL_120 D4).
    pub fn appearance_default_with(
        &mut self,
        config_frost: f32,
        config_outset: f32,
    ) -> awl_core::appearance::Appearance {
        let mut a = awl_core::appearance::Appearance::defaults_with(config_frost, config_outset);
        for slider in awl_core::appearance::SLIDERS {
            if let Some(v) = self.settings.slider(slider) {
                a.set(slider, v);
            }
        }
        self.appearance = a;
        a
    }
    /// The saved weather place (AWL_120 D5); None = not set.
    pub fn weather_place(&self) -> Option<String> {
        self.settings.weather_location.clone()
    }
    /// A new place saved in Config, once ("" = cleared).
    pub fn take_weather_change(&mut self) -> Option<String> {
        self.weather_change.take()
    }
    /// Enter on the Weather location row: save the typed place (empty clears).
    fn save_weather_place(&mut self, i: usize) {
        let Some(edit) = self.weather_edit.take() else {
            // Not editing yet: Enter starts editing.
            self.weather_edit = Some(String::new());
            return;
        };
        let place = edit.trim().to_string();
        self.settings.weather_location = (!place.is_empty()).then(|| place.clone());
        self.weather_change = Some(place);
        self.save_settings(i);
    }
    /// An appearance change not yet applied by main (once per release or key).
    pub fn take_appearance_change(&mut self) -> Option<awl_core::appearance::Appearance> {
        self.appearance_change.take()
    }
    fn save_settings(&mut self, i: usize) {
        self.states[i].error = match self.settings_path.as_ref().map(|p| self.settings.save(p)) {
            Some(Err(_)) => Some("Couldn't save settings".into()),
            _ => {
                self.settings_error = false;
                None
            }
        };
    }
    /// Set slider `n`; `commit` saves it and reports the change to main.
    fn set_slider(&mut self, i: usize, n: usize, value: f32, commit: bool) {
        let slider = awl_core::appearance::SLIDERS[n];
        self.appearance.set(slider, value);
        if commit {
            self.settings
                .set_slider(slider, self.appearance.get(slider));
            self.appearance_change = Some(self.appearance);
            self.save_settings(i);
        }
    }
    /// A pointer event in the Config view (pixels), given its layout.
    fn settings_event(
        &mut self,
        i: usize,
        kind: Kind,
        x: f32,
        y: f32,
        view: &app_search::SettingsView,
    ) {
        let fraction = |t: [f32; 4]| ((x - t[0]) / (t[2] - t[0]).max(1.)).clamp(0., 1.);
        let slider_at = view
            .sliders
            .iter()
            .position(|r| app_search::contains(r.row, x, y));
        let on_switch = app_search::contains(view.row, x, y);
        let on_capture = app_search::contains(view.capture_row, x, y);
        let on_autostart = app_search::contains(view.autostart_row, x, y);
        let on_recent = app_search::contains(view.recent_row, x, y);
        let on_island = app_search::contains(view.island_row, x, y);
        let on_island_top = app_search::contains(view.island_top_row, x, y);
        if kind == Kind::Down && app_search::contains(view.weather_row, x, y) {
            self.settings_focus[i] = app_search::WEATHER_ROW;
            self.weather_edit.get_or_insert_with(String::new);
            return;
        }
        let first = app_search::FIRST_SLIDER_ROW;
        let switch_at = if on_switch {
            Some(0)
        } else if on_capture {
            Some(1)
        } else if on_autostart {
            Some(app_search::AUTOSTART_ROW)
        } else if on_recent {
            Some(app_search::RECENT_ROW)
        } else if on_island {
            Some(app_search::ISLAND_ROW)
        } else if on_island_top {
            Some(app_search::ISLAND_TOP_ROW)
        } else if app_search::contains(view.christmas_row, x, y) {
            Some(app_search::CHRISTMAS_ROW)
        } else {
            None
        };
        match kind {
            Kind::Down => {
                if let Some(row) = switch_at {
                    self.settings_focus[i] = row;
                } else if let Some(n) = slider_at {
                    self.settings_focus[i] = n + first;
                    let t = view.sliders[n].track;
                    if x >= t[0] - 10. && x <= t[2] + 10. {
                        let slider = view.sliders[n].slider;
                        self.slider_drag[i] = Some(n);
                        self.set_slider(i, n, slider.from_fraction(fraction(t)), false);
                    }
                }
                self.switch_event(i, kind, switch_at);
            }
            Kind::Up | Kind::Cancel => {
                if let Some(n) = self.slider_drag[i].take() {
                    let t = view.sliders[n].track;
                    let slider = view.sliders[n].slider;
                    let value = if kind == Kind::Up {
                        slider.from_fraction(fraction(t))
                    } else {
                        self.appearance.get(slider)
                    };
                    self.set_slider(i, n, value, true);
                    self.settings_pressed[i] = None;
                } else {
                    self.switch_event(i, kind, switch_at);
                }
            }
            _ => {
                if let Some(n) = self.slider_drag[i] {
                    let t = view.sliders[n].track;
                    let slider = view.sliders[n].slider;
                    self.set_slider(i, n, slider.from_fraction(fraction(t)), false);
                } else if let Some(row) = switch_at {
                    self.settings_focus[i] = row;
                } else if let Some(n) = slider_at {
                    self.settings_focus[i] = n + first;
                }
            }
        }
    }
    /// A flip of "hide from recordings" not yet applied by main.
    pub fn take_recording_change(&mut self) -> Option<bool> {
        self.recording_change.take()
    }
    fn toggle_recordings(&mut self, i: usize) {
        self.hide_recordings = !self.hide_recordings;
        self.settings.hide_from_recordings = Some(self.hide_recordings);
        self.recording_change = Some(self.hide_recordings);
        self.states[i].error = match self.settings_path.as_ref().map(|p| self.settings.save(p)) {
            Some(Err(_)) => Some("Couldn't save settings".into()),
            _ => {
                self.settings_error = false;
                None
            }
        };
    }
    /// Print Screen opens Awl Capture: the saved choice, on when unset.
    pub fn print_screen_default(&mut self) -> bool {
        self.print_screen = self.settings.print_screen_capture.unwrap_or(true);
        self.print_screen
    }
    /// The Recent category (AWL_110.md): the saved choice, off when unset.
    pub fn recent_default(&mut self) -> bool {
        self.recent_on = self.settings.recent_apps.unwrap_or(false);
        self.recent_on
    }
    /// A flip of the Recent switch not yet applied by main.
    pub fn take_recent_change(&mut self) -> Option<bool> {
        self.recent_change.take()
    }
    /// AWL_138: the island's switches (always on, over fullscreen apps).
    fn toggle_island(&mut self, i: usize, top: bool) {
        let slot = if top {
            &mut self.settings.island_above_fullscreen
        } else {
            &mut self.settings.island_always_on
        };
        *slot = Some(!slot.unwrap_or(false));
        self.island_change = true;
        self.save_settings(i);
    }
    /// Whether an island switch flipped since the last call.
    pub fn take_island_change(&mut self) -> bool {
        std::mem::take(&mut self.island_change)
    }
    /// The saved settings (read-only).
    pub fn saved(&self) -> &super::settings::Settings {
        &self.settings
    }
    /// Change settings the app owns outside Config (desktop lyrics, the
    /// island's place) and save them. Returns whether the save worked.
    pub fn change_settings(&mut self, f: impl FnOnce(&mut super::settings::Settings)) -> bool {
        f(&mut self.settings);
        match self.settings_path.as_ref() {
            Some(p) => self.settings.save(p).is_ok(),
            None => true,
        }
    }
    /// AWL_160: the Christmas lights, on when unset.
    pub fn christmas_on(&self) -> bool {
        self.settings.christmas_lights.unwrap_or(true)
    }
    fn toggle_christmas(&mut self, i: usize) {
        self.settings.christmas_lights = Some(!self.christmas_on());
        self.christmas_change = true;
        self.save_settings(i);
    }
    /// Whether the Christmas switch flipped since the last call.
    pub fn take_christmas_change(&mut self) -> bool {
        std::mem::take(&mut self.christmas_change)
    }
    fn toggle_recent(&mut self, i: usize) {
        self.recent_on = !self.recent_on;
        self.settings.recent_apps = Some(self.recent_on);
        self.recent_change = Some(self.recent_on);
        self.save_settings(i);
    }
    /// A flip of the Print Screen switch not yet applied by main.
    pub fn take_print_screen_change(&mut self) -> Option<bool> {
        self.print_screen_change.take()
    }
    /// Whether Print Screen asked for Awl Capture since the last call.
    pub fn take_capture_request(&mut self) -> bool {
        std::mem::take(&mut self.capture_request)
    }
    /// Awl Capture's saved recording quality and microphone (step 2).
    pub fn capture_prefs(&self) -> (Option<u32>, bool) {
        (
            self.settings.capture_quality,
            self.settings.capture_microphone.unwrap_or(true),
        )
    }
    /// Save Awl Capture's recording quality and microphone.
    pub fn set_capture_prefs(&mut self, quality: u32, microphone: bool) {
        self.settings.capture_quality = Some(quality);
        self.settings.capture_microphone = Some(microphone);
        self.save_settings(0);
    }
    fn toggle_print_screen(&mut self, i: usize) {
        self.print_screen = !self.print_screen;
        self.settings.print_screen_capture = Some(self.print_screen);
        self.print_screen_change = Some(self.print_screen);
        self.save_settings(i);
    }
    /// A press or release on the recording switch row (`on_row`); kept for
    /// the 0.3.0 controller tests.
    #[cfg(test)]
    fn settings_pointer(&mut self, i: usize, kind: Kind, on_row: bool) {
        self.settings_switch(i, kind, on_row, false);
    }
    /// A press or release in the Config view on a switch row: `on_row` the
    /// recording switch, `on_capture` the Print Screen switch.
    #[cfg(test)]
    fn settings_switch(&mut self, i: usize, kind: Kind, on_row: bool, on_capture: bool) {
        let at = if on_row {
            Some(0)
        } else if on_capture {
            Some(1)
        } else {
            None
        };
        self.switch_event(i, kind, at);
    }
    /// A press or release on switch row `at` (0 recording, 1 Print Screen,
    /// 2 auto start); a flip needs both on the same row.
    fn switch_event(&mut self, i: usize, kind: Kind, at: Option<usize>) {
        match kind {
            Kind::Down => self.settings_pressed[i] = at,
            Kind::Up => {
                if let Some(row) =
                    std::mem::take(&mut self.settings_pressed[i]).filter(|r| Some(*r) == at)
                {
                    match row {
                        0 => self.toggle_recordings(i),
                        1 => self.toggle_print_screen(i),
                        app_search::AUTOSTART_ROW => self.toggle_autostart(i),
                        app_search::CHRISTMAS_ROW => self.toggle_christmas(i),
                        _ => self.toggle_recent(i),
                    }
                }
            }
            Kind::Cancel => self.settings_pressed[i] = None,
            _ => {}
        }
    }
    /// Use the user's Run key for auto start (the app; tests keep memory).
    pub fn set_autostart(
        &mut self,
        store: Box<dyn awl_platform::autostart::Store>,
        name: String,
        command: String,
    ) {
        self.autostart = store;
        self.autostart_name = name;
        self.autostart_command = command;
        self.refresh_autostart();
    }
    /// Read the real state (Config shows what Windows will do).
    fn refresh_autostart(&mut self) {
        self.autostart_on = matches!(self.autostart.get(&self.autostart_name), Ok(Some(_)));
    }
    fn toggle_autostart(&mut self, i: usize) {
        let on = !self.autostart_on;
        // AWL_FLOW_RENAME.md: the value from before 0.8.0 never starts the
        // old build next to this one.
        let _ = self.autostart.remove(awl_core::product::LEGACY_DIR);
        let result = if on {
            self.autostart
                .set(&self.autostart_name, &self.autostart_command)
        } else {
            self.autostart.remove(&self.autostart_name)
        };
        match result {
            Ok(()) => {
                self.autostart_on = on;
                self.states[i].error = None;
            }
            Err(_) => self.states[i].error = Some("Couldn't change auto start".into()),
        }
    }
    /// A key in the Calculator (AWL_070.md): Enter answers, Backspace
    /// deletes (and leaves on an empty sum), Delete clears, Esc closes.
    fn calculator_key(&mut self, i: usize, key: u16) {
        use awl_core::calculator::{Key, Outcome};
        match key {
            0x1b => self.close(),
            0x0d => self.states[i].calc.equals(),
            0x2e => {
                self.states[i].calc.press(Key::Clear);
            }
            0x08 => {
                if self.states[i].calc.backspace() == Outcome::Leave {
                    self.states[i].set_calculator(false);
                }
            }
            _ => {}
        }
    }
    /// A pointer event on the Calculator: a key acts on release over the
    /// key it was pressed on.
    fn calculator_pointer(&mut self, i: usize, kind: Kind, x: f32, y: f32) {
        let Some(view) = self.views[i].as_ref().and_then(|v| v.calculator.clone()) else {
            return;
        };
        let at = view.key_at(x, y);
        match kind {
            Kind::Down => self.calc_pressed[i] = at,
            Kind::Up => {
                if let Some(key) = self.calc_pressed[i].take().filter(|k| Some(*k) == at) {
                    if self.states[i].calc.press(key) == awl_core::calculator::Outcome::Leave {
                        self.states[i].set_calculator(false);
                    }
                }
            }
            Kind::Cancel => self.calc_pressed[i] = None,
            _ => {}
        }
        self.calc_hover[i] = at;
    }
    fn type_text(&mut self, i: usize, text: &str) {
        if self.states[i].settings {
            // The Config view takes typing only on the Weather location row.
            if self.settings_focus[i] != app_search::WEATHER_ROW {
                return;
            }
            self.weather_edit.get_or_insert_with(String::new);
        }
        if self.states[i].calculator {
            let calc = &mut self.states[i].calc;
            self.carets[i].focus(BOX_CALC, &calc.expr);
            calc.type_at(&mut self.carets[i], text);
            return;
        }
        if let Some(id) = self.active_box(i) {
            self.insert_text(i, id, text);
        }
    }
    /// AWL_148: the box on monitor `i` that has the keyboard, if any.
    fn active_box(&self, i: usize) -> Option<u8> {
        let state = &self.states[i];
        if state.settings {
            return (self.settings_focus[i] == app_search::WEATHER_ROW
                && self.weather_edit.is_some())
            .then_some(BOX_WEATHER);
        }
        if state.calculator {
            return Some(BOX_CALC);
        }
        if let Some(tool) = state.tool {
            if self.tools[i].search.is_some() {
                return Some(BOX_TOOL_FIND);
            }
            return tool.takes_text().then_some(BOX_TOOL);
        }
        if state.picker {
            let p = &self.pickers[i];
            return Some(if p.renaming.is_some() {
                BOX_RENAME
            } else if p.adding.is_some() {
                BOX_LINK
            } else {
                BOX_FILTER
            });
        }
        Some(BOX_QUERY)
    }
    /// The box's text, its caret and its limit.
    fn box_parts(
        &mut self,
        i: usize,
        id: u8,
    ) -> Option<(&mut String, &mut awl_core::text_edit::Caret, usize)> {
        let caret = &mut self.carets[i];
        let (text, max) = match id {
            BOX_QUERY => (&mut self.states[i].query, 128),
            BOX_CALC => (&mut self.states[i].calc.expr, 120),
            BOX_TOOL => (&mut self.tools[i].text, 64),
            BOX_TOOL_FIND => (&mut self.tools[i].search.as_mut()?.text, 32),
            BOX_WEATHER => (self.weather_edit.as_mut()?, 64),
            BOX_FILTER => (&mut self.pickers[i].filter, picker::FILTER_LIMIT),
            BOX_RENAME => (self.pickers[i].renaming.as_mut()?, picker::NAME_LIMIT),
            BOX_LINK => (&mut self.pickers[i].adding.as_mut()?.link, picker::LINK_LIMIT),
            _ => return None,
        };
        caret.focus(id, text);
        Some((text, caret, max))
    }
    /// The caret and selection of box `id` for drawing `text`.
    fn box_mark(&self, i: usize, id: u8, text: &str) -> awl_core::text_edit::Mark {
        let mut caret = self.carets[i];
        caret.focus(id, text);
        caret.mark(text)
    }
    /// What follows a change to box `id`'s text.
    fn box_edited(&mut self, i: usize, id: u8) {
        match id {
            BOX_QUERY => {
                let state = &mut self.states[i];
                state.reset_scroll();
                state.selected = 0;
                state.error = None;
                if state.extensions {
                    if let Some(m) = &mut self.exts {
                        m.first = 0;
                        m.confirm = None;
                    }
                }
            }
            BOX_CALC => self.states[i].calc.edited(),
            BOX_TOOL => {
                if let Some(tool) = self.states[i].tool {
                    self.tools[i].text_changed(tool);
                }
            }
            BOX_TOOL_FIND => {
                if let Some(f) = &mut self.tools[i].search {
                    f.selected = 0;
                }
            }
            BOX_FILTER => self.refilter(i),
            BOX_LINK => {
                if let Some(sheet) = &mut self.pickers[i].adding {
                    sheet.error = None;
                }
            }
            _ => {}
        }
    }
    /// Typed or pasted text at the caret of box `id`.
    fn insert_text(&mut self, i: usize, id: u8, text: &str) -> bool {
        if id == BOX_CALC {
            let calc = &mut self.states[i].calc;
            self.carets[i].focus(BOX_CALC, &calc.expr);
            let before = calc.expr.clone();
            calc.type_at(&mut self.carets[i], text);
            return calc.expr != before;
        }
        let Some((t, caret, max)) = self.box_parts(i, id) else {
            return false;
        };
        let changed = caret.insert(t, text, max, |_| true);
        if changed {
            self.box_edited(i, id);
        }
        changed
    }
    /// AWL_148: a key for the box that has the keyboard: arrows, Home/End
    /// (Shift selects, Ctrl by word), Ctrl+A/C/X/V, Backspace and Delete.
    /// False leaves the key to the view (Enter, Esc, Up/Down, Tab,
    /// Backspace on an empty box, and the keys below).
    fn box_key(&mut self, i: usize, key: u16, ctrl: bool, overlays: &[Overlay]) -> bool {
        use awl_core::text_edit::{self as te, Key as K};
        if self.states[i].browse && self.quick.model.viewing.is_some() {
            return false;
        }
        let Some(id) = self.active_box(i) else {
            return false;
        };
        let shift = awl_platform::shift_down();
        // Plain arrows and Home/End still move the picker's cards, and a
        // tool's rows and tabs while its text is empty.
        let arrows = matches!(key, te::VK_LEFT | te::VK_RIGHT | te::VK_HOME | te::VK_END);
        let shared = id == BOX_FILTER || (id == BOX_TOOL && self.tools[i].text.is_empty());
        if arrows && shared && !shift && !ctrl {
            return false;
        }
        let Some((t, caret, max)) = self.box_parts(i, id) else {
            return false;
        };
        // Delete at the end with nothing selected keeps its old meaning:
        // the Calculator clears, the picker removes the card.
        if key == te::VK_DELETE
            && !ctrl
            && matches!(id, BOX_CALC | BOX_FILTER)
            && caret.selection().is_none()
            && caret.cursor >= t.chars().count()
        {
            return false;
        }
        match caret.key(t, key, ctrl, shift) {
            K::Unhandled => return false,
            K::Handled { changed } => {
                if changed {
                    self.box_edited(i, id);
                }
            }
            K::Copy(text) => {
                if let Some(o) = overlays.get(i) {
                    let _ = awl_platform::capture::copy_text(o.hwnd, &text);
                }
                if key == 0x58 {
                    self.box_edited(i, id);
                }
            }
            K::Paste => {
                if let Some(text) = overlays
                    .get(i)
                    .and_then(|o| awl_platform::wallpaper_set::clipboard_text(o.hwnd, max * 4))
                {
                    self.insert_text(i, id, &text);
                }
            }
        }
        true
    }
    fn settings_key(&mut self, i: usize, key: u16) {
        let focus = self.settings_focus[i];
        if focus == app_search::WEATHER_ROW {
            match key {
                0x08 if self.weather_edit.as_ref().is_some_and(|e| !e.is_empty()) => {
                    if let Some(e) = &mut self.weather_edit {
                        e.pop();
                    }
                    return;
                }
                0x0d => {
                    self.save_weather_place(i);
                    return;
                }
                0x1b if self.weather_edit.is_some() => {
                    self.weather_edit = None;
                    return;
                }
                // Up/Down leave the row (below); other keys are typing.
                0x26 | 0x28 | 0x08 | 0x1b => {}
                _ => return,
            }
        }
        if matches!(key, 0x26 | 0x28) {
            // Moving away drops an unsaved place.
            self.weather_edit = None;
        }
        match key {
            0x1b => self.close(),
            0x08 => self.states[i].set_settings(false),
            0x0d | 0x20 if focus == 0 => self.toggle_recordings(i),
            0x0d | 0x20 if focus == 1 => self.toggle_print_screen(i),
            0x0d | 0x20 if focus == app_search::AUTOSTART_ROW => self.toggle_autostart(i),
            0x0d | 0x20 if focus == app_search::RECENT_ROW => self.toggle_recent(i),
            0x0d | 0x20 if focus == app_search::ISLAND_ROW => self.toggle_island(i, false),
            0x0d | 0x20 if focus == app_search::ISLAND_TOP_ROW => self.toggle_island(i, true),
            0x0d | 0x20 if focus == app_search::CHRISTMAS_ROW => self.toggle_christmas(i),
            0x26 | 0x28 => {
                let focus = if key == 0x26 {
                    focus.saturating_sub(1)
                } else {
                    (focus + 1).min(app_search::SETTINGS_ROWS - 1)
                };
                self.settings_focus[i] = focus;
                // AWL_110.md: the focused row scrolls into view.
                let shown = self.views[i]
                    .as_ref()
                    .and_then(|v| v.settings.as_ref())
                    .map_or(1, |s| s.shown);
                self.states[i].settings_reveal(focus, shown);
            }
            0x25 | 0x27
                if (app_search::FIRST_SLIDER_ROW..app_search::WEATHER_ROW).contains(&focus) =>
            {
                let n = focus - app_search::FIRST_SLIDER_ROW;
                let slider = awl_core::appearance::SLIDERS[n];
                let value = slider.stepped(self.appearance.get(slider), key == 0x27);
                self.set_slider(i, n, value, true);
            }
            _ => {}
        }
    }
    /// Each command's behaviour is a later slice; for now running one only
    /// records it and leaves search open.
    /// The updater's news, shown under the box of the monitor that asked;
    /// a started setup quits Awl Flow. Returns whether anything changed.
    pub fn poll_updates(&mut self) -> bool {
        let news = self.updates.take();
        for status in &news {
            if let Some(state) = self.update_monitor.and_then(|i| self.states.get_mut(i)) {
                state.error = Some(status.message());
            }
            if *status == crate::updater::Status::Installing {
                self.quit = true;
            }
        }
        !news.is_empty()
    }
    /// AWL_157: the Terminal's `awl quit` and `awl capture` (the same
    /// paths as Quit Awl and Print Screen).
    pub fn request_quit(&mut self) {
        self.quit = true;
    }
    pub fn request_capture(&mut self) {
        self.capture_request = true;
    }
    /// AWL_157: a Config value as the terminal shows it (`desktop_lyrics`
    /// belongs to main).
    pub fn term_config_value(&self, key: &str) -> String {
        let s = &self.settings;
        let sw = |v: bool| if v { "on".to_string() } else { "off".to_string() };
        let slider = |k: awl_core::appearance::Slider| {
            let v = self.appearance.get(k);
            format!("{}", (v * 100.).round() / 100.)
        };
        use awl_core::appearance::Slider;
        match key {
            "hide_from_recordings" => sw(self.hide_recordings),
            "print_screen_capture" => sw(self.print_screen),
            "recent_apps" => sw(self.recent_on),
            "christmas_lights" => sw(self.christmas_on()),
            "start_with_windows" => sw(self.autostart_on),
            "frost" => slider(Slider::Frost),
            "element_contrast" => slider(Slider::Contrast),
            "animation_speed" => slider(Slider::Speed),
            "springiness" => slider(Slider::Springiness),
            "border_outset" => slider(Slider::Outset),
            "weather_location" => s.weather_location.clone().unwrap_or_else(|| "(not set)".into()),
            "island_always_on" => sw(s.island_always_on.unwrap_or(false)),
            "island_above_fullscreen" => sw(s.island_above_fullscreen.unwrap_or(false)),
            "capture_quality" => s.capture_quality.map_or_else(|| "(default)".into(), |q| q.to_string()),
            "capture_microphone" => sw(s.capture_microphone.unwrap_or(true)),
            _ => String::new(),
        }
    }
    /// AWL_157: set a Config value the way Config does (the same change
    /// flags main applies). `value` was checked by the parser.
    pub fn term_config(&mut self, key: &str, value: &str) -> Result<String, String> {
        use awl_core::appearance::{SLIDERS, Slider};
        let on = matches!(value.to_ascii_lowercase().as_str(), "on" | "true" | "yes" | "1");
        let sw = |now: bool| now != on;
        let i = 0;
        match key {
            "hide_from_recordings" => {
                if sw(self.hide_recordings) {
                    self.toggle_recordings(i);
                }
            }
            "print_screen_capture" => {
                if sw(self.print_screen) {
                    self.toggle_print_screen(i);
                }
            }
            "christmas_lights" => {
                if sw(self.christmas_on()) {
                    self.toggle_christmas(i);
                }
            }
            "recent_apps" => {
                if sw(self.recent_on) {
                    self.toggle_recent(i);
                }
            }
            "start_with_windows" => {
                if sw(self.autostart_on) {
                    self.toggle_autostart(i);
                }
            }
            "island_always_on" | "island_above_fullscreen" => {
                let top = key == "island_above_fullscreen";
                let now = if top { self.settings.island_above_fullscreen } else { self.settings.island_always_on };
                if sw(now.unwrap_or(false)) {
                    self.toggle_island(i, top);
                }
            }
            "frost" | "element_contrast" | "animation_speed" | "springiness" | "border_outset" => {
                let slider = match key {
                    "frost" => Slider::Frost,
                    "element_contrast" => Slider::Contrast,
                    "animation_speed" => Slider::Speed,
                    "springiness" => Slider::Springiness,
                    _ => Slider::Outset,
                };
                let v: f32 = value.parse().map_err(|_| format!("{key} takes a number"))?;
                if !slider.valid(v) {
                    return Err(format!("{key} is out of range"));
                }
                let n = SLIDERS.iter().position(|s| *s == slider).unwrap_or(0);
                self.set_slider(i, n, v, true);
            }
            "weather_location" => {
                let place = value.trim().to_string();
                self.settings.weather_location = (!place.is_empty()).then(|| place.clone());
                self.weather_change = Some(place);
                self.save_settings(i);
            }
            "capture_quality" => {
                let q: u32 = value.parse().map_err(|_| "capture_quality takes a height like 1080".to_string())?;
                let mic = self.settings.capture_microphone.unwrap_or(true);
                self.set_capture_prefs(q, mic);
            }
            "capture_microphone" => {
                let q = self.settings.capture_quality.unwrap_or(1080);
                self.set_capture_prefs(q, on);
            }
            _ => return Err(format!("No setting {key}")),
        }
        match self.states.first().and_then(|s| s.error.clone()) {
            Some(e) => Err(e),
            None => Ok(format!("{key} = {}", self.term_config_value(key))),
        }
    }
    /// AWL_157: the extensions manager (the terminal's `awl extension`).
    pub fn extensions_mut(&mut self) -> Option<&mut super::extensions::Manager> {
        self.exts.as_mut()
    }
    /// Whether Quit Awl was run since the last call.
    pub fn take_quit(&mut self) -> bool {
        std::mem::take(&mut self.quit)
    }
    /// The overlay thread to wake from tool workers (AWL_130.md).
    pub fn set_wake(&mut self, wake: u32) {
        for t in &mut self.tools {
            t.wake = wake;
        }
        self.quick.wake = wake;
        if let Some(m) = &mut self.exts {
            m.wake = wake;
        }
    }
    /// AWL_149: the extension manager.
    pub fn set_extensions(&mut self, mut m: super::extensions::Manager) {
        m.wake = self.quick.wake;
        m.set_grants(self.settings.extension_grants.clone().unwrap_or_default());
        self.exts = Some(m);
    }
    /// The enabled extensions when they changed (main applies them); the
    /// enabled list is saved in settings.
    pub fn take_extension_change(&mut self) -> Option<awl_core::extensions::Active> {
        let m = self.exts.as_mut()?;
        let change = m.take_change();
        if let Some((ids, config, grants)) = m.take_save() {
            self.settings.extensions = Some(ids);
            self.settings.extension_config = Some(config);
            self.settings.extension_grants = Some(grants);
            if let Some(Err(_)) = self.settings_path.as_ref().map(|p| self.settings.save(p)) {
                if let Some(m) = &mut self.exts {
                    m.note = Some("Couldn't save which extensions are enabled".into());
                }
            }
        }
        change
    }
    /// The enabled extensions remembered in settings.
    pub fn enabled_extensions(&self) -> Vec<String> {
        self.settings.extensions.clone().unwrap_or_default()
    }
    /// AWL_150: an installed extension's name (its id when unknown).
    pub fn extension_name(&self, id: &str) -> String {
        self.exts
            .as_ref()
            .and_then(|m| m.store.get(id))
            .map_or_else(|| id.to_owned(), |i| i.manifest.name.clone())
    }
    /// AWL_150: the extension settings remembered in settings.
    pub fn extension_config(&self) -> awl_core::extensions::Config {
        self.settings.extension_config.clone().unwrap_or_default()
    }
    /// AWL_150: the manager's change count (the top panel refreshes its
    /// Extensions tab when it moves).
    pub fn extension_revision(&self) -> u64 {
        self.exts.as_ref().map_or(0, |m| m.revision)
    }
    /// AWL_150: the panel's rows, settings page and note.
    /// AWL_151: `minute` is now (the schedule editor marks the slot on now).
    pub fn extension_panel(
        &mut self,
        minute: Option<u16>,
    ) -> (
        Vec<awl_core::extensions::Item>,
        Option<awl_core::extensions::Page>,
        Option<awl_core::extensions::Details>,
        Option<String>,
    ) {
        let library = self.wallpaper_choices();
        match &mut self.exts {
            Some(m) => (m.installed_items(), m.page_view(&library, minute), m.panel_details.clone(), m.panel_note.clone()),
            None => (Vec::new(), None, None, Some("Extensions aren't available".into())),
        }
    }
    /// AWL_151: the owner's wallpaper library as schedule choices.
    pub fn wallpaper_choices(&self) -> Vec<super::extensions::LibraryChoice> {
        (0..self.library.entries.len())
            .map(|i| {
                let thumb = self.library.thumbs.get(i).cloned().flatten().map(|px| awl_core::extensions::Sprite {
                    pixels: px,
                    w: awl_core::wallpaper_picker::THUMB_W,
                    h: awl_core::wallpaper_picker::THUMB_H,
                });
                (self.library.display_name(i), super::timed::from_source(&self.library.entries[i]), thumb)
            })
            .collect()
    }
    /// AWL_151: put a schedule's wallpaper on every monitor, one after
    /// another (`folder` holds the extension's own pictures).
    pub fn apply_scheduled(
        &mut self,
        wallpaper: &awl_core::schedule::Wallpaper,
        folder: &std::path::Path,
        monitors: usize,
    ) -> Result<(), String> {
        let source = super::timed::to_source(wallpaper, folder);
        let entry = self.library.entries.iter().position(|e| *e == source);
        self.backend.begin_batch();
        let mut result = Ok(());
        for i in 0..monitors {
            if let Err(e) = self.library.apply_source(&source, i, self.backend.as_mut()) {
                result = Err(e);
                break;
            }
            if let Some(a) = self.applied.get_mut(i) {
                *a = entry;
            }
        }
        self.backend.end_batch();
        if let (Ok(()), Some(e)) = (&result, entry) {
            self.library.set_current(e);
        }
        result
    }
    /// AWL_150: a press on the panel's Extensions tab. Browse more opens
    /// Search's >Extensions on Browse on monitor `i`.
    pub fn extension_panel_act(
        &mut self,
        i: usize,
        overlays: &[Overlay],
        hit: awl_core::extensions::PanelHit,
    ) {
        if hit == awl_core::extensions::PanelHit::Browse {
            if i < self.states.len() && self.exts.is_some() {
                self.open(i, overlays, OpenOrigin::Keyboard);
                self.states[i].text(">");
                self.enter_extensions(i);
                if let Some(m) = &mut self.exts {
                    m.set_tab(awl_core::extensions::Tab::Browse);
                }
            }
            return;
        }
        let mut log = std::mem::take(&mut self.quick_log);
        if let Some(m) = &mut self.exts {
            m.panel_act(hit, &mut log);
        }
        self.quick_log = log;
    }
    /// AWL_152: the permissions `id` was granted.
    pub fn extension_granted(&self, id: &str) -> Vec<awl_core::core_extension::Permission> {
        self.exts.as_ref().map(|m| m.granted(id)).unwrap_or_default()
    }
    /// AWL_151: the panel shows something new (the slot on now moved).
    pub fn extension_touch(&mut self) {
        if let Some(m) = &mut self.exts {
            m.revision += 1;
        }
    }
    /// AWL_151: the schedule occurrences applied so far.
    pub fn schedule_applied(&self) -> Vec<String> {
        self.settings.schedule_applied.clone().unwrap_or_default()
    }
    /// An installed extension's folder.
    pub fn extension_folder(&self, id: &str) -> Option<std::path::PathBuf> {
        self.exts.as_ref().map(|m| m.folder(id))
    }
    /// A note in the Extensions view (an extension couldn't fully apply).
    pub fn extension_note(&mut self, note: String) {
        if let Some(m) = &mut self.exts {
            m.note = Some(note);
        }
    }
    /// The extension manager on monitor `i`.
    fn enter_extensions(&mut self, i: usize) {
        let Some(m) = &mut self.exts else {
            self.states[i].error = Some("Extensions aren't available".into());
            return;
        };
        m.enter();
        self.states[i].set_extensions(true);
        self.pressed[i] = None;
    }
    /// Keys in Extensions: Tab switches tabs, Up/Down and Page keys
    /// scroll, Backspace on an empty box leaves, Esc closes.
    fn extensions_key(&mut self, i: usize, key: u16) {
        let count = self.extension_rows(i);
        let shown = self.extension_rows_shown(i);
        let Some(m) = &mut self.exts else { return };
        match key {
            0x1b => self.close(),
            0x09 => {
                let next = match m.tab {
                    awl_core::extensions::Tab::Installed => awl_core::extensions::Tab::Browse,
                    awl_core::extensions::Tab::Browse => awl_core::extensions::Tab::Installed,
                };
                m.set_tab(next);
            }
            0x26 => m.scroll(-1, count, shown),
            0x28 => m.scroll(1, count, shown),
            0x21 => m.scroll(-4, count, shown),
            0x22 => m.scroll(4, count, shown),
            0x08 if self.states[i].query.is_empty() => {
                self.states[i].set_extensions(false);
                self.states[i].query = app_search::COMMAND_PREFIX.to_string();
            }
            _ => {}
        }
    }
    /// Rows the filter leaves on the current tab.
    fn extension_rows(&self, i: usize) -> usize {
        self.exts.as_ref().map_or(0, |m| {
            let items = m.items();
            awl_core::extensions::filter(&items, &self.states[i].query).len()
        })
    }
    /// Rows drawn on the current page.
    fn extension_rows_shown(&self, i: usize) -> usize {
        self.views[i].as_ref().and_then(|v| v.extensions.as_ref()).map_or(1, |v| v.rows.len())
    }
    /// A pointer event on Extensions: a target acts on release over the
    /// target it was pressed on.
    fn extensions_pointer(&mut self, i: usize, kind: Kind, x: f32, y: f32) {
        let Some(view) = self.views[i].as_ref().and_then(|v| v.extensions.clone()) else {
            return;
        };
        let at = view.hit(x, y);
        let mut log = std::mem::take(&mut self.quick_log);
        if let Some(m) = &mut self.exts {
            match kind {
                Kind::Down => m.pressed = at,
                Kind::Up => {
                    if let Some(hit) = m.pressed.take().filter(|h| Some(*h) == at) {
                        m.act(hit, view.row_id(hit), &mut log);
                    }
                }
                Kind::Cancel => m.pressed = None,
                Kind::Leave => {
                    m.pressed = None;
                    m.hovered = None;
                    self.quick_log = log;
                    return;
                }
                _ => {}
            }
            m.hovered = at;
        }
        self.quick_log = log;
    }
    /// 1.16.1: while Awl Capture picks, the screen is frozen: Search
    /// closes and neither its key nor the edge opens it. True when it
    /// closed.
    pub fn set_frozen(&mut self, frozen: bool) -> bool {
        self.frozen = frozen;
        if frozen && self.any_open() {
            self.close();
            return true;
        }
        false
    }
    /// AWL_147: Quick Browse searches through Awl Web.
    pub fn set_web(&mut self, web: Option<awl_platform::awl_web::Handle>) {
        self.quick.set_web(web);
    }
    /// Quick Browse's log lines since the last call.
    pub fn take_quick_log(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.quick_log)
    }
    /// Quick Browse on monitor `i`; the last search stays, its query in
    /// the box.
    fn enter_browse(&mut self, i: usize) {
        self.states[i].set_browse(true);
        self.states[i].query = self.quick.model.asked.clone();
        self.quick.model.back();
        self.quick.hovered = None;
        self.quick.pressed = None;
        self.pressed[i] = None;
        self.browse_monitor = i;
    }
    /// Keys in Quick Browse: in the viewer Esc/Backspace go back and
    /// Left/Right switch images; otherwise Enter searches, Backspace on an
    /// empty box leaves for the command list and Esc closes.
    fn browse_key(&mut self, i: usize, key: u16, ctrl: bool) {
        if self.quick.model.viewing.is_some() {
            match key {
                0x1b | 0x08 => {
                    self.quick.model.back();
                }
                0x25 => {
                    self.quick.step(-1);
                }
                0x27 => {
                    self.quick.step(1);
                }
                _ => {}
            }
            return;
        }
        match key {
            0x1b => self.close(),
            0x0d => {
                let query = self.states[i].query.clone();
                self.quick.search(&query);
            }
            0x08 if self.states[i].query.is_empty() => {
                self.states[i].set_browse(false);
                self.states[i].query = app_search::COMMAND_PREFIX.to_string();
            }
            0x08 if ctrl => self.states[i].query.clear(),
            0x08 => self.states[i].backspace(),
            _ => {}
        }
    }
    /// A pointer event on Quick Browse: a target acts on release over the
    /// target it was pressed on.
    fn browse_pointer(&mut self, i: usize, kind: Kind, x: f32, y: f32, overlays: &[Overlay]) {
        let Some(view) = self.views[i].as_ref().and_then(|v| v.browse.clone()) else {
            return;
        };
        let at = view.hit(x, y);
        match kind {
            Kind::Down => self.quick.pressed = at,
            Kind::Up => {
                if let Some(hit) = self.quick.pressed.take().filter(|h| Some(*h) == at) {
                    let mut log = std::mem::take(&mut self.quick_log);
                    self.quick.act(hit, overlays.get(i), &mut log);
                    self.quick_log = log;
                }
            }
            Kind::Cancel => self.quick.pressed = None,
            Kind::Leave => {
                self.quick.pressed = None;
                self.quick.hovered = None;
                return;
            }
            _ => {}
        }
        self.quick.hovered = at;
    }
    /// Leave the open tool for the command list; a running job stops.
    fn leave_tool(&mut self, i: usize) {
        self.tools[i].cancel();
        self.tools[i].pressed = None;
        self.tools[i].dragging = false;
        self.states[i].set_tool(None);
    }
    fn set_tool_tab(&mut self, i: usize, tab: usize) {
        let Some(tool) = &mut self.states[i].tool else {
            return;
        };
        let tab = awl_core::tools::TABS[tab.min(awl_core::tools::TABS.len() - 1)];
        if tool.tab != tab {
            tool.tab = tab;
            self.tools[i].focus = 0;
            self.tools[i].outcome = None;
        }
        if tab == awl_core::tools::Tab::Currency {
            self.rates.wanted(self.tools[i].wake);
        }
    }
    /// The open dialog for the tool's File row.
    fn tool_choose(&mut self, i: usize, overlays: &[Overlay]) {
        use awl_core::tools::ToolKind;
        let (Some(tool), Some(overlay)) = (self.states[i].tool, overlays.get(i)) else {
            return;
        };
        if self.tools[i].busy() {
            return;
        }
        let (title, filters): (&str, &[(&str, &str)]) = match tool.kind {
            ToolKind::Compressor => ("Choose a file to compress", &[]),
            ToolKind::Converter => (
                "Choose an image to convert",
                &[("Images", awl_core::tools::IMAGE_PATTERN)],
            ),
        };
        // The dialog takes the keyboard: end this search session first so
        // its focus loss is stale, and drop clicks made inside the dialog.
        input::end();
        let chosen = awl_platform::file_dialog::choose(overlay.hwnd, title, filters);
        input::begin(overlay.hwnd);
        let _ = awl_platform::edge_reveal::take_presses();
        match chosen {
            Ok(Some(path)) => match tool.kind {
                ToolKind::Compressor => self.tools[i].set_file(path),
                ToolKind::Converter => self.tools[i].set_image(path),
            },
            Ok(None) => {}
            Err(_) => self.tools[i].outcome = Some(Err("The file dialog couldn't open".into())),
        }
    }
    /// The tool's button: compress (or cancel), or convert.
    fn tool_button(&mut self, i: usize, overlays: &[Overlay]) {
        use awl_core::tools::ToolKind;
        let Some(tool) = self.states[i].tool else {
            return;
        };
        let t = &mut self.tools[i];
        match tool.kind {
            ToolKind::Compressor if t.busy() => {
                t.cancel();
                t.outcome = Some(Err("Cancelled; nothing was saved".into()));
            }
            ToolKind::Compressor if t.file.is_none() => self.tool_choose(i, overlays),
            ToolKind::Compressor => {
                t.start_compress();
            }
            _ if t.image.is_none() => self.tool_choose(i, overlays),
            _ => {
                t.start_convert();
            }
        }
    }
    fn tool_act(&mut self, i: usize, hit: awl_core::tools::ToolHit, overlays: &[Overlay]) {
        use awl_core::tools::ToolHit;
        let Some(tool) = self.states[i].tool else {
            return;
        };
        match hit {
            ToolHit::Tab(t) => self.set_tool_tab(i, t),
            ToolHit::Prev(n) => self.tools[i].step(tool, n, -1, &self.rates),
            ToolHit::Next(n) => self.tools[i].step(tool, n, 1, &self.rates),
            ToolHit::Row(n) if super::tools::is_file_row(tool, n) => self.tool_choose(i, overlays),
            ToolHit::Button => self.tool_button(i, overlays),
            ToolHit::Match(k) => self.tools[i].choose_match(tool, k, &self.rates),
            _ => {}
        }
    }
    /// Keys in a tool (AWL_130.md): Esc closes, Backspace deletes typed
    /// text or leaves, Up/Down/Tab move the focus, Left/Right change the
    /// focused value, Enter acts.
    fn tool_key(&mut self, i: usize, key: u16, overlays: &[Overlay]) {
        use awl_core::tools::Focus;
        let Some(tool) = self.states[i].tool else {
            return;
        };
        // AWL_131.md: while a row is being searched, keys go to it.
        if self.tools[i].search.is_some() {
            self.tools[i].search_key(tool, key, &self.rates);
            return;
        }
        let focus = self.tools[i].focus_item(tool);
        match key {
            0x1b => self.close(),
            0x08 => {
                if !self.tools[i].backspace(tool) {
                    self.leave_tool(i);
                }
            }
            0x26 => self.tools[i].move_focus(tool, -1),
            0x28 | 0x09 => self.tools[i].move_focus(tool, 1),
            0x25 | 0x27 => {
                let delta = if key == 0x25 { -1 } else { 1 };
                match focus {
                    Focus::Tabs => {
                        let at = awl_core::tools::TABS
                            .iter()
                            .position(|t| *t == tool.tab)
                            .unwrap_or(0);
                        self.set_tool_tab(i, (at as i32 + delta).max(0) as usize);
                    }
                    Focus::Row(n) => self.tools[i].step(tool, n, delta, &self.rates),
                    Focus::Button => {}
                }
            }
            0x0d => match focus {
                Focus::Row(n) if super::tools::is_file_row(tool, n) => {
                    self.tool_choose(i, overlays)
                }
                Focus::Button => self.tool_button(i, overlays),
                _ => {}
            },
            _ => {}
        }
    }
    /// Pointer events on a tool: targets act on release over the target
    /// they were pressed on; the strength slider drags.
    fn tool_pointer(&mut self, i: usize, kind: Kind, x: f32, y: f32, overlays: &[Overlay]) {
        use awl_core::tools::ToolHit;
        let Some(view) = self.views[i].as_ref().and_then(|v| v.tool.clone()) else {
            return;
        };
        let tool = view.tool;
        let hit = view.hit(x, y);
        let t = &mut self.tools[i];
        match kind {
            Kind::Down => {
                t.pressed = hit;
                // A press anywhere but the list ends type-to-find.
                if !matches!(hit, Some(ToolHit::Match(_))) {
                    t.search = None;
                }
                if let Some(row) = view.row_at(x, y) {
                    t.focus_row(tool, row);
                    // AWL_131.md: a double-click on a Choice row's value
                    // (not its arrows) turns it into a search field.
                    if hit.is_none() {
                        let interval = awl_platform::pointer::click_interval_seconds();
                        t.row_click(tool, row, &self.rates, interval);
                    }
                }
                if let Some(ToolHit::Track(n, f)) = hit {
                    t.dragging = true;
                    t.drag_level(n, awl_core::tools::level_at(f));
                }
            }
            Kind::Move | Kind::Hover => {
                t.hovered = hit;
                if t.dragging {
                    if let Some(ToolHit::Track(n, _)) = t.pressed {
                        t.drag_level(n, awl_core::tools::level_at(view.fraction(n, x)));
                    }
                }
            }
            Kind::Up => {
                let pressed = t.pressed.take();
                if std::mem::take(&mut t.dragging) {
                    t.start_estimate();
                } else if let Some(p) = pressed.filter(|p| super::tools::same_target(*p, hit)) {
                    self.tool_act(i, p, overlays);
                }
            }
            Kind::Cancel => {
                t.pressed = None;
                if std::mem::take(&mut t.dragging) {
                    t.start_estimate();
                }
            }
            Kind::Leave => t.hovered = None,
        }
    }
    /// AWL_147: open Search on monitor `i` in `kind` with `path` chosen (the
    /// capture review's Compressor and Converter buttons). The Converter
    /// opens on Images.
    pub fn open_tool(
        &mut self,
        i: usize,
        overlays: &[Overlay],
        kind: awl_core::tools::ToolKind,
        path: std::path::PathBuf,
    ) {
        if i >= self.states.len() {
            return;
        }
        self.open(i, overlays, OpenOrigin::Keyboard);
        self.enter_tool(i, kind, path);
    }
    fn enter_tool(&mut self, i: usize, kind: awl_core::tools::ToolKind, path: std::path::PathBuf) {
        use awl_core::tools::{TABS, Tab, ToolKind};
        self.tools[i].reset();
        self.states[i].set_tool(Some(kind));
        self.pressed[i] = None;
        match kind {
            ToolKind::Compressor => self.tools[i].set_file(path),
            ToolKind::Converter => {
                let images = TABS.iter().position(|t| *t == Tab::Images).unwrap_or(0);
                self.set_tool_tab(i, images);
                self.tools[i].set_image(path);
            }
        }
    }
    fn run_command(&mut self, i: usize, command: Command) {
        self.ran = Some(command);
        if command == Command::Quit {
            self.quit = true;
            return;
        }
        if command == Command::Update {
            self.update_monitor = Some(i);
            self.states[i].error = Some(if self.updates.start() {
                "Checking for updates…".into()
            } else {
                "Already checking for updates…".into()
            });
            return;
        }
        if command.coming_soon() {
            self.states[i].error = Some(format!("{} is coming soon", command.name()));
            return;
        }
        if command == Command::Compressor || command == Command::Converter {
            let kind = if command == Command::Compressor {
                awl_core::tools::ToolKind::Compressor
            } else {
                awl_core::tools::ToolKind::Converter
            };
            self.tools[i].reset();
            self.states[i].set_tool(Some(kind));
            self.pressed[i] = None;
            return;
        }
        if command == Command::QuickBrowse {
            self.enter_browse(i);
            return;
        }
        if command == Command::Extensions {
            self.enter_extensions(i);
            return;
        }
        if command == Command::Calculator {
            self.states[i].set_calculator(true);
            self.calc_pressed[i] = None;
            self.calc_hover[i] = None;
            self.pressed[i] = None;
            return;
        }
        if command == Command::Config {
            self.refresh_autostart();
            self.states[i].set_settings(true);
            self.settings_focus[i] = 0;
            self.slider_drag[i] = None;
            self.pressed[i] = None;
            self.settings_pressed[i] = None;
        }
        if command == Command::Wallpaper {
            // AWL_131.md: save the current wallpaper's frame while the
            // picker is browsed, so the first switch needs no replay.
            self.backend.prepare(i);
            self.states[i].set_picker(true);
            self.pickers[i] = Picker::default();
            self.add_pressed[i] = None;
            self.pressed[i] = None;
            self.failed[i] = None;
            // Open on the wallpaper applied last, without applying it again.
            let count = self.library.count();
            let current = self.applied[i]
                .or(self.library.current)
                .filter(|e| *e < count);
            self.applied[i] = current;
            if let Some(card) = current.and_then(|e| self.card_of(i, e)) {
                let cards = self.cards(i);
                self.pickers[i].snap(card, cards);
            }
        }
    }
    /// Library entries shown as cards under this monitor's name filter
    /// (AWL_133.md), in list order.
    fn shown(&self, i: usize) -> Vec<usize> {
        picker::matches(&self.library.titles[..], &self.pickers[i].filter)
    }
    /// Cards in the row: the shown wallpapers, "+" at the end, and a second
    /// "+" first once the row is wider than the screen.
    fn cards(&self, i: usize) -> usize {
        self.shown(i).len() + 1 + self.pickers[i].leading() as usize
    }
    /// The card showing library entry `entry`, if the filter shows it.
    fn card_of(&self, i: usize, entry: usize) -> Option<usize> {
        let slot = self.shown(i).iter().position(|e| *e == entry)?;
        Some(self.pickers[i].card(slot))
    }
    /// The library entry for picker slot `slot` (a position among the shown).
    fn slot_entry(&self, i: usize, slot: usize) -> Option<usize> {
        self.shown(i).get(slot).copied()
    }
    /// Map the core picker's slot-based activation to library entries.
    fn library_activate(&self, i: usize, activate: Activate) -> Option<Activate> {
        Some(match activate {
            Activate::Add => Activate::Add,
            Activate::Apply(slot) => Activate::Apply(self.slot_entry(i, slot)?),
            Activate::Delete(slot) => Activate::Delete(self.slot_entry(i, slot)?),
            Activate::Rename(slot) => Activate::Rename(self.slot_entry(i, slot)?),
        })
    }
    /// The filter changed: stay on the wallpaper applied here if it still
    /// shows (nothing is applied again), else go to the first match.
    fn refilter(&mut self, i: usize) {
        let shown = self.shown(i);
        let leading = self.pickers[i].leading() as usize;
        let slot = self.applied[i]
            .and_then(|e| shown.iter().position(|x| *x == e))
            .unwrap_or(0);
        self.pickers[i].snap(slot + leading, shown.len() + 1 + leading);
        self.states[i].error = None;
    }
    /// The clear (X) button: clear the filter, or with none go back to the
    /// command list (AWL_133.md).
    fn clear_filter(&mut self, i: usize) {
        if self.pickers[i].filter.is_empty() {
            self.states[i].set_picker(false);
        } else {
            self.pickers[i].filter.clear();
            self.refilter(i);
        }
    }
    /// Apply the wallpaper the row has come to rest on, once
    /// (WALLPAPER_PICKER.md "switch on selection"). Returns true on a change.
    pub(crate) fn auto_apply(&mut self, i: usize) -> bool {
        if self.pickers[i].renaming.is_some() || self.pickers[i].adding.is_some() {
            return false;
        }
        let Some(entry) = self.pickers[i]
            .settled(self.cards(i))
            .and_then(|slot| self.slot_entry(i, slot))
        else {
            return false;
        };
        if self.applied[i] == Some(entry) {
            self.failed[i] = None;
            return false;
        }
        if self.failed[i] == Some(entry) {
            return false;
        }
        self.apply(i, entry);
        true
    }
    fn apply(&mut self, i: usize, entry: usize) {
        match self.library.apply(entry, i, self.backend.as_mut()) {
            Ok(()) => {
                self.applied[i] = Some(entry);
                self.failed[i] = None;
                self.library.set_current(entry);
                self.states[i].error = None;
            }
            Err(e) => {
                self.failed[i] = Some(entry);
                self.states[i].error = Some(e);
            }
        }
    }
    /// Search lost the keyboard on monitor `i` to `foreground`.
    pub(crate) fn focus_lost(&mut self, i: usize, foreground: Foreground, overlays: &[Overlay]) {
        // A wallpaper switch from the picker can hand the foreground to the
        // desktop or to Wallpaper Engine; keep the picker and take the
        // keyboard back. Any other app closes search, as before.
        if self.states[i].open && self.states[i].picker && foreground != Foreground::Other {
            if let Some(o) = overlays.get(i) {
                input::begin(o.hwnd);
            }
            return;
        }
        self.close();
    }
    fn start_rename(&mut self, i: usize, entry: usize) {
        self.pickers[i].renaming = Some(self.library.display_name(entry));
        self.states[i].error = None;
    }
    /// Save the name being edited (an empty name restores the default).
    fn finish_rename(&mut self, i: usize) {
        let Some(name) = self.pickers[i].renaming.take() else {
            return;
        };
        let cards = self.cards(i);
        let Some(entry) = self.pickers[i]
            .entry(self.pickers[i].selected, cards)
            .and_then(|slot| self.slot_entry(i, slot))
        else {
            return;
        };
        if let Err(e) = self.library.rename(entry, &name) {
            self.states[i].error = Some(e);
            return;
        }
        // AWL_133.md: a new name that no longer matches the filter clears it,
        // so the row stays on the renamed wallpaper (nothing else applies).
        if self.card_of(i, entry).is_none() {
            self.pickers[i].filter.clear();
            if let Some(card) = self.card_of(i, entry) {
                let cards = self.cards(i);
                self.pickers[i].snap(card, cards);
            }
        }
    }
    /// The section's span for the border field this frame.
    pub fn span(&self, i: usize, w: f64, h: f64) -> (f64, f64) {
        app_search::span(w, h, self.states[i].wide.value)
    }
    fn activate(&mut self, i: usize, activate: Activate) {
        match activate {
            Activate::Add => {
                self.pickers[i].adding = Some(AddSheet::default());
                self.states[i].error = None;
            }
            // The middle card is applied when the row settles; Enter or a
            // click on it only retries one that failed.
            Activate::Apply(entry) => {
                if self.applied[i] != Some(entry) {
                    self.apply(i, entry);
                }
            }
            Activate::Rename(entry) => self.start_rename(i, entry),
            Activate::Delete(entry) => self.delete_wallpaper(i, entry),
        }
    }
    /// Delete key on the middle card: remove it from the list, then select
    /// its right (else left) neighbour; the settle applies it as usual.
    fn delete_wallpaper(&mut self, i: usize, entry: usize) {
        let slot = self.shown(i).iter().position(|e| *e == entry);
        if let Err(e) = self.library.remove(entry) {
            self.states[i].error = Some(e);
            return;
        }
        let shift = |slot: &mut Option<usize>| {
            *slot = match *slot {
                Some(a) if a == entry => None,
                Some(a) if a > entry => Some(a - 1),
                other => other,
            }
        };
        self.applied.iter_mut().for_each(shift);
        self.failed.iter_mut().for_each(shift);
        let remaining = self.shown(i).len();
        self.pickers[i].removed(slot.unwrap_or(0), remaining);
        for j in 0..self.pickers.len() {
            let cards = self.cards(j);
            if j != i && self.pickers[j].selected >= cards {
                self.pickers[j].select(cards - 1, cards);
            }
        }
        self.states[i].error = None;
    }
    fn added(&mut self, i: usize, result: Result<usize, String>) {
        match result {
            Ok(index) => {
                self.pickers[i].adding = None;
                // AWL_133.md: the new wallpaper must show.
                self.pickers[i].filter.clear();
                let card = self.pickers[i].card(index);
                let count = self.cards(i);
                self.pickers[i].select(card, count);
            }
            Err(e) => {
                if let Some(sheet) = &mut self.pickers[i].adding {
                    sheet.error = Some(e);
                }
            }
        }
    }
    fn add_link(&mut self, i: usize) {
        let Some(link) = self.pickers[i].adding.as_ref().map(|a| a.link.clone()) else {
            return;
        };
        let result = self.library.add_link(&link);
        self.added(i, result);
    }
    fn choose_file(&mut self, i: usize, overlays: &[Overlay]) {
        let Some(overlay) = overlays.get(i) else {
            return;
        };
        // The dialog takes the keyboard: end this search session first so
        // its focus loss is stale, and drop clicks made inside the dialog.
        input::end();
        let chosen = awl_platform::wallpaper_set::choose_file(overlay.hwnd);
        input::begin(overlay.hwnd);
        let _ = awl_platform::edge_reveal::take_presses();
        match chosen {
            Ok(Some(path)) => {
                let result = self.library.add_file(&path);
                self.added(i, result);
            }
            Ok(None) => {}
            Err(_) => self.added(i, Err("The file dialog couldn't open".into())),
        }
    }
    fn picker_text(&mut self, i: usize, text: &str) {
        if let Some(name) = &mut self.pickers[i].renaming {
            for c in text.chars().filter(|c| !c.is_control()) {
                if name.chars().count() < picker::NAME_LIMIT {
                    name.push(c);
                }
            }
            return;
        }
        if let Some(sheet) = &mut self.pickers[i].adding {
            for c in text.chars().filter(|c| !c.is_control()) {
                if sheet.link.chars().count() < picker::LINK_LIMIT {
                    sheet.link.push(c);
                }
            }
            sheet.error = None;
            return;
        }
        // AWL_133.md: typing filters the wallpapers by name.
        let before = self.pickers[i].filter.clone();
        let filter = &mut self.pickers[i].filter;
        for c in text.chars().filter(|c| !c.is_control()) {
            if filter.chars().count() < picker::FILTER_LIMIT {
                filter.push(c);
            }
        }
        if self.pickers[i].filter != before {
            self.refilter(i);
        }
    }
    fn picker_key(&mut self, i: usize, key: u16, ctrl: bool, overlays: &[Overlay]) {
        if self.pickers[i].adding.is_some() {
            match key {
                0x1b => self.pickers[i].adding = None,
                0x08 => {
                    if let Some(sheet) = &mut self.pickers[i].adding {
                        if ctrl {
                            sheet.link.clear();
                        } else {
                            sheet.link.pop();
                        }
                        sheet.error = None;
                    }
                }
                0x0d => self.add_link(i),
                0x56 if ctrl => {
                    if let Some(text) = overlays.get(i).and_then(|o| {
                        awl_platform::wallpaper_set::clipboard_text(o.hwnd, picker::LINK_LIMIT)
                    }) {
                        self.picker_text(i, text.trim());
                    }
                }
                _ => {}
            }
            return;
        }
        if let Some(name) = &mut self.pickers[i].renaming {
            match key {
                0x1b => self.pickers[i].renaming = None,
                0x0d => self.finish_rename(i),
                0x08 if ctrl => name.clear(),
                0x08 => {
                    name.pop();
                }
                0x56 if ctrl => {
                    if let Some(text) = overlays.get(i).and_then(|o| {
                        awl_platform::wallpaper_set::clipboard_text(o.hwnd, picker::NAME_LIMIT)
                    }) {
                        self.picker_text(i, text.trim());
                    }
                }
                _ => {}
            }
            return;
        }
        match key {
            0x1b => self.close(),
            0x08 if self.pickers[i].filter.is_empty() => self.states[i].set_picker(false),
            0x08 => {
                if ctrl {
                    self.pickers[i].filter.clear();
                } else {
                    self.pickers[i].filter.pop();
                }
                self.refilter(i);
            }
            _ => {
                let count = self.cards(i);
                if let Some(activate) = self.pickers[i]
                    .key(key, count)
                    .and_then(|a| self.library_activate(i, a))
                {
                    self.activate(i, activate);
                }
            }
        }
    }
    fn picker_pointer(
        &mut self,
        i: usize,
        kind: Kind,
        x: f32,
        y: f32,
        bounds: [f32; 4],
        overlays: &[Overlay],
    ) {
        let scale = overlays.get(i).map_or(1., |o| o.dpi as f32 / 96.);
        let count = self.cards(i);
        if matches!(kind, Kind::Down) {
            // Pressing anywhere saves a name being edited.
            self.finish_rename(i);
        }
        if self.pickers[i].adding.is_some() {
            let layout = picker::add_layout(bounds, scale);
            match kind {
                Kind::Down => {
                    if let Some(o) = overlays.get(i) {
                        input::begin(o.hwnd);
                    }
                    self.add_pressed[i] = Some(picker::add_hit(&layout, x, y));
                }
                Kind::Up => {
                    let Some(pressed) = self.add_pressed[i].take() else {
                        return;
                    };
                    let now = picker::add_hit(&layout, x, y);
                    if pressed != now {
                        return;
                    }
                    match now {
                        Some(AddTarget::ChooseFile) => self.choose_file(i, overlays),
                        Some(AddTarget::AddLink) => self.add_link(i),
                        Some(AddTarget::Close) => self.pickers[i].adding = None,
                        Some(AddTarget::Link) => {}
                        None => {
                            if !app_search::contains(layout.sheet, x, y) {
                                self.pickers[i].adding = None;
                            }
                        }
                    }
                }
                Kind::Cancel => self.add_pressed[i] = None,
                _ => {}
            }
            return;
        }
        match kind {
            Kind::Down => {
                if let Some(o) = overlays.get(i) {
                    input::begin(o.hwnd);
                }
                let clear = picker::clear_rect(picker::field_rect(bounds, scale), scale);
                if app_search::contains(clear, x, y) {
                    self.clear_filter(i);
                    return;
                }
                self.pickers[i].press(x);
            }
            Kind::Move => self.pickers[i].drag_to(x, count, scale),
            Kind::Up => {
                if let Some(activate) = self.pickers[i]
                    .release(x, y, bounds, count, scale)
                    .and_then(|a| self.library_activate(i, a))
                {
                    self.activate(i, activate);
                }
            }
            Kind::Cancel => self.pickers[i].cancel(count),
            _ => {}
        }
    }
    fn launch(&mut self, i: usize, index: usize, overlays: &[Overlay]) {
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
        // AWL_130.md: tool workers' results (each woke the loop once).
        for (i, t) in self.tools.iter_mut().enumerate() {
            changed |= t.poll() && self.states[i].tool.is_some();
        }
        if self.rates.take() {
            changed |= self.states.iter().any(|s| s.open && s.tool.is_some());
        }
        // AWL_147: Quick Browse replies and pictures.
        let mut log = std::mem::take(&mut self.quick_log);
        if self.quick.poll(&mut log) {
            changed |= self.states.iter().any(|s| s.open && s.browse);
        }
        // AWL_149: the extensions list and installs.
        if let Some(m) = &mut self.exts {
            if m.poll(&mut log) {
                changed |= self.states.iter().any(|s| s.open && s.extensions);
            }
        }
        self.quick_log = log;
        // Google's check passed in Awl Web: show the results.
        if self.quick.take_reopen() && !overlays.is_empty() {
            let i = self.browse_monitor.min(overlays.len() - 1);
            if !(self.states[i].open && self.states[i].browse) {
                self.open(i, overlays, OpenOrigin::Keyboard);
                self.enter_browse(i);
            }
            changed = true;
        }
        if self.library.poll() {
            changed |= self.states.iter().any(|s| s.open && s.picker);
        }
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
                        self.match_pins();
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
            // AWL_132: while the drawer's password field types and search is
            // closed, its keys belong to the drawer.
            if let Some(key) = drawer_route(
                self.drawer_typing,
                self.any_open(),
                &event,
                input::settled_focus_loss,
            ) {
                if key != DrawerKey::Ignored {
                    self.drawer_keys.push(key);
                }
                changed = true;
                continue;
            }
            match event {
                Event::Capture => {
                    self.capture_request = true;
                    changed = true;
                }
                Event::Toggle if self.frozen => {
                    // 1.16.1: Awl Capture is picking; the screen is frozen.
                }
                Event::Toggle if awl_platform::game_mode() => {
                    // AWL_110 game mode: the search key doesn't open search.
                }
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
                            if self.states[i].picker {
                                if app_search::contains(view.bounds, x as f32, y as f32)
                                    && self.pickers[i].adding.is_none()
                                {
                                    self.finish_rename(i);
                                    let count = self.cards(i);
                                    self.pickers[i].wheel(delta, count);
                                    changed = true;
                                }
                            } else if self.states[i].extensions
                                && app_search::contains(view.bounds, x as f32, y as f32)
                            {
                                let count = self.extension_rows(i);
                                let shown = self.extension_rows_shown(i);
                                if let Some(m) = &mut self.exts {
                                    m.scroll(if delta > 0 { -1 } else { 1 }, count, shown);
                                }
                                changed = true;
                            } else if self.states[i].settings
                                && app_search::contains(view.bounds, x as f32, y as f32)
                            {
                                self.states[i].settings_scroll(delta);
                                self.settings_pressed[i] = None;
                                changed = true;
                            } else if app_search::contains(view.bounds, x as f32, y as f32) {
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
                        if let Some(i) = overlays.iter().position(|o| o.hwnd.0 as usize == hwnd) {
                            let foreground = awl_platform::app_search::foreground();
                            self.focus_lost(i, foreground, overlays);
                        } else {
                            self.close();
                        }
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
                        if self.box_key(i, key, ctrl, overlays) {
                            changed = true;
                            continue;
                        }
                        if self.states[i].settings {
                            self.settings_key(i, key);
                            changed = true;
                            continue;
                        }
                        if self.states[i].calculator {
                            self.calculator_key(i, key);
                            changed = true;
                            continue;
                        }
                        if self.states[i].tool.is_some() {
                            self.tool_key(i, key, overlays);
                            changed = true;
                            continue;
                        }
                        if self.states[i].picker {
                            self.picker_key(i, key, ctrl, overlays);
                            changed = true;
                            continue;
                        }
                        if self.states[i].extensions {
                            self.extensions_key(i, key);
                            changed = true;
                            continue;
                        }
                        if self.states[i].browse {
                            self.browse_key(i, key, ctrl);
                            changed = true;
                            continue;
                        }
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
                            self.type_text(i, &text);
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
        if let Some(settings) = view.settings.clone().filter(|_| {
            self.states[i].open
                && self.states[i].settings
                && (inside || self.slider_drag[i].is_some())
        }) {
            if matches!(event.kind, Kind::Down)
                && input::begin(overlays[i].hwnd)
                && self.states[i].error.as_deref() == Some("Click search to type")
            {
                self.states[i].error = None;
            }
            self.settings_event(i, event.kind, x, y, &settings);
            return true;
        }
        if self.states[i].open
            && self.states[i].tool.is_some()
            && (inside || self.tools[i].dragging || self.tools[i].pressed.is_some())
        {
            if matches!(event.kind, Kind::Down)
                && input::begin(overlays[i].hwnd)
                && self.states[i].error.as_deref() == Some("Click search to type")
            {
                self.states[i].error = None;
            }
            self.tool_pointer(i, event.kind, x, y, overlays);
            return true;
        }
        let ext_pressed = self.exts.as_ref().is_some_and(|m| m.pressed.is_some());
        if self.states[i].open && self.states[i].extensions && (inside || ext_pressed) {
            if matches!(event.kind, Kind::Down)
                && input::begin(overlays[i].hwnd)
                && self.states[i].error.as_deref() == Some("Click search to type")
            {
                self.states[i].error = None;
            }
            self.extensions_pointer(i, event.kind, x, y);
            return true;
        }
        if self.states[i].open && self.states[i].browse && (inside || self.quick.pressed.is_some()) {
            if matches!(event.kind, Kind::Down)
                && input::begin(overlays[i].hwnd)
                && self.states[i].error.as_deref() == Some("Click search to type")
            {
                self.states[i].error = None;
            }
            self.browse_pointer(i, event.kind, x, y, overlays);
            return true;
        }
        if self.states[i].open
            && self.states[i].calculator
            && (inside || self.calc_pressed[i].is_some())
        {
            if matches!(event.kind, Kind::Down)
                && input::begin(overlays[i].hwnd)
                && self.states[i].error.as_deref() == Some("Click search to type")
            {
                self.states[i].error = None;
            }
            self.calculator_pointer(i, event.kind, x, y);
            return true;
        }
        if self.states[i].open
            && self.states[i].picker
            && (inside || self.pickers[i].dragging() || self.add_pressed[i].is_some())
        {
            let panel = view.picker.as_ref().map_or(view.bounds, |p| p.panel);
            self.picker_pointer(i, event.kind, x, y, panel, overlays);
            return true;
        }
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
        active |= self.states[i].wide.advance(dt);
        let scale = dpi as f32 / 96.;
        let picking = self.states[i].picker;
        let commands = app_search::command_filter(&self.states[i].query).is_some();
        if self.command_mode[i] != commands {
            // Rows switch between apps and commands: no motion across lists.
            self.command_mode[i] = commands;
            self.row_motion[i] = RowMotion::default();
            self.highlights[i] = Highlight::default();
            self.pressed[i] = None;
        }
        let rows = if self.states[i].growth.value > 0.
            && !picking
            && !self.states[i].settings
            && !self.states[i].calculator
            && self.states[i].tool.is_none()
            && !self.states[i].browse
            && !self.states[i].extensions
        {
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
            if !commands {
                v.pinned = v.rows.iter().map(|(index, _)| *index).filter(|i| self.pinned(*i)).collect();
            }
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
            if self.states[i].growth.active() {
                self.row_motion[i].snap_top(v);
            }
            active |= self.row_motion[i].update(v, dt);
            if let Some(calc) = &mut v.calculator {
                let state = &self.states[i].calc;
                v.query = state.expr.clone();
                calc.previous = state.previous.clone().unwrap_or_default();
                let (answer, error) = match (state.failed, state.answer()) {
                    (Some(e), _) | (None, Some(Err(e))) => (e.message().to_owned(), true),
                    (None, Some(Ok(a))) => (awl_core::calculator::format(a), false),
                    (None, None) => ("0".to_owned(), false),
                };
                // While typing, a half-written sum ("2×") shows no error yet.
                let typing = state.failed.is_none()
                    && state.answer() == Some(Err(awl_core::calculator::Error::Invalid));
                calc.answer = if typing { String::new() } else { answer };
                calc.error = error && !typing;
                calc.hovered = self.calc_hover[i];
                calc.pressed = self.calc_pressed[i];
            }
            if let Some(tool) = &mut v.tool {
                v.query = match &self.tools[i].search {
                    Some(f) => f.text.clone(),
                    None => self.tools[i].text.clone(),
                };
                tool.hint = self.tools[i].fill(tool, &self.rates);
            }
            // AWL_148: the box's caret and selection.
            v.mark = self
                .active_box(i)
                .filter(|id| matches!(*id, BOX_QUERY | BOX_CALC | BOX_TOOL | BOX_TOOL_FIND))
                .map(|id| self.box_mark(i, id, &v.query));
            if self.states[i].extensions {
                if let Some(m) = &self.exts {
                    let b = v.bounds.map(|x| x / scale);
                    let bottom = v.input[1] / scale - 12.;
                    v.extensions = Some(m.view(&self.states[i].query, [b[0], b[2], b[1], bottom], scale));
                }
            }
            if self.states[i].browse {
                let b = v.bounds.map(|x| x / scale);
                let input_top = v.input[1] / scale;
                let mut browse = awl_core::browse::BrowseView::layout(
                    &self.quick.model,
                    b[0],
                    b[2],
                    b[1] + 10.,
                    input_top - 12.,
                    scale,
                );
                browse.hovered = self.quick.hovered;
                browse.pressed = self.quick.pressed;
                v.browse = Some(browse);
            }
            if let Some(settings) = &mut v.settings {
                settings.on = self.hide_recordings;
                settings.capture_on = self.print_screen;
                settings.autostart_on = self.autostart_on;
                settings.recent_on = self.recent_on;
                settings.island_on = self.settings.island_always_on.unwrap_or(false);
                settings.island_top_on = self.settings.island_above_fullscreen.unwrap_or(false);
                settings.christmas_on = self.settings.christmas_lights.unwrap_or(true);
                settings.weather_editing = self.weather_edit.is_some();
                settings.weather_text = self
                    .weather_edit
                    .clone()
                    .or_else(|| self.settings.weather_location.clone())
                    .unwrap_or_default();
                settings.focus = self.settings_focus[i];
                settings.weather_mark = self
                    .weather_edit
                    .as_ref()
                    .map(|e| self.box_mark(i, BOX_WEATHER, e));
                for r in &mut settings.sliders {
                    let v = self.appearance.get(r.slider);
                    r.fraction = r.slider.fraction(v);
                    r.text = r.slider.text(v);
                }
                if self.settings_error && v.error.is_none() {
                    v.error = Some("Settings couldn't be loaded; using the default".into());
                }
            }
            if picking {
                active |= self.pickers[i].advance(dt);
                let (w, h) = (b.width as f32 / scale, b.height as f32 / scale);
                // Decided on the full-width panel, so it does not flip while
                // the section widens.
                let full = app_search::picker_panel(w, h, scale, 1.);
                let shown = self.shown(i);
                self.pickers[i].set_leading(picker::needs_both(shown.len(), full, scale));
                active |= self.pickers[i].active();
                if self.auto_apply(i) {
                    v.error = self.states[i].error.clone();
                }
                let panel = app_search::picker_panel(w, h, scale, self.states[i].wide.value);
                self.pickers[i].set_fit(picker::fit(panel, scale));
                let monitor = picker::monitor_label(i, b.x == 0 && b.y == 0);
                v.picker = Some(self.pickers[i].view_filtered(
                    panel,
                    &shown,
                    self.applied[i],
                    &monitor,
                    scale,
                ));
                if let (Some(picker), Some(id)) = (&mut v.picker, self.active_box(i)) {
                    let text = match id {
                        BOX_RENAME => self.pickers[i].renaming.clone().unwrap_or_default(),
                        BOX_LINK => self.pickers[i]
                            .adding
                            .as_ref()
                            .map(|a| a.link.clone())
                            .unwrap_or_default(),
                        _ => self.pickers[i].filter.clone(),
                    };
                    picker.mark = Some(self.box_mark(i, id, &text));
                }
            }
        } else {
            self.row_motion[i] = RowMotion::default();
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
        renderer.wallpaper_titles = self.library.titles.clone();
        renderer.wallpaper_thumbs = self.library.thumbs.clone();
    }
}

#[cfg(test)]
mod appearance_controller_tests {
    use super::*;
    use awl_core::appearance::{SLIDERS, Slider};
    /// CONFIG_SLIDERS.md gate C6 (no settings file: Search is built without
    /// the shell, so nothing is written and nothing is applied).
    #[test]
    fn config_sliders_focus_step_and_drag() {
        let mut search = Search::new(1, false).unwrap();
        let start = search.appearance_default(0.6);
        assert_eq!(start.frost, 0.6);
        search.states[0].show();
        search.states[0].text(">conf");
        search.action(0, Action::Command(5), &[]);
        assert!(search.states[0].settings);
        // Up/Down move the highlight and clamp.
        search.settings_key(0, 0x26);
        assert_eq!(search.settings_focus[0], 0);
        for _ in 0..app_search::SETTINGS_ROWS {
            search.settings_key(0, 0x28);
        }
        // 0.4.0: the Print Screen switch row is focus 1; 0.7.0: auto start
        // is focus 2; 1.1.0: recent apps is focus 3, so the last slider is
        // SLIDERS.len() + 3.
        // 1.2.0: Border outset is the last slider and Weather location
        // the last row.
        // 1.8.0: two island switches come before the sliders.
        // 2.2.0: Christmas lights is the last row, after it.
        assert_eq!(search.settings_focus[0], app_search::CHRISTMAS_ROW);
        search.settings_key(0, 0x26);
        assert_eq!(search.settings_focus[0], SLIDERS.len() + 6);
        assert_eq!(search.settings_focus[0], app_search::WEATHER_ROW);
        // Left/Right on the weather row change no slider.
        search.settings_key(0, 0x27);
        assert_eq!(search.take_appearance_change(), None);
        // Two up is Springiness.
        search.settings_key(0, 0x26);
        search.settings_key(0, 0x26);
        // Enter/Space only flip the switch on the switch row.
        search.settings_key(0, 0x0d);
        assert_eq!(search.take_recording_change(), None);
        // Left/Right step the highlighted slider (Springiness), save, report.
        search.settings_key(0, 0x25);
        let a = search.take_appearance_change().unwrap();
        assert!((a.springiness - 0.95).abs() < 1e-5);
        assert_eq!(search.take_appearance_change(), None, "reported once");
        search.settings_key(0, 0x27);
        assert_eq!(search.take_appearance_change().unwrap().springiness, 1.);
        search.settings_key(0, 0x27);
        assert_eq!(
            search.take_appearance_change().unwrap().springiness,
            1.,
            "clamps"
        );
        // On the switch row Left/Right do nothing; Enter flips it.
        for _ in 0..10 {
            search.settings_key(0, 0x26);
        }
        search.settings_key(0, 0x27);
        assert_eq!(search.take_appearance_change(), None);
        search.settings_key(0, 0x20);
        assert!(search.take_recording_change().is_some());
        // Press-drag-release on the Frost track: one change, at release.
        search.states[0].growth.advance(1.);
        let view = search.states[0].view(800., 600., 1., &[], false).unwrap();
        let settings = view.settings.unwrap();
        let frost = &settings.sliders[0];
        assert_eq!(frost.slider, Slider::Frost);
        let t = frost.track;
        let y = (frost.row[1] + frost.row[3]) / 2.;
        search.settings_event(0, Kind::Down, t[0], y, &settings);
        // 0.7.0: the first slider moved from focus 2 to 3 (auto-start row).
        assert_eq!(search.settings_focus[0], app_search::FIRST_SLIDER_ROW);
        assert_eq!(search.appearance.frost, 0.2, "set from the pointer");
        search.settings_event(0, Kind::Move, (t[0] + t[2]) / 2., y, &settings);
        assert!((search.appearance.frost - 0.6).abs() < 1e-5);
        assert_eq!(
            search.take_appearance_change(),
            None,
            "nothing while dragging"
        );
        // Outside the panel (far right, far below) the drag keeps tracking.
        search.settings_event(0, Kind::Move, t[2] + 500., y + 400., &settings);
        assert_eq!(search.appearance.frost, 1.);
        search.settings_event(0, Kind::Up, t[2] + 500., y + 400., &settings);
        let a = search.take_appearance_change().unwrap();
        assert_eq!(a.frost, 1.);
        assert_eq!(
            search.take_appearance_change(),
            None,
            "one change per release"
        );
        assert!(search.slider_drag[0].is_none());
        assert_eq!(
            search.take_recording_change(),
            None,
            "the drag never flips the switch"
        );
        // Hover highlights the row under the pointer (1.8.0: a row still
        // in view at 800x600, now that two island rows sit above the sliders).
        let row = settings.island_row;
        search.settings_event(
            0,
            Kind::Hover,
            row[0] + 4.,
            (row[1] + row[3]) / 2.,
            &settings,
        );
        assert_eq!(search.settings_focus[0], app_search::ISLAND_ROW);
        // Backspace and Esc as before.
        search.settings_key(0, 0x08);
        assert!(!search.states[0].settings && search.states[0].open);
        search.action(0, Action::Command(5), &[]);
        search.settings_key(0, 0x1b);
        assert!(!search.states[0].open);
    }

    #[test]
    fn config_print_screen_switch_flips_and_reports_once() {
        let mut search = Search::new(1, false).unwrap();
        assert!(search.print_screen_default());
        search.states[0].show();
        search.states[0].text(">conf");
        search.action(0, Action::Command(5), &[]);
        assert!(search.states[0].settings);
        search.settings_key(0, 0x28);
        assert_eq!(search.settings_focus[0], 1);
        search.settings_key(0, 0x0d);
        assert_eq!(search.take_print_screen_change(), Some(false));
        assert_eq!(search.take_print_screen_change(), None, "reported once");
        assert_eq!(
            search.take_recording_change(),
            None,
            "other switch untouched"
        );
        search.settings_key(0, 0x20);
        assert_eq!(search.take_print_screen_change(), Some(true));
        // Left/Right do nothing on a switch row.
        search.settings_key(0, 0x27);
        assert_eq!(search.take_appearance_change(), None);
        assert_eq!(search.take_print_screen_change(), None);
    }

    /// AWL_110 R5: the Recent switch is off by default, flips with
    /// Enter/Space on its row, is saved and is reported once.
    /// AWL_120 D5: typing a place on the Weather location row saves it.
    #[test]
    fn d5_config_weather_place_types_and_saves() {
        let mut search = Search::new(1, false).unwrap();
        search.states[0].show();
        search.states[0].text(">conf");
        search.action(0, Action::Command(5), &[]);
        assert!(search.states[0].settings);
        for _ in 0..app_search::WEATHER_ROW {
            search.settings_key(0, 0x28);
        }
        assert_eq!(search.settings_focus[0], app_search::WEATHER_ROW);
        // Typing: keydowns of letters and space don't clear the text.
        search.settings_key(0, 0x4c);
        search.type_text(0, "Lago");
        search.settings_key(0, 0x20);
        search.type_text(0, " x");
        search.settings_key(0, 0x08);
        search.settings_key(0, 0x08);
        search.type_text(0, "s");
        assert_eq!(search.weather_edit.as_deref(), Some("Lagos"));
        assert!(search.states[0].settings, "Backspace edits, not leaves");
        search.settings_key(0, 0x0d);
        assert_eq!(search.take_weather_change().as_deref(), Some("Lagos"));
        assert_eq!(search.take_weather_change(), None, "once");
        assert_eq!(search.weather_place().as_deref(), Some("Lagos"));
        // Enter again starts editing; Enter on an empty place clears it.
        search.settings_key(0, 0x0d);
        search.settings_key(0, 0x0d);
        assert_eq!(search.take_weather_change().as_deref(), Some(""));
        assert_eq!(search.weather_place(), None);
    }
    /// AWL_160 C3: Christmas lights are on when unset, flip on their row
    /// (keyboard and terminal), are saved, and are reported once.
    #[test]
    fn c3_config_christmas_switch_flips_and_reports_once() {
        let mut search = Search::new(1, false).unwrap();
        assert!(search.christmas_on() && !search.take_christmas_change());
        search.states[0].show();
        search.states[0].text(">conf");
        search.action(0, Action::Command(5), &[]);
        for _ in 0..app_search::CHRISTMAS_ROW {
            search.settings_key(0, 0x28);
        }
        assert_eq!(search.settings_focus[0], app_search::CHRISTMAS_ROW);
        search.settings_key(0, 0x0d);
        assert!(!search.christmas_on() && search.take_christmas_change());
        assert!(!search.take_christmas_change(), "reported once");
        assert_eq!(search.settings.christmas_lights, Some(false));
        search.term_config("christmas_lights", "off").unwrap();
        assert!(!search.take_christmas_change(), "already off");
        search.term_config("christmas_lights", "on").unwrap();
        assert!(search.christmas_on() && search.take_christmas_change());
        assert_eq!(search.term_config_value("christmas_lights"), "on");
        assert_eq!(search.take_recent_change(), None, "other switches untouched");
        // A click on its switch.
        search.states[0].growth.advance(1.);
        let view = search.states[0].view(800., 600., 1., &[], false).unwrap();
        let s = view.settings.unwrap();
        let (x, y) = (s.christmas_switch[0] + 4., (s.christmas_row[1] + s.christmas_row[3]) / 2.);
        search.settings_event(0, Kind::Down, x, y, &s);
        search.settings_event(0, Kind::Up, x, y, &s);
        assert!(!search.christmas_on() && search.take_christmas_change());
    }
    #[test]
    fn r5_config_recent_switch_flips_and_reports_once() {
        let mut search = Search::new(1, false).unwrap();
        assert!(!search.recent_default());
        search.states[0].show();
        search.states[0].text(">conf");
        search.action(0, Action::Command(5), &[]);
        assert!(search.states[0].settings);
        for _ in 0..app_search::RECENT_ROW {
            search.settings_key(0, 0x28);
        }
        assert_eq!(search.settings_focus[0], app_search::RECENT_ROW);
        search.settings_key(0, 0x0d);
        assert_eq!(search.take_recent_change(), Some(true));
        assert_eq!(search.take_recent_change(), None, "reported once");
        assert_eq!(search.settings.recent_apps, Some(true));
        assert_eq!(
            search.take_print_screen_change(),
            None,
            "other switches untouched"
        );
        search.settings_key(0, 0x20);
        assert_eq!(search.take_recent_change(), Some(false));
        assert_eq!(search.settings.recent_apps, Some(false));
    }
}

#[cfg(test)]
mod release_070_tests {
    use super::*;
    use awl_core::app_search::COMMANDS;
    use awl_core::calculator::Key;
    fn search() -> Search {
        let mut search = Search::new(1, false).unwrap();
        search.states[0].show();
        search.states[0].growth.advance(1.);
        search
    }
    fn run(search: &mut Search, name: &str) {
        let i = COMMANDS.iter().position(|c| c.name() == name).unwrap();
        search.states[0].query = ">".into();
        search.action(0, Action::Command(i), &[]);
    }
    /// The view as the app builds it (no overlay: a synthetic monitor).
    fn view(search: &mut Search) -> awl_core::app_search::View {
        let mut v = search.states[0].view(1600., 900., 1., &[], false).unwrap();
        v.calculator.as_mut().map(|c| c.previous.clear());
        search.views[0] = Some(v.clone());
        v
    }
    /// AWL_070.md H5: clicks and typing make the same sums; Enter answers;
    /// Backspace on empty goes back; Esc closes.
    #[test]
    fn h5_calculator_clicks_typing_and_leaving() {
        let mut s = search();
        s.states[0].growth.advance(1.);
        run(&mut s, "Calculator");
        assert!(s.states[0].calculator && s.states[0].open);
        let v = view(&mut s);
        let calc = v.calculator.unwrap();
        let click = |s: &mut Search, key: Key| {
            let r = calc.keys.iter().find(|(k, _)| *k == key).unwrap().1;
            let (x, y) = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
            s.calculator_pointer(0, Kind::Down, x, y);
            s.calculator_pointer(0, Kind::Up, x, y);
        };
        for k in [
            Key::Open,
            Key::Digit(2),
            Key::Add,
            Key::Digit(3),
            Key::Close,
            Key::Square,
        ] {
            click(&mut s, k);
        }
        let clicked = s.states[0].calc.expr.clone();
        s.calculator_key(0, 0x2e);
        assert_eq!(s.states[0].calc.expr, "");
        s.type_text(0, "(2+3)²");
        assert_eq!(s.states[0].calc.expr, clicked);
        // A press that leaves its key does nothing.
        let r = calc.keys[0].1;
        s.calculator_pointer(0, Kind::Down, r[0] + 2., r[1] + 2.);
        s.calculator_pointer(0, Kind::Up, r[0] - 50., r[1] - 50.);
        assert_eq!(s.states[0].calc.expr, clicked);
        s.calculator_key(0, 0x0d);
        assert_eq!(s.states[0].calc.expr, "25");
        assert_eq!(s.states[0].calc.previous.as_deref(), Some("(2+3)² ="));
        for _ in 0..2 {
            s.calculator_key(0, 0x08);
        }
        assert!(s.states[0].calculator, "still in the calculator");
        s.calculator_key(0, 0x08);
        assert!(
            !s.states[0].calculator && s.states[0].open,
            "back to commands"
        );
        run(&mut s, "Calculator");
        s.calculator_key(0, 0x1b);
        assert!(!s.states[0].open, "Esc closes");
    }
    /// AWL_070.md H6.
    #[test]
    fn h6_coming_soon() {
        let soon: Vec<&str> = COMMANDS
            .iter()
            .filter(|c| c.coming_soon())
            .map(|c| c.name())
            .collect();
        assert!(
            soon.is_empty(),
            "AWL_100.md: Update Awl works now; AWL_130.md: Compressor and Converter too; AWL_147.md: Quick Browse"
        );
        for name in soon {
            let mut s = search();
            run(&mut s, name);
            assert!(s.states[0].open);
            assert!(!s.states[0].settings && !s.states[0].calculator && !s.states[0].picker);
            assert_eq!(s.states[0].error, Some(format!("{name} is coming soon")));
        }
    }
    /// Poll the tool workers until `done` (test files only; no network).
    fn settle(s: &mut Search, done: impl Fn(&Search) -> bool) {
        let start = std::time::Instant::now();
        while !done(s) {
            assert!(start.elapsed().as_secs() < 60, "worker never finished");
            s.tools[0].poll();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
    fn click(s: &mut Search, r: [f32; 4]) {
        let (x, y) = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
        s.tool_pointer(0, Kind::Down, x, y, &[]);
        s.tool_pointer(0, Kind::Up, x, y, &[]);
    }
    fn texts(s: &mut Search) -> awl_core::tools::ToolView {
        let mut t = view(s).tool.unwrap();
        s.tools[0].fill(&mut t, &s.rates);
        t
    }
    /// AWL_130.md T1: both tools open from the command menu; Backspace on
    /// empty text goes back to the commands; Esc closes. Units typing and
    /// clicks; Currency with saved rates (no network).
    #[test]
    fn t1_tools_open_type_click_and_leave() {
        use awl_core::tools::{Tab, ToolKind};
        let mut s = search();
        for name in ["Compressor", "Converter"] {
            run(&mut s, name);
            assert!(s.states[0].open && s.states[0].error.is_none());
            assert!(s.states[0].tool.is_some(), "{name} opens");
            let v = view(&mut s);
            assert!(v.tool.is_some() && v.rows.is_empty() && !v.commands);
            s.tool_key(0, 0x08, &[]);
            assert!(
                s.states[0].tool.is_none() && s.states[0].open,
                "Backspace goes back"
            );
            assert!(view(&mut s).commands, "the command list is back");
        }
        run(&mut s, "Converter");
        assert_eq!(s.states[0].tool.unwrap().kind, ToolKind::Converter);
        assert_eq!(s.states[0].tool.unwrap().tab, Tab::Units);
        s.type_text(0, "5 km to mi");
        assert_eq!(texts(&mut s).headline, "5 km = 3.10686 mi");
        s.type_text(0, "x");
        assert!(texts(&mut s).warning);
        s.tool_key(0, 0x08, &[]);
        assert!(s.states[0].tool.is_some(), "Backspace deleted a character");
        // Arrows: the To unit steps.
        let t = texts(&mut s);
        click(&mut s, t.rows[2].next);
        assert_eq!(texts(&mut s).headline, "5 km = 2.69978 nmi");
        // Currency with rates already present: no fetch starts.
        s.rates.set(awl_core::tools::Rates::new(
            "2026-12-07".into(),
            vec![("USD".into(), 1.0865), ("GBP".into(), 0.8367)],
        ));
        let t = texts(&mut s);
        click(&mut s, t.tabs[1]);
        assert_eq!(s.states[0].tool.unwrap().tab, Tab::Currency);
        assert!(!s.rates.wanted(0), "fresh rates: no fetch");
        while s.tools[0].backspace(s.states[0].tool.unwrap()) {}
        s.type_text(0, "100");
        let t = texts(&mut s);
        assert_eq!(t.headline, "100.00 USD = 92.04 EUR");
        assert_eq!(t.detail, "Rates of 2026-12-07 · Rates by ExchangeRate-API");
        click(&mut s, t.rows[1].next);
        assert_eq!(texts(&mut s).headline, "100.00 USD = 77.01 GBP");
        // Keyboard: focus on the tab row, Right goes to Images.
        s.tools[0].focus = 0;
        s.tool_key(0, 0x27, &[]);
        assert_eq!(s.states[0].tool.unwrap().tab, Tab::Images);
        assert_eq!(texts(&mut s).button_text, "Choose an image");
        s.tool_key(0, 0x1b, &[]);
        assert!(!s.states[0].open, "Esc closes");
    }
    /// AWL_147 Q1 (app): Quick Browse opens wide with an empty box; Enter
    /// with no text doesn't search; with text (no Awl Web here) it ends
    /// with a message; Backspace on empty leaves for the command list; the
    /// layout is filled in the view.
    #[test]
    fn q1_quick_browse_keys() {
        let mut s = search();
        run(&mut s, "Quick Browse");
        assert!(s.states[0].browse && s.states[0].query.is_empty());
        let v = view(&mut s);
        assert!(v.rows.is_empty() && !v.commands);
        s.browse_key(0, 0x0d, false);
        assert_eq!(s.quick.model.asked, "", "an empty box doesn't search");
        s.type_text(0, "cats");
        assert_eq!(s.states[0].query, "cats");
        s.browse_key(0, 0x0d, false);
        assert_eq!(s.quick.model.asked, "cats");
        assert!(s.quick.model.status().unwrap().contains("Awl Web"));
        s.browse_key(0, 0x08, true);
        assert!(s.states[0].query.is_empty() && s.states[0].browse, "Ctrl+Backspace clears");
        s.browse_key(0, 0x08, false);
        assert!(!s.states[0].browse && s.states[0].open);
        assert!(view(&mut s).commands, "the command list is back");
        run(&mut s, "Quick Browse");
        s.browse_key(0, 0x1b, false);
        assert!(!s.states[0].open, "Esc closes");
    }
    /// AWL_147 C2: the capture review's file opens in its tool; the
    /// Converter opens on Images with the image chosen.
    #[test]
    fn c2_open_tool_with_a_file() {
        use awl_core::tools::{Tab, ToolKind};
        let dir = std::env::temp_dir().join(format!("awl-c2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("shot.png");
        std::fs::write(&png, b"not really a png").unwrap();
        let mut s = search();
        s.states[0].show();
        s.enter_tool(0, ToolKind::Converter, png.clone());
        let tool = s.states[0].tool.unwrap();
        assert_eq!((tool.kind, tool.tab), (ToolKind::Converter, Tab::Images));
        assert_eq!(s.tools[0].image.as_ref().map(|c| c.path.clone()), Some(png.clone()));
        s.enter_tool(0, ToolKind::Compressor, png.clone());
        assert_eq!(s.states[0].tool.unwrap().kind, ToolKind::Compressor);
        assert_eq!(s.tools[0].file.as_ref().map(|c| c.path.clone()), Some(png.clone()));
        assert!(s.tools[0].image.is_none(), "the tool was reset");
        s.tools[0].cancel();
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// AWL_149: the Extensions mode: the command opens it, the box filters,
    /// Tab switches tabs, Backspace on empty leaves for the command list.
    #[test]
    fn x4_extensions_mode() {
        let dir = std::env::temp_dir().join(format!("awl-x4m-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("midnight")).unwrap();
        std::fs::write(
            dir.join("midnight/extension.json"),
            r#"{"id":"midnight","name":"Midnight","version":"1.0.0","type":"visual","visual":{}}"#,
        )
        .unwrap();
        let fetch: super::super::extensions::Fetch =
            Arc::new(|_: &str, _: usize| Err("offline".to_string()));
        let mut s = search();
        s.set_extensions(super::super::extensions::Manager::new(dir.clone(), &[], Default::default(), fetch));
        s.enter_extensions(0);
        assert!(s.states[0].extensions && s.states[0].query.is_empty());
        assert_eq!(s.extension_rows(0), 1);
        s.type_text(0, "zzz");
        assert_eq!(s.extension_rows(0), 0, "the box filters");
        s.states[0].query.clear();
        s.extensions_key(0, 0x09);
        assert_eq!(s.exts.as_ref().unwrap().tab, awl_core::extensions::Tab::Browse);
        s.extensions_key(0, 0x08);
        assert!(!s.states[0].extensions && s.states[0].query == ">");
        assert!(s.take_extension_change().is_some(), "the first frame applies settings");
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// AWL_148 E3: each of Search's boxes edits at the caret; keys a box
    /// doesn't take still reach the view.
    #[test]
    fn e3_search_boxes() {
        const LEFT: u16 = 0x25;
        const HOME: u16 = 0x24;
        const DEL: u16 = 0x2E;
        let key = |s: &mut Search, k: u16, ctrl: bool| s.box_key(0, k, ctrl, &[]);
        // Search's own box.
        let mut s = search();
        s.type_text(0, "hello world");
        assert!(key(&mut s, LEFT, false) && key(&mut s, LEFT, false));
        s.type_text(0, "X");
        assert_eq!(s.states[0].query, "hello worXld");
        assert!(key(&mut s, HOME, false));
        s.type_text(0, "a");
        assert_eq!(s.states[0].query, "ahello worXld");
        let mark = |s: &Search| s.box_mark(0, BOX_QUERY, &s.states[0].query);
        assert_eq!(mark(&s).caret, 1, "drawn where it is");
        assert!(key(&mut s, 0x41, true), "Ctrl+A");
        assert_eq!(mark(&s).selection, Some((0, 13)));
        assert!(key(&mut s, 0x08, false));
        assert_eq!(s.states[0].query, "");
        assert!(!key(&mut s, 0x08, false), "Backspace on empty is the view's");
        assert!(!key(&mut s, 0x28, false), "Down is the view's");
        // The Calculator.
        s.states[0].set_calculator(true);
        s.type_text(0, "12+3");
        assert!(key(&mut s, LEFT, false));
        s.type_text(0, "4");
        assert_eq!(s.states[0].calc.expr, "12+43");
        assert!(key(&mut s, DEL, false), "Delete before the end deletes");
        assert_eq!(s.states[0].calc.expr, "12+4");
        assert!(!key(&mut s, DEL, false), "Delete at the end still clears (the view's)");
        s.states[0].set_calculator(false);
        // A tool's text: plain arrows are the tool's while it is empty.
        let mut s = search();
        run(&mut s, "Converter");
        assert!(!key(&mut s, LEFT, false), "empty: Left moves the tab");
        s.type_text(0, "5 km to m");
        assert!(key(&mut s, LEFT, false));
        s.type_text(0, "x");
        assert_eq!(s.tools[0].text, "5 km to xm");
        // Config's Weather location.
        let mut s = search();
        s.states[0].set_settings(true);
        s.settings_focus[0] = app_search::WEATHER_ROW;
        s.type_text(0, "Lagos");
        assert!(key(&mut s, HOME, false));
        s.type_text(0, "x");
        assert_eq!(s.weather_edit.as_deref(), Some("xLagos"));
        // The picker: plain arrows move the cards; the name and link edit.
        let mut s = search();
        s.states[0].set_picker(true);
        s.type_text(0, "ab");
        assert_eq!(s.pickers[0].filter, "ab");
        assert!(!key(&mut s, LEFT, false), "Left moves the cards");
        assert!(key(&mut s, LEFT, true), "Ctrl+Left moves the caret");
        s.type_text(0, "z");
        assert_eq!(s.pickers[0].filter, "zab");
        assert!(!key(&mut s, DEL, false) || !s.pickers[0].filter.is_empty());
        s.pickers[0].renaming = Some("Sea".into());
        assert!(key(&mut s, LEFT, false));
        s.type_text(0, "l");
        assert_eq!(s.pickers[0].renaming.as_deref(), Some("Sela"));
        s.pickers[0].renaming = None;
        s.pickers[0].adding = Some(Default::default());
        s.type_text(0, "steam/1");
        assert!(key(&mut s, HOME, false));
        s.type_text(0, "x");
        assert_eq!(s.pickers[0].adding.as_ref().unwrap().link, "xsteam/1");
    }
    /// The view with the tool's texts and matches, also stored for clicks.
    fn filled(s: &mut Search) -> awl_core::tools::ToolView {
        let mut v = view(s);
        let hint = {
            let tool = v.tool.as_mut().unwrap();
            s.tools[0].fill(tool, &s.rates)
        };
        let tool = v.tool.clone().unwrap();
        assert!(!hint.is_empty());
        s.views[0] = Some(v);
        tool
    }
    fn press(s: &mut Search, r: [f32; 4]) {
        let (x, y) = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
        s.tool_pointer(0, Kind::Down, x, y, &[]);
        s.tool_pointer(0, Kind::Up, x, y, &[]);
    }
    /// AWL_131.md A1: double-click a Choice row to type and pick.
    #[test]
    fn a1_type_to_find_in_tool_rows() {
        use awl_core::tools::{Category, unit_choices};
        let mut s = search();
        run(&mut s, "Converter");
        s.type_text(0, "2");
        let t = filled(&mut s);
        let from = t.rows[1].value_rect;
        press(&mut s, from);
        assert!(s.tools[0].search.is_none(), "one click does not search");
        press(&mut s, from);
        assert_eq!(
            s.tools[0].search.as_ref().map(|f| f.row),
            Some(1),
            "double-click searches"
        );
        s.type_text(0, "mi");
        assert_eq!(s.tools[0].text, "2", "the amount is untouched");
        let t = filled(&mut s);
        assert_eq!(t.searching, Some(1));
        assert_eq!(t.matches[0].0, "Miles (mi)");
        for (_, r) in &t.matches {
            assert!(
                r[0] >= t.display[0]
                    && r[2] <= t.display[2]
                    && r[1] >= t.display[1]
                    && r[3] <= t.display[3]
            );
        }
        s.tool_key(0, 0x0d, &[]);
        assert!(s.tools[0].search.is_none());
        let lengths = unit_choices(Category::Length);
        assert_eq!(lengths[s.tools[0].unit_from].0, "Miles (mi)");
        assert!(filled(&mut s).headline.starts_with("2 mi = "));
        // Down + Enter chooses the second match.
        let to = filled(&mut s).rows[2].value_rect;
        press(&mut s, to);
        press(&mut s, to);
        s.type_text(0, "me");
        let second = s.tools[0].matches(s.states[0].tool.unwrap(), &s.rates)[1];
        s.tool_key(0, 0x28, &[]);
        s.tool_key(0, 0x0d, &[]);
        assert_eq!(s.tools[0].unit_to, second);
        // A click on a match chooses it.
        press(&mut s, to);
        press(&mut s, to);
        s.type_text(0, "yard");
        let t = filled(&mut s);
        press(&mut s, t.matches[0].1);
        assert_eq!(lengths[s.tools[0].unit_to].0, "Yards (yd)");
        assert!(s.tools[0].search.is_none());
        // Esc cancels (search stays open); Backspace on empty cancels too.
        let before = s.tools[0].unit_to;
        press(&mut s, to);
        press(&mut s, to);
        s.type_text(0, "k");
        s.tool_key(0, 0x1b, &[]);
        assert!(s.tools[0].search.is_none() && s.states[0].open);
        assert_eq!(s.tools[0].unit_to, before);
        press(&mut s, to);
        press(&mut s, to);
        s.type_text(0, "k");
        s.tool_key(0, 0x08, &[]);
        assert!(s.tools[0].search.is_some());
        s.tool_key(0, 0x08, &[]);
        assert!(s.tools[0].search.is_none());
        assert!(s.states[0].tool.is_some(), "still in the Converter");
        assert_eq!(s.tools[0].unit_to, before);
        // Category search; formats on the Images tab.
        let cat = filled(&mut s).rows[0].value_rect;
        press(&mut s, cat);
        press(&mut s, cat);
        s.type_text(0, "temp");
        s.tool_key(0, 0x0d, &[]);
        assert_eq!(s.tools[0].category(), Category::Temperature);
        s.states[0].tool.as_mut().unwrap().tab = awl_core::tools::Tab::Images;
        let fmt = filled(&mut s).rows[1].value_rect;
        press(&mut s, fmt);
        press(&mut s, fmt);
        s.type_text(0, "tif");
        s.tool_key(0, 0x0d, &[]);
        assert_eq!(
            awl_core::tools::IMAGE_FORMATS[s.tools[0].format].name(),
            "TIFF"
        );
    }
    /// AWL_130.md T5/T6/T8 through the controller: a test file, the
    /// estimate, the slider, Compress, and the worker's message count.
    #[test]
    fn t5_compressor_end_to_end() {
        use super::super::tools::{Estimate, tests as files};
        let dir = files::scratch("ctl");
        let src = dir.join("report.csv");
        let data = files::text(6 * 1024 * 1024);
        std::fs::write(&src, &data).unwrap();
        let mut s = search();
        run(&mut s, "Compressor");
        assert_eq!(texts(&mut s).button_text, "Choose a file");
        s.tools[0].set_file(src.clone());
        settle(&mut s, |s| {
            matches!(s.tools[0].estimate, Estimate::Ready(_))
        });
        let t = texts(&mut s);
        assert!(t.headline.starts_with("6.0 MB → about "), "{}", t.headline);
        assert!(t.detail.contains("estimated from a sample"));
        // Drag the slider to the far left: level 1; release re-estimates.
        let track = t.rows[1].track;
        let y = (track[1] + track[3]) / 2.;
        s.tool_pointer(0, Kind::Down, track[0] + 1., y, &[]);
        assert_eq!(s.tools[0].level, 1);
        s.tool_pointer(0, Kind::Move, track[2] + 50., y, &[]);
        assert_eq!(s.tools[0].level, 9);
        s.tool_pointer(0, Kind::Up, track[2] + 50., y, &[]);
        assert_eq!(s.tools[0].estimate, Estimate::Working);
        settle(&mut s, |s| {
            matches!(s.tools[0].estimate, Estimate::Ready(_))
        });
        let Estimate::Ready(estimate) = s.tools[0].estimate else {
            unreachable!()
        };
        let before = s.tools[0].received;
        let t = texts(&mut s);
        click(&mut s, t.button.unwrap());
        assert!(s.tools[0].busy());
        settle(&mut s, |s| s.tools[0].outcome.is_some());
        let Some(Ok((path, bytes))) = s.tools[0].outcome.clone() else {
            panic!("{:?}", s.tools[0].outcome)
        };
        assert_eq!(path, dir.join("report.csv.zip"));
        let error = (estimate as f64 - bytes as f64).abs() / bytes as f64;
        assert!(error <= 0.15, "estimate {estimate} real {bytes}");
        assert!(
            s.tools[0].received - before <= 102,
            "T8: {} messages",
            s.tools[0].received - before
        );
        assert!(texts(&mut s).headline.starts_with("Saved report.csv.zip"));
        assert_eq!(std::fs::read(&src).unwrap(), data, "source unchanged");
        // Closing search during a job cancels it and leaves no output.
        let t = texts(&mut s);
        click(&mut s, t.button.unwrap());
        assert!(s.tools[0].busy());
        s.close();
        assert!(!s.tools[0].busy());
        let partial = dir.join("report.csv (2).zip");
        let start = std::time::Instant::now();
        while partial.exists() && start.elapsed().as_secs() < 30 {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(!partial.exists(), "a cancelled job removes its output");
        std::fs::remove_dir_all(&dir).unwrap();
    }
    /// AWL_100.md U4: Update Awl with a fake updater (no network).
    #[test]
    fn u4_update_command() {
        use crate::updater::Status;
        use std::sync::{Arc, Mutex};
        #[derive(Default)]
        struct Fake {
            started: usize,
            queue: Arc<Mutex<Vec<Status>>>,
        }
        impl super::Updates for Fake {
            fn start(&mut self) -> bool {
                self.started += 1;
                self.started == 1
            }
            fn take(&mut self) -> Vec<Status> {
                std::mem::take(&mut *self.queue.lock().unwrap())
            }
        }
        let queue = Arc::new(Mutex::new(Vec::new()));
        let mut s = search();
        s.updates = Box::new(Fake {
            started: 0,
            queue: queue.clone(),
        });
        assert!(!awl_core::app_search::Command::Update.coming_soon());
        run(&mut s, "Update Awl");
        assert!(s.states[0].open);
        assert_eq!(s.states[0].error.as_deref(), Some("Checking for updates…"));
        assert!(!s.poll_updates(), "nothing reported yet");
        for (status, text) in [
            (
                Status::UpToDate((1, 0, 0)),
                "Awl Flow is up to date (v1.0.0)",
            ),
            (Status::CheckFailed, "Couldn't check for updates"),
            (
                Status::Downloading((1, 0, 1)),
                "Downloading Awl Flow 1.0.1…",
            ),
            (Status::DownloadFailed, "Couldn't download the update"),
        ] {
            queue.lock().unwrap().push(status);
            assert!(s.poll_updates());
            assert_eq!(s.states[0].error.as_deref(), Some(text));
            assert!(!s.take_quit());
        }
        run(&mut s, "Update Awl");
        assert_eq!(
            s.states[0].error.as_deref(),
            Some("Already checking for updates…")
        );
        queue.lock().unwrap().push(Status::Installing);
        assert!(s.poll_updates());
        assert!(s.take_quit(), "the setup replaces Awl Flow: quit");
    }
    /// AWL_070.md H7 (fake store: no registry).
    #[test]
    fn h7_autostart_switch() {
        use awl_platform::autostart::Memory;
        let mut s = search();
        let mut store = Memory::default();
        store.values.insert("Other".into(), "x".into());
        // AWL_FLOW_RENAME.md N3: the value from before 0.8.0.
        store.values.insert("Awl-Rust-Dev".into(), "old".into());
        s.autostart = Box::new(store);
        assert_eq!(s.autostart_name, "Awl-Flow", "the app's default name");
        s.autostart_command = "\"C:\\a.exe\" --config \"C:\\c.toml\"".into();
        run(&mut s, "Config");
        assert!(s.states[0].settings && !s.autostart_on);
        // Keyboard: focus row 2, Enter turns it on, Space off.
        s.settings_key(0, 0x28);
        s.settings_key(0, 0x28);
        assert_eq!(s.settings_focus[0], app_search::AUTOSTART_ROW);
        s.settings_key(0, 0x0d);
        assert!(s.autostart_on);
        assert_eq!(
            s.autostart.get("Awl-Flow").unwrap().as_deref(),
            Some(s.autostart_command.as_str())
        );
        assert_eq!(
            s.autostart.get("Awl-Rust-Dev").unwrap(),
            None,
            "legacy removed"
        );
        assert_eq!(s.autostart.get("Other").unwrap().as_deref(), Some("x"));
        s.settings_key(0, 0x20);
        assert!(!s.autostart_on);
        assert_eq!(s.autostart.get("Awl-Flow").unwrap(), None);
        // Turning it off also removes a legacy value that came back.
        s.settings_key(0, 0x20);
        s.autostart.set("Awl-Rust-Dev", "old").unwrap();
        s.settings_key(0, 0x20);
        assert!(!s.autostart_on);
        assert_eq!(
            s.autostart.get("Awl-Rust-Dev").unwrap(),
            None,
            "legacy removed on off"
        );
        // A click on the row: press and release.
        let v = s.states[0].view(1600., 900., 1., &[], false).unwrap();
        let settings = v.settings.unwrap();
        let r = settings.autostart_row;
        let (x, y) = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
        s.settings_event(0, Kind::Down, x, y, &settings);
        s.settings_event(0, Kind::Up, x, y, &settings);
        assert!(s.autostart_on);
        assert!(s.take_recording_change().is_none() && s.take_print_screen_change().is_none());
        // The switch shows the store when Config opens.
        s.autostart = Box::new(Memory::default());
        s.settings_key(0, 0x08);
        run(&mut s, "Config");
        assert!(!s.autostart_on);
        // A failing store keeps the switch and says so.
        s.autostart = Box::new(Memory {
            fail: true,
            ..Default::default()
        });
        s.settings_focus[0] = app_search::AUTOSTART_ROW;
        s.settings_key(0, 0x0d);
        assert!(!s.autostart_on);
        assert_eq!(
            s.states[0].error.as_deref(),
            Some("Couldn't change auto start")
        );
    }
}

/// Which events belong to the drawer's password field: only those of the
/// overlay it types on, and only while search is closed.
pub fn drawer_route(
    owner: Option<usize>,
    search_open: bool,
    event: &Event,
    settled_loss: impl Fn(usize, usize) -> bool,
) -> Option<DrawerKey> {
    let owner = owner.filter(|_| !search_open)?;
    match event {
        Event::Char(h, v) if *h == owner => Some(DrawerKey::Char(*v)),
        Event::Key(h, k, ctrl) if *h == owner => Some(DrawerKey::Key(*k, *ctrl)),
        Event::FocusLost(h, session) if *h == owner => Some(if settled_loss(*h, *session) {
            DrawerKey::Lost
        } else {
            DrawerKey::Ignored
        }),
        Event::Focused(h, ..) | Event::Scroll(h, ..) if *h == owner => Some(DrawerKey::Ignored),
        _ => None,
    }
}

/// AWL_148: Search's text boxes (a caret follows one at a time).
const BOX_QUERY: u8 = 1;
const BOX_CALC: u8 = 2;
const BOX_TOOL: u8 = 3;
const BOX_TOOL_FIND: u8 = 4;
const BOX_WEATHER: u8 = 5;
const BOX_FILTER: u8 = 6;
const BOX_RENAME: u8 = 7;
const BOX_LINK: u8 = 8;

/// A key for the drawer's Wi-Fi password field (AWL_132.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawerKey {
    /// One UTF-16 unit (a surrogate pair arrives as two).
    Char(u16),
    Key(u16, bool),
    /// Windows moved the keyboard to another window.
    Lost,
    Ignored,
}

#[cfg(test)]
mod freeze_tests {
    use super::*;
    /// 1.16.1 F1: while Awl Capture picks, Search closes, and its key and
    /// the edge don't open it; unfrozen, it opens again.
    #[test]
    fn f1_capture_freezes_search() {
        let mut s = Search::new(1, true).unwrap();
        s.states[0].show();
        assert!(s.set_frozen(true), "open search closes");
        assert!(!s.any_open());
        assert!(!s.set_frozen(true), "nothing more to close");
        let tracker = awl_platform::tracking::Tracker::default();
        assert!(!s.observe_edge(&[], &tracker), "the edge doesn't open it");
        assert!(!s.set_frozen(false));
        assert!(!s.frozen);
    }
}
