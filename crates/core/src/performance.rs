//! Top-edge Performance panel (PERFORMANCE_PANEL.md): section geometry,
//! card layout, value formatting and open/close state. Pure; the platform
//! sampler fills [`Stats`] and the renderer paints [`View`].
use crate::{Edge, Section, ui_motion::Ease};
use std::collections::VecDeque;

pub const ID: &str = "__awl_performance";
pub const WIDTH_MAX: f64 = 880.;
pub const SIDE_MARGIN: f64 = 80.;
pub const DEPTH: f64 = 372.;
pub const OPEN_SECONDS: f64 = 0.26;
/// Gauges, bars and the battery ease to each reading over this, with a
/// bell-curve speed (0.3.0, CONFIG_SLIDERS.md; was 0.9 s with the spring).
pub const FILL_SECONDS: f64 = 1.6;
/// Largest battery wave height while the fill moves (DIP).
pub const WAVE_MAX: f32 = 6.;
/// Wave phase per unit of fill motion (AWL_120: half the old 18, slower waves).
pub const WAVE_PHASE: f32 = 9.;
/// Indices into `Panel::fills`.
const CPU: usize = 0;
const GPU: usize = 1;
const BATTERY: usize = 2;
const STORAGE: usize = 3;
const MEMORY: usize = 4;
pub const PAD: f64 = 16.;
pub const GAP: f64 = 10.;
pub const TAB_H: f64 = 40.;
pub const ROW1_H: f64 = 112.;
pub const ROW2_H: f64 = 164.;
pub const BATTERY_W: f64 = 112.;
pub const HISTORY: usize = 40;
/// Content height under the tab row top (tab + gap + rows).
pub const CONTENT_H: f64 = TAB_H + 8. + ROW1_H + GAP + ROW2_H;

/// The panel span along the top edge: centred, at most `WIDTH_MAX` (the
/// Performance tab, the widest; the trigger strip and region use it).
pub fn span(w: f64) -> (f64, f64) {
    span_of(w, crate::dashboard::Tab::Performance)
}
/// The Dashboard is narrower (owner, 2026-12-08).
pub const DASHBOARD_WIDTH_MAX: f64 = 720.;
/// Each tab's own span: centred, at most its width.
pub fn span_of(w: f64, tab: crate::dashboard::Tab) -> (f64, f64) {
    let max = match tab {
        crate::dashboard::Tab::Dashboard => DASHBOARD_WIDTH_MAX,
        crate::dashboard::Tab::Media => crate::media_tab::MEDIA_WIDTH_MAX,
        crate::dashboard::Tab::Performance => WIDTH_MAX,
        crate::dashboard::Tab::Extensions | crate::dashboard::Tab::Terminal | crate::dashboard::Tab::Ext(_) => DASHBOARD_WIDTH_MAX,
    };
    let width = max.min((w - 2. * SIDE_MARGIN).max(200.));
    ((w - width) / 2., (w + width) / 2.)
}
/// Swapping tabs: the panel resizes and the contents slide over this, on
/// the spring curve at the owner's springiness (AWL_122).
pub const SWAP_SECONDS: f64 = 0.24;
pub fn depth(h: f64) -> f64 {
    DEPTH.min((h * 0.7).max(1.))
}
pub fn section(w: f64, h: f64) -> Section {
    let (from, to) = span(w);
    Section {
        id: ID.into(),
        edge: Edge::Top,
        from,
        to,
        depth: depth(h),
        corner_radius: 22.,
        label: String::new(),
    }
}
/// Reserve the panel section at the front (end-relative indices unchanged).
pub fn reserve(sections: &mut Vec<Section>, w: f64, h: f64) {
    if !sections.iter().any(|s| s.id == ID) {
        sections.insert(0, section(w, h));
    }
}
/// As `reserve`, with the panel's current span (it resizes between tabs).
pub fn reserve_span(sections: &mut Vec<Section>, span: (f64, f64), h: f64) {
    if !sections.iter().any(|s| s.id == ID) {
        let mut s = section(span.0 + span.1, h);
        s.from = span.0;
        s.to = span.1;
        sections.insert(0, s);
    }
}
/// The top-border strip a click opens the panel from (DIP).
pub fn trigger(w: f64, border: f64) -> [f64; 4] {
    let (from, to) = span(w);
    [from, 0., to, border.max(2.)]
}

/// One fixed drive.
#[derive(Clone, Debug, PartialEq)]
pub struct Drive {
    pub name: String,
    pub used: u64,
    pub total: u64,
}
/// One sample from the platform. None = unavailable on this machine.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stats {
    pub cpu_name: String,
    pub cpu: Option<f32>,
    pub gpu_name: String,
    pub gpu: Option<f32>,
    pub gpu_temp: Option<f32>,
    /// (used, total) bytes.
    pub memory: Option<(u64, u64)>,
    pub drives: Vec<Drive>,
    /// Bytes per second.
    pub down: Option<f64>,
    pub up: Option<f64>,
    /// Bytes since boot.
    pub totals: Option<(u64, u64)>,
}
/// Battery from the status watcher: charge and a short state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Power {
    #[default]
    None,
    Charging(u8),
    OnBattery(u8),
    PluggedIn(u8),
}

/// CPU usage 0..100 from two `GetSystemTimes` samples (idle, kernel, user);
/// kernel time includes idle. None when no time passed.
pub fn cpu_usage(before: (u64, u64, u64), now: (u64, u64, u64)) -> Option<f32> {
    let idle = now.0.checked_sub(before.0)?;
    let kernel = now.1.checked_sub(before.1)?;
    let user = now.2.checked_sub(before.2)?;
    let total = kernel + user;
    (total > 0)
        .then(|| (100. * (total.saturating_sub(idle)) as f64 / total as f64).clamp(0., 100.) as f32)
}
/// Bytes per second between two counter readings; a reset gives 0.
pub fn rate(before: u64, now: u64, seconds: f64) -> f64 {
    if seconds <= 0. || now < before {
        0.
    } else {
        (now - before) as f64 / seconds
    }
}
pub fn bytes(value: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    if value < 1024 {
        return format!("{value} B");
    }
    let mut v = value as f64;
    let mut unit = 0;
    while v >= 1024. && unit < UNITS.len() - 1 {
        v /= 1024.;
        unit += 1;
    }
    format!("{v:.1} {}", UNITS[unit])
}
/// "used / total GB" in the larger value's unit.
pub fn amount(used: u64, total: u64) -> String {
    let gib = 1024f64.powi(3);
    if total as f64 >= 1024. * gib {
        let tib = gib * 1024.;
        format!("{:.1} / {:.1} TB", used as f64 / tib, total as f64 / tib)
    } else {
        format!("{:.1} / {:.1} GB", used as f64 / gib, total as f64 / gib)
    }
}
pub fn speed(value: f64) -> String {
    format!("{}/s", bytes(value.max(0.).round() as u64))
}
pub fn percent(value: f32) -> String {
    format!("{}%", value.clamp(0., 100.).round() as u32)
}
fn share(used: u64, total: u64) -> f32 {
    if total == 0 {
        0.
    } else {
        (used as f64 / total as f64).clamp(0., 1.) as f32
    }
}

