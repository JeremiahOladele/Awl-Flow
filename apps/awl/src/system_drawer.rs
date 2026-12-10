//! Right-edge system drawer wiring (RIGHT_SYSTEM_PANEL.md slice 2).
//!
//! Routes pointer events for the slim volume/brightness controls and the drawer
//! through one arbitration path, so a pull or a cancel can never write a device
//! level. Every side effect goes through [`Devices`]; the app passes [`Windows`],
//! tests pass a recording fake. Geometry comes from `awl_core::system_panel`.
use awl_core::notification_list::{self as list, ListHit, ListLayout};
use awl_core::panel_pages::{
    self as pages, ConnectRequest, Page, PageHit, PageLayout, PageView, ProjectEffect, ProjectPage,
    Topology, WifiEffect, WifiPage,
};
use awl_core::{
    quick_controls,
    system_panel::*,
    system_status::{Battery, Radio, Snapshot, Wifi},
};
use awl_platform::pointer::Kind;
use std::{collections::HashMap, path::PathBuf, sync::Arc};

/// One-shot radio confirmation deadline.
pub const RADIO_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

/// Device side effects. Automated tests must only ever use a fake.
pub trait Devices {
    fn level(&mut self, monitor: usize, lane: usize, value: u8);
    fn radio(&mut self, effect: Effect);
    /// Read-only notification access state (NOTIFICATION_ACCESS.md).
    fn notification_access(&mut self) -> NotificationAccess;
    /// Explicit click: ask Windows for notification access.
    fn request_notification_access(&mut self);
    /// Start one background read of the current notifications.
    fn load_notifications(&mut self);
    /// Explicit click: remove every notification from Windows.
    fn clear_notifications(&mut self);
    /// Explicit click: remove one notification from Windows.
    fn remove_notification(&mut self, id: u32);
    /// Subscribe to change events; returns whether it holds.
    fn watch_notifications(&mut self) -> bool;
    /// AWL_132 Wi-Fi page: one scan request (the list arrives later).
    fn wifi_scan(&mut self);
    /// Explicit Connect: Ok(profile made for this attempt) or refused.
    fn wifi_connect(&mut self, request: ConnectRequest) -> Result<Option<String>, ()>;
    fn wifi_disconnect(&mut self);
    /// Delete a profile Awl made for a failed attempt.
    fn wifi_forget(&mut self, profile: &str);
    /// Arm the one-shot connect deadline wake.
    fn wifi_deadline(&mut self);
    /// AWL_132 Project page: read the current display mode (read only).
    fn display_mode(&mut self) -> Option<(Topology, u32)>;
    /// Explicit click: switch the display mode (result arrives later).
    fn display_apply(&mut self, t: Topology);
}

/// One-shot Wi-Fi connect deadline.
pub const CONNECT_TIMEOUT: std::time::Duration =
    std::time::Duration::from_secs(pages::CONNECT_SECONDS);

