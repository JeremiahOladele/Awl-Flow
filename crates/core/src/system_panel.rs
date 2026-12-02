//! Right-edge system panel model (RIGHT_SYSTEM_PANEL.md slice 1).
//!
//! Pure logic only: setting catalog, sidebar slots and their persistence,
//! drawer pull-versus-slider arbitration, CPU f64 drawer geometry, the inline
//! radio toggle state machine and the ephemeral notification feed model.
//! Platform backends and drawing consume these types; nothing here touches a
//! device, the registry or a notification store.
use crate::system_status::Radio;
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
};

/// How a setting may be operated from the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Inline radio toggle confirmed by an actual StateChanged event.
    RadioToggle,
    /// Inline read-only status; editing opens Windows Settings.
    Status,
    /// Inline level control (existing volume/brightness paths).
    Level,
    /// Explicit "Open settings" action; never shown as a toggle or level.
    Settings,
}

macro_rules! settings {
    ($($v:ident, $id:literal, $label:literal, $kind:ident, $uri:literal;)*) => {
        /// Every configuration-tab entry from SYSTEM_CONFIGURATION_FEASIBILITY.md.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum Setting { $($v),* }
        impl Setting {
            pub const ALL: &'static [Setting] = &[$(Setting::$v),*];
            /// Stable persisted identifier.
            pub fn id(self) -> &'static str { match self { $(Setting::$v => $id),* } }
            pub fn label(self) -> &'static str { match self { $(Setting::$v => $label),* } }
            pub fn kind(self) -> Kind { match self { $(Setting::$v => Kind::$kind),* } }
            /// Matching Windows Settings page for the explicit fallback/edit action.
            pub fn settings_uri(self) -> &'static str { match self { $(Setting::$v => $uri),* } }
            pub fn from_id(id: &str) -> Option<Setting> {
                match id { $($id => Some(Setting::$v),)* _ => None }
            }
        }
    };
}
settings! {
    Wifi, "wifi", "Wi-Fi", RadioToggle, "ms-settings:network-wifi";
    Bluetooth, "bluetooth", "Bluetooth", RadioToggle, "ms-settings:bluetooth";
    Battery, "battery", "Battery", Status, "ms-settings:batterysaver";
    Power, "power", "Power", Status, "ms-settings:powersleep";
    Volume, "volume", "Sound", Level, "ms-settings:sound";
    Brightness, "brightness", "Brightness", Level, "ms-settings:display";
    Hotspot, "hotspot", "Mobile hotspot", Settings, "ms-settings:network-mobilehotspot";
    Cellular, "cellular", "Cellular", Settings, "ms-settings:network-cellular";
    Airplane, "airplane", "Airplane mode", Settings, "ms-settings:network-airplanemode";
    Ethernet, "ethernet", "Ethernet", Status, "ms-settings:network-ethernet";
    Vpn, "vpn", "VPN", Settings, "ms-settings:network-vpn";
    Proxy, "proxy", "Proxy", Settings, "ms-settings:network-proxy";
    Cast, "cast", "Cast", Settings, "ms-settings:connecteddevices";
    ProjectToPc, "project-to-pc", "Projecting to this PC", Settings, "ms-settings:project";
    DisplayLayout, "display-layout", "Project", Settings, "ms-settings:display";
    Displays, "displays", "Displays", Settings, "ms-settings:display";
    NightLight, "night-light", "Night light", Settings, "ms-settings:nightlight";
    Storage, "storage", "Storage", Settings, "ms-settings:storagesense";
    NearbySharing, "nearby-sharing", "Nearby sharing", Settings, "ms-settings:crossdevice";
    Notifications, "notifications", "Notifications", Settings, "ms-settings:notifications";
    DoNotDisturb, "do-not-disturb", "Do not disturb", Settings, "ms-settings:notifications";
    Accessibility, "accessibility", "Accessibility", Settings, "ms-settings:easeofaccess-display";
    Camera, "camera", "Camera privacy", Settings, "ms-settings:privacy-webcam";
    Microphone, "microphone", "Microphone privacy", Settings, "ms-settings:privacy-microphone";
    Location, "location", "Location privacy", Settings, "ms-settings:privacy-location";
    Printers, "printers", "Printers", Settings, "ms-settings:printers";
    OtherDevices, "other-devices", "Other devices", Settings, "ms-settings:connecteddevices";
    Mouse, "mouse", "Mouse", Settings, "ms-settings:mousetouchpad";
    Touchpad, "touchpad", "Touchpad", Settings, "ms-settings:devices-touchpad";
    Keyboard, "keyboard", "Keyboard / typing", Settings, "ms-settings:typing";
    Language, "language", "Language", Settings, "ms-settings:regionlanguage";
    DateTime, "date-time", "Date & time", Status, "ms-settings:dateandtime";
    Personalization, "personalization", "Personalization", Settings, "ms-settings:personalization-background";
    Apps, "apps", "Applications", Settings, "ms-settings:appsfeatures";
    DefaultApps, "default-apps", "Default applications", Settings, "ms-settings:defaultapps";
    Accounts, "accounts", "Accounts", Settings, "ms-settings:yourinfo";
    WindowsUpdate, "windows-update", "Windows Update", Settings, "ms-settings:windowsupdate";
    AllSettings, "all-settings", "All settings", Settings, "ms-settings:";
}

/// Hardware/OS support; Unknown is distinct from Unsupported and from Off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    Supported,
    Unsupported,
    Unknown,
}
/// Choices offered for a slot: everything not known to be unsupported.
pub fn choices(support: impl Fn(Setting) -> Support) -> Vec<Setting> {
    Setting::ALL
        .iter()
        .copied()
        .filter(|&s| support(s) != Support::Unsupported)
        .collect()
}

pub const SLOT_COUNT: usize = 3;
pub const SLOTS_HEADER: &str = "awl-sidebar-slots v1";
pub const SLOTS_MAX_BYTES: u64 = 4096;

