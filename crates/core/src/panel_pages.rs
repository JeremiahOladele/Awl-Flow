//! System-tab pages (AWL_132.md): Wi-Fi and Project inside the drawer.
//!
//! Pure logic and CPU f64 layout only. The app routes clicks, keys and backend
//! results here and carries out the returned effects; drawing and hit-testing
//! read the same layout. Nothing here touches a radio, network or display.

/// A page that replaces the System tab's tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Wifi,
    Project,
}

/// Wi-Fi authentication as far as the panel cares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Auth {
    Open,
    WpaPsk,
    Wpa2Psk,
    Wpa3Sae,
    /// 802.1X (WPA/WPA2/WPA3 Enterprise): Windows Settings.
    Enterprise,
    /// WEP, OWE or anything unknown: Windows Settings.
    Other,
}
impl Auth {
    pub fn needs_password(self) -> bool {
        matches!(self, Auth::WpaPsk | Auth::Wpa2Psk | Auth::Wpa3Sae)
    }
    /// The panel can connect to it (otherwise "Open settings").
    pub fn in_panel(self) -> bool {
        matches!(self, Auth::Open) || self.needs_password()
    }
}

/// One visible network.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Network {
    /// Raw SSID bytes (may not be UTF-8).
    pub ssid: Vec<u8>,
    /// Signal quality 0..=100.
    pub signal: u8,
    pub auth: Auth,
    /// Saved Windows profile name, when there is one.
    pub profile: Option<String>,
    pub connected: bool,
}
impl Network {
    pub fn name(&self) -> String {
        String::from_utf8_lossy(&self.ssid).into_owned()
    }
    /// Signal bars 1..=4.
    pub fn bars(&self) -> u8 {
        match self.signal {
            0..=25 => 1,
            26..=50 => 2,
            51..=75 => 3,
            _ => 4,
        }
    }
    pub fn detail(&self) -> &'static str {
        if self.connected {
            "Connected"
        } else if self.profile.is_some() {
            "Saved"
        } else if self.auth == Auth::Open {
            "Open"
        } else {
            "Secured"
        }
    }
}

pub const MAX_NETWORKS: usize = 40;

/// One row per SSID: the strongest entry wins, saved and connected merge.
/// Hidden networks are dropped. Connected first, then strongest first.
pub fn merge(raw: Vec<Network>) -> Vec<Network> {
    let mut out: Vec<Network> = Vec::new();
    for n in raw.into_iter().filter(|n| !n.ssid.is_empty()) {
        if let Some(o) = out.iter_mut().find(|o| o.ssid == n.ssid) {
            let connected = o.connected || n.connected;
            let profile = o.profile.clone().or_else(|| n.profile.clone());
            if n.signal > o.signal {
                *o = n;
            }
            o.connected = connected;
            o.profile = profile;
        } else {
            out.push(n);
        }
    }
    out.sort_by(|a, b| {
        b.connected
            .cmp(&a.connected)
            .then(b.signal.cmp(&a.signal))
            .then_with(|| a.ssid.cmp(&b.ssid))
    });
    out.truncate(MAX_NETWORKS);
    out
}

/// Why the list is not shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListError {
    NoAdapter,
    /// Windows 24H2+: desktop apps need location access to list networks.
    LocationDenied,
    Failed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListState {
    Off,
    Loading,
    Ready,
    Error(ListError),
}
pub const LOCATION_URI: &str = "ms-settings:privacy-location";
pub const WIFI_URI: &str = "ms-settings:network-wifi";
/// Windows' own Cast flyout (Win+K), for the Cast tile (owner, 2026-12-08).
pub const CAST_FLYOUT_URI: &str = "ms-settings-connectabledevices:devicediscovery";
impl ListState {
    /// Message shown instead of rows (None when rows show).
    pub fn message(self, empty: bool) -> Option<&'static str> {
        match self {
            ListState::Off => Some("Wi-Fi is off"),
            ListState::Loading if empty => Some("Looking for networks…"),
            ListState::Loading => None,
            ListState::Ready if empty => Some("No networks found"),
            ListState::Ready => None,
            ListState::Error(ListError::NoAdapter) => Some("No Wi-Fi adapter"),
            ListState::Error(ListError::LocationDenied) => {
                Some("Windows needs location access to list networks")
            }
            ListState::Error(ListError::Failed) => Some("Couldn't list networks"),
        }
    }
    /// Button under the message: label and the Settings page it opens.
    pub fn button(self) -> Option<(&'static str, &'static str)> {
        (self == ListState::Error(ListError::LocationDenied))
            .then_some(("Location settings", LOCATION_URI))
    }
}