/// State shared by every monitor: slots, radio toggles, notification feed.
pub struct Shared {
    pub slots: Slots,
    pub load: LoadOutcome,
    path: Option<PathBuf>,
    pub toggles: [RadioToggle; 4],
    deadlines: [Option<std::time::Instant>; 4],
    pub feed: Feed,
    pub save_error: bool,
    /// Apps whose notification card is expanded.
    pub expanded: Vec<String>,
    /// App logos (premultiplied BGRA, square), in memory only.
    pub logos: HashMap<String, Arc<[u8]>>,
    /// A load is running; `reload` queues exactly one more.
    loading: bool,
    reload: bool,
    watching: bool,
    /// Swipes in progress: (notification id, seconds since the click).
    pub leaving: Vec<(u32, f64)>,
    /// Clear all in progress: seconds since the click.
    pub falling: Option<f64>,
    /// Removed here but maybe not yet in Windows: filtered from reloads.
    removed: Vec<u32>,
    /// AWL_132 pages (one Wi-Fi adapter and one display layout for all monitors).
    pub wifi: WifiPage,
    pub project: ProjectPage,
    wifi_deadline: Option<std::time::Instant>,
    /// Pending high surrogate of a typed character.
    high: Option<u16>,
    /// AWL_150: game extensions that are on (buttons after Runner and
    /// Snake), and every game's saved best score.
    pub games: Vec<GameExt>,
    pub scores: super::high_scores::HighScores,
}
/// AWL_150: a game extension on the drawer's idle scene.
#[derive(Clone, Debug)]
pub struct GameExt {
    pub id: String,
    pub template: awl_core::extensions::Template,
    pub pace: f64,
    pub skin: Arc<awl_core::extensions::Skin>,
    /// AWL_155: a custom game's program.
    pub custom: Option<Arc<awl_core::game_maker::Program>>,
}
impl Shared {
    pub fn default_path() -> Option<PathBuf> {
        std::env::var_os("LOCALAPPDATA").map(|p| Slots::path(std::path::Path::new(&p)))
    }
    pub fn load(path: Option<PathBuf>) -> Self {
        let (slots, load) = path
            .as_deref()
            .map_or((Slots::default(), LoadOutcome::Missing), Slots::load);
        Self {
            slots,
            load,
            path,
            toggles: [
                RadioToggle::new(RadioKind::Wifi),
                RadioToggle::new(RadioKind::Bluetooth),
                RadioToggle::new(RadioKind::Cellular),
                RadioToggle::new(RadioKind::Hotspot),
            ],
            deadlines: [None; 4],
            feed: Feed::default(),
            save_error: false,
            expanded: Vec::new(),
            logos: HashMap::new(),
            loading: false,
            reload: false,
            watching: false,
            leaving: Vec::new(),
            falling: None,
            removed: Vec::new(),
            wifi: WifiPage::default(),
            project: ProjectPage::default(),
            wifi_deadline: None,
            high: None,
            games: Vec::new(),
            scores: Default::default(),
        }
    }
    /// Start the swipe of one notification (explicit delete click).
    pub fn dismiss(&mut self, id: u32) {
        if self.falling.is_none() && !self.leaving.iter().any(|(i, _)| *i == id) {
            self.leaving.push((id, 0.));
        }
    }
    /// Advance swipes and the fall; finished ones reach Windows. Returns
    /// whether any motion is still running (no frames are needed otherwise).
    pub fn advance_list(&mut self, dt: f64, dev: &mut impl Devices) -> bool {
        let dt = dt.max(0.);
        for (_, t) in &mut self.leaving {
            *t += dt;
        }
        let (done, running): (Vec<_>, Vec<_>) = self
            .leaving
            .drain(..)
            .partition(|(_, t)| *t >= list::LEAVE_SECONDS);
        self.leaving = running;
        for (id, _) in done {
            self.feed.remove(id);
            self.removed.push(id);
            dev.remove_notification(id);
        }
        if let Some(t) = self.falling.as_mut() {
            *t += dt;
            if *t >= list::FALL_SECONDS {
                self.falling = None;
                let ids: Vec<u32> = self
                    .feed
                    .groups()
                    .iter()
                    .flat_map(|g| g.entries.iter().map(|e| e.id))
                    .collect();
                self.removed.extend(ids);
                self.feed.clear();
                self.expanded.clear();
                dev.clear_notifications();
            }
        }
        !self.leaving.is_empty() || self.falling.is_some()
    }
    /// The layout input for every card: entry swipe times and expansion.
    pub fn group_specs(&self) -> Vec<list::GroupSpec> {
        self.feed
            .groups()
            .iter()
            .map(|g| list::GroupSpec {
                leave: g
                    .entries
                    .iter()
                    .map(|e| {
                        self.leaving
                            .iter()
                            .find(|(id, _)| *id == e.id)
                            .map(|(_, t)| *t)
                    })
                    .collect(),
                expanded: self.expanded.iter().any(|a| a == g.app),
            })
            .collect()
    }
    /// Start a load, or queue one if a load is running (never more than one).
    pub fn load_notifications(&mut self, dev: &mut impl Devices) {
        if !self.feed.allowed() {
            return;
        }
        if self.loading {
            self.reload = true;
            return;
        }
        if self.feed.state() == FeedState::Allowed {
            self.feed.loading();
        }
        if !self.watching {
            self.watching = dev.watch_notifications();
        }
        self.loading = true;
        dev.load_notifications();
    }
    /// A finished load: replace the list (or show unavailable on failure).
    pub fn notifications_loaded(
        &mut self,
        result: Result<(Vec<Notification>, HashMap<String, Arc<[u8]>>), ()>,
        dev: &mut impl Devices,
    ) {
        self.loading = false;
        match result {
            Ok((mut entries, logos)) => {
                self.logos.extend(logos);
                // Ids Windows no longer lists are confirmed gone.
                self.removed
                    .retain(|id| entries.iter().any(|e| e.id == *id));
                entries.retain(|e| !self.removed.contains(&e.id));
                self.feed.replace(entries);
                let apps: Vec<String> = self
                    .feed
                    .groups()
                    .iter()
                    .map(|g| g.app.to_owned())
                    .collect();
                self.expanded.retain(|a| apps.contains(a));
            }
            Err(()) if self.feed.allowed() => self.feed.set_unready(FeedState::Unavailable),
            Err(()) => {}
        }
        if std::mem::take(&mut self.reload) {
            self.load_notifications(dev);
        }
    }
    /// Flip one app card between collapsed and expanded.
    pub fn toggle_expanded(&mut self, app: &str) {
        if let Some(i) = self.expanded.iter().position(|a| a == app) {
            self.expanded.remove(i);
        } else {
            self.expanded.push(app.to_owned());
        }
    }
    fn index(kind: RadioKind) -> usize {
        match kind {
            RadioKind::Wifi => 0,
            RadioKind::Bluetooth => 1,
            RadioKind::Cellular => 2,
            RadioKind::Hotspot => 3,
        }
    }
    /// Actual radio states from the status watcher (the only confirmation source).
    pub fn status(&mut self, snapshot: &Snapshot) {
        self.toggles[0].state_changed(wifi_radio(snapshot.wifi));
        self.toggles[1].state_changed(snapshot.bluetooth);
        self.toggles[2].state_changed(snapshot.cellular);
        self.toggles[3].state_changed(snapshot.hotspot);
        for i in 0..4 {
            if !matches!(self.toggles[i].state(), ToggleState::Applying { .. }) {
                self.deadlines[i] = None;
            }
        }
    }
    fn effects(&mut self, effects: Vec<Effect>, dev: &mut impl Devices) {
        for e in effects {
            if let Effect::ArmTimeout(kind) = e {
                self.deadlines[Self::index(kind)] = Some(std::time::Instant::now() + RADIO_TIMEOUT);
            }
            dev.radio(e);
        }
    }
    pub fn access(&mut self, kind: RadioKind, access: Access, dev: &mut impl Devices) {
        let effects = self.toggles[Self::index(kind)].access(access);
        self.effects(effects, dev);
    }
    pub fn queued(&mut self, kind: RadioKind, queued: bool) {
        self.toggles[Self::index(kind)].set_result(queued);
    }
    /// Expire confirmation deadlines that have passed; returns true if any did.
    pub fn expire(&mut self, now: std::time::Instant) -> bool {
        let mut changed = false;
        for i in 0..4 {
            if self.deadlines[i].is_some_and(|d| now >= d) {
                self.deadlines[i] = None;
                self.toggles[i].timeout();
                changed = true;
            }
        }
        changed
    }
    /// Expire the Wi-Fi connect deadline (AWL_132); true if it fired.
    pub fn expire_wifi(&mut self, now: std::time::Instant, dev: &mut impl Devices) -> bool {
        if self.wifi_deadline.is_some_and(|d| now >= d) {
            self.wifi_deadline = None;
            let fx = self.wifi.deadline();
            self.wifi_effects(fx, dev);
            return true;
        }
        false
    }
    /// Carry out Wi-Fi page effects. Returns true if the drawer should close
    /// (a Windows Settings page opened).
    pub fn wifi_effects(&mut self, effects: Vec<WifiEffect>, dev: &mut impl Devices) -> bool {
        let mut close = false;
        for e in effects {
            match e {
                WifiEffect::Scan => dev.wifi_scan(),
                WifiEffect::Connect(request) => {
                    let started = dev.wifi_connect(request);
                    let more = self.wifi.started(started);
                    close |= self.wifi_effects(more, dev);
                }
                WifiEffect::Disconnect => dev.wifi_disconnect(),
                WifiEffect::Forget(profile) => dev.wifi_forget(&profile),
                WifiEffect::OpenSettings(uri) => {
                    dev.radio(Effect::OpenSettings(uri));
                    close = true;
                }
                // Native focus follows `wifi.typing` (main keeps it in step).
                WifiEffect::Typing(_) => {}
                WifiEffect::ArmDeadline => {
                    self.wifi_deadline = Some(std::time::Instant::now() + CONNECT_TIMEOUT);
                    dev.wifi_deadline();
                }
                WifiEffect::Toggle => close |= self.run(Action::Toggle(RadioKind::Wifi), dev),
            }
        }
        if !self.wifi.busy() {
            self.wifi_deadline = None;
        }
        close
    }
    /// A Wi-Fi backend result (list, attempt end, disconnect).
    pub fn wifi_outcome(&mut self, outcome: awl_platform::wifi::Outcome, dev: &mut impl Devices) {
        use awl_platform::wifi::Outcome;
        let fx = match outcome {
            Outcome::Listed(result) => self.wifi.listed(result),
            Outcome::Finished { ssid, ok } => self.wifi.finished(&ssid, ok),
            Outcome::Disconnected => self.wifi.disconnected(),
        };
        self.wifi_effects(fx, dev);
    }
    /// The actual Wi-Fi radio state, while a Wi-Fi page is open.
    pub fn wifi_radio(&mut self, dev: &mut impl Devices) {
        let on = self.toggles[0].actual() == Radio::On;
        let fx = self.wifi.radio(on);
        self.wifi_effects(fx, dev);
    }
    /// A key for the password field. Returns true if the drawer should close.
    pub fn wifi_key(&mut self, key: crate::app_search::DrawerKey, dev: &mut impl Devices) -> bool {
        use crate::app_search::DrawerKey;
        match key {
            DrawerKey::Char(v) => {
                if (0xd800..=0xdbff).contains(&v) {
                    self.high = Some(v);
                } else {
                    let text = match self.high.take() {
                        Some(h) => String::from_utf16_lossy(&[h, v]),
                        None => String::from_utf16_lossy(&[v]),
                    };
                    self.wifi.char(&text);
                }
                false
            }
            DrawerKey::Key(k, ctrl) => {
                let fx = self.wifi.key(k, ctrl, awl_platform::shift_down());
                self.wifi_effects(fx, dev)
            }
            DrawerKey::Lost => {
                self.wifi.focus_lost();
                false
            }
            DrawerKey::Ignored => false,
        }
    }
    /// Project page effects.
    fn project_effects(&mut self, effects: Vec<ProjectEffect>, dev: &mut impl Devices) {
        for e in effects {
            match e {
                ProjectEffect::Read => {
                    let state = dev.display_mode();
                    self.project.state(state);
                }
                ProjectEffect::Apply(t) => dev.display_apply(t),
            }
        }
    }
    /// A display mode switch finished.
    pub fn project_applied(&mut self, ok: bool, dev: &mut impl Devices) {
        let fx = self.project.applied(ok);
        self.project_effects(fx, dev);
    }
    /// Run a drawer action. Returns true if the drawer should close.
    pub fn run(&mut self, action: Action, dev: &mut impl Devices) -> bool {
        match action {
            Action::None => false,
            Action::SlotsChanged => {
                self.save_error = self
                    .path
                    .as_deref()
                    .is_some_and(|p| self.slots.save(p).is_err());
                false
            }
            Action::Toggle(kind) => {
                let t = &mut self.toggles[Self::index(kind)];
                let effects = if t.fallback_uri().is_some() {
                    t.open_settings()
                } else {
                    t.click()
                };
                let opens = effects.iter().any(|e| matches!(e, Effect::OpenSettings(_)));
                self.effects(effects, dev);
                opens
            }
            Action::OpenSettings(uri) => {
                dev.radio(Effect::OpenSettings(uri));
                true
            }
            // Pages are per monitor: `Monitor::run` opens them.
            Action::OpenPage(_) => false,
            Action::ClearNotifications => {
                // The cards fall out of view first; Windows is cleared when
                // the fall ends (`advance_list`).
                if self.feed.allowed() && !self.feed.is_empty() && self.falling.is_none() {
                    self.leaving.clear();
                    self.falling = Some(0.);
                }
                let _ = dev;
                false
            }
            Action::RequestNotificationAccess => {
                // One request at a time; a click while asking does nothing.
                if self.feed.state() == FeedState::Ask {
                    self.feed.asking();
                    dev.request_notification_access();
                }
                false
            }
            Action::RefreshNotifications => {
                if self.feed.state() != FeedState::Asking {
                    let access = dev.notification_access();
                    // Allowed and already listed: reload without dropping the list.
                    if !(access == NotificationAccess::Allowed && self.feed.allowed()) {
                        self.feed.set_access(access);
                    }
                    self.load_notifications(dev);
                }
                false
            }
        }
    }
    /// A completed notification access request (or the startup read).
    pub fn notification_outcome(&mut self, access: NotificationAccess, dev: &mut impl Devices) {
        self.feed.set_access(access);
        self.load_notifications(dev);
    }
    pub fn value(&self, s: Setting, snapshot: &Snapshot, levels: [Option<u8>; 2]) -> Value {
        let toggle = |t: &RadioToggle, status: Option<&'static str>| Value::Toggle {
            status,
            actual: t.actual(),
            busy: matches!(
                t.state(),
                ToggleState::Requesting { .. } | ToggleState::Applying { .. }
            ),
            fallback: t.state() == ToggleState::Fallback,
        };
        let percent =
            |v: Option<u8>| v.map_or(Value::OpenSettings, |v| Value::Text(format!("{v}%")));
        match s {
            Setting::Wifi => toggle(&self.toggles[0], wifi_status(snapshot.wifi)),
            Setting::Bluetooth => toggle(&self.toggles[1], None),
            Setting::Cellular => toggle(&self.toggles[2], None),
            Setting::Hotspot => toggle(&self.toggles[3], None),
            Setting::Battery => Value::Text(
                snapshot
                    .charge
                    .map_or_else(|| "Unknown".into(), |c| format!("{c}%")),
            ),
            Setting::Power => Value::Text(
                match snapshot.battery {
                    Battery::Charging => "Charging",
                    Battery::PluggedIn | Battery::Absent => "Plugged in",
                    Battery::Discharging => "On battery",
                    Battery::Idle => "Idle",
                    Battery::Unknown => "Unknown",
                }
                .into(),
            ),
            Setting::Volume => percent(levels[0]),
            Setting::Brightness => percent(levels[1]),
            Setting::DisplayLayout => Value::Page(
                self.project
                    .current
                    .map_or("Display mode", |(t, _)| t.label()),
            ),
            _ => Value::OpenSettings,
        }
    }
}
/// Live Wi-Fi connection caption from the status watcher (network events).
pub fn wifi_status(wifi: Wifi) -> Option<&'static str> {
    match wifi {
        Wifi::Disconnected => Some("Not connected"),
        Wifi::Local => Some("No internet"),
        Wifi::Constrained => Some("Limited"),
        Wifi::Internet => Some("Connected"),
        Wifi::Off | Wifi::Unknown => None,
    }
}
pub fn wifi_radio(wifi: Wifi) -> Radio {
    match wifi {
        Wifi::Unknown => Radio::Unknown,
        Wifi::Off => Radio::Off,
        _ => Radio::On,
    }
}
/// Hover text for a sidebar slot, following the slot's setting identity.
pub fn slot_text(s: Setting, snapshot: &Snapshot, levels: [Option<u8>; 2]) -> String {
    match s {
        Setting::Wifi => crate::hover_detail::status_text(0, snapshot),
        Setting::Bluetooth => crate::hover_detail::status_text(1, snapshot),
        Setting::Battery => crate::hover_detail::status_text(2, snapshot),
        Setting::Hotspot | Setting::Cellular => {
            let state = if s == Setting::Hotspot {
                snapshot.hotspot
            } else {
                snapshot.cellular
            };
            match state {
                Radio::On => format!("{} on", s.label()),
                Radio::Off => format!("{} off", s.label()),
                Radio::Unknown => format!("{} unavailable", s.label()),
            }
        }
        Setting::Volume | Setting::Brightness => {
            let v = levels[usize::from(s == Setting::Brightness)];
            v.map_or_else(|| s.label().into(), |v| format!("{} {v}%", s.label()))
        }
        _ => format!("{} · Open settings", s.label()),
    }
}

