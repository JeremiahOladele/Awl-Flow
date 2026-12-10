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
    Hotspot, "hotspot", "Mobile hotspot", RadioToggle, "ms-settings:network-mobilehotspot";
    Cellular, "cellular", "Cellular", RadioToggle, "ms-settings:network-cellular";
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
    /// The data-folder location under the given LOCALAPPDATA root.
    pub fn path(local_app_data: &Path) -> PathBuf {
        crate::product::data_path(local_app_data, "sidebar-slots.txt")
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
    /// AWL_152: a core extension's page (0..3), in a row under the tabs.
    Ext(u8),
}
/// AWL_152: the extension pages' row (DIP).
pub const EXT_ROW_H: f64 = 28.;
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

/// Windows Settings shortcuts listed under the controls (owner-approved
/// in-between design, 2026-12-02).
pub const LINKS: [Setting; 4] = [
    Setting::Displays,
    Setting::Personalization,
    Setting::WindowsUpdate,
    Setting::AllSettings,
];

const PAD: f64 = 14.;
/// Inner panel inset from the drawer edge (the frame border width around it).
pub const PANEL_INSET: f64 = 10.;
const TAB_H: f64 = 36.;
const HEADER_H: f64 = 24.;
const HEADING_GAP: f64 = 8.;
const SECTION_GAP: f64 = 18.;
pub const TRAY_TILE_H: f64 = 104.;
/// Quick state tile: icon, label and state line.
pub const QUICK_TILE_H: f64 = 80.;
const GAP: f64 = 10.;
pub const LINK_H: f64 = 40.;
const LINK_PAD: f64 = 4.;
pub const FOOTER_H: f64 = 56.;
pub const GEAR: f64 = 36.;
pub const QUICK_COLUMNS: usize = 3;