/// Password text, wiped on drop. Debug never shows it.
#[derive(Default, PartialEq, Eq)]
pub struct Secret(String);
impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Secret(***)")
    }
}
impl Drop for Secret {
    fn drop(&mut self) {
        self.wipe();
    }
}
pub const PASSWORD_MAX: usize = 64;
impl Secret {
    pub fn new(text: &str) -> Self {
        Self(text.to_owned())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
    pub fn len(&self) -> usize {
        self.0.chars().count()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn push(&mut self, c: char) {
        if !c.is_control() && self.len() < PASSWORD_MAX {
            self.0.push(c);
        }
    }
    pub fn pop(&mut self) {
        self.0.pop();
    }
    /// AWL_148: edit the text in place. Room for the longest password is
    /// made once (the old copy wiped), so edits never leave a copy behind.
    pub fn edit<R>(&mut self, f: impl FnOnce(&mut String) -> R) -> R {
        let room = PASSWORD_MAX * 4;
        if self.0.capacity() < room {
            let mut fresh = String::with_capacity(room);
            fresh.push_str(&self.0);
            self.wipe();
            self.0 = fresh;
        }
        f(&mut self.0)
    }
    /// Overwrite the bytes, then empty.
    pub fn wipe(&mut self) {
        // SAFETY: zero bytes are valid UTF-8.
        unsafe { self.0.as_bytes_mut().fill(0) };
        self.0.clear();
    }
    /// A WPA passphrase: 8–63 characters, or exactly 64 hex digits.
    pub fn valid_psk(&self) -> bool {
        let n = self.len();
        (8..=63).contains(&n) || (n == 64 && self.0.chars().all(|c| c.is_ascii_hexdigit()))
    }
    /// One bullet per character.
    pub fn masked(&self) -> String {
        "•".repeat(self.len())
    }
}

/// What the app asks Windows to connect to.
#[derive(Debug, PartialEq, Eq)]
pub struct ConnectRequest {
    pub ssid: Vec<u8>,
    pub auth: Auth,
    /// Saved profile to use; None makes a new one.
    pub profile: Option<String>,
    pub password: Option<Secret>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum WifiEffect {
    /// One scan request; the list arrives later.
    Scan,
    Connect(ConnectRequest),
    Disconnect,
    /// Delete a profile Awl made for an attempt that failed.
    Forget(String),
    OpenSettings(&'static str),
    /// The password field wants (true) or gives up (false) the keyboard.
    Typing(bool),
    /// One-shot connect deadline (`CONNECT_SECONDS`).
    ArmDeadline,
    /// The radio switch row was clicked (the existing RadioToggle path).
    Toggle,
}
pub const CONNECT_SECONDS: u64 = 30;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectState {
    Idle,
    Connecting {
        ssid: Vec<u8>,
        /// A profile Awl created for this attempt (deleted on failure).
        created: Option<String>,
    },
    Failed {
        ssid: Vec<u8>,
        password: bool,
    },
}
pub const FAILED_PASSWORD: &str = "Couldn't connect. Check the password and try again.";
pub const FAILED_OTHER: &str = "Couldn't connect.";

/// Wi-Fi page state (one adapter, shared by every monitor's drawer).
#[derive(Debug)]
pub struct WifiPage {
    pub list: ListState,
    pub networks: Vec<Network>,
    pub selected: Option<Vec<u8>>,
    /// Some: the password field is shown.
    pub password: Option<Secret>,
    pub show: bool,
    /// The field holds the keyboard (the app keeps native focus in step).
    pub typing: bool,
    pub connect: ConnectState,
    /// AWL_148: the field's caret and selection.
    pub caret: crate::text_edit::Caret,
}
impl Default for WifiPage {
    fn default() -> Self {
        Self {
            list: ListState::Off,
            networks: Vec::new(),
            selected: None,
            password: None,
            show: false,
            typing: false,
            caret: Default::default(),
            connect: ConnectState::Idle,
        }
    }
}
/// Buttons under a selected network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Connect,
    Retry,
    Cancel,
    Disconnect,
    Settings,
}
impl Button {
    pub fn label(self) -> &'static str {
        match self {
            Button::Connect => "Connect",
            Button::Retry => "Retry",
            Button::Cancel => "Cancel",
            Button::Disconnect => "Disconnect",
            Button::Settings => "Open settings",
        }
    }
    pub fn primary(self) -> bool {
        matches!(self, Button::Connect | Button::Retry | Button::Settings)
    }
    fn width(self) -> f64 {
        match self {
            Button::Connect | Button::Retry => 96.,
            Button::Cancel => 84.,
            Button::Disconnect => 110.,
            Button::Settings => 130.,
        }
    }
}
impl WifiPage {
    pub fn selected_network(&self) -> Option<&Network> {
        let s = self.selected.as_ref()?;
        self.networks.iter().find(|n| &n.ssid == s)
    }
    pub fn selected_index(&self) -> Option<usize> {
        let s = self.selected.as_ref()?;
        self.networks.iter().position(|n| &n.ssid == s)
    }
    fn connecting(&self, ssid: &[u8]) -> bool {
        matches!(&self.connect, ConnectState::Connecting { ssid: s, .. } if s == ssid)
    }
    pub fn busy(&self) -> bool {
        matches!(self.connect, ConnectState::Connecting { .. })
    }
    /// The row's second line.
    pub fn detail(&self, n: &Network) -> &'static str {
        if self.connecting(&n.ssid) {
            "Connecting…"
        } else {
            n.detail()
        }
    }
    /// Error text under the selected network.
    pub fn error(&self) -> Option<&'static str> {
        match &self.connect {
            ConnectState::Failed { ssid, password } if Some(ssid) == self.selected.as_ref() => {
                Some(if *password {
                    FAILED_PASSWORD
                } else {
                    FAILED_OTHER
                })
            }
            _ => None,
        }
    }
    /// Buttons for the selected network (empty when nothing is selected).
    pub fn buttons(&self) -> Vec<Button> {
        let Some(n) = self.selected_network() else {
            return vec![];
        };
        if n.connected {
            vec![Button::Disconnect]
        } else if !n.auth.in_panel() && n.profile.is_none() {
            vec![Button::Settings]
        } else if self.password.is_some() {
            vec![Button::Cancel, Button::Connect]
        } else if self.error().is_some() {
            vec![Button::Cancel, Button::Retry]
        } else {
            vec![Button::Cancel, Button::Connect]
        }
    }
    /// A button can be clicked now.
    pub fn enabled(&self, b: Button) -> bool {
        match b {
            Button::Cancel | Button::Settings => true,
            _ if self.busy() => false,
            Button::Connect => self.password.as_ref().is_none_or(Secret::valid_psk),
            Button::Retry | Button::Disconnect => true,
        }
    }
    fn end_typing(&mut self, fx: &mut Vec<WifiEffect>) {
        if self.typing {
            self.typing = false;
            fx.push(WifiEffect::Typing(false));
        }
    }
    fn drop_password(&mut self, fx: &mut Vec<WifiEffect>) {
        self.password = None;
        self.show = false;
        self.end_typing(fx);
    }
    /// The page opened.
    pub fn open(&mut self, radio_on: bool) -> Vec<WifiEffect> {
        let mut fx = vec![];
        self.drop_password(&mut fx);
        self.selected = None;
        if !self.busy() {
            self.connect = ConnectState::Idle;
        }
        if radio_on {
            if self.list != ListState::Ready {
                self.list = ListState::Loading;
            }
            fx.push(WifiEffect::Scan);
        } else {
            self.list = ListState::Off;
            self.networks.clear();
        }
        fx
    }
    /// The page closed (back, other tab, drawer closed): the password goes.
    pub fn leave(&mut self) -> Vec<WifiEffect> {
        let mut fx = vec![];
        self.drop_password(&mut fx);
        self.selected = None;
        fx
    }
    /// The actual radio state changed while the page is open.
    pub fn radio(&mut self, on: bool) -> Vec<WifiEffect> {
        match (on, self.list) {
            (true, ListState::Off) => {
                self.list = ListState::Loading;
                vec![WifiEffect::Scan]
            }
            (false, l) if l != ListState::Off => {
                self.list = ListState::Off;
                self.networks.clear();
                let mut fx = vec![];
                self.drop_password(&mut fx);
                self.selected = None;
                fx
            }
            _ => vec![],
        }
    }
    /// A list read finished. Keeps the selection by SSID.
    pub fn listed(&mut self, result: Result<Vec<Network>, ListError>) -> Vec<WifiEffect> {
        if self.list == ListState::Off {
            return vec![];
        }
        match result {
            Ok(raw) => {
                self.networks = merge(raw);
                self.list = ListState::Ready;
            }
            Err(e) => {
                self.networks.clear();
                self.list = ListState::Error(e);
            }
        }
        let mut fx = vec![];
        if self.selected_index().is_none() && !self.busy() {
            self.selected = None;
            self.drop_password(&mut fx);
        }
        fx
    }
    /// Click on a network row.
    pub fn select(&mut self, index: usize) -> Vec<WifiEffect> {
        let mut fx = vec![];
        let Some(n) = self.networks.get(index).cloned() else {
            return fx;
        };
        if self.selected.as_ref() == Some(&n.ssid) {
            return fx;
        }
        self.drop_password(&mut fx);
        self.selected = Some(n.ssid.clone());
        if !self.busy() {
            self.connect = ConnectState::Idle;
        }
        if !n.connected && n.profile.is_none() && n.auth.needs_password() {
            self.password = Some(Secret::default());
            self.typing = true;
            fx.push(WifiEffect::Typing(true));
        }
        fx
    }
    /// Click on the password field: take the keyboard again.
    pub fn focus_field(&mut self) -> Vec<WifiEffect> {
        if self.password.is_some() && !self.typing && !self.busy() {
            self.typing = true;
            return vec![WifiEffect::Typing(true)];
        }
        vec![]
    }
    /// Windows took the keyboard away (another app was clicked).
    pub fn focus_lost(&mut self) {
        self.typing = false;
    }
    pub fn toggle_show(&mut self) {
        if self.password.is_some() {
            self.show = !self.show;
        }
    }
    pub fn press(&mut self, b: Button) -> Vec<WifiEffect> {
        if !self.enabled(b) {
            return vec![];
        }
        match b {
            Button::Connect | Button::Retry => self.connect(),
            Button::Cancel => self.cancel(),
            Button::Disconnect => vec![WifiEffect::Disconnect],
            Button::Settings => vec![WifiEffect::OpenSettings(WIFI_URI)],
        }
    }
    pub fn cancel(&mut self) -> Vec<WifiEffect> {
        let mut fx = vec![];
        self.drop_password(&mut fx);
        self.selected = None;
        if !self.busy() {
            self.connect = ConnectState::Idle;
        }
        fx
    }
    /// Connect to the selected network (Connect button, Retry or Enter).
    pub fn connect(&mut self) -> Vec<WifiEffect> {
        let Some(n) = self.selected_network().cloned() else {
            return vec![];
        };
        if self.busy() || n.connected {
            return vec![];
        }
        if !n.auth.in_panel() && n.profile.is_none() {
            return vec![WifiEffect::OpenSettings(WIFI_URI)];
        }
        let password = if n.profile.is_none() && n.auth.needs_password() {
            match self.password.as_ref() {
                Some(p) if p.valid_psk() => self.password.take(),
                _ => return vec![],
            }
        } else {
            None
        };
        let mut fx = vec![];
        self.show = false;
        self.end_typing(&mut fx);
        self.connect = ConnectState::Connecting {
            ssid: n.ssid.clone(),
            created: None,
        };
        fx.push(WifiEffect::Connect(ConnectRequest {
            ssid: n.ssid,
            auth: n.auth,
            profile: n.profile,
            password,
        }));
        fx.push(WifiEffect::ArmDeadline);
        fx
    }
    /// The connect call returned: Ok(created profile) or refused at once.
    pub fn started(&mut self, result: Result<Option<String>, ()>) -> Vec<WifiEffect> {
        let ConnectState::Connecting { ssid, .. } = &self.connect else {
            return vec![];
        };
        let ssid = ssid.clone();
        match result {
            Ok(created) => {
                self.connect = ConnectState::Connecting { ssid, created };
                vec![]
            }
            Err(()) => self.finished(&ssid, false),
        }
    }
    /// Windows reported the attempt's end (or the deadline passed).
    pub fn finished(&mut self, ssid: &[u8], ok: bool) -> Vec<WifiEffect> {
        let ConnectState::Connecting { ssid: s, created } = &self.connect else {
            return vec![];
        };
        if s != ssid {
            return vec![];
        }
        let created = created.clone();
        let mut fx = vec![];
        if ok {
            self.connect = ConnectState::Idle;
            self.drop_password(&mut fx);
            if let Some(n) = self.networks.iter_mut().find(|n| n.ssid == ssid) {
                n.connected = true;
            }
            for n in self.networks.iter_mut().filter(|n| n.ssid != ssid) {
                n.connected = false;
            }
        } else {
            let needs = self
                .networks
                .iter()
                .find(|n| n.ssid == ssid)
                .is_some_and(|n| n.profile.is_none() && n.auth.needs_password());
            if let Some(p) = created {
                fx.push(WifiEffect::Forget(p));
            }
            self.connect = ConnectState::Failed {
                ssid: ssid.to_vec(),
                password: needs,
            };
            if needs && self.selected.as_deref() == Some(ssid) {
                self.password = Some(Secret::default());
                self.typing = true;
                fx.push(WifiEffect::Typing(true));
            }
        }
        fx.push(WifiEffect::Scan);
        fx
    }
    /// The one-shot deadline fired.
    pub fn deadline(&mut self) -> Vec<WifiEffect> {
        match &self.connect {
            ConnectState::Connecting { ssid, .. } => {
                let ssid = ssid.clone();
                self.finished(&ssid, false)
            }
            _ => vec![],
        }
    }
    /// Windows reported a disconnect.
    pub fn disconnected(&mut self) -> Vec<WifiEffect> {
        for n in &mut self.networks {
            n.connected = false;
        }
        vec![WifiEffect::Scan]
    }
    /// A typed character for the field.
    pub fn char(&mut self, text: &str) {
        if !self.typing || self.busy() {
            return;
        }
        self.paste(text);
    }
    /// Typed or pasted text, at the caret (AWL_148).
    pub fn paste(&mut self, text: &str) {
        if !self.typing || self.busy() {
            return;
        }
        let caret = &mut self.caret;
        if let Some(p) = self.password.as_mut() {
            p.edit(|s| caret.insert(s, text, PASSWORD_MAX, |c| !c.is_control()));
        }
    }
    /// A key for the field (virtual-key code). Enter connects, Esc cancels.
    pub fn key(&mut self, vk: u16, ctrl: bool, shift: bool) -> Vec<WifiEffect> {
        if !self.typing {
            return vec![];
        }
        match vk {
            0x0d => self.connect(),
            0x1b => self.cancel(),
            // A password is never copied or cut.
            0x43 | 0x58 if ctrl => vec![],
            _ => {
                // AWL_148: arrows, Home/End, Ctrl+A, Backspace, Delete.
                // Ctrl+V is read by the app into `paste`.
                let caret = &mut self.caret;
                if let Some(p) = self.password.as_mut() {
                    p.edit(|s| caret.key(s, vk, ctrl, shift));
                }
                vec![]
            }
        }
    }
}