/// Card rectangles (DIP, monitor coordinates).
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub panel: [f64; 4],
    /// The Performance tab; `dashboard_tab` and `media_tab` sit left of
    /// it, in that order (AWL_120 D5, AWL_135).
    pub tab: [f64; 4],
    pub dashboard_tab: [f64; 4],
    pub media_tab: [f64; 4],
    /// AWL_150: the Extensions tab (right of Performance) and its area.
    pub extensions_tab: [f64; 4],
    pub extensions: [f64; 4],
    /// AWL_157: the Terminal tab (its content uses the `extensions` area).
    pub terminal_tab: [f64; 4],
    /// AWL_152: core extensions' tabs after Extensions (their content
    /// uses the `extensions` area).
    pub ext_tabs: Vec<[f64; 4]>,
    pub dashboard: crate::dashboard::Layout,
    pub media: crate::media_tab::Layout,
    pub cpu: Usage,
    pub gpu: Usage,
    pub battery: Battery,
    pub storage: Storage,
    pub network: Network,
    pub memory: Memory,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Usage {
    pub card: [f64; 4],
    pub icon: [f64; 4],
    pub title: [f64; 4],
    pub name: [f64; 4],
    pub label: [f64; 4],
    pub value: [f64; 4],
    pub temp: [f64; 4],
    pub bar: [f64; 4],
}
#[derive(Clone, Debug, PartialEq)]
pub struct Battery {
    pub card: [f64; 4],
    pub icon: [f64; 4],
    pub title: [f64; 4],
    pub fill: [f64; 4],
    pub state: [f64; 4],
    pub value: [f64; 4],
}
#[derive(Clone, Debug, PartialEq)]
pub struct Storage {
    pub card: [f64; 4],
    pub ring: [f64; 4],
    pub title: [f64; 4],
    pub amount: [f64; 4],
    pub pill: [f64; 4],
}
#[derive(Clone, Debug, PartialEq)]
pub struct Network {
    pub card: [f64; 4],
    pub title: [f64; 4],
    pub graph: [f64; 4],
    /// Download, Upload, Total rows: (label, value).
    pub rows: [([f64; 4], [f64; 4]); 3],
}
#[derive(Clone, Debug, PartialEq)]
pub struct Memory {
    pub card: [f64; 4],
    pub title: [f64; 4],
    pub ring: [f64; 4],
    pub amount: [f64; 4],
}
fn usage(card: [f64; 4]) -> Usage {
    let [x, y, r, b] = card;
    let right_col = r - 96.;
    Usage {
        card,
        icon: [x + 12., y + 12., x + 48., y + 48.],
        title: [x + 58., y + 12., right_col - 6., y + 32.],
        name: [x + 58., y + 32., right_col - 6., y + 50.],
        label: [right_col, y + 12., r - 14., y + 30.],
        value: [r - 82., y + 34., r - 14., y + 78.],
        temp: [x + 14., b - 46., right_col - 6., b - 26.],
        bar: [x + 14., b - 16., right_col - 6., b - 10.],
    }
}
/// The layout when the section's current depth is `depth` (content rides
/// down with it) and its span is `span`.
pub fn layout(span: (f64, f64), depth: f64) -> Layout {
    layout_tabs(span, depth, 0)
}
/// AWL_152: the layout with `extra` extension tabs after Extensions.
pub fn layout_tabs(span: (f64, f64), depth: f64, extra: usize) -> Layout {
    let (from, to) = span;
    let bottom = depth - PAD;
    let top = bottom - CONTENT_H;
    let panel = [from, top - PAD, to, depth];
    let (l, r) = (from + PAD, to - PAD);
    // AWL_150: four tabs, centred; AWL_152: and extension tabs after.
    // AWL_157: and Terminal after Extensions.
    let n = 5. + extra as f64;
    // AWL_157: the row fits the narrowest tab's panel (it stays put while
    // the panel resizes between tabs).
    let row = (r - l).min(DASHBOARD_WIDTH_MAX.min(crate::media_tab::MEDIA_WIDTH_MAX) - 2. * PAD);
    let tab_w = 150f64.min((row + 8.) / n - 8.);
    let cx = (l + r) / 2.;
    let at = |k: f64| {
        let x = cx - n / 2. * tab_w - (n - 1.) / 2. * 8. + k * (tab_w + 8.);
        [x, top, x + tab_w, top + TAB_H]
    };
    let (dashboard_tab, media_tab, tab, extensions_tab) = (at(0.), at(1.), at(2.), at(3.));
    let terminal_tab = at(4.);
    let ext_tabs = (0..extra).map(|k| at(5. + k as f64)).collect();
    let row1 = top + TAB_H + 8.;
    let dashboard = crate::dashboard::layout([l, row1, r, bottom], row1 + ROW1_H, GAP);
    let media = crate::media_tab::layout([l, row1, r, bottom]);
    let row2 = row1 + ROW1_H + GAP;
    let left_w = r - l - BATTERY_W - GAP;
    let half = (left_w - GAP) / 2.;
    let cpu = usage([l, row1, l + half, row1 + ROW1_H]);
    let gpu = usage([l + half + GAP, row1, l + left_w, row1 + ROW1_H]);
    let bx = r - BATTERY_W;
    let bcard = [bx, row1, r, row2 + ROW2_H];
    let battery = Battery {
        card: bcard,
        icon: [bx + 12., row1 + 12., bx + 36., row1 + 36.],
        title: [bx + 12., row1 + 38., r - 10., row1 + 58.],
        // The whole card (AWL_120 D1): 100% fills to the top edge.
        fill: [bx, row1, r, bcard[3]],
        state: [bx + 10., bcard[3] - 66., r - 10., bcard[3] - 46.],
        value: [bx + 8., bcard[3] - 46., r - 8., bcard[3] - 8.],
    };
    let row2_w = left_w - 2. * GAP;
    let sw = row2_w * 0.38;
    let nw = row2_w * 0.40;
    let s = [l, row2, l + sw, row2 + ROW2_H];
    let ring = 104f64.min(sw * 0.45);
    let storage = Storage {
        card: s,
        ring: [s[0] + 18., s[1] + 12., s[0] + 18. + ring, s[1] + 12. + ring],
        title: [s[0] + 32. + ring, s[1] + 34., s[2] - 12., s[1] + 58.],
        amount: [s[0] + 32. + ring, s[1] + 60., s[2] - 12., s[1] + 80.],
        pill: {
            let pw = 180f64.min(sw - 40.);
            let pc = s[0] + 18. + ring / 2. + 30.;
            let left = (pc - pw / 2.).max(s[0] + 12.);
            [left, s[3] - 36., (left + pw).min(s[2] - 12.), s[3] - 10.]
        },
    };
    let n = [s[2] + GAP, row2, s[2] + GAP + nw, row2 + ROW2_H];
    let row = |i: f64| {
        let y = n[3] - 80. + i * 22.;
        (
            [n[0] + 12., y, n[0] + (n[2] - n[0]) * 0.55, y + 20.],
            [n[0] + (n[2] - n[0]) * 0.45, y, n[2] - 12., y + 20.],
        )
    };
    let network = Network {
        card: n,
        title: [
            n[0] + 12.,
            n[1] + 10.,
            n[0] + (n[2] - n[0]) * 0.45,
            n[1] + 34.,
        ],
        graph: [
            n[0] + (n[2] - n[0]) * 0.48,
            n[1] + 14.,
            n[2] - 12.,
            n[1] + 62.,
        ],
        rows: [row(0.), row(1.), row(2.)],
    };
    let m = [n[2] + GAP, row2, l + left_w, row2 + ROW2_H];
    let mcx = (m[0] + m[2]) / 2.;
    let md = 92f64.min(m[2] - m[0] - 24.);
    let memory = Memory {
        card: m,
        title: [m[0] + 12., m[1] + 10., m[2] - 12., m[1] + 34.],
        ring: [mcx - md / 2., m[1] + 40., mcx + md / 2., m[1] + 40. + md],
        amount: [m[0] + 8., m[3] - 28., m[2] - 8., m[3] - 8.],
    };
    Layout {
        panel,
        tab,
        dashboard_tab,
        media_tab,
        extensions_tab,
        extensions: [l, row1, r, bottom],
        terminal_tab,
        ext_tabs,
        dashboard,
        media,
        cpu,
        gpu,
        battery,
        storage,
        network,
        memory,
    }
}