/// System tab layout in monitor DIP. Scrolled content (header, tray tiles and
/// quick tiles) is at scroll 0: draw and hit-test at `y - scroll`, clipped to
/// `viewport`. Tabs and the footer never scroll.
#[derive(Clone, Debug, PartialEq)]
pub struct ConfigLayout {
    /// The inset inner panel all content sits in.
    pub panel: [f64; 4],
    pub tabs: [[f64; 4]; 2],
    /// AWL_152: extension pages' tabs, a row under the two tabs.
    pub ext_tabs: Vec<[f64; 4]>,
    pub viewport: [f64; 4],
    /// "Tray" heading row.
    pub header: [f64; 4],
    pub slots: [[f64; 4]; SLOT_COUNT],
    /// "Controls" heading row.
    pub controls_header: [f64; 4],
    /// Each quick state tile.
    pub quick: Vec<(Setting, [f64; 4])>,
    /// "Settings" heading row.
    pub settings_header: [f64; 4],
    /// The rounded box holding the Settings rows.
    pub links_box: [f64; 4],
    /// One row per `LINKS` entry.
    pub links: [[f64; 4]; LINKS.len()],
    pub footer: [f64; 4],
    /// The footer's icon-only gear button (bottom right): Windows Settings home.
    pub all_settings: [f64; 4],
    pub content_bottom: f64,
    /// Notifications tab: message centre line and its action button.
    pub feed_center: [f64; 2],
    pub feed_button: [f64; 4],
}
impl ConfigLayout {
    pub fn new(rect: [f64; 4], quick: &[Setting]) -> Self {
        Self::with_pages(rect, quick, 0)
    }
    /// AWL_152: with `pages` extension pages in a row under the tabs.
    pub fn with_pages(rect: [f64; 4], quick: &[Setting], pages: usize) -> Self {
        // A lighter inner panel inset in the drawer; the black frame shows
        // around it as a border (owner, 2026-12-02). Content lives inside it.
        let panel = [
            rect[0] + PANEL_INSET,
            rect[1] + PANEL_INSET,
            rect[2] - PANEL_INSET,
            (rect[3] - PANEL_INSET).max(rect[1] + PANEL_INSET + 1.),
        ];
        let [l, t, r, b] = panel;
        let half = (r - l - 2. * PAD - 4.) / 2.;
        let tabs = std::array::from_fn(|i| {
            let x = l + PAD + i as f64 * (half + 4.);
            [x, t + PAD, x + half, t + PAD + TAB_H]
        });
        let extra = if pages > 0 { EXT_ROW_H + 6. } else { 0. };
        let ext_tabs = {
            let n = pages as f64;
            let w = (r - l - 2. * PAD - 4. * (n - 1.).max(0.)) / n.max(1.);
            (0..pages)
                .map(|i| {
                    let x = l + PAD + i as f64 * (w + 4.);
                    let y = t + PAD + TAB_H + 6.;
                    [x, y, x + w, y + EXT_ROW_H]
                })
                .collect()
        };
        let footer = [l, (b - FOOTER_H).max(t + PAD + TAB_H + extra), r, b];
        let viewport = [
            l + PAD,
            t + 2. * PAD + TAB_H + extra,
            r - PAD,
            footer[1].max(t + 2. * PAD + TAB_H + extra),
        ];
        let inner = viewport[2] - viewport[0];
        let header = [
            viewport[0],
            viewport[1],
            viewport[2],
            viewport[1] + HEADER_H,
        ];
        let tile_w = (inner - 2. * GAP) / SLOT_COUNT as f64;
        let slots_top = header[3] + 8.;
        let slots = std::array::from_fn(|i| {
            let x = viewport[0] + i as f64 * (tile_w + GAP);
            [x, slots_top, x + tile_w, slots_top + TRAY_TILE_H]
        });
        let row = |top: f64| [viewport[0], top, viewport[2], top + HEADER_H];
        let controls_header = row(slots_top + TRAY_TILE_H + SECTION_GAP);
        let quick_top = controls_header[3] + HEADING_GAP;
        let quick_w = (inner - (QUICK_COLUMNS - 1) as f64 * GAP) / QUICK_COLUMNS as f64;
        let quick: Vec<_> = quick
            .iter()
            .enumerate()
            .map(|(i, &s)| {
                let (col, row) = ((i % QUICK_COLUMNS) as f64, (i / QUICK_COLUMNS) as f64);
                let x = viewport[0] + col * (quick_w + GAP);
                let y = quick_top + row * (QUICK_TILE_H + GAP);
                (s, [x, y, x + quick_w, y + QUICK_TILE_H])
            })
            .collect();
        let quick_bottom = quick.last().map_or(quick_top, |q| q.1[3]);
        let settings_header = row(quick_bottom + SECTION_GAP);
        let box_top = settings_header[3] + HEADING_GAP;
        let links = std::array::from_fn(|i| {
            let y = box_top + LINK_PAD + i as f64 * LINK_H;
            [
                viewport[0] + LINK_PAD,
                y,
                viewport[2] - LINK_PAD,
                y + LINK_H,
            ]
        });
        let links_box = [
            viewport[0],
            box_top,
            viewport[2],
            box_top + 2. * LINK_PAD + LINKS.len() as f64 * LINK_H,
        ];
        let content_bottom = links_box[3];
        let gear_top = footer[1] + (FOOTER_H - GEAR) / 2.;
        // Bottom right, against the right edge (owner, 2026-12-02).
        let all_settings = [r - PAD - GEAR, gear_top, r - PAD, gear_top + GEAR];
        Self {
            panel,
            tabs,
            ext_tabs,
            viewport,
            header,
            slots,
            controls_header,
            quick,
            settings_header,
            links_box,
            links,
            footer,
            all_settings,
            content_bottom,
            feed_center: feed_center(viewport),
            feed_button: {
                let [cx, cy] = feed_center(viewport);
                [
                    cx - FEED_BUTTON_W / 2.,
                    cy + 76.,
                    cx + FEED_BUTTON_W / 2.,
                    cy + 76. + FEED_BUTTON_H,
                ]
            },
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

/// Notifications tab button size (DIP).
pub const FEED_BUTTON_W: f64 = 150.;
pub const FEED_BUTTON_H: f64 = 32.;
/// Notifications tab message centre: icon centre line, upper part of the viewport.
fn feed_center(viewport: [f64; 4]) -> [f64; 2] {
    [
        (viewport[0] + viewport[2]) / 2.,
        viewport[1] + ((viewport[3] - viewport[1]) * 0.3).min(120.),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadioKind {
    Wifi,
    Bluetooth,
    /// Mobile broadband radio (cellular data).
    Cellular,
    /// Mobile hotspot (tethering), not a radio but the same confirm/fallback flow.
    Hotspot,
}
impl RadioKind {
    pub fn setting(self) -> Setting {
        match self {
            RadioKind::Wifi => Setting::Wifi,
            RadioKind::Bluetooth => Setting::Bluetooth,
            RadioKind::Cellular => Setting::Cellular,
            RadioKind::Hotspot => Setting::Hotspot,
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
    /// Default: Awl's notification access is not enabled (no package identity).
    NotEnabled,
    /// Identity present, Windows has not been asked yet (NOTIFICATION_ACCESS.md).
    Ask,
    /// A request is waiting for the Windows prompt.
    Asking,
    /// Access allowed; the notification list is the next checkpoint.
    Allowed,
    Loading,
    Empty,
    Denied,
    Unavailable,
    Ready,
}
/// Windows notification access as read by the platform (NOTIFICATION_ACCESS.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationAccess {
    NoIdentity,
    Unspecified,
    Allowed,
    Denied,
    Unavailable,
}
impl NotificationAccess {
    pub fn feed_state(self) -> FeedState {
        match self {
            Self::NoIdentity => FeedState::NotEnabled,
            Self::Unspecified => FeedState::Ask,
            Self::Allowed => FeedState::Allowed,
            Self::Denied => FeedState::Denied,
            Self::Unavailable => FeedState::Unavailable,
        }
    }
}
/// Windows Settings page where notification access is granted or revoked.
pub const NOTIFICATION_PRIVACY_URI: &str = "ms-settings:privacy-notifications";
impl FeedState {
    /// The Notifications tab button label, when this state has one.
    pub fn button(self) -> Option<&'static str> {
        match self {
            Self::Ask => Some("Allow access"),
            Self::Denied => Some("Open Settings"),
            _ => None,
        }
    }
}
pub const FEED_CAP: usize = 256;
/// Longest title or body kept per notification, in characters.
pub const TEXT_CAP: usize = 256;
fn cut(text: &str) -> String {
    text.chars().take(TEXT_CAP).collect()
}
/// A toast's text elements: the first is the title, the rest joined form the body.
pub fn notification_text(texts: &[String]) -> (String, String) {
    let title = texts.first().map_or_else(String::new, |t| cut(t.trim()));
    let body = texts
        .iter()
        .skip(1)
        .map(|t| t.trim())
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    (title, cut(&body))
}
/// Windows `DateTime` ticks (100 ns since 1601) to Unix seconds (0 if earlier).
pub fn windows_time(ticks: i64) -> u64 {
    (ticks / 10_000_000 - 11_644_473_600).max(0) as u64
}
/// Card time label: "now", then minutes, hours and days.
pub fn relative_time(now: u64, arrived: u64) -> String {
    let age = now.saturating_sub(arrived);
    match age {
        0..60 => "now".into(),
        60..3600 => format!("{}m", age / 60),
        3600..86400 => format!("{}h", age / 3600),
        _ => format!("{}d", age / 86400),
    }
}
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
    /// Apply a read or requested access state (drops entries).
    pub fn set_access(&mut self, access: NotificationAccess) {
        self.set_unready(access.feed_state());
    }
    /// A request was sent; wait for Windows.
    pub fn asking(&mut self) {
        self.set_unready(FeedState::Asking);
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
    /// A completed load replaces the list (newest first, capped, texts cut).
    /// Ignored unless access is allowed (Allowed, Loading, Ready or Empty).
    pub fn replace(&mut self, entries: Vec<Notification>) {
        if !matches!(
            self.state,
            FeedState::Allowed | FeedState::Loading | FeedState::Ready | FeedState::Empty
        ) {
            return;
        }
        self.entries.clear();
        self.state = FeedState::Loading;
        for mut n in entries {
            n.title = cut(&n.title);
            n.body = cut(&n.body);
            self.add(n);
        }
        self.loaded();
    }
    /// Whether the list may be shown or loaded (access allowed).
    pub fn allowed(&self) -> bool {
        matches!(
            self.state,
            FeedState::Allowed | FeedState::Loading | FeedState::Ready | FeedState::Empty
        )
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
    Slot(usize),
    Quick(Setting),
    /// A Settings list row (index into `LINKS`).
    Link(usize),
    /// The footer gear: Windows Settings home.
    AllSettings,
    /// The Notifications tab button (NOTIFICATION_ACCESS.md).
    FeedButton,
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
    /// Open an in-panel page (AWL_132.md).
    OpenPage(crate::panel_pages::Page),
    /// Explicit click: ask Windows for notification access.
    RequestNotificationAccess,
    /// Re-read notification access (the Notifications tab was opened).
    RefreshNotifications,
    /// Explicit click: remove every notification from Windows.
    ClearNotifications,
}
/// The action a tile runs on a click.
pub fn tile_action(s: Setting) -> Action {
    match s {
        // AWL_132 (owner 2026-12-08): Wi-Fi and Project work inside the panel.
        Setting::Wifi => Action::OpenPage(crate::panel_pages::Page::Wifi),
        Setting::DisplayLayout => Action::OpenPage(crate::panel_pages::Page::Project),
        // No public casting API: Windows' own Cast flyout (AWL_132 1.5.1).
        Setting::Cast => Action::OpenSettings(crate::panel_pages::CAST_FLYOUT_URI),
        Setting::Bluetooth => Action::Toggle(RadioKind::Bluetooth),
        Setting::Cellular => Action::Toggle(RadioKind::Cellular),
        Setting::Hotspot => Action::Toggle(RadioKind::Hotspot),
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
        /// Live connection state while the radio is on (Wi-Fi), e.g. "Not
        /// connected" while it is still searching. None: plain On/Off.
        status: Option<&'static str>,
    },
    Text(String),
    OpenSettings,
    /// Opens an in-panel page; the caption says what it holds.
    Page(&'static str),
}
impl Value {
    /// Lit (accent) when a radio is actually on or a live status is shown.
    pub fn lit(&self) -> bool {
        match self {
            Value::Toggle { actual, .. } => *actual == Radio::On,
            Value::Text(_) => true,
            Value::OpenSettings | Value::Page(_) => false,
        }
    }
    /// Short caption under a tray tile's label.
    pub fn caption(&self, s: Setting) -> String {
        let _ = s;
        match self {
            Value::Toggle { fallback: true, .. } => "Open settings".into(),
            Value::Toggle { busy: true, .. } => "Workingâ€¦".into(),
            Value::Toggle { actual, status, .. } => match actual {
                Radio::On => status.unwrap_or("On").into(),
                Radio::Off => "Off".into(),
                Radio::Unknown => "Unknown".into(),
            },
            Value::Text(t) => t.clone(),
            Value::OpenSettings => "Settings".into(),
            Value::Page(caption) => (*caption).into(),
        }
    }
}
/// A Settings list row as drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinkView {
    pub setting: Setting,
    pub rect: [f32; 4],
    pub hover: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct TileView {
    pub setting: Setting,
    /// Physical rect including its glide offset (or the pointer, while dragged).
    pub rect: [f32; 4],
    pub value: Value,
    /// Eased 0..=1 states.
    pub hover: f32,
    pub lit: f32,
    pub target: f32,
    pub dragging: bool,
}
/// Physical-pixel drawer snapshot for the renderer (monitor-local).
#[derive(Clone, Debug, PartialEq)]
pub struct DrawerView {
    pub scale: f32,
    pub rect: [f32; 4],
    pub panel: [f32; 4],
    pub tab: Tab,
    pub tabs: [[f32; 4]; 2],
    /// AWL_152: extension pages' tabs (rect, title, active) and the page
    /// showing.
    pub ext_tabs: Vec<([f32; 4], String, bool)>,
    pub ext_page: Option<crate::core_extension::SectionView>,
    /// Eased active-tab pill.
    pub tab_pill: [f32; 4],
    pub viewport: [f32; 4],
    pub header: [f32; 4],
    pub dragging: bool,
    /// Tray tiles, offset by scroll.
    pub slots: Vec<TileView>,
    /// Quick tiles intersecting the viewport, offset by scroll.
    pub quick: Vec<TileView>,
    pub controls_header: [f32; 4],
    pub settings_header: [f32; 4],
    pub links_box: [f32; 4],
    pub links: Vec<LinkView>,
    pub footer: [f32; 4],
    pub all_settings: [f32; 4],
    pub all_settings_hover: f32,
    pub feed: FeedState,
    /// Notifications tab message centre and button (pixels), button hovered.
    pub feed_center: [f32; 2],
    pub feed_button: [f32; 4],
    pub feed_button_hover: bool,
    /// The notification list, set by the app while the list is shown.
    pub feed_list: Option<crate::notification_list::ListView>,
    /// Scroll thumb [top, bottom] as fractions of the viewport, when scrollable.
    pub scroll_thumb: Option<[f32; 2]>,
    /// Awl Runner (AWL_RUNNER.md), set by the app on the Notifications tab
    /// when there are no notifications or while its screen is open.
    pub runner: Option<crate::runner::View>,
    /// AWL_146: Awl Snake, set by the app while its screen is open.
    pub snake: Option<crate::snake::View>,
    /// AWL_155: a game-maker game, set by the app while its screen is open.
    pub custom: Option<crate::game_maker::View>,
    /// An in-panel page (AWL_132.md), set by the app while one is open on the
    /// System tab; it replaces the tiles.
    pub page: Option<crate::panel_pages::PageView>,
}

pub const DRAWER_SECONDS: f64 = 0.22;
pub const GLIDE_SECONDS: f64 = 0.26;
pub const FADE_SECONDS: f64 = 0.14;
/// Index of a panel choice in the fixed per-tile animation array.
fn choice_index(s: Setting) -> Option<usize> {
    PANEL_CHOICES.iter().position(|&c| c == s)
}
/// Per-tile animation state (DIP glide offset and eased highlights).
#[derive(Clone, Copy, Debug)]
pub struct TileAnim {
    pub dx: crate::ui_motion::Ease,
    pub dy: crate::ui_motion::Ease,
    pub hover: crate::ui_motion::Ease,
    pub lit: crate::ui_motion::Ease,
    pub target: crate::ui_motion::Ease,
}
impl Default for TileAnim {
    fn default() -> Self {
        let e = |d| crate::ui_motion::Ease::new(0., d);
        Self {
            dx: crate::ui_motion::Ease::spring(0., GLIDE_SECONDS),
            dy: crate::ui_motion::Ease::spring(0., GLIDE_SECONDS),
            hover: e(FADE_SECONDS),
            lit: e(FADE_SECONDS),
            target: e(FADE_SECONDS),
        }
    }
}
impl TileAnim {
    fn active(&self) -> bool {
        [self.dx, self.dy, self.hover, self.lit, self.target]
            .iter()
            .any(|e| e.active())
    }
    /// Start a glide from `offset` (old minus new position) back to zero.
    fn glide_from(&mut self, offset: [f64; 2]) {
        self.dx = crate::ui_motion::Ease::spring(offset[0] as f32, GLIDE_SECONDS);
        self.dy = crate::ui_motion::Ease::spring(offset[1] as f32, GLIDE_SECONDS);
        self.dx.target(0.);
        self.dy.target(0.);
    }
}
/// A tile being dragged to swap places.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TileDrag {
    pub source: Item,
    pub setting: Setting,
    /// Pointer offset inside the tile when it was picked up (DIP).
    pub grab: [f64; 2],
    /// Current pointer (DIP).
    pub at: [f64; 2],
    pub over: Option<Item>,
}
/// Per-monitor drawer state. Geometry is CPU f64 DIP, shared by drawing and input.
#[derive(Clone, Debug)]
pub struct Drawer {
    pub growth: crate::ui_motion::Ease,
    pub open: bool,
    pub gesture: Option<Gesture>,
    pub tab: Tab,
    pub tab_slide: crate::ui_motion::Ease,
    pub scroll: f64,
    pub hovered: Option<Item>,
    pub drag: Option<TileDrag>,
    pub tiles: [TileAnim; 9],
    pub all_settings_hover: crate::ui_motion::Ease,
    pub link_hover: [crate::ui_motion::Ease; LINKS.len()],
    /// Notification access state, kept in step with the shared feed by the app.
    pub feed: FeedState,
    /// AWL_152: core extensions' pages (set by the app).
    pub ext_pages: Vec<crate::core_extension::SectionState>,
}
impl Default for Drawer {
    fn default() -> Self {
        Self {
            growth: crate::ui_motion::Ease::spring(0., DRAWER_SECONDS),
            open: false,
            gesture: None,
            // Notification access is not enabled yet, so open on the system tab.
            tab: Tab::Configuration,
            tab_slide: crate::ui_motion::Ease::spring(1., DRAWER_SECONDS),
            scroll: 0.,
            hovered: None,
            drag: None,
            tiles: [TileAnim::default(); 9],
            all_settings_hover: crate::ui_motion::Ease::new(0., FADE_SECONDS),
            link_hover: [crate::ui_motion::Ease::new(0., FADE_SECONDS); LINKS.len()],
            feed: FeedState::NotEnabled,
            ext_pages: Vec::new(),
        }
    }
}
/// Swap semantics of dropping `source` onto `target`. Returns true if the
/// slots changed: slotâ†”slot swap; quickâ†’slot assigns (the old one returns to
/// the grid); slotâ†’quick puts that tile in the slot. Anything else: no change.
pub fn drop_tile(source: Item, target: Item, slots: &mut Slots) -> bool {
    match (source, target) {
        (Item::Slot(i), Item::Slot(j)) if i != j && i < SLOT_COUNT && j < SLOT_COUNT => {
            slots.0.swap(i, j);
            true
        }
        (Item::Quick(s), Item::Slot(j)) if j < SLOT_COUNT && !slots.0.contains(&s) => {
            slots.0[j] = s;
            true
        }
        (Item::Slot(i), Item::Quick(s)) if i < SLOT_COUNT && !slots.0.contains(&s) => {
            slots.0[i] = s;
            true
        }
        _ => false,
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
    /// Any drawer or tile animation still moving.
    pub fn active(&self) -> bool {
        self.growth.active()
            || self.tab_slide.active()
            || self.all_settings_hover.active()
            || self.link_hover.iter().any(crate::ui_motion::Ease::active)
            || self.tiles.iter().any(TileAnim::active)
    }
    /// Animate from the current openness to open/closed.
    pub fn settle(&mut self, open: bool) {
        let from = self.progress() as f32;
        self.gesture = None;
        self.open = open;
        self.growth = crate::ui_motion::Ease::spring(from, DRAWER_SECONDS);
        self.growth.target(if open { 1. } else { 0. });
        if !open {
            self.drag = None;
            self.hovered = None;
        }
    }
    /// Advance every animation. `lit` reports each panel choice's on state.
    pub fn advance(&mut self, dt: f64) -> bool {
        self.advance_with(dt, &Slots::default(), |_| None)
    }
    /// `slots` maps tray items to settings; `lit` gives each choice's on state.
    pub fn advance_with(
        &mut self,
        dt: f64,
        slots: &Slots,
        lit: impl Fn(Setting) -> Option<bool>,
    ) -> bool {
        self.growth.advance(dt);
        self.tab_slide.target(if self.tab == Tab::Configuration {
            1.
        } else {
            0.
        });
        self.tab_slide.advance(dt);
        self.all_settings_hover
            .target(if self.hovered == Some(Item::AllSettings) {
                1.
            } else {
                0.
            });
        self.all_settings_hover.advance(dt);
        for (i, e) in self.link_hover.iter_mut().enumerate() {
            e.target(if self.hovered == Some(Item::Link(i)) {
                1.
            } else {
                0.
            });
            e.advance(dt);
        }
        let hovered = self.hovered;
        let drag = self.drag;
        let shows = |item: Option<Item>| item.and_then(|i| Self::item_setting(i, slots));
        let over = shows(drag.and_then(|d| d.over));
        let hover = if drag.is_none() { shows(hovered) } else { None };
        for (i, t) in self.tiles.iter_mut().enumerate() {
            let s = PANEL_CHOICES[i];
            if let Some(on) = lit(s) {
                t.lit.target(if on { 1. } else { 0. });
            }
            let over_this = over == Some(s);
            let hover_this = hover == Some(s);
            t.hover.target(if hover_this { 1. } else { 0. });
            t.target.target(if over_this { 1. } else { 0. });
            for e in [
                &mut t.dx,
                &mut t.dy,
                &mut t.hover,
                &mut t.lit,
                &mut t.target,
            ] {
                e.advance(dt);
            }
        }
        self.active()
    }
    pub fn layout(&self, w: f64, h: f64, quick: &[Setting]) -> ConfigLayout {
        ConfigLayout::with_pages(drawer_rect(w, h, self.progress()), quick, self.ext_pages.len())
    }
    /// AWL_152: set the extension pages; a page that went away shows the
    /// System tab instead.
    pub fn set_ext_pages(&mut self, pages: Vec<crate::core_extension::SectionState>) {
        self.ext_pages = pages;
        self.ext_pages.truncate(crate::core_extension::MAX_PAGES);
        if let Tab::Ext(k) = self.tab {
            if usize::from(k) >= self.ext_pages.len() {
                self.tab = Tab::Configuration;
            }
        }
    }
    /// AWL_152: the extension page showing, if one is.
    pub fn ext_page(&mut self) -> Option<&mut crate::core_extension::SectionState> {
        match self.tab {
            Tab::Ext(k) if self.open => self.ext_pages.get_mut(usize::from(k)),
            _ => None,
        }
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
        for (i, &r) in layout.ext_tabs.iter().enumerate() {
            if inside(r, y) {
                return Some(Item::Tab(Tab::Ext(i as u8)));
            }
        }
        if matches!(self.tab, Tab::Ext(_)) {
            // The page takes its own presses (the app routes them).
            return None;
        }
        if self.tab == Tab::Notifications {
            return (self.feed.button().is_some() && inside(layout.feed_button, y))
                .then_some(Item::FeedButton);
        }
        if inside(layout.all_settings, y) {
            return Some(Item::AllSettings);
        }
        if !inside(layout.viewport, y) {
            return None;
        }
        let y = y + self.scroll;
        if let Some(i) = layout.slots.iter().position(|&r| inside(r, y)) {
            return Some(Item::Slot(i));
        }
        if let Some(i) = layout.links.iter().position(|&r| inside(r, y)) {
            return Some(Item::Link(i));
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
    /// A completed click (press and release on the same item, no drag).
    pub fn activate(&mut self, item: Item, slots: &mut Slots) -> Action {
        match item {
            Item::Tab(tab) => {
                self.tab = tab;
                if tab == Tab::Notifications {
                    Action::RefreshNotifications
                } else {
                    Action::None
                }
            }
            Item::FeedButton => match self.feed {
                FeedState::Ask => Action::RequestNotificationAccess,
                FeedState::Denied => Action::OpenSettings(NOTIFICATION_PRIVACY_URI),
                _ => Action::None,
            },
            Item::AllSettings => Action::OpenSettings(Setting::AllSettings.settings_uri()),
            Item::Link(i) => LINKS
                .get(i)
                .map_or(Action::None, |s| Action::OpenSettings(s.settings_uri())),
            Item::Slot(i) => slots.0.get(i).map_or(Action::None, |&s| tile_action(s)),
            Item::Quick(s) => tile_action(s),
        }
    }
    /// The setting a tile item shows.
    pub fn item_setting(item: Item, slots: &Slots) -> Option<Setting> {
        match item {
            Item::Slot(i) => slots.0.get(i).copied(),
            Item::Quick(s) => Some(s),
            _ => None,
        }
    }
    /// Every tile's layout rect (DIP, scroll 0) keyed by setting.
    fn tile_rects(layout: &ConfigLayout, slots: &Slots) -> Vec<(Setting, [f64; 4])> {
        let mut v: Vec<_> = layout
            .slots
            .iter()
            .zip(slots.0)
            .map(|(r, s)| (s, *r))
            .collect();
        v.extend(layout.quick.iter().copied());
        v
    }
    /// Pick up a tile (after the press moved past the slop).
    pub fn begin_drag(
        &mut self,
        item: Item,
        slots: &Slots,
        layout: &ConfigLayout,
        at: [f64; 2],
    ) -> bool {
        let Some(setting) = Self::item_setting(item, slots) else {
            return false;
        };
        let Some(r) = Self::tile_rects(layout, slots)
            .into_iter()
            .find(|(s, _)| *s == setting)
            .map(|(_, r)| r)
        else {
            return false;
        };
        self.drag = Some(TileDrag {
            source: item,
            setting,
            grab: [at[0] - r[0], at[1] + self.scroll - r[1]],
            at,
            over: None,
        });
        true
    }
    /// Move the dragged tile; returns the item it is over (a valid drop only).
    pub fn drag_to(&mut self, layout: &ConfigLayout, slots: &Slots, at: [f64; 2]) {
        let hit = self.hit(layout, at[0], at[1]);
        if let Some(d) = self.drag.as_mut() {
            d.at = at;
            d.over = hit.filter(|&t| {
                let mut probe = *slots;
                t != d.source && drop_tile(d.source, t, &mut probe)
            });
        }
    }
    /// Release: swap if over a valid target. Every moved tile glides from its
    /// old place; the dropped tile glides from where it was released.
    pub fn end_drag(&mut self, w: f64, h: f64, slots: &mut Slots) -> bool {
        let Some(d) = self.drag.take() else {
            return false;
        };
        let before_layout = self.layout(w, h, &quick_tiles(slots));
        let before = Self::tile_rects(&before_layout, slots);
        let changed = d.over.is_some_and(|t| drop_tile(d.source, t, slots));
        let after_layout = self.layout(w, h, &quick_tiles(slots));
        let after = Self::tile_rects(&after_layout, slots);
        for (s, new) in &after {
            let Some(i) = choice_index(*s) else { continue };
            let old = if *s == d.setting {
                // Where the ghost was released (scroll-0 coordinates).
                Some([d.at[0] - d.grab[0], d.at[1] + self.scroll - d.grab[1]])
            } else {
                before
                    .iter()
                    .find(|(b, _)| b == s)
                    .map(|(_, r)| [r[0], r[1]])
            };
            if let Some(old) = old {
                let offset = [old[0] - new[0], old[1] - new[1]];
                if offset != [0., 0.] {
                    self.tiles[i].glide_from(offset);
                }
            }
        }
        changed
    }
    /// Cancel or capture loss: the tile glides back, slots unchanged.
    pub fn cancel_drag(&mut self, w: f64, h: f64, slots: &Slots) {
        if let Some(mut d) = self.drag {
            d.over = None;
            self.drag = Some(d);
            let mut unchanged = *slots;
            self.end_drag(w, h, &mut unchanged);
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
        let drag = self.drag;
        let tile = |setting: Setting, r: [f64; 4], item: Item| {
            let anim = choice_index(setting).map(|i| self.tiles[i]);
            let dragging = drag.is_some_and(|d| d.setting == setting);
            let rect = if let Some(d) = drag.filter(|_| dragging) {
                let (tw, th) = (r[2] - r[0], r[3] - r[1]);
                let x = d.at[0] - d.grab[0];
                let y = d.at[1] + self.scroll - d.grab[1];
                [x, y, x + tw, y + th]
            } else {
                let (dx, dy) =
                    anim.map_or((0., 0.), |a| (f64::from(a.dx.value), f64::from(a.dy.value)));
                [r[0] + dx, r[1] + dy, r[2] + dx, r[3] + dy]
            };
            let _ = item;
            let value = value(setting);
            TileView {
                setting,
                rect: px(rect, self.scroll),
                hover: anim.map_or(0., |a| a.hover.value),
                lit: anim.map_or(f32::from(u8::from(value.lit())), |a| a.lit.value),
                target: anim.map_or(0., |a| a.target.value),
                dragging,
                value,
            }
        };
        let t = f64::from(self.tab_slide.value);
        let [a, b] = layout.tabs;
        let tab_pill = px(
            [
                a[0] + (b[0] - a[0]) * t,
                a[1],
                a[2] + (b[2] - a[2]) * t,
                a[3],
            ],
            0.,
        );
        Some(DrawerView {
            scale,
            rect: px(drawer_rect(w, h, self.progress()), 0.),
            panel: px(layout.panel, 0.),
            tab: self.tab,
            tabs: layout.tabs.map(|r| px(r, 0.)),
            ext_tabs: layout
                .ext_tabs
                .iter()
                .zip(&self.ext_pages)
                .enumerate()
                .map(|(k, (r, p))| (px(*r, 0.), p.title.clone(), self.tab == Tab::Ext(k as u8)))
                .collect(),
            ext_page: match self.tab {
                Tab::Ext(k) => self.ext_pages.get(usize::from(k)).map(|p| p.view(layout.viewport, scale)),
                _ => None,
            },
            tab_pill,
            viewport: px(vp, 0.),
            header: px(layout.header, self.scroll),
            dragging: drag.is_some(),
            slots: layout
                .slots
                .iter()
                .zip(slots.0)
                .enumerate()
                .map(|(i, (r, setting))| tile(setting, *r, Item::Slot(i)))
                .collect(),
            quick: layout
                .quick
                .iter()
                .filter(|(s, r)| visible(r) || drag.is_some_and(|d| d.setting == *s))
                .map(|(setting, r)| tile(*setting, *r, Item::Quick(*setting)))
                .collect(),
            controls_header: px(layout.controls_header, self.scroll),
            settings_header: px(layout.settings_header, self.scroll),
            links_box: px(layout.links_box, self.scroll),
            links: layout
                .links
                .iter()
                .zip(LINKS)
                .zip(self.link_hover)
                .filter(|((r, _), _)| visible(r))
                .map(|((r, setting), hover)| LinkView {
                    setting,
                    rect: px(*r, self.scroll),
                    hover: hover.value,
                })
                .collect(),
            footer: px(layout.footer, 0.),
            all_settings: px(layout.all_settings, 0.),
            all_settings_hover: self.all_settings_hover.value,
            feed,
            feed_center: [
                (layout.feed_center[0] * s) as f32,
                (layout.feed_center[1] * s) as f32,
            ],
            feed_button: px(layout.feed_button, 0.),
            feed_button_hover: self.hovered == Some(Item::FeedButton),
            feed_list: None,
            runner: None,
            snake: None,
            custom: None,
            page: None,
            scroll_thumb,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEASIBILITY: &str = include_str!("system_settings_table.md");

    /// NOTIFICATION_ACCESS.md gate N1.
    #[test]
    fn notification_access_states_button_hit_and_actions() {
        use NotificationAccess as A;
        let table = [
            (A::NoIdentity, FeedState::NotEnabled, None),
            (A::Unspecified, FeedState::Ask, Some("Allow access")),
            (A::Allowed, FeedState::Allowed, None),
            (A::Denied, FeedState::Denied, Some("Open Settings")),
            (A::Unavailable, FeedState::Unavailable, None),
        ];
        for (access, state, button) in table {
            assert_eq!(access.feed_state(), state);
            assert_eq!(state.button(), button);
            let mut feed = Feed::default();
            feed.loading();
            feed.add(Notification {
                id: 1,
                app: "a".into(),
                title: "t".into(),
                body: "b".into(),
                arrived: 1,
            });
            feed.set_access(access);
            assert_eq!((feed.state(), feed.len()), (state, 0), "entries dropped");
        }
        assert_eq!(FeedState::Asking.button(), None);
        let mut slots = Slots::default();
        let mut d = Drawer::default();
        d.settle(true);
        d.advance(1.);
        let layout = d.layout(1600., 900., &quick_tiles(&slots));
        let b = layout.feed_button;
        let (x, y) = ((b[0] + b[2]) / 2., (b[1] + b[3]) / 2.);
        assert!(b[0] >= layout.viewport[0] && b[2] <= layout.viewport[2]);
        assert!(b[1] >= layout.viewport[1] && b[3] <= layout.viewport[3]);
        // The System tab never hits the feed button.
        d.feed = FeedState::Ask;
        assert_ne!(d.hit(&layout, x, y), Some(Item::FeedButton));
        assert_eq!(
            d.activate(Item::Tab(Tab::Notifications), &mut slots),
            Action::RefreshNotifications
        );
        assert_eq!(
            d.activate(Item::Tab(Tab::Configuration), &mut slots),
            Action::None
        );
        d.tab = Tab::Notifications;
        for (state, hit, action) in [
            (FeedState::Ask, true, Action::RequestNotificationAccess),
            (
                FeedState::Denied,
                true,
                Action::OpenSettings(NOTIFICATION_PRIVACY_URI),
            ),
            (FeedState::NotEnabled, false, Action::None),
            (FeedState::Asking, false, Action::None),
            (FeedState::Allowed, false, Action::None),
            (FeedState::Unavailable, false, Action::None),
        ] {
            d.feed = state;
            assert_eq!(
                d.hit(&layout, x, y) == Some(Item::FeedButton),
                hit,
                "{state:?}"
            );
            assert_eq!(
                d.activate(Item::FeedButton, &mut slots),
                action,
                "{state:?}"
            );
        }
        assert_eq!(d.hit(&layout, x, b[1] - 1.), None);
    }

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
        // Owner 2026-12-02: hotspot and cellular switch directly; airplane stays Settings.
        assert_eq!(
            toggles,
            [
                Setting::Wifi,
                Setting::Bluetooth,
                Setting::Hotspot,
                Setting::Cellular
            ]
        );
        for s in [
            Setting::Airplane,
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
                let p = layout.panel;
                assert!(p[0] > rect[0] && p[2] < rect[2] && p[1] > rect[1] && p[3] < rect[3]);
                let inside_x = |r: [f64; 4]| r[0] >= p[0] && r[2] <= p[2];
                assert!(
                    layout.footer[3] <= p[3] && layout.tabs[0][1] >= p[1],
                    "{w}x{h} inside panel"
                );
                // Footer is fixed inside the drawer, below the viewport.
                assert!(inside_x(layout.footer) && layout.footer[3] <= rect[3]);
                assert!(layout.viewport[3] <= layout.footer[1] + 1e-9);
                assert!(
                    inside_x(layout.all_settings) && layout.all_settings[1] >= layout.footer[1]
                );
                let mut items: Vec<[f64; 4]> = vec![layout.header];
                items.extend(layout.slots);
                items.push(layout.controls_header);
                items.extend(layout.quick.iter().map(|q| q.1));
                items.push(layout.settings_header);
                items.extend(layout.links);
                // The rows' background box is not clickable: fit only.
                assert!(inside_x(layout.links_box), "{w}x{h} box clip");
                // Sections stack in order, never overlapping.
                let last_quick = layout.quick.last().unwrap().1;
                assert!(layout.slots[0][3] <= layout.controls_header[1]);
                assert!(layout.controls_header[3] <= layout.quick[0].1[1]);
                assert!(last_quick[3] <= layout.settings_header[1]);
                assert!(layout.settings_header[3] <= layout.links_box[1]);
                for pair in layout.links.windows(2) {
                    assert!(pair[0][3] <= pair[1][1], "row overlap {w}x{h}");
                }
                for r in layout.links {
                    assert!(r[0] >= layout.links_box[0] && r[2] <= layout.links_box[2]);
                    assert!(r[1] >= layout.links_box[1] && r[3] <= layout.links_box[3]);
                }
                assert_eq!(layout.content_bottom, layout.links_box[3]);
                // The gear: footer, bottom right, square.
                let g = layout.all_settings;
                assert!(g[1] >= layout.footer[1] && g[3] <= layout.footer[3]);
                assert!(
                    (g[2] - (p[2] - PAD)).abs() < 1e-9,
                    "gear at the right {w}x{h}"
                );
                assert!(g[0] > (p[0] + p[2]) / 2.);
                assert_eq!(g[2] - g[0], g[3] - g[1]);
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
    fn settings_rows_and_gear_open_settings_and_never_drag() {
        let (w, h) = (1600., 900.);
        let mut d = Drawer::default();
        d.settle(true);
        d.advance(1.);
        let mut slots = Slots::default();
        let layout = d.layout(w, h, &quick_tiles(&slots));
        let mid = |r: [f64; 4]| [(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.];
        let uris = [
            "ms-settings:display",
            "ms-settings:personalization-background",
            "ms-settings:windowsupdate",
            "ms-settings:",
        ];
        for (i, uri) in uris.into_iter().enumerate() {
            let r = layout.links[i];
            d.scroll = layout.reveal(0., r);
            let p = mid(r);
            let item = d.hit(&layout, p[0], p[1] - d.scroll).unwrap();
            assert_eq!(item, Item::Link(i));
            assert_eq!(d.activate(item, &mut slots), Action::OpenSettings(uri));
            assert!(!d.begin_drag(item, &slots, &layout, p));
        }
        d.scroll = 0.;
        let g = mid(layout.all_settings);
        assert_eq!(d.hit(&layout, g[0], g[1]), Some(Item::AllSettings));
        assert_eq!(
            d.activate(Item::AllSettings, &mut slots),
            Action::OpenSettings("ms-settings:")
        );
        assert!(!d.begin_drag(Item::AllSettings, &slots, &layout, g));
        assert_eq!(slots, Slots::default(), "no clicks changed the tray");
        // Row hover eases in and settles.
        d.hovered = Some(Item::Link(2));
        assert!(d.advance(0.05));
        assert!(d.link_hover[2].value > 0. && d.link_hover[2].value < 1.);
        while d.advance(1. / 60.) {}
        assert_eq!(d.link_hover.map(|e| e.value), [0., 0., 1., 0.]);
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
        // Clicks run the tile's action.
        let mut d = Drawer::default();
        let mut slots = Slots::default();
        assert_eq!(
            d.activate(Item::Slot(0), &mut slots),
            Action::OpenPage(crate::panel_pages::Page::Wifi)
        );
        assert_eq!(
            d.activate(Item::Quick(Setting::DisplayLayout), &mut slots),
            Action::OpenPage(crate::panel_pages::Page::Project)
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
        // Drop semantics.
        let mut slots = Slots::default();
        assert!(drop_tile(
            Item::Quick(Setting::Cast),
            Item::Slot(1),
            &mut slots
        ));
        assert_eq!(slots.0, [Setting::Wifi, Setting::Cast, Setting::Battery]);
        assert!(
            quick_tiles(&slots).contains(&Setting::Bluetooth),
            "old one returns"
        );
        assert!(drop_tile(Item::Slot(0), Item::Slot(2), &mut slots));
        assert_eq!(slots.0, [Setting::Battery, Setting::Cast, Setting::Wifi]);
        assert!(drop_tile(
            Item::Slot(1),
            Item::Quick(Setting::Hotspot),
            &mut slots
        ));
        assert_eq!(slots.0, [Setting::Battery, Setting::Hotspot, Setting::Wifi]);
        let before = slots;
        assert!(!drop_tile(
            Item::Quick(Setting::Cast),
            Item::Quick(Setting::DisplayLayout),
            &mut slots
        ));
        assert!(!drop_tile(Item::Slot(1), Item::Slot(1), &mut slots));
        assert!(!drop_tile(
            Item::Slot(0),
            Item::Tab(Tab::Notifications),
            &mut slots
        ));
        assert!(
            !drop_tile(Item::Quick(Setting::Wifi), Item::Slot(0), &mut slots),
            "already in tray"
        );
        assert_eq!(slots, before);
        // Older slot files with non-choice settings still load and display.
        let legacy = Slots([Setting::Vpn, Setting::Volume, Setting::Wifi]);
        assert_eq!(Slots::parse(&legacy.serialize()), Ok(legacy));
        assert_eq!(quick_tiles(&legacy).len(), 8);
    }

    #[test]
    fn dragged_tiles_glide_from_old_places_and_settle_exactly() {
        let (w, h) = (1600., 900.);
        let mut d = Drawer::default();
        d.settle(true);
        d.advance(1.);
        assert!(!d.active(), "nothing moving at rest");
        let mut slots = Slots::default();
        let layout = d.layout(w, h, &quick_tiles(&slots));
        let cast = layout
            .quick
            .iter()
            .find(|q| q.0 == Setting::Cast)
            .unwrap()
            .1;
        let slot1 = layout.slots[1];
        let press = [cast[0] + 10., cast[1] + 10.];
        assert!(d.begin_drag(Item::Quick(Setting::Cast), &slots, &layout, press));
        let over = [(slot1[0] + slot1[2]) / 2., (slot1[1] + slot1[3]) / 2.];
        d.drag_to(&layout, &slots, over);
        assert_eq!(d.drag.unwrap().over, Some(Item::Slot(1)));
        assert!(
            d.advance_with(0.05, &slots, |_| None),
            "drop target eases in"
        );
        assert!(d.end_drag(w, h, &mut slots));
        assert_eq!(slots.0[1], Setting::Cast);
        // Cast glides from where it was released; Bluetooth from slot 1 to the grid.
        let cast_i = choice_index(Setting::Cast).unwrap();
        let bt_i = choice_index(Setting::Bluetooth).unwrap();
        let after = d.layout(w, h, &quick_tiles(&slots));
        let released = [over[0] - 10., over[1] - 10.];
        assert!(
            (f64::from(d.tiles[cast_i].dx.value) - (released[0] - after.slots[1][0])).abs() < 1e-3
        );
        assert!(
            (f64::from(d.tiles[cast_i].dy.value) - (released[1] - after.slots[1][1])).abs() < 1e-3
        );
        let bt_new = after
            .quick
            .iter()
            .find(|q| q.0 == Setting::Bluetooth)
            .unwrap()
            .1;
        assert!((f64::from(d.tiles[bt_i].dy.value) - (slot1[1] - bt_new[1])).abs() < 1e-3);
        assert!(d.active());
        let mut t = 0.;
        while d.advance_with(1. / 60., &slots, |_| None) {
            t += 1. / 60.;
            assert!(t < 1., "animations settle in bounded time");
        }
        for a in d.tiles {
            assert_eq!(
                (a.dx.value, a.dy.value, a.target.value, a.hover.value),
                (0., 0., 0., 0.)
            );
        }
        // Cancel: the tile glides back and slots stay unchanged.
        let before = slots;
        let layout = d.layout(w, h, &quick_tiles(&slots));
        let s0 = layout.slots[0];
        d.begin_drag(Item::Slot(0), &slots, &layout, [s0[0] + 5., s0[1] + 5.]);
        d.drag_to(&layout, &slots, [s0[0] + 205., s0[1] + 125.]);
        d.cancel_drag(w, h, &slots);
        assert!(d.drag.is_none());
        assert_eq!(slots, before);
        let wifi = choice_index(Setting::Wifi).unwrap();
        assert!(
            d.tiles[wifi].dx.value > 100.,
            "glides back from the release point"
        );
        while d.advance_with(1. / 60., &slots, |_| None) {}
        assert_eq!((d.tiles[wifi].dx.value, d.tiles[wifi].dy.value), (0., 0.));
        // Lit and the tab pill ease too, then settle.
        d.tab = Tab::Notifications;
        assert!(d.advance_with(0.05, &slots, |s| Some(s == Setting::Cast)));
        // Spring envelope (SPRING_MOTION.md gate 2): past the start, at most 12% beyond the target.
        assert!(d.tab_slide.value >= -0.12 && d.tab_slide.value < 1.);
        while d.advance_with(1. / 60., &slots, |s| Some(s == Setting::Cast)) {}
        assert_eq!(d.tab_slide.value, 0.);
        assert_eq!(d.tiles[cast_i].lit.value, 1.);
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