/// Windows display topology (Win+P).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topology {
    Internal,
    Clone,
    Extend,
    External,
}
pub const TOPOLOGIES: [Topology; 4] = [
    Topology::Internal,
    Topology::Clone,
    Topology::Extend,
    Topology::External,
];
impl Topology {
    pub fn label(self) -> &'static str {
        match self {
            Topology::Internal => "PC screen only",
            Topology::Clone => "Duplicate",
            Topology::Extend => "Extend",
            Topology::External => "Second screen only",
        }
    }
}
pub const ONE_DISPLAY: &str = "Only one display is connected";
pub const SWITCH_FAILED: &str = "Windows couldn't switch the display mode.";
pub const READ_FAILED: &str = "Couldn't read the display mode.";

#[derive(Debug, PartialEq, Eq)]
pub enum ProjectEffect {
    /// Ask Windows to switch (explicit click only).
    Apply(Topology),
    /// Read the current mode again.
    Read,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProjectPage {
    /// Current mode and the number of connected displays, when read.
    pub current: Option<(Topology, u32)>,
    pub read_failed: bool,
    pub busy: Option<Topology>,
    pub failed: bool,
}
impl ProjectPage {
    pub fn open(&mut self) -> Vec<ProjectEffect> {
        self.failed = false;
        vec![ProjectEffect::Read]
    }
    pub fn state(&mut self, state: Option<(Topology, u32)>) {
        self.read_failed = state.is_none();
        self.current = state;
    }
    pub fn lit(&self, t: Topology) -> bool {
        self.current.is_some_and(|(c, _)| c == t)
    }
    pub fn one_display(&self) -> bool {
        self.current.is_some_and(|(_, n)| n <= 1)
    }
    pub fn enabled(&self, t: Topology) -> bool {
        self.busy.is_none() && !self.lit(t) && !self.one_display()
    }
    pub fn click(&mut self, t: Topology) -> Vec<ProjectEffect> {
        if !self.enabled(t) {
            return vec![];
        }
        self.busy = Some(t);
        self.failed = false;
        vec![ProjectEffect::Apply(t)]
    }
    pub fn applied(&mut self, ok: bool) -> Vec<ProjectEffect> {
        if self.busy.take().is_none() {
            return vec![];
        }
        self.failed = !ok;
        vec![ProjectEffect::Read]
    }
    pub fn note(&self) -> Option<&'static str> {
        if self.failed {
            Some(SWITCH_FAILED)
        } else if self.read_failed {
            Some(READ_FAILED)
        } else if self.one_display() {
            Some(ONE_DISPLAY)
        } else {
            None
        }
    }
}