impl Layout {
    pub fn tab_rect(&self, tab: crate::dashboard::Tab) -> [f64; 4] {
        match tab {
            crate::dashboard::Tab::Dashboard => self.dashboard_tab,
            crate::dashboard::Tab::Media => self.media_tab,
            crate::dashboard::Tab::Performance => self.tab,
            crate::dashboard::Tab::Extensions => self.extensions_tab,
            crate::dashboard::Tab::Terminal => self.terminal_tab,
            crate::dashboard::Tab::Ext(k) => self.ext_tabs.get(usize::from(k)).copied().unwrap_or(self.extensions_tab),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    DrivePill,
    /// A Media tab control (AWL_135); the app sends it to the session.
    Media(crate::media_tab::Press),
    /// A tab was chosen (the panel redraws).
    Tab,
    /// A Dashboard control; month changes are already applied.
    Dashboard(crate::dashboard::Press),
    /// AWL_140: a library press; its effect waits in `take_effects`.
    Library(crate::music_library::Hit),
    /// AWL_150: an Extensions tab press; its action waits in
    /// `extensions.actions`.
    Extensions,
    /// AWL_152: a press in an extension's tab; its act waits in the
    /// section's `acts`.
    ExtSection,
    /// AWL_157: a press on the Terminal tab (Help already printed).
    Terminal(crate::terminal::Hit),
    /// Anywhere else on the panel (consumed, no action).
    Panel,
}

/// Open/close state, the latest sample and the download history.
pub struct Panel {
    pub open: bool,
    pub growth: Ease,
    pub drive: usize,
    pub stats: Option<Stats>,
    pub history: VecDeque<f64>,
    pub pill_hover: bool,
    /// Displayed CPU, GPU, battery, storage and memory fractions (0..1),
    /// each easing to its reading; all start at 0 when the panel opens.
    pub fills: [Ease; 5],
    /// The network graph's open progress.
    pub reveal: Ease,
    pub power: Power,
    /// AWL_120: the open tab (Dashboard first; kept while Awl runs), the
    /// calendar's month offset, the platform's data and the hovered media
    /// button.
    pub tab: crate::dashboard::Tab,
    pub month: i32,
    pub data: crate::dashboard::Data,
    pub media_hover: Option<usize>,
    /// The resize from `span_from` to the open tab's span and the slide
    /// from `from_tab` (both 0..1; 1 = settled).
    pub morph: Ease,
    pub span_from: Option<(f64, f64)>,
    /// AWL_135: the Media tab's lyrics (set by the app) and hovered button.
    pub lyrics: crate::media_tab::Lyrics,
    pub media_tab_hover: Option<usize>,
    /// AWL_136: smoothed output loudness for the visualizer dots.
    pub pulse: crate::media_tab::Pulse,
    /// AWL_137: the source picker is open, and its hovered row.
    pub source_menu: bool,
    pub source_hover: Option<usize>,
    /// AWL_138: lyrics on the desktop are on (set by the app).
    pub desktop_lyrics: bool,
    /// AWL_139: dragging the timeline (fraction 0..1), and Awl's own loop
    /// (set by the app).
    pub scrub: Option<f64>,
    pub awl_loop: bool,
    /// AWL_140: the output volume (0..100, set by the app; None until
    /// Windows answered), dragging its slider, the library, the effects
    /// the app must carry out, and the picker's hovered provider.
    pub volume: Option<u8>,
    pub volume_drag: bool,
    pub library: crate::music_library::Library,
    pub effects: Vec<crate::music_library::Effect>,
    pub provider_hover: Option<usize>,
    pub slide: Ease,
    pub from_tab: crate::dashboard::Tab,
    /// AWL_150: the Extensions tab (rows set by the app).
    pub extensions: crate::extensions::PanelState,
    /// AWL_152: core extensions' tabs (set by the app).
    pub ext_tabs: Vec<crate::core_extension::SectionState>,
    /// AWL_157: the Terminal tab's screen and prompt.
    pub terminal: crate::terminal::Terminal,
}
fn fill() -> Ease {
    Ease::bell(0., FILL_SECONDS)
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            open: false,
            growth: Ease::spring(0., OPEN_SECONDS),
            drive: 0,
            stats: None,
            history: VecDeque::with_capacity(HISTORY),
            pill_hover: false,
            fills: [fill(); 5],
            reveal: fill(),
            power: Power::None,
            tab: Default::default(),
            month: 0,
            data: Default::default(),
            media_hover: None,
            morph: Ease::spring(1., SWAP_SECONDS),
            span_from: None,
            lyrics: Default::default(),
            media_tab_hover: None,
            pulse: Default::default(),
            source_menu: false,
            source_hover: None,
            desktop_lyrics: false,
            scrub: None,
            awl_loop: false,
            volume: None,
            volume_drag: false,
            library: Default::default(),
            effects: Vec::new(),
            provider_hover: None,
            slide: Ease::spring(1., SWAP_SECONDS),
            from_tab: Default::default(),
            extensions: Default::default(),
            ext_tabs: Vec::new(),
            terminal: Default::default(),
        }
    }
}
fn charge(power: Power) -> Option<f32> {
    match power {
        Power::None => None,
        Power::Charging(c) | Power::OnBattery(c) | Power::PluggedIn(c) => {
            Some(f32::from(c.min(100)) / 100.)
        }
    }
}
impl Panel {
    pub fn visible(&self) -> bool {
        self.open || self.growth.value > 0. || self.growth.active()
    }
    pub fn set_open(&mut self, open: bool) {
        if open && !self.open {
            // Every value rises from empty to its reading (0.2.0).
            self.fills = [fill(); 5];
            self.reveal = fill();
            self.reveal.target(1.);
            self.month = 0;
        }
        self.open = open;
        self.growth.target(if open { 1. } else { 0. });
        if !open {
            self.pill_hover = false;
            self.media_hover = None;
            self.media_tab_hover = None;
            self.source_menu = false;
            self.source_hover = None;
            self.provider_hover = None;
            self.volume_drag = false;
            self.library.focus_lost();
            self.library.hover = None;
        }
        self.retarget();
    }
    /// The reading each displayed value eases to (None = unavailable).
    fn targets(&self) -> [Option<f32>; 5] {
        let stats = self.stats.as_ref();
        let drive = stats.and_then(|s| s.drives.get(self.drive));
        [
            stats.and_then(|s| s.cpu).map(|v| (v / 100.).clamp(0., 1.)),
            stats.and_then(|s| s.gpu).map(|v| (v / 100.).clamp(0., 1.)),
            charge(self.power),
            drive.map(|d| share(d.used, d.total)),
            stats.and_then(|s| s.memory).map(|(u, t)| share(u, t)),
        ]
    }
    fn retarget(&mut self) {
        if !self.open {
            return;
        }
        let targets = self.targets();
        for (fill, target) in self.fills.iter_mut().zip(targets) {
            fill.target(target.unwrap_or(0.));
        }
    }
    /// The battery reading from the status watcher (glides when it changes).
    pub fn set_power(&mut self, power: Power) {
        if self.power != power {
            self.power = power;
            self.retarget();
        }
    }
    /// Displayed fraction `i`, clamped to 0..1.
    pub fn shown(&self, i: usize) -> f32 {
        self.fills[i].value.clamp(0., 1.)
    }
    /// Battery wave height (DIP): only while the fill moves.
    pub fn wave(&self) -> f32 {
        let f = &self.fills[BATTERY];
        if !f.active() {
            return 0.;
        }
        let distance = (charge(self.power).unwrap_or(0.) - f.value).abs().min(1.);
        (WAVE_MAX * distance).max(0.5)
    }
    pub fn advance(&mut self, dt: f64) -> bool {
        let mut active = self.growth.advance(dt);
        for f in &mut self.fills {
            active |= f.advance(dt);
        }
        active |= self.reveal.advance(dt);
        active |= self.morph.advance(dt);
        active |= self.slide.advance(dt);
        active
    }
    /// Field depth for this frame (nominal × growth).
    pub fn depth(&self, nominal: f64) -> f64 {
        nominal * f64::from(self.growth.value.max(0.))
    }
    /// The panel's span now: between the tabs' spans while it resizes.
    pub fn current_span(&self, w: f64) -> (f64, f64) {
        let b = span_of(w, self.tab);
        let Some(a) = self.span_from.filter(|_| self.morph.active()) else {
            return b;
        };
        // The spring may overshoot a little past the new width.
        let t = f64::from(self.morph.value.clamp(-0.2, 1.2));
        (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
    }
    /// The panel is changing width (the field must rebuild each frame).
    pub fn reshaping(&self) -> bool {
        self.morph.active()
    }
    /// Layout now: the panel at its current span, each tab's content at
    /// its own span (they share the centre and the tab row).
    pub fn layout_now(&self, w: f64, h: f64) -> Layout {
        use crate::dashboard::Tab;
        let d = self.depth(depth(h));
        let extra = self.ext_tabs.len();
        let mut l = layout_tabs(span_of(w, Tab::Performance), d, extra);
        l.dashboard = layout(span_of(w, Tab::Dashboard), d).dashboard;
        l.media = layout(span_of(w, Tab::Media), d).media;
        l.extensions = layout(span_of(w, Tab::Extensions), d).extensions;
        let (from, to) = self.current_span(w);
        l.panel[0] = from;
        l.panel[2] = to;
        l
    }
    /// AWL_140: the island's art was clicked: open on the Media tab (a
    /// closed panel opens straight onto it; an open one slides to it).
    pub fn open_media(&mut self, w: f64) {
        use crate::dashboard::Tab;
        if self.open {
            self.choose(Tab::Media, w);
        } else {
            self.tab = Tab::Media;
            self.from_tab = Tab::Media;
            self.span_from = None;
            self.retarget();
            self.set_open(true);
        }
    }
    /// Show `tab`: the panel resizes to it and the contents slide.
    fn choose(&mut self, tab: crate::dashboard::Tab, w: f64) {
        if tab == self.tab {
            return;
        }
        self.span_from = Some(self.current_span(w));
        self.morph = Ease::spring(0., SWAP_SECONDS);
        self.morph.target(1.);
        self.from_tab = self.tab;
        self.tab = tab;
        self.slide = Ease::spring(0., SWAP_SECONDS);
        self.slide.target(1.);
        // The new tab replays its entry animation, as when the panel opens.
        self.fills = [fill(); 5];
        self.reveal = fill();
        self.reveal.target(1.);
        self.retarget();
    }
    /// A press at DIP `(x, y)`: opens from the trigger strip when closed.
    /// Returns whether the press belongs to the panel.
    pub fn press(&mut self, x: f64, y: f64, w: f64, h: f64, border: f64) -> Option<Hit> {
        let inside = |r: [f64; 4]| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
        if !self.open {
            if inside(trigger(w, border)) {
                self.set_open(true);
                return Some(Hit::Panel);
            }
            return None;
        }
        let l = self.layout_now(w, h);
        use crate::dashboard::{Press, Tab};
        for tab in self.tabs() {
            if inside(l.tab_rect(tab)) {
                self.choose(tab, w);
                self.pill_hover = false;
                self.media_hover = None;
                self.media_tab_hover = None;
                self.source_menu = false;
                self.source_hover = None;
                return Some(Hit::Tab);
            }
        }
        if self.tab == Tab::Media {
            use crate::media_tab::Press as M;
            let open = self.source_menu;
            // AWL_140: the library takes presses, except on the source
            // pill and the open picker.
            if self.library.open && !open && !inside(l.media.source) {
                let ll = crate::music_library::layout(&l.media);
                match crate::music_library::hit(&ll, &self.library, x, y) {
                    Some(h) => {
                        let effect = self.library.press(h);
                        if effect != crate::music_library::Effect::None {
                            self.effects.push(effect);
                        }
                        self.library.hover = None;
                        return Some(Hit::Library(h));
                    }
                    None => self.library.focus = None,
                }
            } else if let Some(p) =
                crate::media_tab::press(&l.media, self.data.media.as_ref(), open, x, y)
                    .filter(|p| !self.library.open || matches!(p, M::SourceMenu | M::CloseMenu | M::Source(_) | M::Provider(_)))
            {
                self.source_menu = p == M::SourceMenu && !open;
                self.source_hover = None;
                self.provider_hover = None;
                match p {
                    // AWL_139: a press on the bar starts a drag; the seek
                    // is sent when it is let go.
                    M::Seek(f) => self.scrub = Some(f),
                    // AWL_140: the volume follows the pointer until let go.
                    M::Volume(f) => {
                        self.volume_drag = true;
                        self.volume = Some((f * 100.).round() as u8);
                    }
                    M::Library => {
                        let p = self.library.provider;
                        self.library.show(p);
                    }
                    M::Provider(p) => self.library.show(p),
                    _ => {}
                }
                return Some(Hit::Media(p));
            }
            // A press elsewhere (off the panel too) closes the picker.
            if std::mem::take(&mut self.source_menu) {
                self.source_hover = None;
                self.provider_hover = None;
                return Some(Hit::Media(M::CloseMenu));
            }
        } else if self.tab == Tab::Extensions {
            if self.extensions.press(l.extensions, x, y) {
                return Some(Hit::Extensions);
            }
        } else if self.tab == Tab::Terminal {
            let tl = crate::terminal::layout(l.extensions);
            if let Some(h) = crate::terminal::hit(&tl, x, y) {
                if h == crate::terminal::Hit::Help {
                    self.terminal.print(crate::terminal::help());
                }
                return Some(Hit::Terminal(h));
            }
        } else if let Tab::Ext(k) = self.tab {
            if let Some(s) = self.ext_tabs.get_mut(usize::from(k)) {
                if s.press(l.extensions, x, y) {
                    return Some(Hit::ExtSection);
                }
            }
        } else if self.tab == Tab::Dashboard {
            if let Some(p) = crate::dashboard::press(&l.dashboard, x, y) {
                match p {
                    Press::PreviousMonth => self.month = (self.month - 1).max(-1200),
                    Press::NextMonth => self.month = (self.month + 1).min(1200),
                    _ => {}
                }
                return Some(Hit::Dashboard(p));
            }
        } else if inside(l.storage.pill) {
            self.next_drive();
            return Some(Hit::DrivePill);
        }
        let section = [l.panel[0], 0., l.panel[2], l.panel[3]];
        inside(section).then_some(Hit::Panel)
    }
    /// Whether DIP `(x, y)` is on the open panel (its events belong to it).
    pub fn press_inside(&self, x: f64, y: f64, w: f64, h: f64) -> bool {
        let l = self.layout_now(w, h);
        self.open && x >= l.panel[0] && x < l.panel[2] && y >= 0. && y < l.panel[3]
    }
    /// Hover at DIP `(x, y)`; returns whether the pill hover changed.
    /// AWL_145: a wheel turn over the Media library scrolls its results
    /// or queue. Whether anything moved.
    pub fn library_wheel(&mut self, x: f64, y: f64, notches: f64, w: f64, h: f64) -> bool {
        if !self.media_open() || !self.library.open {
            return false;
        }
        let l = crate::music_library::layout(&self.layout_now(w, h).media);
        self.library.wheel(&l, x, y, notches)
    }
    /// AWL_150: a wheel turn over the Extensions tab scrolls it.
    pub fn extensions_wheel(&mut self, notches: f64, w: f64, h: f64) -> bool {
        if !(self.open && self.tab == crate::dashboard::Tab::Extensions) {
            return false;
        }
        let area = self.layout_now(w, h).extensions;
        self.extensions.wheel(area, notches)
    }
    /// AWL_152: the tabs, left to right (extension tabs after Extensions).
    pub fn tabs(&self) -> Vec<crate::dashboard::Tab> {
        let mut t = crate::dashboard::Tab::ALL.to_vec();
        t.extend((0..self.ext_tabs.len().min(crate::core_extension::MAX_TABS)).map(|k| crate::dashboard::Tab::Ext(k as u8)));
        t
    }
    /// AWL_152: the extension tab showing, if one is.
    pub fn ext_open(&mut self) -> Option<&mut crate::core_extension::SectionState> {
        match self.tab {
            crate::dashboard::Tab::Ext(k) if self.open => self.ext_tabs.get_mut(usize::from(k)),
            _ => None,
        }
    }
    /// AWL_152: a wheel turn over an extension tab scrolls it.
    pub fn ext_wheel(&mut self, notches: f64, w: f64, h: f64) -> bool {
        let area = self.layout_now(w, h).extensions;
        self.ext_open().is_some_and(|s| s.wheel(area, notches))
    }
    /// AWL_152: set the extension tabs; a tab that went away shows the
    /// Extensions tab instead.
    pub fn set_ext_tabs(&mut self, tabs: Vec<crate::core_extension::SectionState>) {
        use crate::dashboard::Tab;
        self.ext_tabs = tabs;
        self.ext_tabs.truncate(crate::core_extension::MAX_TABS);
        for t in [&mut self.tab, &mut self.from_tab] {
            if let Tab::Ext(k) = *t {
                if usize::from(k) >= self.ext_tabs.len() {
                    *t = Tab::Extensions;
                }
            }
        }
    }
    /// AWL_157: the Terminal tab is showing (it takes the keyboard).
    pub fn terminal_open(&self) -> bool {
        self.open && self.tab == crate::dashboard::Tab::Terminal
    }
    /// AWL_157: a wheel turn over the Terminal scrolls its output.
    pub fn terminal_wheel(&mut self, notches: f64) -> bool {
        if !self.terminal_open() {
            return false;
        }
        self.terminal.wheel(notches);
        true
    }
    /// AWL_157: show a tab (the terminal's `awl open`).
    pub fn show_tab(&mut self, tab: crate::dashboard::Tab, w: f64) {
        if self.open {
            self.choose(tab, w);
        } else {
            self.tab = tab;
            self.from_tab = tab;
            self.span_from = None;
            self.retarget();
            self.set_open(true);
        }
    }
    /// AWL_150: the Extensions tab is showing.
    pub fn extensions_open(&self) -> bool {
        self.open && self.tab == crate::dashboard::Tab::Extensions
    }
    pub fn hover(&mut self, x: f64, y: f64, w: f64, h: f64) -> bool {
        let l = self.layout_now(w, h);
        let ext_changed = if self.open && self.tab == crate::dashboard::Tab::Extensions {
            self.extensions.hover_at(l.extensions, x, y)
        } else {
            self.extensions.hover.take().is_some()
        };
        let area = l.extensions;
        let ext_changed = ext_changed | self.ext_open().is_some_and(|s| s.hover_at(area, x, y));
        // AWL_157: the Terminal's ? button.
        let help = self.terminal_open()
            && crate::terminal::hit(&crate::terminal::layout(area), x, y) == Some(crate::terminal::Hit::Help);
        let ext_changed = ext_changed | (std::mem::replace(&mut self.terminal.help_hover, help) != help);
        let inside = |p: [f64; 4]| self.open && x >= p[0] && x < p[2] && y >= p[1] && y < p[3];
        let dashboard = self.tab == crate::dashboard::Tab::Dashboard;
        let on = !dashboard && inside(l.storage.pill);
        let media = if dashboard && self.data.media.is_some() {
            l.dashboard.buttons.iter().position(|b| inside(*b))
        } else {
            None
        };
        let changed = std::mem::replace(&mut self.media_hover, media) != media;
        let media_now = self.data.media.as_ref().filter(|_| self.tab == crate::dashboard::Tab::Media);
        let picker = self.source_menu && self.open;
        let on_media = self.open && self.tab == crate::dashboard::Tab::Media;
        let library = on_media && self.library.open && !picker;
        let tab_media = match media_now {
            Some(_) if !picker && !library => l.media.buttons.iter().position(|b| inside(*b)),
            _ => None,
        };
        // AWL_140: the minimise button lights with or without music.
        let tab_media = tab_media.or_else(|| {
            (on_media && !picker && !library && inside(l.media.minimise))
                .then_some(crate::media_tab::HOVER_MINIMISE)
        });
        // AWL_156: the stop button, while there is media.
        let tab_media = tab_media.or_else(|| {
            (media_now.is_some() && !picker && !library && inside(l.media.stop)).then_some(crate::media_tab::HOVER_STOP)
        });
        let row = match media_now {
            Some(m) if picker => crate::media_tab::menu_row_at(&l.media, m, x, y),
            _ => None,
        };
        let provider = match media_now {
            Some(m) if picker => crate::media_tab::provider_at(&l.media, m, x, y)
                .map(|p| p as usize),
            _ => None,
        };
        let lib_hover = if library {
            let ll = crate::music_library::layout(&l.media);
            crate::music_library::hit(&ll, &self.library, x, y)
                .filter(|h| !matches!(h, crate::music_library::Hit::Search | crate::music_library::Hit::ClientId))
        } else {
            None
        };
        let changed = changed
            | (std::mem::replace(&mut self.library.hover, lib_hover) != lib_hover)
            | (std::mem::replace(&mut self.provider_hover, provider) != provider);
        let changed = changed | (std::mem::replace(&mut self.source_hover, row) != row);
        let changed = changed
            | (std::mem::replace(&mut self.media_tab_hover, tab_media) != tab_media);
        (std::mem::replace(&mut self.pill_hover, on) != on) | changed | ext_changed
    }
    /// AWL_139: the timeline is being dragged.
    pub fn scrubbing(&self) -> bool {
        self.scrub.is_some()
    }
    /// Drag the timeline to DIP `x`; returns whether the place changed.
    pub fn scrub_to(&mut self, x: f64, w: f64, h: f64) -> bool {
        if self.scrub.is_none() {
            return false;
        }
        let f = crate::media_tab::bar_fraction(&self.layout_now(w, h).media, x);
        std::mem::replace(&mut self.scrub, Some(f)) != Some(f)
    }
    /// AWL_140: drag the volume to DIP `x`: the new level when it changed.
    pub fn volume_to(&mut self, x: f64, w: f64, h: f64) -> Option<u8> {
        if !self.volume_drag {
            return None;
        }
        let f = crate::media_tab::volume_fraction(&self.layout_now(w, h).media, x);
        let v = Some((f * 100.).round() as u8);
        (std::mem::replace(&mut self.volume, v) != v).then_some(v.unwrap())
    }
    /// Let go of the volume slider.
    pub fn volume_end(&mut self) -> bool {
        std::mem::take(&mut self.volume_drag)
    }
    /// The library's effects since the last call.
    pub fn take_effects(&mut self) -> Vec<crate::music_library::Effect> {
        std::mem::take(&mut self.effects)
    }
    /// Whether the library's text field holds the keyboard.
    pub fn typing(&self) -> bool {
        self.media_open() && self.library.typing()
    }
    /// Let go of the timeline: the fraction to seek to.
    pub fn scrub_end(&mut self) -> Option<f64> {
        self.scrub.take()
    }
    /// Whether the Media tab is showing (lyrics are wanted for its song).
    pub fn media_open(&self) -> bool {
        self.open && self.tab == crate::dashboard::Tab::Media
    }
    /// When the Media tab next needs a redraw (tick clock, ms), if ever.
    pub fn media_tick(&self) -> Option<u64> {
        // AWL_140: the library has no moving parts (no visualizer).
        crate::media_tab::next_tick(
            self.data.media.as_ref(),
            &self.lyrics,
            self.media_open() && !self.library.open,
            self.data.now.tick_ms,
        )
    }
    /// Whether the Dashboard is showing and wants a weather reading.
    pub fn dashboard_open(&self) -> bool {
        self.open && self.tab == crate::dashboard::Tab::Dashboard
    }
    /// A press outside the panel (global hook): closes it.
    pub fn outside(&mut self, x: f64, y: f64, w: f64, h: f64) -> bool {
        if !self.open {
            return false;
        }
        let l = self.layout_now(w, h);
        let inside = x >= l.panel[0] && x < l.panel[2] && y >= 0. && y < l.panel[3];
        if !inside {
            self.set_open(false);
        }
        !inside
    }
    fn next_drive(&mut self) {
        let count = self.stats.as_ref().map_or(0, |s| s.drives.len());
        self.drive = if count == 0 {
            0
        } else {
            (self.drive + 1) % count
        };
        self.retarget();
    }
    pub fn push(&mut self, stats: Stats) {
        if let Some(down) = stats.down {
            if self.history.len() == HISTORY {
                self.history.pop_front();
            }
            self.history.push_back(down);
        }
        let count = stats.drives.len();
        if self.drive >= count {
            self.drive = 0;
        }
        self.stats = Some(stats);
        self.retarget();
    }
    /// Drawing data (pixels).
    pub fn view(&self, w: f64, h: f64, scale: f32, power: Power) -> Option<View> {
        if !self.visible() {
            return None;
        }
        let l = self.layout_now(w, h);
        let s = f64::from(scale);
        let px = |r: [f64; 4]| r.map(|v| (v * s) as f32);
        let stats = self.stats.clone().unwrap_or_default();
        // Numbers count with their fills; the reading decides "—".
        let shown_percent = |i: usize, available: bool| {
            if available {
                percent(100. * self.shown(i))
            } else {
                "—".into()
            }
        };
        let usage_view = |u: &Usage,
                          title: &str,
                          name: &str,
                          index: usize,
                          value: Option<f32>,
                          temp: Option<f32>| UsageView {
            card: px(u.card),
            icon: px(u.icon),
            title: (px(u.title), title.to_owned()),
            name: (
                px(u.name),
                if name.is_empty() {
                    "—".into()
                } else {
                    name.to_owned()
                },
            ),
            label: px(u.label),
            value: (px(u.value), shown_percent(index, value.is_some())),
            temp: temp.map(|t| (px(u.temp), format!("{}°C", t.round() as i32))),
            bar: px(u.bar),
            fraction: if value.is_some() {
                self.shown(index)
            } else {
                0.
            },
        };
        let drive = stats.drives.get(self.drive);
        let peak = self.history.iter().copied().fold(1., f64::max);
        // Swapping tabs: the old content slides out as the new slides in
        // (AWL_121); settled, only the open tab's content is drawn.
        use crate::dashboard::Tab;
        let p = self.slide.value.clamp(-0.2, 1.2);
        let sliding = self.slide.active() && self.from_tab != self.tab;
        let width = ((l.panel[2] - l.panel[0]) * s) as f32;
        // The new tab comes in from the side it sits on (AWL_135).
        let dir = if self.tab.index() > self.from_tab.index() {
            1.
        } else {
            -1.
        };
        let dx = |tab: Tab| -> Option<f32> {
            if tab == self.tab {
                Some(if sliding { (1. - p) * width * dir } else { 0. })
            } else if sliding && tab == self.from_tab {
                Some(-p * width * dir)
            } else {
                None
            }
        };
        let (perf_dx, dash_dx, media_dx, ext_dx) =
            (dx(Tab::Performance), dx(Tab::Dashboard), dx(Tab::Media), dx(Tab::Extensions));
        let term_dx = dx(Tab::Terminal);
        let q = f64::from(p.clamp(0., 1.));
        let underline = if sliding {
            let (a, b) = (l.tab_rect(self.from_tab), l.tab_rect(self.tab));
            std::array::from_fn(|i| a[i] + (b[i] - a[i]) * q)
        } else {
            l.tab_rect(self.tab)
        };
        let active = if sliding && q < 0.5 {
            self.from_tab
        } else {
            self.tab
        };
        let media = media_dx.is_some().then(|| {
            let (mut v, buttons) = crate::media_tab::view(
                &l.media,
                self.data.media.as_ref(),
                &self.lyrics,
                self.data.now.tick_ms,
                self.media_tab_hover,
                self.pulse.level,
                self.source_menu.then_some(self.source_hover),
                s,
            );
            v.desktop_on = self.desktop_lyrics;
            v.volume = self.volume.map(|v| f32::from(v) / 100.);
            v.provider_hover = self.provider_hover;
            if self.library.open {
                let ll = crate::music_library::layout(&l.media);
                v.library = Some(crate::music_library::view(
                    &ll,
                    &self.library,
                    self.data.media.as_ref(),
                    s,
                ));
            }
            if let Some(m) = self.data.media.as_ref() {
                let spotify = self.library.account == crate::music_library::Account::SignedIn
                    && crate::media_tab::is_spotify(m);
                v.loop_mode = crate::media_tab::loop_mode(m, self.awl_loop, self.library.loop_mode, spotify);
                v.looping = v.loop_mode != crate::music_library::LoopMode::Queue;
                // While the timeline is dragged it shows the dragged place.
                if let (Some(f), true) = (self.scrub, m.duration_ms > 0) {
                    v.progress = f as f32;
                    v.elapsed = crate::media_tab::time_text((f * m.duration_ms as f64).round() as u64);
                }
            }
            (v, buttons)
        });
        let dashboard = dash_dx.is_some().then(|| {
            crate::dashboard::view(
                &l.dashboard,
                &self.data,
                self.month,
                [
                    stats.cpu.map(|_| self.shown(CPU)),
                    stats.memory.map(|_| self.shown(MEMORY)),
                    drive.map(|_| self.shown(STORAGE)),
                ],
                self.media_hover,
                s,
            )
        });
        Some(View {
            scale,
            panel: px(l.panel),
            tab: px(l.tab),
            dashboard_tab: px(l.dashboard_tab),
            media_tab: px(l.media_tab),
            extensions_tab: px(l.extensions_tab),
            extensions: ext_dx.is_some().then(|| self.extensions.view(l.extensions, scale)),
            ext_dx,
            terminal_tab: px(l.terminal_tab),
            terminal: term_dx.is_some().then(|| {
                crate::terminal::view(&self.terminal, &crate::terminal::layout(l.extensions), s)
            }),
            term_dx,
            ext_tabs: self.ext_tabs.iter().zip(&l.ext_tabs).map(|(s, r)| (px(*r), s.title.clone())).collect(),
            ext_sections: self
                .ext_tabs
                .iter()
                .enumerate()
                .filter_map(|(k, s)| Some((s.view(l.extensions, scale), dx(Tab::Ext(k as u8))?)))
                .collect(),
            dashboard,
            media,
            perf_dx,
            dash_dx,
            media_dx,
            underline: px(underline),
            active,
            cpu: usage_view(&l.cpu, "CPU", &stats.cpu_name, CPU, stats.cpu, None),
            gpu: usage_view(
                &l.gpu,
                "GPU",
                &stats.gpu_name,
                GPU,
                stats.gpu,
                stats.gpu_temp,
            ),
            battery: BatteryView {
                card: px(l.battery.card),
                icon: px(l.battery.icon),
                title: px(l.battery.title),
                fill: px(l.battery.fill),
                state: (
                    px(l.battery.state),
                    match power {
                        Power::None => "No battery",
                        Power::Charging(_) => "Charging",
                        Power::OnBattery(_) => "On battery",
                        Power::PluggedIn(_) => "Plugged in",
                    }
                    .into(),
                ),
                value: (
                    px(l.battery.value),
                    shown_percent(BATTERY, charge(power).is_some()),
                ),
                charge: if charge(power).is_some() {
                    self.shown(BATTERY)
                } else {
                    0.
                },
                charging: matches!(power, Power::Charging(_)),
                wave: self.wave() * scale,
                phase: self.fills[BATTERY].value * WAVE_PHASE,
            },
            storage: StorageView {
                card: px(l.storage.card),
                ring: px(l.storage.ring),
                fraction: if drive.is_some() {
                    self.shown(STORAGE)
                } else {
                    0.
                },
                percent: shown_percent(STORAGE, drive.is_some()),
                title: px(l.storage.title),
                amount: (
                    px(l.storage.amount),
                    drive.map_or_else(String::new, |d| amount(d.used, d.total)),
                ),
                pill: (
                    px(l.storage.pill),
                    drive.map_or_else(|| "No drives".into(), |d| d.name.clone()),
                ),
                pill_hover: self.pill_hover,
            },
            network: NetworkView {
                card: px(l.network.card),
                title: px(l.network.title),
                graph: px(l.network.graph),
                history: {
                    let grow = self.reveal.value.clamp(0., 1.);
                    self.history
                        .iter()
                        .map(|v| (v / peak) as f32 * grow)
                        .collect()
                },
                rows: [
                    (
                        px(l.network.rows[0].0),
                        "Download".into(),
                        px(l.network.rows[0].1),
                        stats.down.map_or_else(|| "—".into(), speed),
                    ),
                    (
                        px(l.network.rows[1].0),
                        "Upload".into(),
                        px(l.network.rows[1].1),
                        stats.up.map_or_else(|| "—".into(), speed),
                    ),
                    (
                        px(l.network.rows[2].0),
                        "Total".into(),
                        px(l.network.rows[2].1),
                        stats.totals.map_or_else(
                            || "—".into(),
                            |(d, u)| format!("↓{}  ↑{}", bytes(d), bytes(u)),
                        ),
                    ),
                ],
            },
            memory: MemoryView {
                card: px(l.memory.card),
                title: px(l.memory.title),
                ring: px(l.memory.ring),
                fraction: if stats.memory.is_some() {
                    self.shown(MEMORY)
                } else {
                    0.
                },
                percent: shown_percent(MEMORY, stats.memory.is_some()),
                amount: (
                    px(l.memory.amount),
                    stats.memory.map_or_else(String::new, |(u, t)| amount(u, t)),
                ),
            },
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub scale: f32,
    pub panel: [f32; 4],
    pub tab: [f32; 4],
    pub dashboard_tab: [f32; 4],
    pub media_tab: [f32; 4],
    /// Some while the Dashboard is drawn (open, or sliding in or out).
    pub dashboard: Option<crate::dashboard::View>,
    /// Some while the Media tab is drawn: its view and its five buttons.
    pub media: Option<(crate::media_tab::View, [[f32; 4]; 5])>,
    /// Horizontal offsets (pixels) of the Performance cards, the
    /// Dashboard and the Media tab while they slide; None = not drawn.
    pub perf_dx: Option<f32>,
    pub dash_dx: Option<f32>,
    pub media_dx: Option<f32>,
    /// AWL_150: the Extensions tab button, its content and slide.
    pub extensions_tab: [f32; 4],
    pub extensions: Option<crate::extensions::PanelView>,
    pub ext_dx: Option<f32>,
    /// AWL_157: the Terminal tab button, its content and slide.
    pub terminal_tab: [f32; 4],
    pub terminal: Option<crate::terminal::View>,
    pub term_dx: Option<f32>,
    /// AWL_152: extension tab buttons (rect, title), and the extension
    /// sections drawn now with their slide.
    pub ext_tabs: Vec<([f32; 4], String)>,
    pub ext_sections: Vec<(crate::core_extension::SectionView, f32)>,
    /// The tab underline's rect (glides between tabs) and the bright tab.
    pub underline: [f32; 4],
    pub active: crate::dashboard::Tab,
    pub cpu: UsageView,
    pub gpu: UsageView,
    pub battery: BatteryView,
    pub storage: StorageView,
    pub network: NetworkView,
    pub memory: MemoryView,
}
#[derive(Clone, Debug, PartialEq)]
pub struct UsageView {
    pub card: [f32; 4],
    pub icon: [f32; 4],
    pub title: ([f32; 4], String),
    pub name: ([f32; 4], String),
    pub label: [f32; 4],
    pub value: ([f32; 4], String),
    pub temp: Option<([f32; 4], String)>,
    pub bar: [f32; 4],
    pub fraction: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct BatteryView {
    pub card: [f32; 4],
    pub icon: [f32; 4],
    pub title: [f32; 4],
    pub fill: [f32; 4],
    pub state: ([f32; 4], String),
    pub value: ([f32; 4], String),
    pub charge: f32,
    pub charging: bool,
    /// Water-tank surface while the fill moves: wave height (pixels) and phase.
    pub wave: f32,
    pub phase: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct StorageView {
    pub card: [f32; 4],
    pub ring: [f32; 4],
    pub fraction: f32,
    pub percent: String,
    pub title: [f32; 4],
    pub amount: ([f32; 4], String),
    pub pill: ([f32; 4], String),
    pub pill_hover: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct NetworkView {
    pub card: [f32; 4],
    pub title: [f32; 4],
    pub graph: [f32; 4],
    /// Download history, 0..1 of its peak, oldest first.
    pub history: Vec<f32>,
    pub rows: [([f32; 4], String, [f32; 4], String); 3],
}
#[derive(Clone, Debug, PartialEq)]
pub struct MemoryView {
    pub card: [f32; 4],
    pub title: [f32; 4],
    pub ring: [f32; 4],
    pub fraction: f32,
    pub percent: String,
    pub amount: ([f32; 4], String),
}

#[cfg(test)]
mod tests {
    use super::*;
    fn inside(inner: [f64; 4], outer: [f64; 4]) -> bool {
        inner[0] >= outer[0] - 1e-9
            && inner[1] >= outer[1] - 1e-9
            && inner[2] <= outer[2] + 1e-9
            && inner[3] <= outer[3] + 1e-9
    }
    fn overlap(a: [f64; 4], b: [f64; 4]) -> bool {
        a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
    }
    /// PERFORMANCE_PANEL.md gate P1.
    #[test]
    fn cards_fit_the_panel_without_overlap_at_every_size() {
        for (w, h) in [(1280., 720.), (1600., 900.), (1920., 1080.)] {
            let d = depth(h);
            assert!(d < h - 12., "fits the monitor");
            let l = layout(span(w), d);
            let (from, to) = span(w);
            assert!(l.panel[0] >= from && l.panel[2] <= to && l.panel[1] >= 0. && l.panel[3] <= d);
            let cards = [
                l.cpu.card,
                l.gpu.card,
                l.battery.card,
                l.storage.card,
                l.network.card,
                l.memory.card,
            ];
            for (i, a) in cards.iter().enumerate() {
                assert!(inside(*a, l.panel), "{w} card {i}");
                assert!(a[1] >= l.tab[3], "below the tab row");
                for b in &cards[i + 1..] {
                    assert!(!overlap(*a, *b), "{w} overlap {i}");
                }
            }
            assert_eq!(l.battery.card[1], l.cpu.card[1]);
            assert_eq!(
                l.battery.card[3], l.memory.card[3],
                "battery spans both rows"
            );
            for u in [&l.cpu, &l.gpu] {
                for r in [u.icon, u.title, u.name, u.label, u.value, u.temp, u.bar] {
                    assert!(inside(r, u.card), "{w} usage part {r:?}");
                }
            }
            for r in [
                l.battery.icon,
                l.battery.title,
                l.battery.fill,
                l.battery.state,
                l.battery.value,
            ] {
                assert!(inside(r, l.battery.card));
            }
            for r in [
                l.storage.ring,
                l.storage.title,
                l.storage.amount,
                l.storage.pill,
            ] {
                assert!(inside(r, l.storage.card), "{w} storage {r:?}");
            }
            assert!(!overlap(l.storage.ring, l.storage.pill));
            let mut parts = vec![l.network.title, l.network.graph];
            for (a, b) in l.network.rows {
                parts.push(a);
                parts.push(b);
            }
            for r in parts {
                assert!(inside(r, l.network.card), "{w} network {r:?}");
            }
            assert!(l.network.graph[3] <= l.network.rows[0].0[1]);
            for r in [l.memory.title, l.memory.ring, l.memory.amount] {
                assert!(inside(r, l.memory.card), "{w} memory {r:?}");
            }
            assert!(l.memory.ring[3] <= l.memory.amount[1]);
            // Scales only multiply.
            let mut p = Panel::default();
            p.set_open(true);
            p.growth.advance(1.);
            for scale in [1f32, 1.25, 1.5, 2.] {
                let v = p.view(w, h, scale, Power::None).unwrap();
                assert_eq!(v.cpu.card[2], (l.cpu.card[2] * f64::from(scale)) as f32);
            }
        }
    }
    /// Gate P2.
    #[test]
    fn values_format_and_deltas_compute() {
        assert_eq!(bytes(0), "0 B");
        assert_eq!(bytes(1023), "1023 B");
        assert_eq!(bytes(1024), "1.0 KB");
        assert_eq!(bytes(1740), "1.7 KB");
        assert_eq!(bytes(5 * 1024 * 1024), "5.0 MB");
        assert_eq!(bytes(23 * 1024u64.pow(3)), "23.0 GB");
        assert_eq!(bytes(3 * 1024u64.pow(4)), "3.0 TB");
        assert_eq!(speed(920.), "920 B/s");
        assert_eq!(speed(1740.), "1.7 KB/s");
        assert_eq!(percent(7.4), "7%");
        assert_eq!(percent(37.6), "38%");
        assert_eq!(percent(140.), "100%");
        assert_eq!(
            amount(
                122 * 1024u64.pow(3) + 600 * 1024u64.pow(2),
                502 * 1024u64.pow(3)
            ),
            "122.6 / 502.0 GB"
        );
        assert_eq!(cpu_usage((100, 400, 100), (190, 500, 100)), Some(10.));
        assert_eq!(cpu_usage((0, 0, 0), (0, 0, 0)), None);
        assert_eq!(cpu_usage((5, 0, 0), (4, 0, 0)), None);
        assert_eq!(rate(1000, 3000, 2.), 1000.);
        assert_eq!(rate(3000, 10, 1.), 0., "counter reset");
        assert_eq!(rate(1, 2, 0.), 0.);
        let mut p = Panel::default();
        for i in 0..60 {
            p.push(Stats {
                down: Some(f64::from(i)),
                ..Default::default()
            });
        }
        assert_eq!(p.history.len(), HISTORY);
        assert_eq!(p.history.front(), Some(&20.));
        assert_eq!(p.history.back(), Some(&59.));
    }
    /// Gate P3.
    #[test]
    fn opens_from_the_top_strip_closes_outside_and_cycles_drives() {
        let (w, h) = (1600., 900.);
        let mut p = Panel::default();
        let (from, to) = span(w);
        assert_eq!(p.press(from - 5., 2., w, h, 12.), None, "outside the span");
        assert_eq!(
            p.press((from + to) / 2., 20., w, h, 12.),
            None,
            "below the border"
        );
        assert!(!p.open && !p.visible());
        assert_eq!(p.press((from + to) / 2., 3., w, h, 12.), Some(Hit::Panel));
        assert!(p.open);
        let mut steps = 0;
        let nominal = depth(h);
        while p.advance(1. / 60.) {
            steps += 1;
            assert!(p.depth(nominal) <= nominal * (1. + crate::OVERSHOOT_ROOM));
        }
        assert!(steps > 3 && !p.advance(1. / 60.), "settles and rests");
        assert_eq!(p.depth(nominal), nominal);
        p.push(Stats {
            drives: vec![
                Drive {
                    name: "C:".into(),
                    used: 1,
                    total: 4,
                },
                Drive {
                    name: "D:".into(),
                    used: 2,
                    total: 4,
                },
            ],
            ..Default::default()
        });
        let l = layout(span(w), p.depth(nominal));
        // 1.2.0 (AWL_120): the panel opens on Dashboard; the drive pill is
        // on the Performance tab.
        let t = l.tab;
        assert_eq!(
            p.press((t[0] + t[2]) / 2., (t[1] + t[3]) / 2., w, h, 12.),
            Some(Hit::Tab)
        );
        let c = l.storage.pill;
        let (x, y) = ((c[0] + c[2]) / 2., (c[1] + c[3]) / 2.);
        assert!(p.hover(x, y, w, h) && p.pill_hover);
        assert_eq!(p.press(x, y, w, h, 12.), Some(Hit::DrivePill));
        assert_eq!(p.drive, 1);
        p.press(x, y, w, h, 12.);
        assert_eq!(p.drive, 0, "wraps");
        // Values glide in (0.2.0): let them settle before reading them.
        p.set_power(Power::Charging(80));
        while p.advance(1. / 60.) {}
        let v = p.view(w, h, 1., Power::Charging(80)).unwrap();
        assert_eq!(v.storage.pill.1, "C:");
        assert_eq!(v.storage.percent, "25%");
        assert_eq!(v.battery.value.1, "80%");
        assert!(v.battery.charging);
        assert!(v.cpu.temp.is_none(), "CPU temperature is hidden");
        // A click on the panel stays; outside closes.
        assert!(!p.outside((from + to) / 2., 100., w, h));
        assert!(p.open);
        assert!(p.outside(10., 600., w, h));
        assert!(!p.open);
        while p.advance(1. / 60.) {}
        assert!(!p.visible() && p.view(w, h, 1., Power::None).is_none());
    }
}

#[cfg(test)]
mod fill_tests {
    use super::*;
    fn sample(cpu: f32) -> Stats {
        Stats {
            cpu: Some(cpu),
            gpu: Some(38.),
            memory: Some((46, 100)),
            drives: vec![Drive {
                name: "C:".into(),
                used: 24,
                total: 100,
            }],
            ..Default::default()
        }
    }
    const DT: f64 = 1. / 60.;
    /// PERFORMANCE_PANEL.md 0.2.0 gates A1 and A3.
    #[test]
    fn values_rise_from_empty_on_open_and_text_follows() {
        let (w, h) = (1600., 900.);
        let mut p = Panel::default();
        p.push(sample(70.));
        p.set_power(Power::Charging(80));
        p.set_open(true);
        let targets = [0.7, 0.38, 0.8, 0.24, 0.46];
        let v = p.view(w, h, 1., Power::Charging(80)).unwrap();
        assert_eq!(
            [
                v.cpu.fraction,
                v.gpu.fraction,
                v.battery.charge,
                v.storage.fraction,
                v.memory.fraction
            ],
            [0.; 5],
            "everything starts empty"
        );
        let mut crossed = [None; 5];
        let mut t = 0.;
        while t < FILL_SECONDS + DT {
            p.advance(DT);
            t += DT;
            let v = p.view(w, h, 1., Power::Charging(80)).unwrap();
            let shown = [
                v.cpu.fraction,
                v.gpu.fraction,
                v.battery.charge,
                v.storage.fraction,
                v.memory.fraction,
            ];
            for i in 0..5 {
                assert!((0. ..=1.).contains(&shown[i]));
                assert!(
                    shown[i] <= targets[i] + 1e-6,
                    "{i} never passes its reading"
                );
                if crossed[i].is_none() && shown[i] >= targets[i] - 1e-4 {
                    crossed[i] = Some(t);
                }
            }
            // A3: the numbers are the displayed fills.
            assert_eq!(v.cpu.value.1, percent(100. * v.cpu.fraction));
            assert_eq!(v.gpu.value.1, percent(100. * v.gpu.fraction));
            assert_eq!(v.battery.value.1, percent(100. * v.battery.charge));
            assert_eq!(v.storage.percent, percent(100. * v.storage.fraction));
            assert_eq!(v.memory.percent, percent(100. * v.memory.fraction));
        }
        let v = p.view(w, h, 1., Power::Charging(80)).unwrap();
        let shown = [
            v.cpu.fraction,
            v.gpu.fraction,
            v.battery.charge,
            v.storage.fraction,
            v.memory.fraction,
        ];
        for i in 0..5 {
            assert!(
                (shown[i] - targets[i]).abs() < 1e-6,
                "{i} lands on its reading"
            );
            // Bell curve (0.3.0): it arrives only at the end, never past it.
            assert!(crossed[i].is_some(), "{i} reaches its reading");
        }
        assert_eq!(v.cpu.value.1, "70%");
    }
    /// Gates A2, A4 and A5.
    #[test]
    fn new_readings_glide_the_battery_waves_and_rest_is_idle() {
        let (w, h) = (1600., 900.);
        let mut p = Panel::default();
        p.push(sample(20.));
        p.set_power(Power::OnBattery(40));
        p.set_open(true);
        let mut waved = false;
        while p.advance(DT) {
            let wave = p.wave();
            assert!(wave <= WAVE_MAX);
            waved |= wave > 0.;
            if p.fills[BATTERY].active() {
                assert!(wave > 0., "waves while it moves");
            }
        }
        assert!(waved);
        assert_eq!(p.wave(), 0., "flat once settled");
        // A5: at rest nothing moves and the view is stable.
        let still = p.view(w, h, 1., Power::OnBattery(40));
        assert!(!p.advance(DT));
        assert_eq!(p.view(w, h, 1., Power::OnBattery(40)), still);
        // A2: a new sample glides from where it is.
        p.push(sample(80.));
        p.advance(DT);
        let cpu = p.view(w, h, 1., Power::OnBattery(40)).unwrap().cpu.fraction;
        assert!(
            cpu > 0.2 && cpu < 0.8,
            "between the old and new reading: {cpu}"
        );
        let mut t = DT;
        while p.advance(DT) {
            t += DT;
        }
        assert!(t <= FILL_SECONDS + 2. * DT);
        assert!((p.shown(CPU) - 0.8).abs() < 1e-6);
        // A4: the charger plugged in moves the battery too.
        p.set_power(Power::Charging(90));
        p.advance(DT);
        assert!(p.shown(BATTERY) > 0.4 && p.shown(BATTERY) < 0.9);
        assert!(p.wave() > 0.);
        while p.advance(DT) {}
        assert!((p.shown(BATTERY) - 0.9).abs() < 1e-6);
        assert_eq!(p.wave(), 0.);
    }
    /// AWL_120 D1: 100% fills to the card's top; slower wave phase.
    #[test]
    fn d1_full_battery_reaches_the_card_top_with_slower_waves() {
        let (w, h) = (1600., 900.);
        let mut p = Panel::default();
        p.push(sample(20.));
        p.set_power(Power::PluggedIn(100));
        p.set_open(true);
        let l = layout(span(w), depth(h));
        assert_eq!(l.battery.fill[1], l.battery.card[1], "fill spans the card");
        assert_eq!(l.battery.fill[3], l.battery.card[3]);
        p.advance(DT);
        let moving = p.view(w, h, 1., Power::PluggedIn(100)).unwrap().battery;
        assert!(
            (moving.phase - p.fills[BATTERY].value * 9.).abs() < 1e-6,
            "half the old phase rate (18)"
        );
        while p.advance(DT) {}
        let b = p.view(w, h, 1., Power::PluggedIn(100)).unwrap().battery;
        assert_eq!(b.charge, 1.);
        assert_eq!(b.wave, 0., "flat at rest");
        let surface = b.fill[3] - (b.fill[3] - b.fill[1]) * b.charge;
        assert_eq!(surface, b.card[1], "surface at the card's top edge");
    }
    /// AWL_120 D5: two tabs, Dashboard first and kept; month arrows; the
    /// Dashboard view replaces the cards while its tab is open.
    #[test]
    fn d5_dashboard_tab_opens_first_switches_and_fits() {
        use crate::dashboard::{Press, Tab};
        for (w, h) in [(1366., 768.), (1920., 1080.)] {
            let mut p = Panel::default();
            let (from, to) = span(w);
            assert_eq!(p.press((from + to) / 2., 3., w, h, 12.), Some(Hit::Panel));
            while p.advance(DT) {}
            assert_eq!(p.tab, Tab::Dashboard, "opens on Dashboard");
            assert!(p.dashboard_open());
            let l = p.layout_now(w, h);
            let inside = |a: [f64; 4], b: [f64; 4]| {
                a[0] >= b[0] && a[1] >= b[1] && a[2] <= b[2] && a[3] <= b[3]
            };
            assert!(l.dashboard_tab[2] <= l.media_tab[0], "side by side");
            assert!(l.media_tab[2] <= l.tab[0], "side by side");
            assert!(inside(l.tab, l.panel) && inside(l.dashboard_tab, l.panel));
            for scale in [1f32, 1.5, 2.] {
                let v = p.view(w, h, scale, Power::None).unwrap();
                let d = v.dashboard.expect("dashboard view");
                let panel = v.panel;
                for r in [
                    d.weather, d.uptime.0, d.clock, d.calendar, d.gauges, d.media,
                ] {
                    assert!(
                        r[0] >= panel[0] && r[2] <= panel[2] && r[3] <= panel[3] + 1e-3,
                        "{w} {scale} card in the panel"
                    );
                    assert!(r[1] >= v.tab[3] - 1e-3, "below the tabs");
                }
            }
            let mid = |r: [f64; 4]| ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
            let (x, y) = mid(l.dashboard.next);
            assert_eq!(
                p.press(x, y, w, h, 12.),
                Some(Hit::Dashboard(Press::NextMonth))
            );
            assert_eq!(p.month, 1);
            let (x, y) = mid(l.tab);
            assert_eq!(p.press(x, y, w, h, 12.), Some(Hit::Tab));
            assert_eq!(p.tab, Tab::Performance);
            // AWL_121: the panel widens and both contents slide, then settle.
            let narrow = p.current_span(w);
            assert_eq!(narrow, span_of(w, Tab::Dashboard));
            assert!(p.advance(DT) && p.reshaping());
            let v = p.view(w, h, 1., Power::None).unwrap();
            let (pd, dd) = (v.perf_dx.unwrap(), v.dash_dx.unwrap());
            assert!(pd > 0. && dd < 0., "new from the right, old to the left");
            // AWL_122 F3: the tab replays its entry animation.
            assert!(
                p.fills.iter().all(|f| f.value < 0.5),
                "fills restart near empty"
            );
            assert!(
                p.reveal.value < 0.5 && p.reveal.active(),
                "graph draws in again"
            );
            // F2: springy (a small overshoot at springiness 1), settles in time.
            let span = |s: (f64, f64)| s.1 - s.0;
            let (narrow_w, wide_w) = (span(narrow), span(span_of(w, Tab::Performance)));
            let mut widest = 0f64;
            let mut elapsed = DT;
            // The swap itself (resize + slide); the replayed fills run on.
            while p.advance(DT) && (p.morph.active() || p.slide.active()) {
                elapsed += DT;
                p.view(w, h, 1., Power::None).unwrap();
                widest = widest.max(span(p.current_span(w)));
            }
            while p.advance(DT) {}
            assert!(elapsed <= SWAP_SECONDS + 2. * DT, "settles in {elapsed}");
            assert!(widest > wide_w, "springs past the new width");
            assert!(
                widest - wide_w <= 0.1 * (wide_w - narrow_w) + 1e-9,
                "small overshoot"
            );
            assert_eq!(p.current_span(w), span_of(w, Tab::Performance));
            let v = p.view(w, h, 1., Power::None).unwrap();
            assert!(v.dashboard.is_none() && v.media.is_none() && v.perf_dx == Some(0.));
            assert_eq!(v.underline, v.tab);
            assert_eq!(v.active, Tab::Performance);
            // F3 the other way: back on the Dashboard the rings rise again.
            while p.advance(DT) {}
            let l = p.layout_now(w, h);
            let (x, y) = mid(l.dashboard_tab);
            assert_eq!(p.press(x, y, w, h, 12.), Some(Hit::Tab));
            assert!(p.reveal.value == 0. && p.reveal.active());
            assert!(p.fills.iter().all(|f| f.value == 0.));
            let (x, y) = mid(p.layout_now(w, h).tab);
            assert_eq!(p.press(x, y, w, h, 12.), Some(Hit::Tab));
            while p.advance(DT) {}
            // Closed and opened again: the tab is kept, the month resets.
            p.set_open(false);
            p.set_open(true);
            assert_eq!(p.tab, Tab::Performance);
            assert_eq!(p.month, 0);
        }
    }
    /// AWL_135 M4: three tabs in order; each press switches, settles at its
    /// span, and slides in from its side.
    #[test]
    fn m4_three_tabs() {
        use crate::dashboard::Tab;
        for (w, h) in [(1366., 768.), (1920., 1080.)] {
            let mut p = Panel::default();
            p.set_open(true);
            while p.advance(DT) {}
            let l = p.layout_now(w, h);
            let rects = Tab::ALL.map(|t| l.tab_rect(t));
            // AWL_150: four tabs; AWL_157: five.
            for i in 0..5 {
                assert!(rects[i][2] > rects[i][0]);
                if i > 0 {
                    assert!(rects[i - 1][2] <= rects[i][0], "in order, apart");
                }
            }
            let mid = |r: [f64; 4]| ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
            for (next, from_right) in [
                (Tab::Media, true),
                (Tab::Performance, true),
                (Tab::Dashboard, false),
                (Tab::Media, true),
                (Tab::Dashboard, false),
                (Tab::Extensions, true),
                (Tab::Terminal, true),
                (Tab::Performance, false),
            ] {
                let (x, y) = mid(p.layout_now(w, h).tab_rect(next));
                assert_eq!(p.press(x, y, w, h, 12.), Some(Hit::Tab));
                assert_eq!(p.tab, next);
                p.advance(DT);
                let v = p.view(w, h, 1., Power::None).unwrap();
                let dx = match next {
                    Tab::Dashboard => v.dash_dx,
                    Tab::Media => v.media_dx,
                    Tab::Performance => v.perf_dx,
                    Tab::Extensions => v.ext_dx,
                    Tab::Terminal => v.term_dx,
                    Tab::Ext(_) => unreachable!(),
                }
                .unwrap();
                assert_eq!(dx > 0., from_right, "{next:?} comes from its side");
                while p.advance(DT) {}
                assert_eq!(p.current_span(w), span_of(w, next));
                let v = p.view(w, h, 1., Power::None).unwrap();
                assert_eq!(v.active, next);
                assert_eq!(v.media.is_some(), next == Tab::Media);
                assert_eq!(v.dashboard.is_some(), next == Tab::Dashboard);
                assert_eq!(v.extensions.is_some(), next == Tab::Extensions);
                assert_eq!(p.extensions_open(), next == Tab::Extensions);
                assert_eq!(v.terminal.is_some(), next == Tab::Terminal);
                assert_eq!(p.terminal_open(), next == Tab::Terminal);
                assert_eq!(p.media_open(), next == Tab::Media);
            }
            let (from, to) = span_of(w, Tab::Media);
            assert!(to - from <= crate::media_tab::MEDIA_WIDTH_MAX);
            // Nothing playing: no tick.
            assert_eq!(p.media_tick(), None);
        }
    }
    /// AWL_157 T8: five tabs plus every extension tab fit every tab's
    /// panel without overlapping; the Terminal press opens it and Help
    /// prints.
    #[test]
    fn awl157_t8_tabs_fit() {
        use crate::dashboard::Tab;
        for w in [1024., 1366., 1920.] {
            for extra in 0..=crate::core_extension::MAX_TABS {
                let l = layout_tabs(span_of(w, Tab::Performance), 600., extra);
                let mut rects: Vec<[f64; 4]> = Tab::ALL.iter().map(|t| l.tab_rect(*t)).collect();
                rects.extend(l.ext_tabs.iter().copied());
                assert_eq!(rects.len(), 5 + extra);
                for t in Tab::ALL {
                    let (from, to) = span_of(w, t);
                    for (k, r) in rects.iter().enumerate() {
                        assert!(r[0] >= from + PAD - 1e-6 && r[2] <= to - PAD + 1e-6, "w={w} extra={extra} tab {k} in {t:?}'s panel");
                        if k > 0 {
                            assert!(rects[k - 1][2] < r[0], "apart");
                        }
                    }
                }
            }
        }
        let (w, h) = (1366., 768.);
        let mut p = Panel::default();
        p.set_open(true);
        while p.advance(DT) {}
        let r = p.layout_now(w, h).terminal_tab;
        assert_eq!(p.press((r[0] + r[2]) / 2., (r[1] + r[3]) / 2., w, h, 12.), Some(Hit::Tab));
        assert!(p.terminal_open());
        while p.advance(DT) {}
        let hr = crate::terminal::layout(p.layout_now(w, h).extensions).help;
        let (x, y) = ((hr[0] + hr[2]) / 2., (hr[1] + hr[3]) / 2.);
        assert!(p.hover(x, y, w, h));
        assert!(p.terminal.help_hover);
        assert_eq!(p.press(x, y, w, h, 12.), Some(Hit::Terminal(crate::terminal::Hit::Help)));
        assert!(p.terminal.lines.len() > 10);
        assert!(p.terminal_wheel(1.));
        p.show_tab(Tab::Media, w);
        assert!(!p.terminal_open());
    }
    /// AWL_137 P2: the panel opens and closes the source picker; a press
    /// anywhere else closes it, and so does leaving the tab.
    #[test]
    fn p2_picker_state() {
        use crate::dashboard::{Media, Source, Tab};
        let (w, h) = (1920., 1080.);
        let mut p = Panel::default();
        p.set_open(true);
        while p.advance(DT) {}
        let (x, y) = {
            let r = p.layout_now(w, h).tab_rect(Tab::Media);
            ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.)
        };
        p.press(x, y, w, h, 12.);
        while p.advance(DT) {}
        p.data.media = Some(Media {
            title: "t".into(),
            sources: vec![Source::default(), Source::default()],
            ..Default::default()
        });
        let l = p.layout_now(w, h).media;
        let mid = |r: [f64; 4]| ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
        use crate::media_tab::Press as M;
        let (sx, sy) = mid(l.source);
        assert_eq!(p.press(sx, sy, w, h, 12.), Some(Hit::Media(M::SourceMenu)));
        assert!(p.source_menu);
        let rows = crate::media_tab::menu_rows(&l, p.data.media.as_ref().unwrap());
        let (rx, ry) = mid(rows[2]);
        assert!(p.hover(rx, ry, w, h));
        assert_eq!(p.source_hover, Some(2));
        assert_eq!(p.view(w, h, 1., Power::None).unwrap().media.unwrap().0.menu.len(), 3);
        assert_eq!(p.press(rx, ry, w, h, 12.), Some(Hit::Media(M::Source(Some(1)))));
        assert!(!p.source_menu, "choosing closes");
        p.press(sx, sy, w, h, 12.);
        assert_eq!(p.press(5., h - 5., w, h, 12.), Some(Hit::Media(M::CloseMenu)), "off the panel");
        assert!(!p.source_menu);
        p.press(sx, sy, w, h, 12.);
        assert!(p.source_menu);
        let r = p.layout_now(w, h).tab_rect(Tab::Dashboard);
        p.press((r[0] + r[2]) / 2., (r[1] + r[3]) / 2., w, h, 12.);
        assert!(!p.source_menu, "leaving the tab closes it");
    }
    /// AWL_140 I8: the island's art opens the panel on Media.
    #[test]
    fn i8_open_media() {
        use crate::dashboard::Tab;
        let w = 1920.;
        let mut p = Panel::default();
        assert_ne!(p.tab, Tab::Media);
        p.open_media(w);
        assert!(p.open && p.tab == Tab::Media && p.media_open());
        while p.advance(DT) {}
        p.set_open(false);
        while p.advance(DT) {}
        p.tab = Tab::Performance;
        p.set_open(true);
        while p.advance(DT) {}
        p.open_media(w);
        assert!(p.open && p.tab == Tab::Media, "an open panel slides to Media");
    }
    /// AWL_140 V2: the volume slider drags and lets go; minimise opens the
    /// library, whose presses give effects; the picker's provider row opens
    /// it too; the source pill still opens the picker in the library.
    #[test]
    fn v2_volume_and_library() {
        use crate::dashboard::{Media, Tab};
        use crate::media_tab::Press as M;
        use crate::music_library as lib;
        let (w, h) = (1920., 1080.);
        let mut p = Panel::default();
        p.open_media(w);
        while p.advance(DT) {}
        let l = p.layout_now(w, h).media;
        let vy = (l.volume[1] + l.volume[3]) / 2.;
        assert_eq!(p.press(l.volume[0], vy, w, h, 12.), Some(Hit::Media(M::Volume(0.))));
        assert!(p.volume_drag && p.volume == Some(0));
        assert_eq!(p.volume_to(l.volume[2] + 50., w, h), Some(100));
        assert_eq!(p.volume_to(l.volume[2] + 60., w, h), None, "no change");
        assert!(p.volume_end() && !p.volume_drag);
        assert_eq!(p.volume_to(l.volume[0], w, h), None, "not dragging");
        let v = p.view(w, h, 1., Power::None).unwrap().media.unwrap().0;
        assert_eq!(v.volume, Some(1.));
        // Minimise: the library.
        let mid = |r: [f64; 4]| ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
        let (x, y) = mid(l.minimise);
        p.hover(x, y, w, h);
        assert_eq!(p.media_tab_hover, Some(crate::media_tab::HOVER_MINIMISE));
        assert_eq!(p.press(x, y, w, h, 12.), Some(Hit::Media(M::Library)));
        assert!(p.library.open && p.typing(), "signed out: the Client ID field types");
        assert!(p.view(w, h, 1., Power::None).unwrap().media.unwrap().0.library.is_some());
        let ll = lib::layout(&l);
        let (x, y) = mid(ll.chips[1]);
        assert_eq!(p.press(x, y, w, h, 12.), Some(Hit::Library(lib::Hit::Provider(lib::Provider::YouTubeMusic))));
        p.library.query = "lofi".into();
        assert_eq!(p.library.key(0x0d, false, false), lib::Effect::OpenYouTube("lofi".into()));
        let (x, y) = mid(ll.controls[1]);
        p.hover(x, y, w, h);
        assert_eq!(p.library.hover, Some(lib::Hit::PlayPause));
        p.press(x, y, w, h, 12.);
        assert_eq!(p.take_effects(), vec![lib::Effect::Control(0)]);
        assert!(p.take_effects().is_empty());
        // The volume rect is the library's in library mode.
        assert!(!matches!(p.press(l.volume[0], vy, w, h, 12.), Some(Hit::Media(M::Volume(_)))));
        // The source pill still opens the picker; its provider row opens
        // the library with Spotify.
        p.data.media = Some(Media {
            title: "t".into(),
            ..Default::default()
        });
        let (x, y) = mid(l.source);
        assert_eq!(p.press(x, y, w, h, 12.), Some(Hit::Media(M::SourceMenu)));
        let m = p.data.media.clone().unwrap();
        let (x, y) = mid(crate::media_tab::provider_row(&l, &m)[0]);
        p.hover(x, y, w, h);
        assert_eq!(p.provider_hover, Some(0));
        assert_eq!(p.press(x, y, w, h, 12.), Some(Hit::Media(M::Provider(lib::Provider::Spotify))));
        assert!(p.library.open && p.library.provider == lib::Provider::Spotify && !p.source_menu);
        let (x, y) = mid(ll.restore);
        assert_eq!(p.press(x, y, w, h, 12.), Some(Hit::Library(lib::Hit::Restore)));
        assert!(!p.library.open && !p.typing());
        p.set_open(false);
        assert_eq!(p.tab, Tab::Media);
    }
    /// AWL_139 T2: pressing the timeline starts a drag that follows the
    /// pointer (also past the bar's ends) and shows the dragged time; the
    /// seek happens on release.
    #[test]
    fn t2_scrub() {
        use crate::dashboard::{Media, Tab};
        let (w, h) = (1920., 1080.);
        let mut p = Panel::default();
        p.set_open(true);
        while p.advance(DT) {}
        let r = p.layout_now(w, h).tab_rect(Tab::Media);
        p.press((r[0] + r[2]) / 2., (r[1] + r[3]) / 2., w, h, 12.);
        while p.advance(DT) {}
        p.data.media = Some(Media {
            title: "t".into(),
            duration_ms: 200_000,
            can_seek: true,
            ..Default::default()
        });
        let bar = p.layout_now(w, h).media.bar;
        let y = (bar[1] + bar[3]) / 2.;
        use crate::media_tab::Press as M;
        assert_eq!(p.press(bar[0], y, w, h, 12.), Some(Hit::Media(M::Seek(0.))));
        assert!(p.scrubbing());
        assert!(p.scrub_to((bar[0] + bar[2]) / 2., w, h));
        let v = p.view(w, h, 1., Power::None).unwrap().media.unwrap().0;
        assert!((v.progress - 0.5).abs() < 1e-6);
        assert_eq!(v.elapsed, "1:40");
        assert!(p.scrub_to(bar[2] + 300., w, h));
        assert!(!p.scrub_to(bar[2] + 400., w, h), "already at the end");
        assert_eq!(p.scrub_end(), Some(1.));
        assert!(!p.scrubbing() && p.scrub_end().is_none());
        assert!(!p.scrub_to(bar[0], w, h), "no drag, no change");
    }
}