/// The three left-sidebar status slots; always distinct.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slots(pub [Setting; SLOT_COUNT]);
impl Default for Slots {
    fn default() -> Self {
        Self([Setting::Wifi, Setting::Bluetooth, Setting::Battery])
    }
}
/// Why persisted slots were (or were not) used; anything but Loaded means defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadOutcome {
    Loaded,
    Missing,
    Oversize,
    Malformed,
    UnknownId,
    Duplicate,
    WrongCount,
    ReadError,
}
impl Slots {
    /// Assign `setting` to `slot`; if another slot already shows it, the two swap.
    pub fn assign(&mut self, slot: usize, setting: Setting) -> bool {
        if slot >= SLOT_COUNT {
            return false;
        }
        match self.0.iter().position(|&s| s == setting) {
            Some(other) => self.0.swap(slot, other),
            None => self.0[slot] = setting,
        }
        true
    }
    pub fn serialize(&self) -> String {
        let mut text = format!("{SLOTS_HEADER}\n");
        for s in self.0 {
            text.push_str(s.id());
            text.push('\n');
        }
        text
    }
    pub fn parse(text: &str) -> Result<Self, LoadOutcome> {
        let mut lines = text.lines().map(str::trim);
        if lines.next() != Some(SLOTS_HEADER) {
            return Err(LoadOutcome::Malformed);
        }
        let mut ids = Vec::new();
        for line in lines.filter(|l| !l.is_empty()) {
            let s = Setting::from_id(line).ok_or(LoadOutcome::UnknownId)?;
            if ids.contains(&s) {
                return Err(LoadOutcome::Duplicate);
            }
            ids.push(s);
        }
        let slots: [Setting; SLOT_COUNT] = ids.try_into().map_err(|_| LoadOutcome::WrongCount)?;
        Ok(Self(slots))
    }
    /// Rust Dev data-folder location under the given LOCALAPPDATA root.
    pub fn path(local_app_data: &Path) -> PathBuf {
        local_app_data.join("Awl-Rust-Dev/sidebar-slots.txt")
    }
    /// Bounded read; every failure yields defaults plus a distinct outcome.
    pub fn load(path: &Path) -> (Self, LoadOutcome) {
        use std::io::Read;
        let file = match std::fs::File::open(path) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return (Self::default(), LoadOutcome::Missing);
            }
            Err(_) => return (Self::default(), LoadOutcome::ReadError),
        };
        let mut bytes = Vec::new();
        if file
            .take(SLOTS_MAX_BYTES + 1)
            .read_to_end(&mut bytes)
            .is_err()
        {
            return (Self::default(), LoadOutcome::ReadError);
        }
        if bytes.len() as u64 > SLOTS_MAX_BYTES {
            return (Self::default(), LoadOutcome::Oversize);
        }
        let parsed = std::str::from_utf8(&bytes)
            .map_err(|_| LoadOutcome::Malformed)
            .and_then(Self::parse);
        match parsed {
            Ok(s) => (s, LoadOutcome::Loaded),
            Err(o) => (Self::default(), o),
        }
    }
    /// Atomic replace through a sibling temp file.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temp = path.with_extension("txt.tmp");
        std::fs::write(&temp, self.serialize())?;
        std::fs::rename(temp, path)
    }
}