// ---------------------------------------------------------------- layout

pub const HEADER_H: f64 = 36.;
const BODY_GAP: f64 = 8.;
pub const SWITCH_H: f64 = 52.;
pub const ROW_H: f64 = 52.;
const ROW_GAP: f64 = 4.;
const FIELD_H: f64 = 36.;
const BUTTON_H: f64 = 32.;
const INSET: f64 = 12.;
const ERROR_H: f64 = 20.;
const MESSAGE_H: f64 = 44.;
pub const STATE_BUTTON_W: f64 = 160.;

/// Something on a page that takes a click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageHit {
    Back,
    Switch,
    Row(usize),
    Field,
    Eye,
    Button(Button),
    StateButton,
    Mode(Topology),
}

/// One network row (DIP, scroll 0).
#[derive(Clone, Debug, PartialEq)]
pub struct RowLayout {
    pub rect: [f64; 4],
    /// The 52 DIP head (icon, name, detail).
    pub head: [f64; 4],
    pub field: Option<[f64; 4]>,
    pub eye: Option<[f64; 4]>,
    pub buttons: Vec<(Button, [f64; 4])>,
    pub error: Option<[f64; 4]>,
}
/// A page's layout in monitor DIP. `body` scrolls: draw and hit at `y - scroll`.
#[derive(Clone, Debug, PartialEq)]
pub struct PageLayout {
    pub header: [f64; 4],
    pub back: [f64; 4],
    /// Clip for the scrolled content.
    pub body: [f64; 4],
    pub switch: Option<[f64; 4]>,
    pub message: Option<[f64; 4]>,
    pub state_button: Option<[f64; 4]>,
    pub rows: Vec<RowLayout>,
    pub modes: Vec<(Topology, [f64; 4])>,
    pub note: Option<[f64; 4]>,
    pub content_bottom: f64,
}
impl PageLayout {
    fn frame(vp: [f64; 4]) -> (Self, f64) {
        let [l, t, r, b] = vp;
        let header = [l, t, r, t + HEADER_H];
        let body = [l, (t + HEADER_H + BODY_GAP).min(b), r, b];
        (
            Self {
                header,
                back: [l, t + 2., l + 32., t + HEADER_H - 2.],
                body,
                switch: None,
                message: None,
                state_button: None,
                rows: vec![],
                modes: vec![],
                note: None,
                content_bottom: body[1],
            },
            body[1],
        )
    }
    pub fn wifi(vp: [f64; 4], page: &WifiPage) -> Self {
        let (mut s, mut y) = Self::frame(vp);
        let [l, _, r, _] = vp;
        s.switch = Some([l, y, r, y + SWITCH_H]);
        y += SWITCH_H + 10.;
        if page.list.message(page.networks.is_empty()).is_some() {
            s.message = Some([l, y, r, y + MESSAGE_H]);
            y += MESSAGE_H;
            if page.list.button().is_some() {
                let cx = (l + r) / 2.;
                let w = STATE_BUTTON_W.min(r - l);
                s.state_button = Some([cx - w / 2., y + 4., cx + w / 2., y + 4. + BUTTON_H]);
                y += BUTTON_H + 8.;
            }
        } else {
            let selected = page.selected_index();
            for i in 0..page.networks.len() {
                let head = [l, y, r, y + ROW_H];
                let mut row = RowLayout {
                    rect: head,
                    head,
                    field: None,
                    eye: None,
                    buttons: vec![],
                    error: None,
                };
                y += ROW_H;
                if selected == Some(i) {
                    if page.password.is_some() {
                        let f = [l + INSET, y, r - INSET, y + FIELD_H];
                        row.eye = Some([f[2] - FIELD_H, f[1], f[2], f[3]]);
                        row.field = Some(f);
                        y += FIELD_H + 10.;
                    } else {
                        y += 4.;
                    }
                    let mut x = r - INSET;
                    let mut buttons = vec![];
                    for b in page.buttons().into_iter().rev() {
                        let w = b.width().min((x - l - INSET).max(1.));
                        buttons.push((b, [x - w, y, x, y + BUTTON_H]));
                        x -= w + 8.;
                    }
                    buttons.reverse();
                    row.buttons = buttons;
                    y += BUTTON_H;
                    if page.error().is_some() {
                        row.error = Some([l + INSET, y + 6., r - INSET, y + 6. + ERROR_H]);
                        y += 6. + ERROR_H;
                    }
                    y += 10.;
                    row.rect[3] = y;
                }
                s.rows.push(row);
                y += ROW_GAP;
            }
        }
        s.content_bottom = y;
        s
    }
    pub fn project(vp: [f64; 4], page: &ProjectPage) -> Self {
        let (mut s, mut y) = Self::frame(vp);
        let [l, _, r, _] = vp;
        for t in TOPOLOGIES {
            s.modes.push((t, [l, y, r, y + ROW_H]));
            y += ROW_H + ROW_GAP;
        }
        if page.note().is_some() {
            s.note = Some([l, y + 6., r, y + 6. + ERROR_H]);
            y += 6. + ERROR_H;
        }
        s.content_bottom = y;
        s
    }
    pub fn max_scroll(&self) -> f64 {
        (self.content_bottom - self.body[3]).max(0.)
    }
    pub fn clamp_scroll(&self, scroll: f64) -> f64 {
        scroll.clamp(0., self.max_scroll())
    }
    /// What is under (`x`, `y`) at `scroll`.
    pub fn hit(&self, x: f64, y: f64, scroll: f64) -> Option<PageHit> {
        let inside = |r: [f64; 4], y: f64| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
        if inside(self.back, y) {
            return Some(PageHit::Back);
        }
        if !inside(self.body, y) {
            return None;
        }
        let y = y + scroll;
        if self.switch.is_some_and(|r| inside(r, y)) {
            return Some(PageHit::Switch);
        }
        if self.state_button.is_some_and(|r| inside(r, y)) {
            return Some(PageHit::StateButton);
        }
        for (i, row) in self.rows.iter().enumerate() {
            if row.eye.is_some_and(|r| inside(r, y)) {
                return Some(PageHit::Eye);
            }
            if row.field.is_some_and(|r| inside(r, y)) {
                return Some(PageHit::Field);
            }
            if let Some((b, _)) = row.buttons.iter().find(|(_, r)| inside(*r, y)) {
                return Some(PageHit::Button(*b));
            }
            if inside(row.head, y) {
                return Some(PageHit::Row(i));
            }
        }
        self.modes
            .iter()
            .find(|(_, r)| inside(*r, y))
            .map(|(t, _)| PageHit::Mode(*t))
    }
}

