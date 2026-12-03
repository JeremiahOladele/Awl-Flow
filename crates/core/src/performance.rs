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

/// The panel span along the top edge: centred, at most `WIDTH_MAX`.
pub fn span(w: f64) -> (f64, f64) {
    let width = WIDTH_MAX.min((w - 2. * SIDE_MARGIN).max(200.));
    ((w - width) / 2., (w + width) / 2.)
}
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
    pub tab: [f64; 4],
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
    let (from, to) = span;
    let bottom = depth - PAD;
    let top = bottom - CONTENT_H;
    let panel = [from, top - PAD, to, depth];
    let (l, r) = (from + PAD, to - PAD);
    let tab_w = 150f64.min(r - l);
    let cx = (l + r) / 2.;
    let tab = [cx - tab_w / 2., top, cx + tab_w / 2., top + TAB_H];
    let row1 = top + TAB_H + 8.;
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
        fill: [bx, row1 + 64., r, bcard[3]],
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
        cpu,
        gpu,
        battery,
        storage,
        network,
        memory,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    DrivePill,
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
        }
        self.open = open;
        self.growth.target(if open { 1. } else { 0. });
        if !open {
            self.pill_hover = false;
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
        active
    }
    /// Field depth for this frame (nominal × growth).
    pub fn depth(&self, nominal: f64) -> f64 {
        nominal * f64::from(self.growth.value.max(0.))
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
        let l = layout(span(w), self.depth(depth(h)));
        if inside(l.storage.pill) {
            self.next_drive();
            return Some(Hit::DrivePill);
        }
        let section = [l.panel[0], 0., l.panel[2], l.panel[3]];
        inside(section).then_some(Hit::Panel)
    }
    /// Whether DIP `(x, y)` is on the open panel (its events belong to it).
    pub fn press_inside(&self, x: f64, y: f64, w: f64, h: f64) -> bool {
        let l = layout(span(w), self.depth(depth(h)));
        self.open && x >= l.panel[0] && x < l.panel[2] && y >= 0. && y < l.panel[3]
    }
    /// Hover at DIP `(x, y)`; returns whether the pill hover changed.
    pub fn hover(&mut self, x: f64, y: f64, w: f64, h: f64) -> bool {
        let l = layout(span(w), self.depth(depth(h)));
        let p = l.storage.pill;
        let on = self.open && x >= p[0] && x < p[2] && y >= p[1] && y < p[3];
        std::mem::replace(&mut self.pill_hover, on) != on
    }
    /// A press outside the panel (global hook): closes it.
    pub fn outside(&mut self, x: f64, y: f64, w: f64, h: f64) -> bool {
        if !self.open {
            return false;
        }
        let l = layout(span(w), self.depth(depth(h)));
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
        let l = layout(span(w), self.depth(depth(h)));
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
        Some(View {
            scale,
            panel: px(l.panel),
            tab: px(l.tab),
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
                phase: self.fills[BATTERY].value * 18.,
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
}
