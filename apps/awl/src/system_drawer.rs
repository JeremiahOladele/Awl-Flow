//! Right-edge system drawer wiring (RIGHT_SYSTEM_PANEL.md slice 2).
//!
//! Routes pointer events for the slim volume/brightness controls and the drawer
//! through one arbitration path, so a pull or a cancel can never write a device
//! level. Every side effect goes through [`Devices`]; the app passes [`Windows`],
//! tests pass a recording fake. Geometry comes from `awl_core::system_panel`.
use awl_core::notification_list::{self as list, ListHit, ListLayout};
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
}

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
}
impl Monitor {
    /// Awl Runner is shown: the Notifications tab of the open drawer, with
    /// no notifications or with its game screen open.
    pub fn runner_shown(&self, shared: &Shared) -> bool {
        self.drawer.open
            && self.drawer.tab == Tab::Notifications
            && (self.runner.open() || shared.feed.state() == FeedState::Empty)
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
        if self.runner.open() && !(self.drawer.open && self.drawer.tab == Tab::Notifications) {
            self.runner.close();
            self.runner_hover = false;
            return true;
        }
        false
    }
    /// The game's drawing data, when shown; `dot` when notifications came in.
    pub fn runner_view(
        &self,
        shared: &Shared,
        w: f64,
        h: f64,
        scale: f32,
    ) -> Option<awl_core::runner::View> {
        if !self.runner_shown(shared) {
            return None;
        }
        let vp = self.runner_viewport(shared, w, h);
        let dot = self.runner.open() && shared.feed.state() == FeedState::Ready;
        Some(awl_core::runner::view(
            &self.runner,
            vp,
            scale,
            dot,
            self.runner_hover,
        ))
    }
    /// The notification list layout while it is shown (Notifications tab, listed).
    pub fn list_layout(&self, shared: &Shared, w: f64, h: f64) -> Option<ListLayout> {
        if self.drawer.tab != Tab::Notifications
            || shared.feed.state() != FeedState::Ready
            || self.runner.open()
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
impl Monitor {
    /// `x`, `y` in monitor-local physical pixels; `w`, `h` in DIP.
    #[allow(clippy::too_many_arguments)]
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
        match kind {
            Kind::Down => {
                // Awl Runner takes clicks on its scene or game screen.
                if self.runner_shown(shared) && self.drawer.contains(w, h, p[0], p[1]) {
                    let vp = self.runner_viewport(shared, w, h);
                    if let Some(hit) = awl_core::runner::hit(&self.runner, vp, p[0], p[1]) {
                        use awl_core::runner::Hit;
                        match hit {
                            Hit::Open => self.runner.show(),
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
                            if shared.run(action, dev) {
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
                        let layout = self.drawer.layout(w, h, &tiles);
                        let here = self.drawer.hit(&layout, p[0], p[1]);
                        if let Some(item) = self.pressed.take().filter(|&i| Some(i) == here) {
                            let action = self.drawer.activate(item, &mut shared.slots);
                            if shared.run(action, dev) {
                                self.drawer.settle(false);
                            }
                        }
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
                r.changed = self.drawer.hovered != hovered || self.list_hover != list_hover;
                self.drawer.hovered = hovered;
                self.list_hover = list_hover;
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