/// Result of one pointer event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Response {
    /// The event belongs to the drawer/slim controls; other handlers skip it.
    pub handled: bool,
    pub capture: bool,
    pub release: bool,
    pub changed: bool,
}

/// Per-monitor drawer input state.
#[derive(Default)]
pub struct Monitor {
    pub drawer: Drawer,
    pressed: Option<Item>,
    last: [f64; 2],
    /// The current press started on the attached slim strip, not the drawer.
    from_slim: bool,
    /// Press point of a tile press: a click, or a drag to swap once it moves.
    tile_press: Option<[f64; 2]>,
    /// Notification list: scroll (DIP), the pressed and hovered buttons.
    pub list_scroll: f64,
    list_pressed: Option<ListHit>,
    pub list_hover: Option<ListHit>,
    /// Awl Runner in this drawer's Notifications tab.
    pub runner: awl_core::runner::Game,
    pub runner_hover: bool,
    /// AWL_146: Awl Snake, its close hover, and the idle scene's game
    /// button under the pointer.
    pub snake: awl_core::snake::Game,
    pub snake_hover: bool,
    /// AWL_155: a game-maker game, and its close hover.
    pub custom: awl_core::game_maker::Game,
    pub custom_hover: bool,
    pub pick_hover: Option<u8>,
    /// AWL_150: the game extension being played (None: Runner or Snake).
    pub game_id: Option<String>,
    /// AWL_132: the in-panel page shown on the System tab, its scroll (DIP),
    /// the pressed and hovered items.
    pub page: Option<Page>,
    pub page_scroll: f64,
    page_pressed: Option<PageHit>,
    pub page_hover: Option<PageHit>,
}
impl Monitor {
    /// AWL_150: the saved-score key of the open game.
    pub fn score_key(&self, snake: bool) -> String {
        match &self.game_id {
            Some(id) => format!("ext:{id}"),
            None if snake => "snake".into(),
            None => "runner".into(),
        }
    }
    /// AWL_150: open a game: Runner, Snake, or a game extension on one of
    /// them, with its pace and its saved best.
    pub fn open_game(&mut self, which: usize, shared: &Shared, vp: [f64; 4]) {
        use awl_core::extensions::Template;
        let ext = which.checked_sub(2).and_then(|k| shared.games.get(k));
        let (template, pace) = match (which, ext) {
            (0, _) => (Template::Runner, 1.),
            (1, _) => (Template::Snake, 1.),
            (_, Some(g)) => (g.template, g.pace),
            _ => return,
        };
        self.game_id = ext.map(|g| g.id.clone());
        self.pick_hover = None;
        match template {
            Template::Runner => {
                self.runner.pace = pace;
                self.runner.best = shared.scores.get(&self.score_key(false));
                self.runner.show();
            }
            Template::Snake => {
                self.snake.pace = pace;
                self.snake.best = shared.scores.get(&self.score_key(true));
                self.snake.show(vp);
            }
            Template::Custom => {
                if let Some(p) = ext.and_then(|g| g.custom.clone()) {
                    let seed = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(1, |d| d.as_nanos() as u64);
                    self.custom.load(p, shared.scores.get(&self.score_key(false)), seed);
                }
            }
        }
    }
    /// AWL_150: the open game extension's look.
    fn skin(&self, shared: &Shared) -> Option<Arc<awl_core::extensions::Skin>> {
        let id = self.game_id.as_ref()?;
        shared.games.iter().find(|g| &g.id == id).map(|g| g.skin.clone())
    }
    /// Awl Runner is shown: the Notifications tab of the open drawer, with
    /// no notifications or with its game screen open.
    pub fn runner_shown(&self, shared: &Shared) -> bool {
        self.drawer.open
            && self.drawer.tab == Tab::Notifications
            && (self.game_open() || shared.feed.state() == FeedState::Empty)
    }
    /// AWL_146: a game's screen is open (Runner or Snake).
    pub fn game_open(&self) -> bool {
        self.runner.open() || self.snake.open() || self.custom.open()
    }
    /// The drawer's viewport (DIP), where the game plays.
    pub fn runner_viewport(&self, shared: &Shared, w: f64, h: f64) -> [f64; 4] {
        self.drawer
            .layout(w, h, &quick_tiles(&shared.slots))
            .viewport
    }
    /// Leave the game when its tab or the drawer closes (AWL_RUNNER.md G5).
    /// True when it closed.
    pub fn runner_keep(&mut self) -> bool {
        if self.game_open() && !(self.drawer.open && self.drawer.tab == Tab::Notifications) {
            self.runner.close();
            self.runner_hover = false;
            self.snake.close();
            self.snake_hover = false;
            self.custom.close();
            self.custom_hover = false;
            return true;
        }
        false
    }
    /// AWL_146: Awl Snake's drawing data while its screen is open.
    pub fn snake_view(
        &self,
        shared: &Shared,
        w: f64,
        h: f64,
        scale: f32,
    ) -> Option<awl_core::snake::View> {
        if !self.snake.open() || !self.runner_shown(shared) {
            return None;
        }
        let vp = self.runner_viewport(shared, w, h);
        let dot = shared.feed.state() == FeedState::Ready;
        let mut v = awl_core::snake::view(&self.snake, vp, scale, dot, self.snake_hover);
        v.skin = self.skin(shared);
        Some(v)
    }
    /// AWL_155: a game-maker game's drawing data while its screen is open.
    pub fn custom_view(
        &mut self,
        shared: &Shared,
        w: f64,
        h: f64,
        scale: f32,
    ) -> Option<awl_core::game_maker::View> {
        if !self.custom.open() || !self.runner_shown(shared) {
            return None;
        }
        let vp = self.runner_viewport(shared, w, h);
        let dot = shared.feed.state() == FeedState::Ready;
        let images = self.skin(shared).map(|k| k.images.clone());
        let mut v = awl_core::game_maker::view(&mut self.custom, vp, scale, dot, self.custom_hover)?;
        v.images = images;
        Some(v)
    }
    /// The game's drawing data, when shown; `dot` when notifications came in.
    pub fn runner_view(
        &self,
        shared: &Shared,
        w: f64,
        h: f64,
        scale: f32,
    ) -> Option<awl_core::runner::View> {
        if !self.runner_shown(shared) || self.snake.open() || self.custom.open() {
            return None;
        }
        let vp = self.runner_viewport(shared, w, h);
        let dot = self.runner.open() && shared.feed.state() == FeedState::Ready;
        let mut v = awl_core::runner::view(&self.runner, vp, scale, dot, self.runner_hover);
        v.pick_hover = self.pick_hover.filter(|_| !self.runner.open());
        v.skin = self.skin(shared).filter(|_| self.runner.open());
        Some(v)
    }
    /// The notification list layout while it is shown (Notifications tab, listed).
    pub fn list_layout(&self, shared: &Shared, w: f64, h: f64) -> Option<ListLayout> {
        if self.drawer.tab != Tab::Notifications
            || shared.feed.state() != FeedState::Ready
            || self.game_open()
        {
            return None;
        }
        let viewport = self
            .drawer
            .layout(w, h, &quick_tiles(&shared.slots))
            .viewport;
        Some(list::layout(viewport, &shared.group_specs()))
    }
    /// Drawing data for the list (pixels), when shown.
    pub fn list_view(
        &mut self,
        shared: &Shared,
        w: f64,
        h: f64,
        scale: f32,
        now: u64,
    ) -> Option<list::ListView> {
        let layout = self.list_layout(shared, w, h)?;
        self.list_scroll = layout.clamp_scroll(self.list_scroll);
        let groups = shared.feed.groups();
        Some(list::view(
            &layout,
            &groups,
            |app| shared.expanded.iter().any(|a| a == app),
            |app| shared.logos.get(app).cloned(),
            now,
            scale,
            self.list_scroll,
            self.list_hover,
            shared.falling,
        ))
    }
    fn list_hit(&self, shared: &Shared, w: f64, h: f64, p: [f64; 2]) -> Option<ListHit> {
        if shared.falling.is_some() {
            return None;
        }
        self.list_layout(shared, w, h)
            .and_then(|l| l.hit(p[0], p[1], self.list_scroll))
    }
    fn list_activate(&mut self, hit: ListHit, shared: &mut Shared, dev: &mut impl Devices) {
        match hit {
            ListHit::Clear => {
                shared.run(Action::ClearNotifications, dev);
            }
            ListHit::Delete(card, entry) => {
                let id = shared
                    .feed
                    .groups()
                    .get(card)
                    .and_then(|g| g.entries.get(entry))
                    .map(|e| e.id);
                if let Some(id) = id {
                    shared.dismiss(id);
                }
            }
            ListHit::Badge(i) => {
                let app = shared.feed.groups().get(i).map(|g| g.app.to_owned());
                if let Some(app) = app {
                    shared.toggle_expanded(&app);
                }
            }
        }
    }
}
/// AWL_132 pages.
impl Monitor {
    /// The page layout while a page shows (System tab of this drawer).
    pub fn page_layout(&self, shared: &Shared, w: f64, h: f64) -> Option<PageLayout> {
        let page = self
            .page
            .filter(|_| self.drawer.tab == Tab::Configuration)?;
        let vp = self
            .drawer
            .layout(w, h, &quick_tiles(&shared.slots))
            .viewport;
        Some(match page {
            Page::Wifi => PageLayout::wifi(vp, &shared.wifi),
            Page::Project => PageLayout::project(vp, &shared.project),
        })
    }
    /// Drawing data for the page (pixels), when shown.
    pub fn page_view(&mut self, shared: &Shared, w: f64, h: f64, scale: f32) -> Option<PageView> {
        let layout = self.page_layout(shared, w, h)?;
        self.page_scroll = layout.clamp_scroll(self.page_scroll);
        Some(match self.page? {
            Page::Wifi => {
                let t = &shared.toggles[0];
                let value = shared.value(Setting::Wifi, &Snapshot::default(), [None; 2]);
                let caption = match value {
                    Value::Toggle { fallback: true, .. } => "Open settings".into(),
                    Value::Toggle { busy: true, .. } => "Working…".into(),
                    _ => match t.actual() {
                        Radio::On => "On".into(),
                        Radio::Off => "Off".into(),
                        Radio::Unknown => "Unknown".into(),
                    },
                };
                pages::wifi_view(
                    &layout,
                    &shared.wifi,
                    pages::SwitchState {
                        on: t.actual() == Radio::On,
                        caption,
                        hover: self.page_hover == Some(PageHit::Switch),
                    },
                    scale,
                    self.page_scroll,
                    self.page_hover,
                )
            }
            Page::Project => pages::project_view(
                &layout,
                &shared.project,
                scale,
                self.page_scroll,
                self.page_hover,
            ),
        })
    }
    /// Open a page (a Wi-Fi or Project tile click).
    pub fn open_page(&mut self, page: Page, shared: &mut Shared, dev: &mut impl Devices) -> bool {
        if self.page == Some(Page::Wifi) && page != Page::Wifi {
            let fx = shared.wifi.leave();
            shared.wifi_effects(fx, dev);
        }
        self.page = Some(page);
        self.page_scroll = 0.;
        self.page_pressed = None;
        self.page_hover = None;
        match page {
            Page::Wifi => {
                let fx = shared.wifi.open(shared.toggles[0].actual() == Radio::On);
                shared.wifi_effects(fx, dev)
            }
            Page::Project => {
                let fx = shared.project.open();
                shared.project_effects(fx, dev);
                false
            }
        }
    }
    /// Leave the page (Back, another tab, drawer closed). The password goes.
    pub fn leave_page(&mut self, shared: &mut Shared, dev: &mut impl Devices) {
        if self.page.take() == Some(Page::Wifi) {
            let fx = shared.wifi.leave();
            shared.wifi_effects(fx, dev);
        }
        self.page_pressed = None;
        self.page_hover = None;
        self.page_scroll = 0.;
    }
    /// Leave the page once the drawer closed or left the System tab.
    /// Returns true when it did.
    pub fn reconcile(&mut self, shared: &mut Shared, dev: &mut impl Devices) -> bool {
        if self.page.is_some() && !(self.drawer.open && self.drawer.tab == Tab::Configuration) {
            self.leave_page(shared, dev);
            return true;
        }
        false
    }
    /// The Wi-Fi password field wants the keyboard on this monitor now.
    pub fn wants_typing(&self, shared: &Shared) -> bool {
        self.page == Some(Page::Wifi)
            && self.drawer.open
            && self.drawer.tab == Tab::Configuration
            && shared.wifi.typing
    }
    /// Run a tile/row action here (pages open per monitor). True: close.
    fn run(&mut self, action: Action, shared: &mut Shared, dev: &mut impl Devices) -> bool {
        match action {
            Action::OpenPage(page) => self.open_page(page, shared, dev),
            action => shared.run(action, dev),
        }
    }
    /// A completed click on a page item. True: the drawer should close.
    fn page_activate(&mut self, hit: PageHit, shared: &mut Shared, dev: &mut impl Devices) -> bool {
        match hit {
            PageHit::Back => {
                self.leave_page(shared, dev);
                false
            }
            PageHit::Switch => shared.wifi_effects(vec![WifiEffect::Toggle], dev),
            PageHit::Row(i) => {
                let fx = shared.wifi.select(i);
                shared.wifi_effects(fx, dev)
            }
            PageHit::Field => {
                let fx = shared.wifi.focus_field();
                shared.wifi_effects(fx, dev)
            }
            PageHit::Eye => {
                shared.wifi.toggle_show();
                false
            }
            PageHit::Button(b) => {
                let fx = shared.wifi.press(b);
                shared.wifi_effects(fx, dev)
            }
            PageHit::StateButton => match shared.wifi.list.button() {
                Some((_, uri)) => shared.wifi_effects(vec![WifiEffect::OpenSettings(uri)], dev),
                None => false,
            },
            PageHit::Mode(t) => {
                let fx = shared.project.click(t);
                shared.project_effects(fx, dev);
                false
            }
        }
    }
}
impl Monitor {
    /// `x`, `y` in monitor-local physical pixels; `w`, `h` in DIP.
    #[allow(clippy::too_many_arguments)]
    /// AWL_152: a wheel turn over an extension page scrolls it.
    pub fn ext_wheel(&mut self, shared: &Shared, notches: f64, w: f64, h: f64) -> bool {
        let tiles = quick_tiles(&shared.slots);
        let vp = self.drawer.layout(w, h, &tiles).viewport;
        self.drawer.ext_page().is_some_and(|p| p.wheel(vp, notches))
    }
    pub fn pointer(
        &mut self,
        monitor: usize,
        kind: Kind,
        x: i32,
        y: i32,
        scale: f64,
        w: f64,
        h: f64,
        quick: &mut quick_controls::Panel,
        slim: Option<&quick_controls::View>,
        shared: &mut Shared,
        dev: &mut impl Devices,
    ) -> Response {
        let p = [f64::from(x) / scale, f64::from(y) / scale];
        let (xf, yf) = (x as f32, y as f32);
        let mut r = Response::default();
        self.drawer.feed = shared.feed.state();
        let width = drawer_width(w);
        let tiles = quick_tiles(&shared.slots);
        // AWL_152: an extension page takes presses and hover in its area.
        if matches!(self.drawer.tab, Tab::Ext(_)) && self.drawer.open {
            let vp = self.drawer.layout(w, h, &tiles).viewport;
            let inside = p[0] >= vp[0] && p[0] < vp[2] && p[1] >= vp[1] && p[1] < vp[3];
            match kind {
                Kind::Down | Kind::Up if inside => {
                    if kind == Kind::Down {
                        if let Some(page) = self.drawer.ext_page() {
                            page.press(vp, p[0], p[1]);
                        }
                    }
                    return Response { handled: true, changed: true, ..r };
                }
                Kind::Move | Kind::Hover => {
                    if let Some(page) = self.drawer.ext_page() {
                        r.changed |= page.hover_at(vp, p[0], p[1]);
                    }
                }
                _ => {}
            }
        }
        match kind {
            Kind::Down => {
                // Awl Runner takes clicks on its scene or game screen.
                if self.runner_shown(shared) && self.drawer.contains(w, h, p[0], p[1]) {
                    let vp = self.runner_viewport(shared, w, h);
                    // AWL_155: a game-maker game's screen.
                    if let Some(hit) = awl_core::game_maker::hit(&self.custom, vp, p[0], p[1]) {
                        use awl_core::game_maker::Hit;
                        match hit {
                            Hit::Close => {
                                self.custom.close();
                                self.custom_hover = false;
                            }
                            Hit::World(at) => self.custom.click(at),
                        }
                        return Response { handled: true, changed: true, ..r };
                    }
                    if self.custom.open() {
                        return Response { handled: true, ..r };
                    }
                    // AWL_146: Awl Snake's screen.
                    if let Some(hit) = awl_core::snake::hit(&self.snake, vp, p[0], p[1]) {
                        use awl_core::snake::Hit;
                        match hit {
                            Hit::Close => {
                                self.snake.close();
                                self.snake_hover = false;
                            }
                            Hit::Start => self.snake.start(),
                        }
                        return Response {
                            handled: true,
                            changed: true,
                            ..r
                        };
                    }
                    if let Some(hit) = awl_core::runner::hit(&self.runner, vp, p[0], p[1]) {
                        use awl_core::runner::Hit;
                        match hit {
                            Hit::Open => self.open_game(0, shared, vp),
                            Hit::Snake => self.open_game(1, shared, vp),
                            Hit::Extra(k) => self.open_game(2 + k, shared, vp),
                            Hit::Close => {
                                self.runner.close();
                                self.runner_hover = false;
                            }
                            Hit::Jump => self.runner.jump(),
                        }
                        return Response {
                            handled: true,
                            changed: true,
                            ..r
                        };
                    }
                }
                if self.drawer.contains(w, h, p[0], p[1]) {
                    let layout = self.drawer.layout(w, h, &tiles);
                    self.pressed = self.drawer.hit(&layout, p[0], p[1]);
                    self.page_pressed = None;
                    if let Some(l) = self.page_layout(shared, w, h) {
                        // A page covers the tiles: only tabs and the gear stay.
                        self.page_pressed = l.hit(p[0], p[1], self.page_scroll);
                        self.pressed = self
                            .pressed
                            .filter(|i| matches!(i, Item::Tab(_) | Item::AllSettings));
                    }
                    self.list_pressed = self.list_hit(shared, w, h, p);
                    self.from_slim = false;
                    if matches!(self.pressed, Some(Item::Slot(_) | Item::Quick(_))) {
                        // A tile press is a click or, past the slop, a drag to
                        // swap places. It never moves the drawer.
                        self.tile_press = Some(p);
                    } else {
                        self.drawer.gesture =
                            Some(Gesture::press(p[0], p[1], width, self.drawer.open, None));
                    }
                    self.last = p;
                    return Response {
                        handled: true,
                        capture: true,
                        ..r
                    };
                }
                // The slim strip, alone or attached to the drawer's left edge.
                if let Some(v) = slim
                    && xf >= v.bounds[0]
                    && xf <= v.bounds[2] + 1.
                    && yf >= v.bounds[1]
                    && yf <= v.bounds[3]
                {
                    let lane = v.hit(xf, yf).filter(|&l| quick.values[l].is_some());
                    self.pressed = None;
                    self.from_slim = true;
                    self.drawer.gesture =
                        Some(Gesture::press(p[0], p[1], width, self.drawer.open, lane));
                    self.last = p;
                    return Response {
                        handled: true,
                        capture: true,
                        ..r
                    };
                }
                if self.drawer.visible() && self.drawer.open {
                    // Click on the overlay outside the drawer dismisses it.
                    self.drawer.settle(false);
                    r.changed = true;
                }
                r
            }
            Kind::Move => {
                // AWL_155: a game-maker game's close button and pointer.
                if self.custom.open() {
                    let vp = self.runner_viewport(shared, w, h);
                    let hit = awl_core::game_maker::hit(&self.custom, vp, p[0], p[1]);
                    if let Some(awl_core::game_maker::Hit::World(at)) = hit {
                        self.custom.mouse = at;
                    }
                    let hover = hit == Some(awl_core::game_maker::Hit::Close);
                    if hover != self.custom_hover {
                        self.custom_hover = hover;
                        r.changed = true;
                    }
                } else if self.snake.open() {
                    let vp = self.runner_viewport(shared, w, h);
                    let hover = awl_core::snake::hit(&self.snake, vp, p[0], p[1])
                        == Some(awl_core::snake::Hit::Close);
                    if hover != self.snake_hover {
                        self.snake_hover = hover;
                        r.changed = true;
                    }
                } else if !self.runner.open() && self.runner_shown(shared) {
                    let vp = self.runner_viewport(shared, w, h);
                    let hover = match awl_core::runner::hit(&self.runner, vp, p[0], p[1]) {
                        Some(awl_core::runner::Hit::Open) => Some(0),
                        Some(awl_core::runner::Hit::Snake) => Some(1),
                        Some(awl_core::runner::Hit::Extra(k)) => Some((2 + k).min(255) as u8),
                        _ => None,
                    };
                    if hover != self.pick_hover {
                        self.pick_hover = hover;
                        r.changed = true;
                    }
                }
                if self.runner.open() {
                    let vp = self.runner_viewport(shared, w, h);
                    let hover = awl_core::runner::hit(&self.runner, vp, p[0], p[1])
                        == Some(awl_core::runner::Hit::Close);
                    if hover != self.runner_hover {
                        self.runner_hover = hover;
                        r.changed = true;
                    }
                }
                if let Some(start) = self.tile_press {
                    let layout = self.drawer.layout(w, h, &tiles);
                    if self.drawer.drag.is_none()
                        && (p[0] - start[0]).hypot(p[1] - start[1]) > SLOP
                        && let Some(item) = self.pressed
                    {
                        self.drawer.begin_drag(item, &shared.slots, &layout, start);
                    }
                    if self.drawer.drag.is_some() {
                        self.drawer.drag_to(&layout, &shared.slots, p);
                    }
                    return Response {
                        handled: true,
                        changed: true,
                        ..r
                    };
                }
                let Some(g) = self.drawer.gesture.as_mut() else {
                    return r;
                };
                let decision = g.motion(p[0], p[1]);
                r.handled = true;
                match decision {
                    Decision::Slider(lane) => {
                        if let Some(v) = slim {
                            let value = v.value_at(lane, yf);
                            quick.held = Some(lane);
                            quick.values[lane] = Some(value);
                            dev.level(monitor, lane, value);
                            r.changed = true;
                        }
                    }
                    Decision::Drawer => r.changed = true,
                    Decision::Ignored if g.was_open() && !self.from_slim => {
                        if let Some(l) = self.list_layout(shared, w, h) {
                            let next = l.clamp_scroll(self.list_scroll + self.last[1] - p[1]);
                            r.changed |= next != self.list_scroll;
                            self.list_scroll = next;
                        } else if let Some(l) = self.page_layout(shared, w, h) {
                            let next = l.clamp_scroll(self.page_scroll + self.last[1] - p[1]);
                            r.changed |= next != self.page_scroll;
                            self.page_scroll = next;
                        } else {
                            let layout = self.drawer.layout(w, h, &tiles);
                            r.changed |= self.drawer.scroll_by(&layout, self.last[1] - p[1]);
                        }
                    }
                    _ => {}
                }
                if decision != Decision::Undecided {
                    self.pressed = None;
                    self.list_pressed = None;
                    self.page_pressed = None;
                }
                self.last = p;
                r
            }
            Kind::Up => {
                if self.tile_press.take().is_some() {
                    let pressed = self.pressed.take();
                    if self.drawer.drag.is_some() {
                        if self.drawer.end_drag(w, h, &mut shared.slots) {
                            shared.run(Action::SlotsChanged, dev);
                        }
                    } else {
                        let layout = self.drawer.layout(w, h, &tiles);
                        let here = self.drawer.hit(&layout, p[0], p[1]);
                        if let Some(item) = pressed.filter(|&i| Some(i) == here) {
                            let action = self.drawer.activate(item, &mut shared.slots);
                            if self.run(action, shared, dev) {
                                self.drawer.settle(false);
                            }
                        }
                    }
                    return Response {
                        handled: true,
                        release: true,
                        changed: true,
                        capture: false,
                    };
                }
                let Some(g) = self.drawer.gesture.take() else {
                    return r;
                };
                r = Response {
                    handled: true,
                    release: true,
                    changed: true,
                    capture: false,
                };
                match g.decision() {
                    Decision::Slider(lane) => {
                        if let Some(v) = slim {
                            let value = v.value_at(lane, yf);
                            quick.values[lane] = Some(value);
                            dev.level(monitor, lane, value);
                        }
                        quick.held = None;
                    }
                    Decision::Drawer => {
                        let open = g.release().open;
                        self.drawer.gesture = Some(g);
                        self.drawer.settle(open);
                    }
                    Decision::Undecided if g.was_open() && !self.from_slim => {
                        let list_here = self.list_hit(shared, w, h, p);
                        if let Some(hit) =
                            self.list_pressed.take().filter(|&h| Some(h) == list_here)
                        {
                            self.list_activate(hit, shared, dev);
                        }
                        let page_here = self
                            .page_layout(shared, w, h)
                            .and_then(|l| l.hit(p[0], p[1], self.page_scroll));
                        if let Some(hit) =
                            self.page_pressed.take().filter(|&h| Some(h) == page_here)
                            && self.page_activate(hit, shared, dev)
                        {
                            self.drawer.settle(false);
                        }
                        let layout = self.drawer.layout(w, h, &tiles);
                        let here = self.drawer.hit(&layout, p[0], p[1]);
                        if let Some(item) = self.pressed.take().filter(|&i| Some(i) == here) {
                            let action = self.drawer.activate(item, &mut shared.slots);
                            if self.run(action, shared, dev) {
                                self.drawer.settle(false);
                            }
                        }
                        self.reconcile(shared, dev);
                    }
                    Decision::Undecided => {
                        // Tap on a slim track sets that level (a click, not motion).
                        if let (Some(lane), Some(v)) = (g.lane(), slim) {
                            let value = v.value_at(lane, yf);
                            quick.values[lane] = Some(value);
                            dev.level(monitor, lane, value);
                        }
                    }
                    Decision::Ignored => {}
                }
                self.pressed = None;
                r
            }
            Kind::Cancel => {
                self.pressed = None;
                self.list_pressed = None;
                self.page_pressed = None;
                quick.held = None;
                if self.tile_press.take().is_some() {
                    // Capture loss mid-drag: the tile glides back, no swap.
                    self.drawer.cancel_drag(w, h, &shared.slots);
                    return Response {
                        handled: true,
                        release: true,
                        changed: true,
                        capture: false,
                    };
                }
                if let Some(g) = self.drawer.gesture.take() {
                    if g.decision() == Decision::Drawer {
                        self.drawer.gesture = Some(g);
                        let open = g.cancel();
                        self.drawer.settle(open);
                    }
                    return Response {
                        handled: true,
                        release: true,
                        changed: true,
                        capture: false,
                    };
                }
                // No gesture: this is WM_CAPTURECHANGED from releasing our own
                // capture after a pull (or focus loss). It must not close an
                // open drawer; only an outside press or a drag back does.
                r
            }
            Kind::Hover | Kind::Leave => {
                let hovered = (kind == Kind::Hover && self.drawer.contains(w, h, p[0], p[1]))
                    .then(|| {
                        let layout = self.drawer.layout(w, h, &tiles);
                        self.drawer.hit(&layout, p[0], p[1])
                    })
                    .flatten();
                let list_hover = (kind == Kind::Hover && self.drawer.contains(w, h, p[0], p[1]))
                    .then(|| self.list_hit(shared, w, h, p))
                    .flatten();
                let page = self.page_layout(shared, w, h);
                let page_hover = (kind == Kind::Hover && self.drawer.contains(w, h, p[0], p[1]))
                    .then(|| {
                        page.as_ref()
                            .and_then(|l| l.hit(p[0], p[1], self.page_scroll))
                    })
                    .flatten();
                let hovered = if page.is_some() {
                    hovered.filter(|i| matches!(i, Item::Tab(_) | Item::AllSettings))
                } else {
                    hovered
                };
                r.changed = self.drawer.hovered != hovered
                    || self.list_hover != list_hover
                    || self.page_hover != page_hover;
                self.drawer.hovered = hovered;
                self.list_hover = list_hover;
                self.page_hover = page_hover;
                r.handled = self.drawer.contains(w, h, p[0], p[1]);
                r
            }
        }
    }
    /// A press elsewhere on the desktop (global hook) dismisses an open drawer.
    /// Presses on the drawer or its attached volume/brightness strip (`strip`,
    /// DIP) do not.
    pub fn outside_press(
        &mut self,
        w: f64,
        h: f64,
        x: f64,
        y: f64,
        strip: Option<[f64; 4]>,
    ) -> bool {
        let on_strip = strip.is_some_and(|r| x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3]);
        if self.drawer.open
            && self.drawer.gesture.is_none()
            && !on_strip
            && !self.drawer.contains(w, h, x, y)
        {
            self.drawer.settle(false);
            return true;
        }
        false
    }
}