// ------------------------------------------------------------------ views

/// A button as drawn (pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct ButtonView {
    pub rect: [f32; 4],
    pub label: &'static str,
    pub primary: bool,
    pub enabled: bool,
    pub hover: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct FieldView {
    pub rect: [f32; 4],
    /// Masked or plain text; empty shows the placeholder.
    pub text: String,
    pub focused: bool,
    /// AWL_148: the caret and selection while typing.
    pub mark: Option<crate::text_edit::Mark>,
    pub eye: [f32; 4],
    pub shown: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct RowView {
    pub rect: [f32; 4],
    pub head: [f32; 4],
    pub name: String,
    pub detail: &'static str,
    /// Signal bars 1..=4 (Wi-Fi); 0 for a display mode row.
    pub bars: u8,
    pub secured: bool,
    pub lit: bool,
    pub selected: bool,
    pub enabled: bool,
    pub hover: bool,
    pub field: Option<FieldView>,
    pub buttons: Vec<ButtonView>,
    pub error: Option<([f32; 4], &'static str)>,
}
/// The page as drawn (pixels, scroll applied).
#[derive(Clone, Debug, PartialEq)]
pub struct PageView {
    pub page: Page,
    pub title: &'static str,
    pub header: [f32; 4],
    pub back: [f32; 4],
    pub back_hover: bool,
    pub body: [f32; 4],
    /// Wi-Fi switch row: rect, on, caption.
    pub switch: Option<([f32; 4], bool, String, bool)>,
    pub message: Option<([f32; 4], &'static str)>,
    pub state_button: Option<ButtonView>,
    pub rows: Vec<RowView>,
    pub note: Option<([f32; 4], &'static str)>,
    pub scroll_thumb: Option<[f32; 2]>,
}
fn px(r: [f64; 4], s: f64, dy: f64) -> [f32; 4] {
    [
        (r[0] * s) as f32,
        ((r[1] - dy) * s) as f32,
        (r[2] * s) as f32,
        ((r[3] - dy) * s) as f32,
    ]
}
fn thumb(layout: &PageLayout, scroll: f64) -> Option<[f32; 2]> {
    let max = layout.max_scroll();
    let span = layout.body[3] - layout.body[1];
    (max > 0. && span > 0.).then(|| {
        let total = span + max;
        [(scroll / total) as f32, ((scroll + span) / total) as f32]
    })
}
/// Wi-Fi switch row state shown on the page.
#[derive(Clone, Debug, PartialEq)]
pub struct SwitchState {
    pub on: bool,
    pub caption: String,
    pub hover: bool,
}
pub fn wifi_view(
    layout: &PageLayout,
    page: &WifiPage,
    switch: SwitchState,
    scale: f32,
    scroll: f64,
    hover: Option<PageHit>,
) -> PageView {
    let s = f64::from(scale);
    let selected = page.selected_index();
    let visible = |r: &[f64; 4]| r[3] - scroll > layout.body[1] && r[1] - scroll < layout.body[3];
    let rows = layout
        .rows
        .iter()
        .zip(&page.networks)
        .enumerate()
        .filter(|(_, (r, _))| visible(&r.rect))
        .map(|(i, (r, n))| RowView {
            rect: px(r.rect, s, scroll),
            head: px(r.head, s, scroll),
            name: n.name(),
            detail: page.detail(n),
            bars: n.bars(),
            secured: n.auth != Auth::Open,
            lit: n.connected,
            selected: selected == Some(i),
            enabled: true,
            hover: hover == Some(PageHit::Row(i)),
            field: r.field.zip(page.password.as_ref()).map(|(f, p)| FieldView {
                rect: px(f, s, scroll),
                text: if page.show {
                    p.as_str().to_owned()
                } else {
                    p.masked()
                },
                focused: page.typing,
                mark: page.typing.then(|| page.caret.mark(p.as_str())),
                eye: px(r.eye.unwrap_or(f), s, scroll),
                shown: page.show,
            }),
            buttons: r
                .buttons
                .iter()
                .map(|(b, rect)| ButtonView {
                    rect: px(*rect, s, scroll),
                    label: b.label(),
                    primary: b.primary(),
                    enabled: page.enabled(*b),
                    hover: hover == Some(PageHit::Button(*b)),
                })
                .collect(),
            error: r
                .error
                .zip(page.error())
                .map(|(e, t)| (px(e, s, scroll), t)),
        })
        .collect();
    PageView {
        page: Page::Wifi,
        title: "Wi-Fi",
        header: px(layout.header, s, 0.),
        back: px(layout.back, s, 0.),
        back_hover: hover == Some(PageHit::Back),
        body: px(layout.body, s, 0.),
        switch: layout
            .switch
            .map(|r| (px(r, s, scroll), switch.on, switch.caption, switch.hover)),
        message: layout
            .message
            .zip(page.list.message(page.networks.is_empty()))
            .map(|(r, t)| (px(r, s, scroll), t)),
        state_button: layout
            .state_button
            .zip(page.list.button())
            .map(|(r, (label, _))| ButtonView {
                rect: px(r, s, scroll),
                label,
                primary: true,
                enabled: true,
                hover: hover == Some(PageHit::StateButton),
            }),
        rows,
        note: None,
        scroll_thumb: thumb(layout, scroll),
    }
}
pub fn project_view(
    layout: &PageLayout,
    page: &ProjectPage,
    scale: f32,
    scroll: f64,
    hover: Option<PageHit>,
) -> PageView {
    let s = f64::from(scale);
    PageView {
        page: Page::Project,
        title: "Project",
        header: px(layout.header, s, 0.),
        back: px(layout.back, s, 0.),
        back_hover: hover == Some(PageHit::Back),
        body: px(layout.body, s, 0.),
        switch: None,
        message: None,
        state_button: None,
        rows: layout
            .modes
            .iter()
            .map(|(t, r)| RowView {
                rect: px(*r, s, scroll),
                head: px(*r, s, scroll),
                name: t.label().into(),
                detail: if page.busy == Some(*t) {
                    "Switching…"
                } else if page.lit(*t) {
                    "Current"
                } else {
                    ""
                },
                bars: 0,
                secured: false,
                lit: page.lit(*t),
                selected: false,
                enabled: page.enabled(*t) || page.lit(*t),
                hover: hover == Some(PageHit::Mode(*t)) && page.enabled(*t),
                field: None,
                buttons: vec![],
                error: None,
            })
            .collect(),
        note: layout
            .note
            .zip(page.note())
            .map(|(r, t)| (px(r, s, scroll), t)),
        scroll_thumb: thumb(layout, scroll),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn net(ssid: &str, signal: u8, auth: Auth, saved: bool, connected: bool) -> Network {
        Network {
            ssid: ssid.as_bytes().to_vec(),
            signal,
            auth,
            profile: saved.then(|| ssid.to_owned()),
            connected,
        }
    }

    /// P2: dedupe, hidden dropped, order, cap; state texts and button.
    #[test]
    fn p2_merge_order_cap_and_states() {
        let raw = vec![
            net("Cafe", 40, Auth::Wpa2Psk, false, false),
            net("Cafe", 70, Auth::Wpa2Psk, true, false),
            net("", 99, Auth::Open, false, false),
            net("Home", 30, Auth::Wpa3Sae, true, true),
            net("Zed", 90, Auth::Open, false, false),
        ];
        let m = merge(raw);
        let names: Vec<_> = m.iter().map(Network::name).collect();
        assert_eq!(names, ["Home", "Zed", "Cafe"]);
        assert_eq!(m[2].signal, 70);
        assert_eq!(m[2].profile.as_deref(), Some("Cafe"));
        let many: Vec<_> = (0..60)
            .map(|i| net(&format!("n{i}"), (i % 100) as u8, Auth::Open, false, false))
            .collect();
        assert_eq!(merge(many).len(), MAX_NETWORKS);
        // Saved and connected merge even when the weaker entry carries them.
        let m = merge(vec![
            net("A", 80, Auth::Wpa2Psk, false, false),
            net("A", 20, Auth::Wpa2Psk, true, true),
        ]);
        assert!(m[0].connected && m[0].profile.is_some() && m[0].signal == 80);
        for (state, text) in [
            (ListState::Off, "Wi-Fi is off"),
            (ListState::Loading, "Looking for networks…"),
            (ListState::Ready, "No networks found"),
            (ListState::Error(ListError::NoAdapter), "No Wi-Fi adapter"),
            (
                ListState::Error(ListError::LocationDenied),
                "Windows needs location access to list networks",
            ),
            (
                ListState::Error(ListError::Failed),
                "Couldn't list networks",
            ),
        ] {
            assert_eq!(state.message(true), Some(text));
        }
        assert_eq!(ListState::Ready.message(false), None);
        assert_eq!(
            ListState::Error(ListError::LocationDenied).button(),
            Some(("Location settings", LOCATION_URI))
        );
        assert_eq!(ListState::Error(ListError::Failed).button(), None);
    }

    fn ready(nets: Vec<Network>) -> WifiPage {
        let mut p = WifiPage::default();
        assert_eq!(p.open(true), vec![WifiEffect::Scan]);
        p.listed(Ok(nets));
        p
    }

    /// AWL_148 E3: the password field edits at the caret and never
    /// copies or cuts.
    #[test]
    fn e3_password_editing() {
        let mut p = ready(vec![net("Cafe", 70, Auth::Wpa2Psk, false, false)]);
        p.select(0);
        p.char("hunter22");
        p.key(0x24, false, false); // Home
        p.char("x");
        p.key(0x27, false, false); // Right
        p.key(0x2E, false, false); // Delete
        assert_eq!(p.password.as_ref().unwrap().as_str(), "xhnter22");
        p.key(0x41, true, false); // Ctrl+A
        assert_eq!(p.key(0x43, true, false), [], "no copy");
        assert_eq!(p.key(0x58, true, false), [], "no cut");
        assert_eq!(p.password.as_ref().unwrap().as_str(), "xhnter22", "cut kept the text");
        p.paste("pass word
");
        assert_eq!(p.password.as_ref().unwrap().as_str(), "pass word", "paste replaced the selection");
        let v = format!("{p:?}");
        assert!(!v.contains("pass word"), "{v}");
        p.key(0x08, true, false); // Ctrl+Backspace: a word
        assert_eq!(p.password.as_ref().unwrap().as_str(), "pass ");
    }
    /// P4: secrecy of the field.
    #[test]
    fn p4_password_never_shows_in_debug_and_masks() {
        let mut p = ready(vec![net("Cafe", 70, Auth::Wpa2Psk, false, false)]);
        p.select(0);
        p.char("hunter22secret");
        let debug = format!("{p:?}");
        assert!(!debug.contains("hunter22secret"), "{debug}");
        assert_eq!(p.password.as_ref().unwrap().masked(), "•".repeat(14));
        let fx = p.connect();
        let debug = format!("{fx:?}");
        assert!(!debug.contains("hunter22"), "{debug}");
        assert!(
            matches!(&fx[1], WifiEffect::Connect(r) if r.password.as_ref().unwrap().as_str() == "hunter22secret")
        );
        // Cancel and leaving drop the text.
        let mut p = ready(vec![net("Cafe", 70, Auth::Wpa2Psk, false, false)]);
        p.select(0);
        p.char("abc");
        p.cancel();
        assert!(p.password.is_none());
        p.select(0);
        p.char("abc");
        p.leave();
        assert!(p.password.is_none());
        let mut s = Secret::new("abcdefgh");
        s.wipe();
        assert!(s.is_empty());
    }

    /// P3 core: passphrase rules and the button set.
    #[test]
    fn p3_passphrase_rules_and_buttons() {
        for (text, ok) in [
            ("1234567", false),
            ("12345678", true),
            (&"a".repeat(63)[..], true),
            (&"a".repeat(64)[..], true),
            (&"g".repeat(64)[..], false),
        ] {
            assert_eq!(Secret::new(text).valid_psk(), ok, "{text}");
        }
        let mut p = ready(vec![
            net("Home", 80, Auth::Wpa2Psk, true, true),
            net("Corp", 70, Auth::Enterprise, false, false),
            net("Cafe", 60, Auth::Wpa3Sae, false, false),
        ]);
        p.select(0);
        assert_eq!(p.buttons(), [Button::Disconnect]);
        p.select(1);
        assert_eq!(p.buttons(), [Button::Settings]);
        assert_eq!(p.connect(), [WifiEffect::OpenSettings(WIFI_URI)]);
        p.select(2);
        assert_eq!(p.buttons(), [Button::Cancel, Button::Connect]);
        assert!(!p.enabled(Button::Connect));
        p.char("1234567");
        assert!(!p.enabled(Button::Connect));
        assert_eq!(p.key(0x0d, false, false), []);
        p.char("8");
        assert!(p.enabled(Button::Connect));
        p.key(0x08, false, false);
        assert_eq!(p.password.as_ref().unwrap().len(), 7);
        p.key(0x08, true, false);
        assert!(p.password.as_ref().unwrap().is_empty());
    }

    /// P6: project rows, one display, single apply, results.
    #[test]
    fn p6_project_page() {
        let mut p = ProjectPage::default();
        assert_eq!(p.open(), [ProjectEffect::Read]);
        p.state(Some((Topology::Internal, 1)));
        assert!(p.lit(Topology::Internal));
        assert!(TOPOLOGIES.iter().all(|&t| !p.enabled(t)));
        assert_eq!(p.note(), Some(ONE_DISPLAY));
        assert_eq!(p.click(Topology::Extend), []);
        p.state(Some((Topology::Extend, 2)));
        assert_eq!(p.click(Topology::Extend), []);
        assert_eq!(
            p.click(Topology::Clone),
            [ProjectEffect::Apply(Topology::Clone)]
        );
        assert_eq!(p.click(Topology::Internal), []);
        assert_eq!(p.applied(false), [ProjectEffect::Read]);
        assert_eq!(p.note(), Some(SWITCH_FAILED));
        assert_eq!(
            p.click(Topology::Clone),
            [ProjectEffect::Apply(Topology::Clone)]
        );
        assert_eq!(p.applied(true), [ProjectEffect::Read]);
        assert_eq!(p.note(), None);
        assert_eq!(p.applied(true), []);
        p.state(None);
        assert_eq!(p.note(), Some(READ_FAILED));
        let l = PageLayout::project([0., 0., 400., 800.], &p);
        let v = project_view(&l, &p, 1., 0., None);
        let names: Vec<_> = v.rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "PC screen only",
                "Duplicate",
                "Extend",
                "Second screen only"
            ]
        );
    }

    /// P7: rects inside the viewport, hits match the drawn rects, scrolling.
    #[test]
    fn p7_layout_fits_and_hits_match() {
        let nets: Vec<_> = (0..40)
            .map(|i| {
                net(
                    &format!("Network {i}"),
                    99 - i as u8,
                    Auth::Wpa2Psk,
                    false,
                    false,
                )
            })
            .collect();
        for width in [1280., 1920., 2560., 3840.] {
            for scale in [1f64, 1.25, 1.5, 2.] {
                let w = width / scale;
                let h = 1080. / scale.min(1.5);
                let rect = crate::system_panel::drawer_rect(w, h, 1.);
                let vp = crate::system_panel::ConfigLayout::new(rect, &[]).viewport;
                let mut p = ready(nets.clone());
                p.select(3);
                p.connect = ConnectState::Failed {
                    ssid: p.networks[3].ssid.clone(),
                    password: true,
                };
                let l = PageLayout::wifi(vp, &p);
                let inside =
                    |r: [f64; 4]| r[0] >= vp[0] - 1e-9 && r[2] <= vp[2] + 1e-9 && r[0] < r[2];
                assert!(inside(l.header) && inside(l.back) && inside(l.switch.unwrap()));
                for row in &l.rows {
                    assert!(inside(row.rect));
                    for r in row.field.iter().chain(&row.eye).chain(&row.error) {
                        assert!(inside(*r));
                    }
                    for (_, r) in &row.buttons {
                        assert!(inside(*r));
                    }
                }
                assert!(l.max_scroll() > 0., "40 rows scroll");
                let row = &l.rows[3];
                let c =
                    |r: [f64; 4], scroll: f64| ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2. - scroll);
                let scroll = l.clamp_scroll(row.rect[1] - l.body[1]);
                let (x, y) = c(row.field.unwrap(), scroll);
                assert_eq!(l.hit(x, y, scroll), Some(PageHit::Field));
                let (x, y) = c(row.eye.unwrap(), scroll);
                assert_eq!(l.hit(x, y, scroll), Some(PageHit::Eye));
                for (b, r) in &row.buttons {
                    let (x, y) = c(*r, scroll);
                    assert_eq!(l.hit(x, y, scroll), Some(PageHit::Button(*b)));
                }
                let (x, y) = c(row.head, scroll);
                assert_eq!(l.hit(x, y, scroll), Some(PageHit::Row(3)));
                let (x, y) = c(l.back, 0.);
                assert_eq!(l.hit(x, y, 500.), Some(PageHit::Back));
                // Drawn rects come from the same layout.
                let v = wifi_view(
                    &l,
                    &p,
                    SwitchState {
                        on: true,
                        caption: "On".into(),
                        hover: false,
                    },
                    scale as f32,
                    scroll,
                    None,
                );
                let drawn = v.rows.iter().find(|r| r.selected).unwrap();
                let f = drawn.field.as_ref().unwrap().rect;
                let want = row.field.unwrap();
                assert!((f[1] - ((want[1] - scroll) * scale) as f32).abs() < 1e-3);
                assert_eq!(drawn.error.map(|e| e.1), Some(FAILED_PASSWORD));
                let pl = PageLayout::project(vp, &ProjectPage::default());
                for (_, r) in &pl.modes {
                    assert!(inside(*r));
                }
            }
        }
    }
}
