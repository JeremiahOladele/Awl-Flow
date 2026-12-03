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
        assert_eq!(search.matches(0), vec![0, 1, 2, 3, 4, 5, 6, 7]);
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
        search.action(0, Action::Command(6), &[]);
        assert_eq!(search.ran, Some(Command::Update));
        // AWL_100.md U4: it checks for updates (no updater in this test).
        assert!(search.states[0].open);
        assert_eq!(
            search.states[0].error.as_deref(),
            Some("Already checking for updates…")
        );
        assert!(!search.take_quit());
        search.action(0, Action::Command(7), &[]);
        assert_eq!(search.ran, Some(Command::Quit));
        assert!(search.take_quit());
        assert!(!search.take_quit(), "reported once");
        // Quick Browse is a stub (QUICK_BROWSE_AND_SLIDER_ICONS.md gate 2).
        search.action(0, Action::Command(4), &[]);
        assert_eq!(search.ran, Some(Command::QuickBrowse));
        assert!(search.states[0].open && !search.states[0].settings);
        assert_eq!(
            search.states[0].error.as_deref(),
            Some("Quick Browse is coming soon")
        );
        // Backspace past the prefix returns to the app list.
        for _ in 0..5 {
            search.states[0].backspace();
        }
        assert_eq!(search.states[0].query, "");
        assert_eq!(search.matches(0), vec![1, 0]);
        assert!(before == search.preferences);
        assert!(!search.hidden_view[0]);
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
    /// The effective "hide from recordings" choice: the saved one, else
    /// `default` (from the frost source). Main applies it at startup.
    pub fn recording_default(&mut self, default: bool) -> bool {
        self.hide_recordings = self.settings.hide_from_recordings.unwrap_or(default);
        self.hide_recordings
    }
    /// The effective appearance: saved values over the defaults (`config_frost`
    /// is the config file's border tint). Main applies it at startup.
    pub fn appearance_default(&mut self, config_frost: f32) -> awl_core::appearance::Appearance {
        let mut a = awl_core::appearance::Appearance::defaults(config_frost);
        for slider in awl_core::appearance::SLIDERS {
            if let Some(v) = self.settings.slider(slider) {
                a.set(slider, v);
            }
        }
        self.appearance = a;
        a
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
        let first = app_search::FIRST_SLIDER_ROW;
        let switch_at = if on_switch {
            Some(0)
        } else if on_capture {
            Some(1)
        } else if on_autostart {
            Some(app_search::AUTOSTART_ROW)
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
                        _ => self.toggle_autostart(i),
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
            // The Config view takes no typing.
        } else if self.states[i].calculator {
            self.states[i].calc.type_text(text);
        } else if self.states[i].picker {
            self.picker_text(i, text);
        } else {
            self.states[i].text(text);
        }
    }
    fn settings_key(&mut self, i: usize, key: u16) {
        let focus = self.settings_focus[i];
        match key {
            0x1b => self.close(),
            0x08 => self.states[i].set_settings(false),
            0x0d | 0x20 if focus == 0 => self.toggle_recordings(i),
            0x0d | 0x20 if focus == 1 => self.toggle_print_screen(i),
            0x0d | 0x20 if focus == app_search::AUTOSTART_ROW => self.toggle_autostart(i),
            0x26 => self.settings_focus[i] = focus.saturating_sub(1),
            0x28 => self.settings_focus[i] = (focus + 1).min(app_search::SETTINGS_ROWS - 1),
            0x25 | 0x27 if focus >= app_search::FIRST_SLIDER_ROW => {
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
    /// Whether Quit Awl was run since the last call.
    pub fn take_quit(&mut self) -> bool {
        std::mem::take(&mut self.quit)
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
            if let Some(entry) = current {
                let card = self.pickers[i].card(entry);
                let cards = self.cards(i);
                self.pickers[i].snap(card, cards);
            }
        }
    }
    /// Cards in the row: the wallpapers, "+" at the end, and a second "+"
    /// first once the row is wider than the screen.
    fn cards(&self, i: usize) -> usize {
        self.library.count() + 1 + self.pickers[i].leading() as usize
    }
    /// Apply the wallpaper the row has come to rest on, once
    /// (WALLPAPER_PICKER.md "switch on selection"). Returns true on a change.
    pub(crate) fn auto_apply(&mut self, i: usize) -> bool {
        if self.pickers[i].renaming.is_some() || self.pickers[i].adding.is_some() {
            return false;
        }
        let Some(entry) = self.pickers[i].settled(self.cards(i)) else {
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
        let Some(entry) = self.pickers[i].entry(self.pickers[i].selected, cards) else {
            return;
        };
        if let Err(e) = self.library.rename(entry, &name) {
            self.states[i].error = Some(e);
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
        let remaining = self.library.count();
        self.pickers[i].removed(entry, remaining);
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
            0x08 => self.states[i].set_picker(false),
            _ => {
                let count = self.cards(i);
                if let Some(activate) = self.pickers[i].key(key, count) {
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
                self.pickers[i].press(x);
            }
            Kind::Move => self.pickers[i].drag_to(x, count, scale),
            Kind::Up => {
                if let Some(activate) = self.pickers[i].release(x, y, bounds, count, scale) {
                    self.activate(i, activate);
                }
            }
            Kind::Cancel => self.pickers[i].cancel(count),
            _ => {}
        }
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
                Event::Capture => {
                    self.capture_request = true;
                    changed = true;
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
                        if self.states[i].picker {
                            self.picker_key(i, key, ctrl, overlays);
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
            if let Some(settings) = &mut v.settings {
                settings.on = self.hide_recordings;
                settings.capture_on = self.print_screen;
                settings.autostart_on = self.autostart_on;
                settings.focus = self.settings_focus[i];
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
                self.pickers[i].set_leading(picker::needs_both(self.library.count(), full, scale));
                active |= self.pickers[i].active();
                if self.auto_apply(i) {
                    v.error = self.states[i].error.clone();
                }
                let panel = app_search::picker_panel(w, h, scale, self.states[i].wide.value);
                self.pickers[i].set_fit(picker::fit(panel, scale));
                v.picker = Some(self.pickers[i].view(panel, self.cards(i), scale));
            }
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
        for _ in 0..10 {
            search.settings_key(0, 0x28);
        }
        // 0.4.0: the Print Screen switch row is focus 1; 0.7.0: auto start
        // is focus 2, so the last slider is SLIDERS.len() + 2.
        assert_eq!(search.settings_focus[0], SLIDERS.len() + 2);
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
        // Hover highlights the row under the pointer.
        let speed = &settings.sliders[2];
        search.settings_event(
            0,
            Kind::Hover,
            speed.row[0] + 4.,
            (speed.row[1] + speed.row[3]) / 2.,
            &settings,
        );
        assert_eq!(search.settings_focus[0], app_search::FIRST_SLIDER_ROW + 2);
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
        assert_eq!(
            soon,
            ["Compressor", "Converter", "Quick Browse"],
            "AWL_100.md: Update Awl works now"
        );
        for name in soon {
            let mut s = search();
            run(&mut s, name);
            assert!(s.states[0].open);
            assert!(!s.states[0].settings && !s.states[0].calculator && !s.states[0].picker);
            assert_eq!(s.states[0].error, Some(format!("{name} is coming soon")));
        }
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