/// Real side effects for the running app.
pub struct Windows<'a> {
    /// Overlay window that receives the one-shot timeout wake.
    pub hwnd: usize,
    pub quick: &'a [awl_platform::quick_controls::Worker],
    pub log: &'a mut dyn std::io::Write,
}
impl Devices for Windows<'_> {
    fn level(&mut self, monitor: usize, lane: usize, value: u8) {
        if let Some(worker) = self.quick.get(monitor) {
            worker.set(lane, value);
        }
    }
    fn radio(&mut self, effect: Effect) {
        use awl_platform::radio_control as rc;
        match effect {
            Effect::RequestAccess(kind) => rc::request_access(kind),
            Effect::SetState(kind, on) => rc::set_state(kind, on),
            Effect::ArmTimeout(_) => rc::arm_timeout(self.hwnd, RADIO_TIMEOUT.as_millis() as u32),
            Effect::OpenSettings(uri) => {
                let accepted = rc::open_settings(uri);
                let _ = writeln!(self.log, "system_drawer open_settings accepted={accepted}");
            }
        }
        if !matches!(effect, Effect::OpenSettings(_)) {
            let _ = writeln!(self.log, "system_drawer radio_effect={effect:?}");
        }
    }
    fn notification_access(&mut self) -> NotificationAccess {
        let access = awl_platform::notification_access::status();
        let _ = writeln!(self.log, "notification_access status={access:?}");
        access
    }
    fn request_notification_access(&mut self) {
        let _ = writeln!(self.log, "notification_access request");
        awl_platform::notification_access::request();
    }
    fn load_notifications(&mut self) {
        awl_platform::notification_feed::load();
    }
    fn clear_notifications(&mut self) {
        let _ = writeln!(self.log, "notification_list clear");
        awl_platform::notification_feed::clear();
    }
    fn remove_notification(&mut self, id: u32) {
        let _ = writeln!(self.log, "notification_list remove_one");
        awl_platform::notification_feed::remove(id);
    }
    fn watch_notifications(&mut self) -> bool {
        let watching = awl_platform::notification_feed::watch();
        let _ = writeln!(self.log, "notification_list change_events={watching}");
        watching
    }
    // AWL_132. The log never holds a network name or a password.
    fn wifi_scan(&mut self) {
        let _ = writeln!(self.log, "wifi scan");
        awl_platform::wifi::scan();
    }
    fn wifi_connect(&mut self, request: ConnectRequest) -> Result<Option<String>, ()> {
        let saved = request.profile.is_some();
        let result = awl_platform::wifi::connect(request);
        let _ = writeln!(
            self.log,
            "wifi connect saved={saved} started={} new_profile={}",
            result.is_ok(),
            matches!(result, Ok(Some(_)))
        );
        result
    }
    fn wifi_disconnect(&mut self) {
        let _ = writeln!(self.log, "wifi disconnect");
        awl_platform::wifi::disconnect();
    }
    fn wifi_forget(&mut self, profile: &str) {
        let _ = writeln!(self.log, "wifi forget_failed_profile");
        awl_platform::wifi::forget(profile);
    }
    fn wifi_deadline(&mut self) {
        awl_platform::wifi::arm_deadline(self.hwnd, CONNECT_TIMEOUT.as_millis() as u32);
    }
    fn display_mode(&mut self) -> Option<(Topology, u32)> {
        let state = awl_platform::display_mode::read();
        let _ = writeln!(self.log, "display_mode read={state:?}");
        state
    }
    fn display_apply(&mut self, t: Topology) {
        let _ = writeln!(self.log, "display_mode apply={t:?}");
        awl_platform::display_mode::apply(t);
    }
}