/// Movement before a gesture is classified, in DIP.
pub const SLOP: f64 = 6.;
/// Fraction of drawer width that commits an open or a close.
pub const COMMIT: f64 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Undecided,
    Drawer,
    Slider(usize),
    /// Moved past slop in a direction that does nothing (no writes, no drawer).
    Ignored,
}
/// One press-to-release gesture on the right strip or open drawer.
#[derive(Clone, Copy, Debug)]
pub struct Gesture {
    start: [f64; 2],
    last: [f64; 2],
    width: f64,
    was_open: bool,
    lane: Option<usize>,
    decision: Decision,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Release {
    pub open: bool,
    pub slider: Option<usize>,
}
impl Gesture {
    /// `lane` is the slider track under the press, if any; `width` is the drawer width.
    pub fn press(x: f64, y: f64, width: f64, was_open: bool, lane: Option<usize>) -> Self {
        Self {
            start: [x, y],
            last: [x, y],
            width: width.max(1.),
            was_open,
            lane,
            decision: Decision::Undecided,
        }
    }
    pub fn motion(&mut self, x: f64, y: f64) -> Decision {
        self.last = [x, y];
        if self.decision != Decision::Undecided {
            return self.decision;
        }
        let dx = self.start[0] - x; // leftward positive
        let dy = y - self.start[1];
        if dx.hypot(dy) <= SLOP {
            return Decision::Undecided;
        }
        self.decision = if dx.abs() >= dy.abs() {
            if (dx > 0.) != self.was_open {
                Decision::Drawer
            } else {
                Decision::Ignored
            }
        } else {
            // The slim strip stays attached to an open drawer (slice 3), so a
            // vertical drag on a track is a slider drag either way.
            match self.lane {
                Some(lane) => Decision::Slider(lane),
                None => Decision::Ignored,
            }
        };
        self.decision
    }
    pub fn decision(&self) -> Decision {
        self.decision
    }
    pub fn was_open(&self) -> bool {
        self.was_open
    }
    pub fn lane(&self) -> Option<usize> {
        self.lane
    }
    /// The only lane a caller may write device levels for during this gesture.
    pub fn slider_lane(&self) -> Option<usize> {
        match self.decision {
            Decision::Slider(lane) => Some(lane),
            _ => None,
        }
    }
    /// Drawer openness 0..=1 to draw now.
    pub fn progress(&self) -> f64 {
        let base = if self.was_open { 1. } else { 0. };
        if self.decision != Decision::Drawer {
            return base;
        }
        ((self.start[0] - self.last[0]) / self.width + base).clamp(0., 1.)
    }
    pub fn release(self) -> Release {
        let open = match self.decision {
            Decision::Drawer if self.was_open => 1. - self.progress() < COMMIT,
            Decision::Drawer => self.progress() >= COMMIT,
            _ => self.was_open,
        };
        Release {
            open,
            slider: self.slider_lane(),
        }
    }
    /// Cancel or capture loss: prior drawer state, no writes.
    pub fn cancel(self) -> bool {
        self.was_open
    }
}

pub const DRAWER_MIN_WIDTH: f64 = 280.;
/// Drawer plus the attached 74 DIP slim strip stays within the unchanged
/// 512 DIP core section limit (owner decision 2026-12-02: narrower drawer).
pub const DRAWER_MAX_WIDTH: f64 = 438.;
pub const DRAWER_MARGIN: f64 = 8.;
pub fn drawer_width(w: f64) -> f64 {
    (w / 3.)
        .max(DRAWER_MIN_WIDTH)
        .min(DRAWER_MAX_WIDTH)
        .min(w - 2. * DRAWER_MARGIN)
        .max(1.)
}
/// Drawer rectangle [l, t, r, b] in monitor DIP at openness `progress`.
pub fn drawer_rect(w: f64, h: f64, progress: f64) -> [f64; 4] {
    let width = drawer_width(w);
    let left = w - width * progress.clamp(0., 1.);
    [
        left,
        DRAWER_MARGIN,
        left + width,
        (h - DRAWER_MARGIN).max(DRAWER_MARGIN + 1.),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Notifications,
    Configuration,
}
pub const TABS: [Tab; 2] = [Tab::Notifications, Tab::Configuration];

/// The nine panel choices (slice 3): the tray shows three, the grid the rest.
pub const PANEL_CHOICES: [Setting; 9] = [
    Setting::Wifi,
    Setting::Bluetooth,
    Setting::Battery,
    Setting::Airplane,
    Setting::Hotspot,
    Setting::Cellular,
    Setting::Cast,
    Setting::DisplayLayout,
    Setting::NearbySharing,
];
/// Quick tiles: every panel choice not currently in a tray slot.
pub fn quick_tiles(slots: &Slots) -> Vec<Setting> {
    PANEL_CHOICES
        .iter()
        .copied()
        .filter(|s| !slots.0.contains(s))
        .collect()
}

const PAD: f64 = 16.;
const TAB_H: f64 = 36.;
const HEADER_H: f64 = 24.;
pub const TRAY_TILE_H: f64 = 104.;
pub const PILL_H: f64 = 52.;
const QUICK_LABEL: f64 = 22.;
const GAP: f64 = 10.;
const ROW_GAP: f64 = 16.;
pub const FOOTER_H: f64 = 56.;
pub const QUICK_COLUMNS: usize = 3;

/// System tab layout in monitor DIP. Scrolled content (header, tray tiles and
/// quick tiles) is at scroll 0: draw and hit-test at `y - scroll`, clipped to
/// `viewport`. Tabs and the footer never scroll.
#[derive(Clone, Debug, PartialEq)]
pub struct ConfigLayout {
    pub tabs: [[f64; 4]; 2],
    pub viewport: [f64; 4],
    pub header: [f64; 4],
    pub edit: [f64; 4],
    pub slots: [[f64; 4]; SLOT_COUNT],
    /// Each quick tile: the whole tile; its pill is the top PILL_H.
    pub quick: Vec<(Setting, [f64; 4])>,
    pub footer: [f64; 4],
    pub all_settings: [f64; 4],
    pub content_bottom: f64,
}
impl ConfigLayout {
    pub fn new(rect: [f64; 4], quick: &[Setting]) -> Self {
        let [l, t, r, b] = rect;
        let half = (r - l - 2. * PAD - 4.) / 2.;
        let tabs = std::array::from_fn(|i| {
            let x = l + PAD + i as f64 * (half + 4.);
            [x, t + PAD, x + half, t + PAD + TAB_H]
        });
        let footer = [l, (b - FOOTER_H).max(t + PAD + TAB_H), r, b];
        let viewport = [
            l + PAD,
            t + 2. * PAD + TAB_H,
            r - PAD,
            footer[1].max(t + 2. * PAD + TAB_H),
        ];
        let inner = viewport[2] - viewport[0];
        let header = [
            viewport[0],
            viewport[1],
            viewport[2],
            viewport[1] + HEADER_H,
        ];
        let edit = [header[2] - 64., header[1], header[2], header[3]];
        let tile_w = (inner - 2. * GAP) / SLOT_COUNT as f64;
        let slots_top = header[3] + 8.;
        let slots = std::array::from_fn(|i| {
            let x = viewport[0] + i as f64 * (tile_w + GAP);
            [x, slots_top, x + tile_w, slots_top + TRAY_TILE_H]
        });
        let quick_top = slots_top + TRAY_TILE_H + 18.;
        let quick_w = (inner - (QUICK_COLUMNS - 1) as f64 * GAP) / QUICK_COLUMNS as f64;
        let quick: Vec<_> = quick
            .iter()
            .enumerate()
            .map(|(i, &s)| {
                let (col, row) = ((i % QUICK_COLUMNS) as f64, (i / QUICK_COLUMNS) as f64);
                let x = viewport[0] + col * (quick_w + GAP);
                let y = quick_top + row * (PILL_H + QUICK_LABEL + ROW_GAP);
                (s, [x, y, x + quick_w, y + PILL_H + QUICK_LABEL])
            })
            .collect();
        let content_bottom = quick.last().map_or(slots_top + TRAY_TILE_H, |q| q.1[3]);
        let all_settings = [r - PAD - 132., footer[1] + 10., r - PAD, footer[3] - 10.];
        Self {
            tabs,
            viewport,
            header,
            edit,
            slots,
            quick,
            footer,
            all_settings,
            content_bottom,
        }
    }
    pub fn max_scroll(&self) -> f64 {
        (self.content_bottom - self.viewport[3]).max(0.)
    }
    pub fn clamp_scroll(&self, scroll: f64) -> f64 {
        scroll.clamp(0., self.max_scroll())
    }
    /// Smallest scroll change that brings `item` fully into the viewport.
    pub fn reveal(&self, scroll: f64, item: [f64; 4]) -> f64 {
        let top = self.viewport[1] + scroll;
        let bottom = self.viewport[3] + scroll;
        let s = if item[1] < top {
            item[1] - self.viewport[1]
        } else if item[3] > bottom {
            item[3] - self.viewport[3]
        } else {
            scroll
        };
        self.clamp_scroll(s)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadioKind {
    Wifi,
    Bluetooth,
}
impl RadioKind {
    pub fn setting(self) -> Setting {
        match self {
            RadioKind::Wifi => Setting::Wifi,
            RadioKind::Bluetooth => Setting::Bluetooth,
        }
    }
}
/// Windows RadioAccessStatus, mirrored without a platform dependency.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Allowed,
    DeniedByUser,
    DeniedBySystem,
    Unspecified,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    RequestAccess(RadioKind),
    SetState(RadioKind, bool),
    /// One-shot confirmation deadline; deliver `RadioToggle::timeout` when it fires.
    ArmTimeout(RadioKind),
    OpenSettings(&'static str),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToggleState {
    Idle,
    Requesting {
        on: bool,
    },
    Applying {
        on: bool,
    },
    Confirmed,
    /// Request rejected/failed/unconfirmed: offer the explicit Settings action.
    Fallback,
}
/// Inline radio toggle. The displayed state is always `actual`, never the target.
#[derive(Clone, Copy, Debug)]
pub struct RadioToggle {
    pub kind: RadioKind,
    actual: Radio,
    state: ToggleState,
}
impl RadioToggle {
    pub fn new(kind: RadioKind) -> Self {
        Self {
            kind,
            actual: Radio::Unknown,
            state: ToggleState::Idle,
        }
    }
    pub fn actual(&self) -> Radio {
        self.actual
    }
    pub fn state(&self) -> ToggleState {
        self.state
    }
    pub fn fallback_uri(&self) -> Option<&'static str> {
        (self.state == ToggleState::Fallback).then(|| self.kind.setting().settings_uri())
    }
    /// Explicit user click on the toggle.
    pub fn click(&mut self) -> Vec<Effect> {
        if matches!(
            self.state,
            ToggleState::Requesting { .. } | ToggleState::Applying { .. }
        ) {
            return vec![];
        }
        let on = match self.actual {
            Radio::On => false,
            Radio::Off => true,
            Radio::Unknown => {
                self.state = ToggleState::Fallback;
                return vec![];
            }
        };
        self.state = ToggleState::Requesting { on };
        vec![Effect::RequestAccess(self.kind)]
    }
    pub fn access(&mut self, access: Access) -> Vec<Effect> {
        let ToggleState::Requesting { on } = self.state else {
            return vec![];
        };
        if access == Access::Allowed {
            self.state = ToggleState::Applying { on };
            vec![
                Effect::SetState(self.kind, on),
                Effect::ArmTimeout(self.kind),
            ]
        } else {
            self.state = ToggleState::Fallback;
            vec![]
        }
    }
    /// Result of queuing SetState; `false` covers errors and non-Allowed results.
    pub fn set_result(&mut self, queued: bool) {
        if !queued && matches!(self.state, ToggleState::Applying { .. }) {
            self.state = ToggleState::Fallback;
        }
    }
    /// Actual StateChanged (or initial read) from the OS.
    pub fn state_changed(&mut self, actual: Radio) {
        self.actual = actual;
        if let ToggleState::Applying { on } = self.state
            && actual == if on { Radio::On } else { Radio::Off }
        {
            self.state = ToggleState::Confirmed;
        }
    }
    pub fn timeout(&mut self) {
        if matches!(self.state, ToggleState::Applying { .. }) {
            self.state = ToggleState::Fallback;
        }
    }
    /// Explicit click on the offered Open settings action.
    pub fn open_settings(&mut self) -> Vec<Effect> {
        self.state = ToggleState::Idle;
        vec![Effect::OpenSettings(self.kind.setting().settings_uri())]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeedState {
    /// Default: Awl's notification access is not enabled.
    NotEnabled,
    Loading,
    Empty,
    Denied,
    Unavailable,
    Ready,
}
pub const FEED_CAP: usize = 256;
/// One notification held only in memory while the feed is on.
#[derive(Clone, PartialEq, Eq)]
pub struct Notification {
    pub id: u32,
    pub app: String,
    pub title: String,
    pub body: String,
    pub arrived: u64,
}
impl std::fmt::Debug for Notification {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Notification {{ id: {}, contents: <redacted> }}",
            self.id
        )
    }
}
#[derive(Debug, PartialEq, Eq)]
pub struct Group<'a> {
    pub app: &'a str,
    pub entries: Vec<&'a Notification>,
}
/// Bounded, ephemeral feed; contents are cleared whenever it is not Ready/Empty.
#[derive(Debug)]
pub struct Feed {
    state: FeedState,
    entries: VecDeque<Notification>,
}
impl Default for Feed {
    fn default() -> Self {
        Self {
            state: FeedState::NotEnabled,
            entries: VecDeque::new(),
        }
    }
}
impl Feed {
    pub fn state(&self) -> FeedState {
        self.state
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn loading(&mut self) {
        self.entries.clear();
        self.state = FeedState::Loading;
    }
    /// Turn off, revocation or unavailability: drop every owned entry.
    pub fn set_unready(&mut self, state: FeedState) {
        self.entries.clear();
        self.state = match state {
            FeedState::Ready | FeedState::Empty => FeedState::NotEnabled,
            s => s,
        };
    }
    pub fn loaded(&mut self) {
        self.state = if self.entries.is_empty() {
            FeedState::Empty
        } else {
            FeedState::Ready
        };
    }
    /// Add or replace by id; evict the oldest beyond FEED_CAP. Ignored unless loading/ready.
    pub fn add(&mut self, n: Notification) {
        if !matches!(
            self.state,
            FeedState::Loading | FeedState::Ready | FeedState::Empty
        ) {
            return;
        }
        self.entries.retain(|e| e.id != n.id);
        let at = self.entries.partition_point(|e| e.arrived > n.arrived);
        self.entries.insert(at, n);
        self.entries.truncate(FEED_CAP);
        if self.state != FeedState::Loading {
            self.state = FeedState::Ready;
        }
    }
    pub fn remove(&mut self, id: u32) {
        self.entries.retain(|e| e.id != id);
        if self.state == FeedState::Ready && self.entries.is_empty() {
            self.state = FeedState::Empty;
        }
    }
    pub fn clear(&mut self) {
        self.entries.clear();
        if self.state == FeedState::Ready {
            self.state = FeedState::Empty;
        }
    }
    /// Groups ordered by their newest entry; entries newest first.
    pub fn groups(&self) -> Vec<Group<'_>> {
        let mut groups: Vec<Group> = Vec::new();
        for e in &self.entries {
            match groups.iter_mut().find(|g| g.app == e.app) {
                Some(g) => g.entries.push(e),
                None => groups.push(Group {
                    app: &e.app,
                    entries: vec![e],
                }),
            }
        }
        groups
    }
}

/// Something in the drawer the pointer can hit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Tab(Tab),
    Edit,
    Slot(usize),
    Quick(Setting),
    AllSettings,
}
/// What a click asks the app to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    /// Slots changed; persist them.
    SlotsChanged,
    /// Inline radio toggle click (the app routes it through `RadioToggle`).
    Toggle(RadioKind),
    /// Explicit Windows Settings page.
    OpenSettings(&'static str),
}
/// The action a tile runs outside Edit mode.
pub fn tile_action(s: Setting) -> Action {
    match s {
        Setting::Wifi => Action::Toggle(RadioKind::Wifi),
        Setting::Bluetooth => Action::Toggle(RadioKind::Bluetooth),
        s => Action::OpenSettings(s.settings_uri()),
    }
}
/// Displayed value of a tile.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Toggle {
        actual: Radio,
        busy: bool,
        fallback: bool,
    },
    Text(String),
    OpenSettings,
}
impl Value {
    /// Lit (accent) when a radio is actually on or a live status is shown.
    pub fn lit(&self) -> bool {
        match self {
            Value::Toggle { actual, .. } => *actual == Radio::On,
            Value::Text(_) => true,
            Value::OpenSettings => false,
        }
    }
    /// Short caption under a tray tile's label.
    pub fn caption(&self, s: Setting) -> String {
        match self {
            Value::Toggle { fallback: true, .. } => "Open settings".into(),
            Value::Toggle { busy: true, .. } => "Working…".into(),
            Value::Toggle { actual, .. } => match (actual, s) {
                (Radio::On, Setting::Wifi) => "Connected".into(),
                (Radio::On, _) => "On".into(),
                (Radio::Off, _) => "Off".into(),
                (Radio::Unknown, _) => "Unknown".into(),
            },
            Value::Text(t) => t.clone(),
            Value::OpenSettings => "Settings".into(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct TileView {
    pub setting: Setting,
    pub rect: [f32; 4],
    pub value: Value,
}
/// Physical-pixel drawer snapshot for the renderer (monitor-local).
#[derive(Clone, Debug, PartialEq)]
pub struct DrawerView {
    pub scale: f32,
    pub rect: [f32; 4],
    pub tab: Tab,
    pub tabs: [[f32; 4]; 2],
    pub viewport: [f32; 4],
    pub header: [f32; 4],
    pub edit: [f32; 4],
    pub editing: bool,
    pub selected_slot: Option<usize>,
    /// Tray tiles, offset by scroll.
    pub slots: Vec<TileView>,
    /// Quick tiles intersecting the viewport, offset by scroll.
    pub quick: Vec<TileView>,
    pub footer: [f32; 4],
    pub all_settings: [f32; 4],
    pub feed: FeedState,
    pub hovered: Option<Item>,
    /// Scroll thumb [top, bottom] as fractions of the viewport, when scrollable.
    pub scroll_thumb: Option<[f32; 2]>,
}

pub const DRAWER_SECONDS: f64 = 0.22;
/// Per-monitor drawer state. Geometry is CPU f64 DIP, shared by drawing and input.
#[derive(Clone, Copy, Debug)]
pub struct Drawer {
    pub growth: crate::ui_motion::Ease,
    pub open: bool,
    pub gesture: Option<Gesture>,
    pub tab: Tab,
    pub scroll: f64,
    pub editing: bool,
    pub selected_slot: Option<usize>,
    pub hovered: Option<Item>,
}
impl Default for Drawer {
    fn default() -> Self {
        Self {
            growth: crate::ui_motion::Ease::new(0., DRAWER_SECONDS),
            open: false,
            gesture: None,
            // Notification access is not enabled yet, so open on the system tab.
            tab: Tab::Configuration,
            scroll: 0.,
            editing: false,
            selected_slot: None,
            hovered: None,
        }
    }
}
impl Drawer {
    /// Openness to draw now: follows the finger during a drawer drag.
    pub fn progress(&self) -> f64 {
        match self.gesture {
            Some(g) if g.decision() == Decision::Drawer => g.progress(),
            _ => f64::from(self.growth.value),
        }
    }
    pub fn visible(&self) -> bool {
        self.progress() > 0.
    }
    pub fn active(&self) -> bool {
        self.growth.active()
    }
    /// Animate from the current openness to open/closed.
    pub fn settle(&mut self, open: bool) {
        let from = self.progress() as f32;
        self.gesture = None;
        self.open = open;
        self.growth = crate::ui_motion::Ease::new(from, DRAWER_SECONDS);
        self.growth.target(if open { 1. } else { 0. });
        if !open {
            self.editing = false;
            self.selected_slot = None;
            self.hovered = None;
        }
    }
    pub fn advance(&mut self, dt: f64) -> bool {
        self.growth.advance(dt)
    }
    pub fn layout(&self, w: f64, h: f64, quick: &[Setting]) -> ConfigLayout {
        ConfigLayout::new(drawer_rect(w, h, self.progress()), quick)
    }
    pub fn contains(&self, w: f64, h: f64, x: f64, y: f64) -> bool {
        let r = drawer_rect(w, h, self.progress());
        self.visible() && x >= r[0] && x < r[2] && y >= r[1] && y < r[3]
    }
    pub fn hit(&self, layout: &ConfigLayout, x: f64, y: f64) -> Option<Item> {
        let inside = |r: [f64; 4], y: f64| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
        for (i, &r) in layout.tabs.iter().enumerate() {
            if inside(r, y) {
                return Some(Item::Tab(TABS[i]));
            }
        }
        if self.tab != Tab::Configuration {
            return None;
        }
        if inside(layout.all_settings, y) {
            return Some(Item::AllSettings);
        }
        if !inside(layout.viewport, y) {
            return None;
        }
        let y = y + self.scroll;
        if inside(layout.edit, y) {
            return Some(Item::Edit);
        }
        if let Some(i) = layout.slots.iter().position(|&r| inside(r, y)) {
            return Some(Item::Slot(i));
        }
        layout
            .quick
            .iter()
            .find(|(_, r)| inside(*r, y))
            .map(|(s, _)| Item::Quick(*s))
    }
    pub fn scroll_by(&mut self, layout: &ConfigLayout, dy: f64) -> bool {
        let next = layout.clamp_scroll(self.scroll + dy);
        let changed = next != self.scroll;
        self.scroll = next;
        changed
    }
    /// A completed click (press and release on the same item).
    pub fn activate(&mut self, item: Item, slots: &mut Slots) -> Action {
        match item {
            Item::Tab(tab) => {
                self.tab = tab;
                self.editing = false;
                self.selected_slot = None;
                Action::None
            }
            Item::Edit => {
                self.editing = !self.editing;
                self.selected_slot = None;
                Action::None
            }
            Item::AllSettings => Action::OpenSettings(Setting::AllSettings.settings_uri()),
            Item::Slot(i) if self.editing => match self.selected_slot {
                None => {
                    self.selected_slot = Some(i);
                    Action::None
                }
                Some(j) if j == i => {
                    self.selected_slot = None;
                    Action::None
                }
                Some(j) => {
                    slots.0.swap(i, j);
                    self.selected_slot = None;
                    Action::SlotsChanged
                }
            },
            Item::Slot(i) => tile_action(slots.0[i]),
            Item::Quick(s) if self.editing => match self.selected_slot.take() {
                Some(i) => {
                    slots.assign(i, s);
                    Action::SlotsChanged
                }
                None => Action::None,
            },
            Item::Quick(s) => tile_action(s),
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn view(
        &self,
        w: f64,
        h: f64,
        scale: f32,
        slots: &Slots,
        feed: FeedState,
        value: impl Fn(Setting) -> Value,
    ) -> Option<DrawerView> {
        if !self.visible() {
            return None;
        }
        let quick = quick_tiles(slots);
        let layout = self.layout(w, h, &quick);
        let s = f64::from(scale);
        let px = |r: [f64; 4], dy: f64| {
            [
                (r[0] * s) as f32,
                ((r[1] - dy) * s) as f32,
                (r[2] * s) as f32,
                ((r[3] - dy) * s) as f32,
            ]
        };
        let vp = layout.viewport;
        let visible = |r: &[f64; 4]| r[3] - self.scroll > vp[1] && r[1] - self.scroll < vp[3];
        let max = layout.max_scroll();
        let span = vp[3] - vp[1];
        let scroll_thumb = (max > 0.).then(|| {
            let total = span + max;
            [
                (self.scroll / total) as f32,
                ((self.scroll + span) / total) as f32,
            ]
        });
        Some(DrawerView {
            scale,
            rect: px(drawer_rect(w, h, self.progress()), 0.),
            tab: self.tab,
            tabs: layout.tabs.map(|r| px(r, 0.)),
            viewport: px(vp, 0.),
            header: px(layout.header, self.scroll),
            edit: px(layout.edit, self.scroll),
            editing: self.editing,
            selected_slot: self.selected_slot,
            slots: layout
                .slots
                .iter()
                .zip(slots.0)
                .map(|(r, setting)| TileView {
                    setting,
                    rect: px(*r, self.scroll),
                    value: value(setting),
                })
                .collect(),
            quick: layout
                .quick
                .iter()
                .filter(|(_, r)| visible(r))
                .map(|(setting, r)| TileView {
                    setting: *setting,
                    rect: px(*r, self.scroll),
                    value: value(*setting),
                })
                .collect(),
            footer: px(layout.footer, 0.),
            all_settings: px(layout.all_settings, 0.),
            feed,
            hovered: self.hovered,
            scroll_thumb,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEASIBILITY: &str = include_str!("../../../docs/SYSTEM_CONFIGURATION_FEASIBILITY.md");

    #[test]
    fn catalog_matches_feasibility_table_and_round_trips() {
        let uris: Vec<&str> = FEASIBILITY
            .lines()
            .filter(|l| {
                l.starts_with("| ") && !l.starts_with("| Setting") && !l.starts_with("| ---")
            })
            .map(|l| l.rsplit('|').nth(1).unwrap().trim())
            .collect();
        assert_eq!(uris.len(), Setting::ALL.len(), "one entry per table row");
        for (&s, uri) in Setting::ALL.iter().zip(&uris) {
            assert_eq!(s.settings_uri(), *uri, "{s:?}");
            assert_eq!(Setting::from_id(s.id()), Some(s));
            assert!(s.id().bytes().all(|b| b.is_ascii_lowercase() || b == b'-'));
            assert!(!s.label().is_empty());
        }
        let mut ids: Vec<_> = Setting::ALL.iter().map(|s| s.id()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), Setting::ALL.len());
        let toggles: Vec<_> = Setting::ALL
            .iter()
            .filter(|s| s.kind() == Kind::RadioToggle)
            .copied()
            .collect();
        assert_eq!(toggles, [Setting::Wifi, Setting::Bluetooth]);
        for s in [
            Setting::Airplane,
            Setting::Hotspot,
            Setting::NightLight,
            Setting::DoNotDisturb,
            Setting::Cast,
        ] {
            assert_eq!(
                s.kind(),
                Kind::Settings,
                "{s:?} must not pretend to be stateful"
            );
        }
    }

    #[test]
    fn every_setting_assigns_to_every_slot_and_slots_stay_distinct() {
        assert_eq!(
            Slots::default().0,
            [Setting::Wifi, Setting::Bluetooth, Setting::Battery]
        );
        for slot in 0..SLOT_COUNT {
            for &s in Setting::ALL {
                let mut slots = Slots::default();
                assert!(slots.assign(slot, s));
                assert_eq!(slots.0[slot], s);
                let mut seen = slots.0.to_vec();
                seen.sort();
                seen.dedup();
                assert_eq!(seen.len(), SLOT_COUNT, "{slot} {s:?}");
            }
        }
        let mut slots = Slots::default();
        slots.assign(0, Setting::Battery);
        assert_eq!(
            slots.0,
            [Setting::Battery, Setting::Bluetooth, Setting::Wifi]
        );
        assert!(!slots.assign(3, Setting::Vpn));
        let offered = choices(|s| match s {
            Setting::Cellular => Support::Unsupported,
            Setting::Touchpad => Support::Unknown,
            _ => Support::Supported,
        });
        assert!(!offered.contains(&Setting::Cellular));
        assert!(offered.contains(&Setting::Touchpad));
        assert_eq!(offered.len(), Setting::ALL.len() - 1);
    }

    #[test]
    fn slot_persistence_round_trips_and_bounds_every_failure() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/system-panel-slots");
        std::fs::create_dir_all(&dir).unwrap();
        let path = Slots::path(&dir);
        let _ = std::fs::remove_file(&path);
        assert_eq!(Slots::load(&path), (Slots::default(), LoadOutcome::Missing));
        let chosen = Slots([Setting::Vpn, Setting::Volume, Setting::AllSettings]);
        chosen.save(&path).unwrap();
        assert_eq!(Slots::load(&path), (chosen, LoadOutcome::Loaded));
        assert!(!path.with_extension("txt.tmp").exists());
        let cases: [(&[u8], LoadOutcome); 7] = [
            (b"garbage", LoadOutcome::Malformed),
            (b"\xff\xfe", LoadOutcome::Malformed),
            (
                b"awl-sidebar-slots v1\nwifi\nfloppy\nbattery\n",
                LoadOutcome::UnknownId,
            ),
            (
                b"awl-sidebar-slots v1\nwifi\nwifi\nbattery\n",
                LoadOutcome::Duplicate,
            ),
            (
                b"awl-sidebar-slots v1\nwifi\nbattery\n",
                LoadOutcome::WrongCount,
            ),
            (
                b"awl-sidebar-slots v1\nwifi\nbattery\nvpn\nproxy\n",
                LoadOutcome::WrongCount,
            ),
            (
                b"awl-sidebar-slots v1\r\nvpn\r\nproxy\r\nmouse\r\n",
                LoadOutcome::Loaded,
            ),
        ];
        for (bytes, outcome) in cases {
            std::fs::write(&path, bytes).unwrap();
            let (slots, got) = Slots::load(&path);
            assert_eq!(got, outcome, "{:?}", String::from_utf8_lossy(bytes));
            if outcome != LoadOutcome::Loaded {
                assert_eq!(slots, Slots::default());
            }
        }
        let mut big = Slots::default().serialize().into_bytes();
        big.resize(SLOTS_MAX_BYTES as usize + 1, b'\n');
        std::fs::write(&path, big).unwrap();
        assert_eq!(
            Slots::load(&path),
            (Slots::default(), LoadOutcome::Oversize)
        );
    }

    /// Feed a gesture; record every device write a caller would issue.
    fn run(g: &mut Gesture, path: &[[f64; 2]], writes: &mut Vec<usize>) {
        for &[x, y] in path {
            g.motion(x, y);
            if let Some(lane) = g.slider_lane() {
                writes.push(lane);
            }
        }
    }

    #[test]
    fn pull_versus_slider_arbitration_and_cancel_issue_no_stray_writes() {
        let w = 300.;
        // Within slop: undecided, no writes.
        let mut g = Gesture::press(1000., 400., w, false, Some(0));
        let mut writes = vec![];
        run(&mut g, &[[997., 402.], [1004., 403.]], &mut writes);
        assert_eq!(g.decision(), Decision::Undecided);
        assert!(writes.is_empty());
        assert_eq!(
            g.release(),
            Release {
                open: false,
                slider: None
            }
        );
        // Leftward pull on a slider track: drawer, zero writes, commit at 35%.
        let mut g = Gesture::press(1000., 400., w, false, Some(1));
        run(
            &mut g,
            &[[992., 402.], [950., 420.], [890., 430.]],
            &mut writes,
        );
        assert_eq!(g.decision(), Decision::Drawer);
        assert!(writes.is_empty());
        assert!((g.progress() - 110. / w).abs() < 1e-9);
        assert_eq!(
            g.release(),
            Release {
                open: true,
                slider: None
            }
        );
        let mut g = Gesture::press(1000., 400., w, false, Some(1));
        run(&mut g, &[[900., 400.]], &mut writes);
        assert_eq!(g.release().open, false, "33% does not commit");
        assert!(writes.is_empty());
        // Vertical on a track: slider writes for that lane only.
        let mut g = Gesture::press(1000., 400., w, false, Some(1));
        run(&mut g, &[[1001., 390.], [1003., 300.]], &mut writes);
        assert_eq!(writes, [1, 1]);
        assert_eq!(
            g.release(),
            Release {
                open: false,
                slider: Some(1)
            }
        );
        writes.clear();
        // Vertical off a track, or rightward while closed: ignored.
        for (lane, to) in [(None, [1000., 300.]), (Some(0), [1050., 401.])] {
            let mut g = Gesture::press(1000., 400., w, false, lane);
            run(&mut g, &[to], &mut writes);
            assert_eq!(g.decision(), Decision::Ignored);
            assert_eq!(g.release().open, false);
        }
        assert!(writes.is_empty());
        // Cancel / capture loss mid-pull restores the prior state.
        for was_open in [false, true] {
            let mut g = Gesture::press(1000., 400., w, was_open, Some(0));
            run(
                &mut g,
                &[[if was_open { 1200. } else { 800. }, 400.]],
                &mut writes,
            );
            assert_eq!(g.decision(), Decision::Drawer);
            assert_eq!(g.cancel(), was_open);
        }
        assert!(writes.is_empty());
        // Open drawer dragged right: 35% closes, less stays open; no slider writes.
        let mut g = Gesture::press(800., 400., w, true, Some(0));
        run(&mut g, &[[910., 400.]], &mut writes);
        assert_eq!(g.release().open, false);
        let mut g = Gesture::press(800., 400., w, true, Some(0));
        run(&mut g, &[[900., 450.]], &mut writes);
        assert_eq!(g.release().open, true);
        assert!(writes.is_empty());
        // Slice 3: the slim strip stays attached to the open drawer, so a
        // vertical drag on its track is a slider drag; off a track it is ignored.
        let mut g = Gesture::press(800., 400., w, true, Some(0));
        run(&mut g, &[[800., 200.]], &mut writes);
        assert_eq!(g.decision(), Decision::Slider(0));
        assert_eq!(writes, [0]);
        let mut g = Gesture::press(800., 400., w, true, None);
        run(&mut g, &[[800., 200.]], &mut writes);
        assert_eq!(g.decision(), Decision::Ignored);
        assert_eq!(writes, [0]);
    }

    #[test]
    fn drawer_layout_matrix_fits_and_every_entry_is_reachable() {
        for w in [640., 800., 1280., 1600.] {
            for h in [300., 360., 480., 600., 768., 900., 1080.] {
                let rect = drawer_rect(w, h, 1.);
                let width = rect[2] - rect[0];
                assert!(width >= DRAWER_MIN_WIDTH.min(w - 16.) && width <= w - 16.);
                let third = (w / 3.).max(DRAWER_MIN_WIDTH).min(DRAWER_MAX_WIDTH);
                assert!((width - third).abs() < 1e-9);
                assert!(width + crate::quick_controls::WIDTH as f64 <= 512.);
                assert_eq!([rect[1], h - rect[3]], [DRAWER_MARGIN, DRAWER_MARGIN]);
                assert_eq!(rect[2], w);
                assert_eq!(drawer_rect(w, h, 0.)[0], w);
                let quick = quick_tiles(&Slots::default());
                assert_eq!(quick.len(), 6);
                let layout = ConfigLayout::new(rect, &quick);
                assert_eq!(layout.tabs.len(), TABS.len());
                assert!(layout.tabs[0][2] < layout.tabs[1][0]);
                let inside_x = |r: [f64; 4]| r[0] >= rect[0] && r[2] <= rect[2];
                // Footer is fixed inside the drawer, below the viewport.
                assert!(inside_x(layout.footer) && layout.footer[3] <= rect[3]);
                assert!(layout.viewport[3] <= layout.footer[1] + 1e-9);
                assert!(
                    inside_x(layout.all_settings) && layout.all_settings[1] >= layout.footer[1]
                );
                let mut items: Vec<[f64; 4]> = vec![layout.header, layout.edit];
                items.extend(layout.slots);
                items.extend(layout.quick.iter().map(|q| q.1));
                for pair in layout.slots.windows(2) {
                    assert!(pair[0][2] <= pair[1][0], "slot overlap {w}x{h}");
                }
                for (i, a) in layout.quick.iter().enumerate() {
                    for b in &layout.quick[i + 1..] {
                        let apart = a.1[2] <= b.1[0]
                            || b.1[2] <= a.1[0]
                            || a.1[3] <= b.1[1]
                            || b.1[3] <= a.1[1];
                        assert!(apart, "quick overlap {w}x{h}");
                    }
                    assert!(a.1[1] >= layout.slots[0][3], "quick below tray {w}x{h}");
                }
                assert!(layout.header[3] <= layout.slots[0][1]);
                for item in items {
                    assert!(inside_x(item), "{w}x{h} horizontal clip");
                    assert!(item[2] - item[0] > 40.);
                    let s = layout.reveal(0., item);
                    assert!(s <= layout.max_scroll() + 1e-9);
                    assert!(
                        item[1] - s >= layout.viewport[1] - 1e-9
                            && item[3] - s <= layout.viewport[3] + 1e-9,
                        "{w}x{h} unreachable"
                    );
                }
                assert_eq!(layout.clamp_scroll(1e9), layout.max_scroll());
                assert_eq!(layout.clamp_scroll(-5.), 0.);
            }
        }
    }

    #[test]
    fn nine_choices_tiles_and_edit_mode_swaps() {
        for c in PANEL_CHOICES {
            assert!(Setting::ALL.contains(&c));
            assert!(
                !c.label().is_empty() && c.label().len() <= 16,
                "{c:?} short label"
            );
        }
        for slot in 0..SLOT_COUNT {
            for c in PANEL_CHOICES {
                let mut slots = Slots::default();
                slots.assign(slot, c);
                let tiles = quick_tiles(&slots);
                assert_eq!(tiles.len(), 6);
                assert!(!tiles.contains(&c));
            }
        }
        // Outside Edit, clicks run the tile's action.
        let mut d = Drawer::default();
        let mut slots = Slots::default();
        assert_eq!(
            d.activate(Item::Slot(0), &mut slots),
            Action::Toggle(RadioKind::Wifi)
        );
        assert_eq!(
            d.activate(Item::Slot(2), &mut slots),
            Action::OpenSettings("ms-settings:batterysaver")
        );
        assert_eq!(
            d.activate(Item::Quick(Setting::Airplane), &mut slots),
            Action::OpenSettings("ms-settings:network-airplanemode")
        );
        assert_eq!(
            d.activate(Item::AllSettings, &mut slots),
            Action::OpenSettings("ms-settings:")
        );
        // Edit: slot then tile assigns; slot then slot switches places.
        assert_eq!(d.activate(Item::Edit, &mut slots), Action::None);
        assert!(d.editing);
        assert_eq!(
            d.activate(Item::Quick(Setting::Cast), &mut slots),
            Action::None,
            "no slot picked"
        );
        assert_eq!(d.activate(Item::Slot(1), &mut slots), Action::None);
        assert_eq!(d.selected_slot, Some(1));
        assert_eq!(
            d.activate(Item::Quick(Setting::Cast), &mut slots),
            Action::SlotsChanged
        );
        assert_eq!(slots.0, [Setting::Wifi, Setting::Cast, Setting::Battery]);
        assert_eq!(d.activate(Item::Slot(0), &mut slots), Action::None);
        assert_eq!(d.activate(Item::Slot(2), &mut slots), Action::SlotsChanged);
        assert_eq!(slots.0, [Setting::Battery, Setting::Cast, Setting::Wifi]);
        assert_eq!(d.activate(Item::Slot(1), &mut slots), Action::None);
        assert_eq!(
            d.activate(Item::Slot(1), &mut slots),
            Action::None,
            "same slot deselects"
        );
        assert_eq!(d.selected_slot, None);
        assert_eq!(d.activate(Item::Edit, &mut slots), Action::None);
        assert!(!d.editing);
        // Older slot files with non-choice settings still load and display.
        let legacy = Slots([Setting::Vpn, Setting::Volume, Setting::Wifi]);
        assert_eq!(Slots::parse(&legacy.serialize()), Ok(legacy));
        assert_eq!(quick_tiles(&legacy).len(), 8);
    }

    /// Fake radio: records every call, never reaches a real device.
    struct FakeRadio {
        access: Access,
        queues: bool,
        confirms: bool,
        actual: Radio,
        calls: Vec<Effect>,
    }
    impl FakeRadio {
        fn execute(&mut self, t: &mut RadioToggle, effects: Vec<Effect>) {
            for e in effects {
                self.calls.push(e);
                match e {
                    Effect::RequestAccess(_) => {
                        let more = t.access(self.access);
                        self.execute(t, more);
                    }
                    Effect::SetState(_, on) => {
                        t.set_result(self.queues);
                        if self.queues && self.confirms {
                            self.actual = if on { Radio::On } else { Radio::Off };
                            t.state_changed(self.actual);
                        }
                    }
                    Effect::ArmTimeout(_) | Effect::OpenSettings(_) => {}
                }
            }
        }
    }
    fn fake(access: Access, queues: bool, confirms: bool) -> (FakeRadio, RadioToggle) {
        let mut t = RadioToggle::new(RadioKind::Bluetooth);
        t.state_changed(Radio::Off);
        let f = FakeRadio {
            access,
            queues,
            confirms,
            actual: Radio::Off,
            calls: vec![],
        };
        (f, t)
    }

    #[test]
    fn radio_toggle_confirms_only_on_actual_state_and_falls_back_to_settings() {
        // Allowed and confirmed.
        let (mut f, mut t) = fake(Access::Allowed, true, true);
        assert!(f.calls.is_empty(), "no request without a click");
        let e = t.click();
        f.execute(&mut t, e);
        assert_eq!(
            f.calls,
            [
                Effect::RequestAccess(RadioKind::Bluetooth),
                Effect::SetState(RadioKind::Bluetooth, true),
                Effect::ArmTimeout(RadioKind::Bluetooth)
            ]
        );
        assert_eq!((t.state(), t.actual()), (ToggleState::Confirmed, Radio::On));
        // Allowed but never confirmed: display stays actual, then timeout falls back.
        let (mut f, mut t) = fake(Access::Allowed, true, false);
        let e = t.click();
        f.execute(&mut t, e);
        assert_eq!(t.actual(), Radio::Off, "no optimistic On");
        assert_eq!(t.state(), ToggleState::Applying { on: true });
        assert!(t.click().is_empty(), "busy toggle ignores repeat clicks");
        t.state_changed(Radio::Off);
        assert_eq!(t.state(), ToggleState::Applying { on: true });
        t.timeout();
        assert_eq!(t.fallback_uri(), Some("ms-settings:bluetooth"));
        assert_eq!(t.actual(), Radio::Off);
        // Denials and queue errors: fallback, exactly one request, no retry.
        for (access, queues) in [
            (Access::DeniedByUser, true),
            (Access::DeniedBySystem, true),
            (Access::Unspecified, true),
            (Access::Allowed, false),
        ] {
            let (mut f, mut t) = fake(access, queues, true);
            let e = t.click();
            f.execute(&mut t, e);
            assert_eq!(t.state(), ToggleState::Fallback, "{access:?}");
            assert_eq!(t.actual(), Radio::Off);
            let requests = f
                .calls
                .iter()
                .filter(|c| matches!(c, Effect::RequestAccess(_)))
                .count();
            assert_eq!(requests, 1);
            if access != Access::Allowed {
                assert!(!f.calls.iter().any(|c| matches!(c, Effect::SetState(..))));
            }
            assert_eq!(
                t.open_settings(),
                [Effect::OpenSettings("ms-settings:bluetooth")]
            );
            assert_eq!(t.state(), ToggleState::Idle);
        }
        // Unknown actual state: no request, Settings fallback for Wi-Fi.
        let mut t = RadioToggle::new(RadioKind::Wifi);
        assert!(t.click().is_empty());
        assert_eq!(t.fallback_uri(), Some("ms-settings:network-wifi"));
    }

    fn note(id: u32, app: &str, arrived: u64) -> Notification {
        Notification {
            id,
            app: app.into(),
            title: format!("synthetic title {id}"),
            body: "synthetic body".into(),
            arrived,
        }
    }

    #[test]
    fn feed_states_grouping_bounds_and_redaction() {
        let mut feed = Feed::default();
        assert_eq!(feed.state(), FeedState::NotEnabled);
        feed.add(note(1, "a", 1));
        assert!(feed.is_empty(), "not-enabled feed holds nothing");
        feed.loading();
        assert_eq!(feed.state(), FeedState::Loading);
        feed.loaded();
        assert_eq!(feed.state(), FeedState::Empty);
        feed.add(note(1, "a", 10));
        feed.add(note(2, "b", 20));
        feed.add(note(3, "a", 30));
        feed.add(note(2, "b", 25)); // replace by id
        assert_eq!(feed.state(), FeedState::Ready);
        let groups = feed.groups();
        assert_eq!(groups.iter().map(|g| g.app).collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!(
            groups[0].entries.iter().map(|e| e.id).collect::<Vec<_>>(),
            [3, 1]
        );
        assert_eq!(feed.len(), 3);
        feed.remove(3);
        assert_eq!(feed.groups()[0].app, "b");
        feed.remove(1);
        feed.remove(2);
        assert_eq!(feed.state(), FeedState::Empty);
        for i in 0..(FEED_CAP as u32 + 40) {
            feed.add(note(i, if i % 2 == 0 { "even" } else { "odd" }, i as u64));
        }
        assert_eq!(feed.len(), FEED_CAP);
        assert!(
            feed.groups()
                .iter()
                .flat_map(|g| &g.entries)
                .all(|e| e.id >= 40)
        );
        let debug = format!("{feed:?}");
        assert!(!debug.contains("synthetic"), "contents must not reach logs");
        for state in [
            FeedState::Denied,
            FeedState::Unavailable,
            FeedState::NotEnabled,
        ] {
            feed.loading();
            feed.add(note(1, "a", 1));
            feed.set_unready(state);
            assert_eq!((feed.state(), feed.len()), (state, 0));
        }
        feed.loading();
        feed.add(note(1, "a", 1));
        feed.loaded();
        feed.clear();
        assert_eq!((feed.state(), feed.len()), (FeedState::Empty, 0));
    }
}