/// An open (or closing) drawer keeps the right edge revealed until it is
/// dismissed by an outside click or drag back, not when the pointer leaves.
pub fn hold_reveal(mut contacts: [bool; 4], drawer: &Drawer) -> [bool; 4] {
    if drawer.visible() {
        contacts[1] = true;
    }
    contacts
}

#[cfg(test)]
#[path = "system_drawer_tests.rs"]
mod tests;

/// Reserve the slim strip for drawer + strip and add the drawer's own section
/// at the front (end-relative section indices elsewhere are unaffected).
pub fn reserve(sections: &mut Vec<awl_core::Section>, w: f64, h: f64, drawer: f64) {
    for s in sections.iter_mut() {
        if s.id == quick_controls::ID {
            *s = quick_controls::reserved_section(w, h, drawer);
        }
    }
    if sections.iter().any(|s| s.id == quick_controls::ID)
        && !sections.iter().any(|s| s.id == quick_controls::DRAWER_ID)
    {
        sections.insert(0, quick_controls::drawer_section(w, h));
    }
}

#[cfg(test)]
mod game_extension_tests {
    use super::*;
    /// AWL_150 Y3: a game extension gets a button after Runner and Snake;
    /// a press opens its engine with its pace, look and saved best; the
    /// built-in games keep their own.
    #[test]
    fn y3_game_extensions_open_with_pace_skin_and_best() {
        use awl_core::extensions::{Skin, Template};
        let mut shared = Shared::load(None);
        shared.scores.raise("ext:space-dash", 140);
        shared.scores.raise("runner", 90);
        shared.games = vec![
            GameExt {
                id: "space-dash".into(),
                template: Template::Runner,
                pace: 1.5,
                skin: Arc::new(Skin { title: "SPACE DASH".into(), ..Default::default() }),
                custom: None,
            },
            GameExt { id: "neon".into(), template: Template::Snake, pace: 0.8, skin: Arc::default(), custom: None },
        ];
        let mut m = Monitor::default();
        m.runner.extras = vec!["Space Dash".into(), "Neon".into()];
        let vp = [0., 0., 420., 600.];
        let picks = awl_core::runner::picks(vp, 4);
        let at = |k: usize| (picks[k][0] + 4., picks[k][1] + 4.);
        let (x, y) = at(2);
        assert_eq!(awl_core::runner::hit(&m.runner, vp, x, y), Some(awl_core::runner::Hit::Extra(0)));
        let (x, y) = at(3);
        assert_eq!(awl_core::runner::hit(&m.runner, vp, x, y), Some(awl_core::runner::Hit::Extra(1)));
        m.open_game(2, &shared, vp);
        assert!(m.runner.open());
        assert_eq!((m.runner.pace, m.runner.best, m.score_key(false)), (1.5, 140, "ext:space-dash".to_string()));
        assert_eq!(m.skin(&shared).unwrap().title, "SPACE DASH");
        m.runner.close();
        m.open_game(0, &shared, vp);
        assert_eq!((m.runner.pace, m.runner.best, m.score_key(false)), (1., 90, "runner".to_string()));
        assert!(m.skin(&shared).is_none());
        m.runner.close();
        m.open_game(3, &shared, vp);
        assert!(m.snake.open());
        assert_eq!((m.snake.pace, m.snake.best, m.score_key(true)), (0.8, 0, "ext:neon".to_string()));
        // Pace: the same time runs 1.5 times as far.
        let mut a = awl_core::runner::Game::new(7);
        let mut b = awl_core::runner::Game::new(7);
        b.pace = 1.5;
        for g in [&mut a, &mut b] {
            g.show();
            g.jump();
            g.advance(0.05, 420.);
        }
        assert!((b.distance / a.distance - 1.5).abs() < 0.05, "{} vs {}", b.distance, a.distance);
        // Snake: twice the pace takes twice the steps in the same time.
        let steps = |pace: f64| {
            let mut g = awl_core::snake::Game::new(5);
            g.pace = pace;
            g.show(vp);
            g.start();
            let head = g.body[0];
            // Two frames, each under the 0.25 s a frame may run.
            for _ in 0..2 {
                g.advance(awl_core::snake::STEP_START * 1.02);
            }
            (g.body[0][0] - head[0]).abs() + (g.body[0][1] - head[1]).abs()
        };
        assert_eq!((steps(1.), steps(2.)), (2, 4));
    }
}
