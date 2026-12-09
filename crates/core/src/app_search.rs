//! Installed-app ranking and shared bottom-section geometry.
use crate::{Edge, Rect, Section, ui_motion::Ease};
pub const ID: &str = "__awl_app_search";
pub const WIDTH: f32 = 520.;
pub const ROW_PITCH: f32 = 52.;
pub const ROW_HEIGHT: f32 = 48.;
pub const NAME_LIMIT: usize = 36;
pub const ROW_EXIT_SECONDS: f64 = 0.06;
pub const ROW_DROP_SECONDS: f64 = 0.15;

/// Bounded native routing. Only Win classification flags survive a callback;
/// no text, arbitrary key history, queue or delayed replay is retained.
#[derive(Clone, Copy, Default)]
pub struct BareWin {
    held: u8,
    pending: u16,
    eligible: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapRoute {
    Pass,
    Block,
    Toggle,
    Forward(u16, u16),
}
impl BareWin {
    pub fn event(&mut self, vk: u16, down: bool, modified: bool) -> TapRoute {
        let bit = match vk {
            0x5b => 1,
            0x5c => 2,
            _ => 0,
        };
        if bit != 0 {
            if down {
                if self.held & bit != 0 {
                    return if self.pending == vk {
                        TapRoute::Block
                    } else {
                        TapRoute::Pass
                    };
                }
                let already = self.held != 0;
                self.held |= bit;
                if self.pending != 0 {
                    let first = std::mem::take(&mut self.pending);
                    return TapRoute::Forward(first, vk);
                }
                if !already && !modified {
                    self.pending = vk;
                    self.eligible = true;
                    return TapRoute::Block;
                }
            } else {
                self.held &= !bit;
                if self.pending == vk {
                    self.pending = 0;
                    return if self.eligible && !modified {
                        TapRoute::Toggle
                    } else {
                        TapRoute::Block
                    };
                }
            }
        } else if self.pending != 0 {
            if down {
                return TapRoute::Forward(std::mem::take(&mut self.pending), vk);
            }
            self.eligible = false;
        }
        TapRoute::Pass
    }
}

pub const EDGE_DWELL_MS: u64 = 300;
#[derive(Default)]
pub struct EdgeDwell {
    contact: Option<(usize, u64, u64)>,
    fired: bool,
}
impl EdgeDwell {
    /// Returns remaining one-shot delay and a single opening, never a polling rate.
    pub fn observe(
        &mut self,
        candidate: Option<usize>,
        epoch: u64,
        now_ms: u64,
    ) -> (Option<u32>, Option<usize>) {
        let Some(index) = candidate else {
            self.contact = None;
            self.fired = false;
            return (None, None);
        };
        if self
            .contact
            .is_none_or(|(old, generation, _)| old != index || generation != epoch)
        {
            self.contact = Some((index, epoch, now_ms));
            self.fired = false;
        }
        if self.fired {
            return (None, None);
        }
        let elapsed = now_ms.saturating_sub(self.contact.unwrap().2);
        if elapsed >= EDGE_DWELL_MS {
            self.fired = true;
            (None, Some(index))
        } else {
            (Some((EDGE_DWELL_MS - elapsed) as u32), None)
        }
    }
}

#[cfg(test)]
mod input_safety_tests {
    use super::*;
    #[test]
    fn bare_taps_chords_modifiers_and_native_releases() {
        use TapRoute::*;
        for win in [0x5b, 0x5c] {
            let mut r = BareWin::default();
            assert_eq!(r.event(win, true, false), Block);
            assert_eq!(r.event(win, true, false), Block);
            assert_eq!(r.event(win, false, false), Toggle);
            assert_eq!(r.event(0x41, true, false), Pass);
            assert_eq!(r.event(0x41, false, false), Pass);
            for first in [0x45, 0x52, 0x10, 0x4c, 0x44, 0x09] {
                let mut r = BareWin::default();
                assert_eq!(r.event(win, true, false), Block);
                assert_eq!(r.event(first, true, false), Forward(win, first));
                assert_eq!(r.event(0x53, true, true), Pass);
                assert_eq!(r.event(first, false, true), Pass);
                assert_eq!(r.event(win, false, true), Pass);
                assert_eq!(r.event(0x53, false, false), Pass);
                assert_eq!(r.event(0x51, true, true), Pass); // quit chord
                assert_eq!(r.event(0x41, true, false), Pass);
            }
            let mut r = BareWin::default();
            assert_eq!(r.event(win, true, true), Pass);
            assert_eq!(r.event(0x45, true, true), Pass);
            assert_eq!(r.event(win, false, true), Pass);
        }
        let mut r = BareWin::default();
        assert_eq!(r.event(0x5b, true, false), Block);
        assert_eq!(r.event(0x5c, true, false), Forward(0x5b, 0x5c));
        assert_eq!(r.event(0x5b, false, false), Pass);
        assert_eq!(r.event(0x5c, false, false), Pass);
    }
    #[test]
    fn edge_requires_full_dwell_and_resets_on_leave_blocker_and_epoch() {
        let mut dwell = EdgeDwell::default();
        assert_eq!(dwell.observe(Some(0), 1, 1000), (Some(300), None));
        assert_eq!(dwell.observe(Some(0), 1, 1299), (Some(1), None));
        assert_eq!(dwell.observe(Some(0), 1, 1300), (None, Some(0)));
        assert_eq!(dwell.observe(Some(0), 1, 1500), (None, None));
        assert_eq!(dwell.observe(None, 2, 1501), (None, None));
        assert_eq!(dwell.observe(Some(0), 3, 1502), (Some(300), None));
        // A coalesced leave/reentry must restart even at the same final point.
        assert_eq!(dwell.observe(Some(0), 5, 1800), (Some(300), None));
        assert_eq!(dwell.observe(None, 5, 2099), (None, None)); // blocker
        assert_eq!(dwell.observe(Some(1), 5, 2100), (Some(300), None));
        assert_eq!(dwell.observe(Some(1), 5, 2400), (None, Some(1)));
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenOrigin {
    Keyboard,
    Edge,
}
pub fn edge_candidate(entries: u32, monitors: usize, already_open: bool) -> Option<usize> {
    if already_open {
        None
    } else {
        (0..monitors).find(|i| entries & 1u32.checked_shl(*i as u32).unwrap_or(0) != 0)
    }
}
impl OpenOrigin {
    pub fn closes_on_leave(self, bounds: [f32; 4], point: [f32; 2]) -> bool {
        self == Self::Edge && !contains(bounds, point[0], point[1])
    }
}
/// Full fitted section footprint, shared by leave and outside-click retention.
pub fn panel_bounds(bounds: Rect, dpi: u32) -> [f32; 4] {
    let scale = dpi as f32 / 96.;
    let [width, height] = dimensions(bounds.width as f32 / scale, bounds.height as f32 / scale);
    let left = bounds.x as f32 + (bounds.width as f32 - width * scale) / 2.;
    [
        left,
        bounds.bottom() as f32 - height * scale,
        left + width * scale,
        bounds.bottom() as f32,
    ]
}
#[derive(Clone, Debug, PartialEq)]
pub struct RowPaint {
    pub index: usize,
    pub rect: [f32; 4],
    pub opacity: f32,
    pub favorite: f32,
    pub hidden: f32,
    pub pulse: f32,
}
// Finite damped landing: overshoot, rebound, exact settle; no idle spring tail.
fn landing(t: f32) -> f32 {
    let response = |t: f32| 1. - (-6. * t).exp() * ((10. * t).cos() + 0.6 * (10. * t).sin());
    response(t) / response(1.)
}
#[derive(Clone, Copy)]
struct RowEase {
    value: f32,
    from: f32,
    target: f32,
    elapsed: f64,
}
impl RowEase {
    fn new(value: f32) -> Self {
        Self {
            value,
            from: value,
            target: value,
            elapsed: ROW_DROP_SECONDS,
        }
    }
    fn target(&mut self, value: f32) {
        if self.target != value {
            self.from = self.value;
            self.target = value;
            self.elapsed = 0.;
        }
    }
    fn advance(&mut self, dt: f64) -> bool {
        if self.elapsed >= ROW_DROP_SECONDS {
            return false;
        }
        if dt <= 0. {
            return true;
        }
        self.elapsed = (self.elapsed + dt.max(0.)).min(ROW_DROP_SECONDS);
        let eased = landing((self.elapsed / ROW_DROP_SECONDS) as f32);
        self.value = if self.elapsed >= ROW_DROP_SECONDS {
            self.target
        } else {
            self.from + (self.target - self.from) * eased
        };
        self.elapsed < ROW_DROP_SECONDS
    }
}
struct MovingRow {
    rect: [RowEase; 4],
    opacity: Ease,
    favorite: Ease,
    hidden: Ease,
    pulse: Option<f64>,
    departure: f64,
}
#[derive(Default)]
pub struct RowMotion {
    rows: std::collections::BTreeMap<usize, MovingRow>,
    top: Option<RowEase>,
}
impl RowMotion {
    /// While the section itself springs open or closed, the list top follows
    /// it exactly; its own landing overshoot would add to the spring's.
    pub fn snap_top(&mut self, view: &View) {
        self.top = Some(RowEase::new(view.bounds[1]));
        // Rows ride with the section too; their landing would stretch the
        // section top above the spring (bounds cover the first row).
        for (index, rect) in &view.rows {
            if let Some(row) = self.rows.get_mut(index) {
                row.rect = rect.map(RowEase::new);
            }
        }
    }
    pub fn click(&mut self, index: usize, hidden: Option<bool>) {
        if let Some(row) = self.rows.get_mut(&index) {
            row.pulse = Some(0.);
            if let Some(hidden) = hidden {
                row.hidden.target(if hidden { 1. } else { 0. });
            }
        }
    }
    pub fn update(&mut self, view: &mut View, dt: f64) -> bool {
        let mut active = false;
        // Side-exit precedes downward collapse. Upward page replacement can
        // move concurrently so wheel scrolling does not acquire a pause.
        let dropping = self
            .top
            .as_ref()
            .is_some_and(|top| view.bounds[1] > top.value)
            || view.rows.iter().any(|(index, rect)| {
                self.rows
                    .get(index)
                    .is_some_and(|row| rect[1] > row.rect[1].value)
            });
        let wait = self
            .rows
            .iter()
            .filter(|(index, row)| {
                row.opacity.value > 0. && !view.rows.iter().any(|(i, _)| i == *index)
            })
            .map(|(_, row)| (ROW_EXIT_SECONDS - row.departure).max(0.))
            .fold(0., f64::max);
        let wait = if dropping { wait } else { 0. };
        let move_dt = (dt.max(0.) - wait).max(0.);
        let top = self.top.get_or_insert_with(|| RowEase::new(view.bounds[1]));
        top.target(view.bounds[1]);
        active |= top.advance(move_dt);
        view.bounds[1] = top.value;
        for (index, rect) in &view.rows {
            let favorite = view.favorites.contains(index);
            let row = self.rows.entry(*index).or_insert_with(|| MovingRow {
                rect: rect.map(RowEase::new),
                opacity: Ease::new(0., ROW_EXIT_SECONDS),
                favorite: Ease::new(if favorite { 1. } else { 0. }, 0.16),
                hidden: Ease::new(if view.hidden_view { 1. } else { 0. }, 0.16),
                pulse: None,
                departure: 0.,
            });
            // On rapid query reversal, resume from the last painted side offset.
            if row.departure > 0. {
                let t = (row.departure / ROW_EXIT_SECONDS).min(1.) as f32;
                let offset = (1. - (1. - t).powi(3))
                    * (row.rect[2].value - row.rect[0].value + 24. * view.scale);
                for edge in [0, 2] {
                    row.rect[edge] = RowEase::new(row.rect[edge].value + offset);
                }
                row.departure = 0.;
            }
            for (edge, target) in row.rect.iter_mut().zip(rect) {
                edge.target(*target);
            }
            row.opacity.target(1.);
            row.favorite.target(if favorite { 1. } else { 0. });
            row.hidden.target(if view.hidden_view { 1. } else { 0. });
        }
        let mut paint = Vec::new();
        for (index, row) in &mut self.rows {
            let present = view.rows.iter().any(|(i, _)| i == index);
            if !present {
                row.opacity.target(0.);
                row.departure = (row.departure + dt.max(0.)).min(ROW_EXIT_SECONDS);
            }
            if present {
                for edge in &mut row.rect {
                    active |= edge.advance(move_dt);
                }
            }
            active |= row.opacity.advance(dt);
            active |= row.favorite.advance(dt);
            active |= row.hidden.advance(dt);
            let pulse = if let Some(time) = &mut row.pulse {
                *time = (*time + dt.max(0.)).min(0.18);
                if *time >= 0.18 {
                    row.pulse = None;
                    0.
                } else {
                    active = true;
                    (*time as f32 / 0.18 * std::f32::consts::PI).sin()
                }
            } else {
                0.
            };
            let mut rect = row.rect.map(|e| e.value);
            if !present {
                let t = (row.departure / ROW_EXIT_SECONDS) as f32;
                let offset = (1. - (1. - t).powi(3)) * (rect[2] - rect[0] + 24. * view.scale);
                rect[0] += offset;
                rect[2] += offset;
            }
            if row.opacity.value > 0. {
                paint.push(RowPaint {
                    index: *index,
                    rect,
                    opacity: row.opacity.value,
                    favorite: row.favorite.value,
                    hidden: row.hidden.value,
                    pulse,
                });
            }
            if let Some((_, r)) = view.rows.iter_mut().find(|(i, _)| i == index) {
                *r = rect;
            }
        }
        self.rows.retain(|index, row| {
            row.opacity.value > 0. || view.rows.iter().any(|(i, _)| i == index)
        });
        // A strong resize rebound must keep every live row inside the section.
        if let Some(first_top) = view.rows.iter().map(|(_, r)| r[1]).min_by(f32::total_cmp) {
            view.bounds[1] = view.bounds[1].min(first_top - 12. * view.scale);
        }
        // Departing decorations paint first; they never become hit/launch targets.
        paint.sort_by_key(
            |r| match view.rows.iter().position(|(i, _)| *i == r.index) {
                Some(position) => (1, usize::MAX - position),
                None => (0, 0),
            },
        );
        view.paint_rows = Some(paint);
        active
    }
}
pub fn display_name(name: &str) -> String {
    if name.chars().count() <= NAME_LIMIT {
        name.to_owned()
    } else {
        format!("{}...", name.chars().take(NAME_LIMIT).collect::<String>())
    }
}
/// Command mode (APP_SEARCH_COMMANDS.md): a query starting with this
/// character lists commands instead of apps.
/// Who took the foreground when search lost the keyboard
/// (WALLPAPER_PICKER.md, bug 2026-12-02).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foreground {
    /// The desktop (Progman/WorkerW) or no window at all.
    Desktop,
    /// A Wallpaper Engine window.
    Engine,
    Other,
}
/// Classify the new foreground window from its class name and executable
/// path; None when there is no foreground window.
pub fn classify_foreground(window: Option<(&str, &str)>) -> Foreground {
    let Some((class, exe)) = window else {
        return Foreground::Desktop;
    };
    if class == "Progman" || class == "WorkerW" {
        return Foreground::Desktop;
    }
    let name = exe.rsplit(['\\', '/']).next().unwrap_or_default();
    if name.eq_ignore_ascii_case("wallpaper32.exe") || name.eq_ignore_ascii_case("wallpaper64.exe")
    {
        Foreground::Engine
    } else {
        Foreground::Other
    }
}

pub const COMMAND_PREFIX: char = '>';
/// The empty search box's hint (owner, 2026-12-02; SEARCH_CONFIG.md).
pub const PLACEHOLDER: &str = "Search apps, or type > for commands";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Calculator,
    Compressor,
    Converter,
    Wallpaper,
    /// A quick web look-up (AWL_147.md).
    QuickBrowse,
    Config,
    /// Browse, enable, disable and delete extensions (AWL_149.md).
    Extensions,
    /// Updates Awl Flow from GitHub Releases (AWL_100.md).
    Update,
    /// Close Awl through the normal teardown (QUIT_COMMAND.md).
    Quit,
}
pub const COMMANDS: [Command; 9] = [
    Command::Calculator,
    Command::Compressor,
    Command::Converter,
    Command::Wallpaper,
    Command::QuickBrowse,
    Command::Config,
    Command::Extensions,
    Command::Update,
    Command::Quit,
];
impl Command {
    pub fn name(self) -> &'static str {
        match self {
            Self::Calculator => "Calculator",
            Self::Compressor => "Compressor",
            Self::Converter => "Converter",
            Self::Wallpaper => "Wallpaper",
            Self::QuickBrowse => "Quick Browse",
            Self::Config => "Config",
            Self::Extensions => "Extensions",
            Self::Update => "Update Awl",
            Self::Quit => "Quit Awl",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Calculator => "Type a sum and get the answer",
            Self::Compressor => "Shrink images and files to a smaller size",
            Self::Converter => "Convert units, currencies and file formats",
            Self::Wallpaper => "Change your desktop background",
            Self::QuickBrowse => "A mini browser for quick look-ups",
            Self::Config => "Awl settings",
            Self::Extensions => "Restyle and extend Awl: themes, fonts, icons",
            Self::Update => "Get the latest Awl release",
            Self::Quit => "Close Awl and give Windows back its taskbar",
        }
    }
}
impl Command {
    /// Not built yet: the row shows "Coming soon" and running it says so
    /// (AWL_070.md H6).
    pub fn coming_soon(self) -> bool {
        // Compressor and Converter are built (AWL_130.md); Quick Browse
        // too (AWL_147.md).
        false
    }
}
/// The command filter when `query` is in command mode, else None.
pub fn command_filter(query: &str) -> Option<&str> {
    query.strip_prefix(COMMAND_PREFIX)
}
/// Command indices into `COMMANDS` matching `filter`, ranked like apps.
pub fn rank_commands(filter: &str) -> Vec<usize> {
    // Nothing typed: the declared order, so Config stays last (SEARCH_CONFIG.md).
    if filter.trim().is_empty() {
        return (0..COMMANDS.len()).collect();
    }
    let names: Vec<String> = COMMANDS.iter().map(|c| c.name().to_owned()).collect();
    rank(&names, filter)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Launch(usize),
    /// Run `COMMANDS[i]` (command mode only).
    Command(usize),
    Favorite(usize),
    Hide(usize),
    HiddenView,
}
pub fn buttons(row: [f32; 4], scale: f32) -> [[f32; 4]; 2] {
    let y = (row[1] + row[3]) / 2.;
    [
        [
            row[2] - 72. * scale,
            y - 18. * scale,
            row[2] - 38. * scale,
            y + 18. * scale,
        ],
        [
            row[2] - 38. * scale,
            y - 18. * scale,
            row[2] - 4. * scale,
            y + 18. * scale,
        ],
    ]
}
pub fn rank_flags(
    names: &[String],
    query: &str,
    favorites: &[bool],
    hidden: &[bool],
    show_hidden: bool,
) -> Vec<usize> {
    let mut rows = rank(names, query);
    rows.retain(|i| hidden.get(*i).copied().unwrap_or(false) == show_hidden);
    rows.sort_by_key(|i| !favorites.get(*i).copied().unwrap_or(false));
    rows
}
#[derive(Default)]
pub struct Highlight {
    edges: Option<[Ease; 4]>,
    target: Option<[f32; 4]>,
}
impl Highlight {
    pub fn update(
        &mut self,
        target: Option<[f32; 4]>,
        scale: f32,
        dt: f64,
    ) -> (Option<[f32; 4]>, bool) {
        use crate::ui_motion::{
            HOVER_LEAD_SECONDS, HOVER_STRETCH_CAP_DIP, HOVER_STRETCH_GAIN, HOVER_TRAIL_SECONDS,
        };
        let Some(rect) = target else {
            *self = Self::default();
            return (None, false);
        };
        if self.edges.is_none() {
            self.edges = Some(rect.map(|v| Ease::new(v, 0.18)));
        }
        if self.target != Some(rect) {
            let old = self.edges.as_ref().unwrap();
            let down = rect[1] + rect[3] > old[1].value + old[3].value;
            let next = std::array::from_fn(|i| {
                let duration = if (i == 1 && !down) || (i == 3 && down) {
                    HOVER_LEAD_SECONDS
                } else {
                    HOVER_TRAIL_SECONDS
                };
                let mut e = Ease::new(old[i].value, duration);
                e.target(rect[i]);
                e
            });
            self.edges = Some(next);
            self.target = Some(rect);
        }
        let edges = self.edges.as_mut().unwrap();
        let mut active = false;
        for e in edges.iter_mut() {
            active |= e.advance(dt);
        }
        let mut r = edges.map(|e| e.value);
        let extension = (r[3] - r[1] - ROW_HEIGHT * scale).max(0.);
        let extra =
            ((extension * HOVER_STRETCH_GAIN).min(HOVER_STRETCH_CAP_DIP * scale) - extension) / 2.;
        r[1] -= extra;
        r[3] += extra;
        (Some(r), active)
    }
}
#[derive(Debug, PartialEq)]
pub enum KeyRoute {
    Pass,
    Block,
    Toggle,
    Replay { keys: Vec<(u16, bool)>, start: bool },
}
pub struct WinKeys {
    held: Option<u16>,
    chord: bool,
    tap: bool,
    replay: bool,
    keys: [bool; 256],
}
impl Default for WinKeys {
    fn default() -> Self {
        Self {
            held: None,
            chord: false,
            tap: false,
            replay: false,
            keys: [false; 256],
        }
    }
}
impl WinKeys {
    pub fn event(&mut self, vk: u16, down: bool, modified: bool) -> KeyRoute {
        if vk == 0x5b || vk == 0x5c {
            if down {
                if self.held.is_none() {
                    self.held = Some(vk);
                    self.chord = false;
                    self.tap = !modified;
                }
                return KeyRoute::Block;
            }
            if self.held != Some(vk) {
                return KeyRoute::Block;
            }
            self.held = None;
            return if self.chord {
                KeyRoute::Replay {
                    keys: vec![(vk, false)],
                    start: false,
                }
            } else if self.tap {
                KeyRoute::Toggle
            } else {
                KeyRoute::Block
            };
        }
        if self.held.is_some() && !self.chord && down {
            self.chord = true;
            self.replay = true;
            if (vk as usize) < 256 {
                self.keys[vk as usize] = true;
            }
            return KeyRoute::Replay {
                keys: vec![(self.held.unwrap(), true), (vk, true)],
                start: true,
            };
        }
        if self.replay {
            if (vk as usize) < 256 {
                self.keys[vk as usize] = down;
            }
            return KeyRoute::Replay {
                keys: vec![(vk, down)],
                start: false,
            };
        }
        if self.held.is_some() {
            self.tap = false;
        }
        KeyRoute::Pass
    }
    pub fn acknowledge(&mut self) {
        if self.held.is_none() && !self.keys.iter().any(|v| *v) {
            self.replay = false;
        }
    }
}
pub fn dimensions(w: f32, h: f32) -> [f32; 2] {
    [(w - 32.).clamp(80., WIDTH), (h - 48.).clamp(80., 440.)]
}
/// Seconds for the section to widen to the screen edges (wallpaper picker).
pub const WIDE_SECONDS: f64 = 0.22;
/// The wallpaper picker keeps this far from each screen side so its ends do
/// not merge into the side borders (AWL_133.md; border 26 + blend 40 + room).
pub const PICKER_SIDE_MARGIN: f64 = 80.;
/// The section's span along the bottom edge. `wide` 0 is the centred search
/// width; 1 is the picker's width, `PICKER_SIDE_MARGIN` from both screen
/// sides (AWL_133.md; it touched both edges before), never narrower than search.
pub fn span(w: f64, h: f64, wide: f32) -> (f64, f64) {
    let [width, _] = dimensions(w as f32, h as f32);
    let from = (w - width as f64) / 2.;
    let to = (w + width as f64) / 2.;
    let t = wide.clamp(0., 1.) as f64;
    if t <= 0. {
        return (from, to);
    }
    let wide_from = from.min(PICKER_SIDE_MARGIN);
    let wide_to = to.max(w - PICKER_SIDE_MARGIN);
    (from + (wide_from - from) * t, to + (wide_to - to) * t)
}
/// The picker panel is one third of the screen height (owner, 2026-12-02),
/// at least this many DIP and never taller than search. 220 since AWL_133.md
/// (was 180): the search field under the cards needs the room.
pub const PICKER_MIN: f32 = 220.;
pub fn picker_height(w: f32, h: f32) -> f32 {
    (h / 3.).max(PICKER_MIN).min(dimensions(w, h)[1])
}
/// The picker's final panel rectangle in pixels; card layout uses it so the
/// opening animation only reveals the row.
pub fn picker_panel(w: f32, h: f32, scale: f32, wide: f32) -> [f32; 4] {
    let (from, to) = span(w as f64, h as f64, wide);
    [
        from as f32 * scale,
        (h - picker_height(w, h)) * scale,
        to as f32 * scale,
        h * scale,
    ]
}
/// Active field depth for the search section from its view ratio. Capped in
/// f64 at exactly the field's limit (nominal x (1 + OVERSHOOT_ROOM)): an f32
/// ratio clamped at 1.1 rounds above it and the field rejects the frame.
pub fn section_depth(nominal: f64, ratio: f32) -> f64 {
    (nominal * f64::from(ratio.max(0.))).min(nominal * (1. + crate::OVERSHOOT_ROOM))
}
pub fn section(w: f64, h: f64) -> Section {
    let [_, height] = dimensions(w as f32, h as f32);
    let (from, to) = span(w, h, 0.);
    Section {
        id: ID.into(),
        edge: Edge::Bottom,
        from,
        to,
        depth: height as f64,
        corner_radius: 22.,
        label: String::new(),
    }
}
pub fn trigger(bounds: Rect, dpi: u32) -> Rect {
    let panel = panel_bounds(bounds, dpi);
    let left = panel[0].ceil() as i32;
    let right = panel[2].ceil() as i32;
    Rect {
        x: left,
        y: bounds.bottom() - 1,
        width: right - left,
        height: 1,
    }
}
pub fn rank(names: &[String], query: &str) -> Vec<usize> {
    let terms: Vec<_> = query.split_whitespace().map(str::to_lowercase).collect();
    let mut rows: Vec<_> = names
        .iter()
        .enumerate()
        .filter_map(|(i, name)| {
            let lower = name.to_lowercase();
            if !terms.iter().all(|q| lower.contains(q)) {
                return None;
            }
            let score = if terms.is_empty() {
                3
            } else if lower == query.trim().to_lowercase() {
                0
            } else if lower.starts_with(&terms[0]) {
                1
            } else {
                2
            };
            Some((score, lower, i))
        })
        .collect();
    rows.sort();
    rows.into_iter().map(|(_, _, i)| i).collect()
}
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    /// AWL_148: the box's caret and selection (the app fills it).
    pub mark: Option<crate::text_edit::Mark>,
    pub paint_rows: Option<Vec<RowPaint>>,
    pub hidden_mix: Option<f32>,
    pub highlight: Option<[f32; 4]>,
    pub favorites: Vec<usize>,
    pub hidden_view: bool,
    pub focused: bool,
    pub bounds: [f32; 4],
    pub input: [f32; 4],
    pub rows: Vec<(usize, [f32; 4])>,
    pub selected: Option<usize>,
    pub query: String,
    pub total: usize,
    pub scale: f32,
    pub loading: bool,
    pub error: Option<String>,
    pub catalog_revision: u64,
    /// Command mode: rows index `COMMANDS`, no favorite/hide buttons.
    pub commands: bool,
    /// Section widening toward the screen edges (wallpaper picker), 0..1.
    pub wide: f32,
    /// The wallpaper picker replaces rows and input while set.
    pub picker: Option<crate::wallpaper_picker::PickerView>,
    /// The Config view (SEARCH_CONFIG.md) replaces rows while set.
    pub settings: Option<SettingsView>,
    /// The Calculator (AWL_070.md) replaces rows while set; the input holds
    /// the sum.
    pub calculator: Option<CalculatorView>,
    /// Compressor or Converter (AWL_130.md) replaces rows while set.
    pub tool: Option<crate::tools::ToolView>,
    /// Quick Browse (AWL_147.md): set by the app over the content area.
    pub browse: Option<crate::browse::BrowseView>,
    /// Extensions (AWL_149.md): set by the app over the content area.
    pub extensions: Option<crate::extensions::ExtView>,
}
/// The Calculator: the display above the keypad (pixels). The texts are
/// filled in by the app.
#[derive(Clone, Debug, PartialEq)]
pub struct CalculatorView {
    pub display: [f32; 4],
    pub keys: Vec<(crate::calculator::Key, [f32; 4])>,
    /// "12 × 3 =" after an "=".
    pub previous: String,
    /// The live answer, or an error message.
    pub answer: String,
    pub error: bool,
    pub hovered: Option<crate::calculator::Key>,
    pub pressed: Option<crate::calculator::Key>,
}
impl CalculatorView {
    pub fn key_at(&self, x: f32, y: f32) -> Option<crate::calculator::Key> {
        self.keys
            .iter()
            .find(|(_, r)| contains(*r, x, y))
            .map(|(k, _)| *k)
    }
}
/// How many Config rows fit a panel `height` DIP tall (at least one).
pub fn settings_capacity(height: f32) -> usize {
    (((height - 100. - SETTINGS_TITLE) / SETTINGS_PITCH + 0.01).floor() as usize)
        .clamp(1, SETTINGS_ROWS)
}
/// Calculator layout (DIP): the display band and the keypad's row pitch and
/// key gap.
pub const CALC_DISPLAY: f32 = 64.;
pub const CALC_PITCH: f32 = 46.;
pub const CALC_GAP: f32 = 6.;
/// The Config view: a title, the recording switch row, the Print Screen
/// switch row (AWL_CAPTURE_SCREENSHOTS.md) and the appearance slider rows
/// (pixels; CONFIG_SLIDERS.md).
#[derive(Clone, Debug, PartialEq)]
pub struct SettingsView {
    pub title: [f32; 4],
    pub row: [f32; 4],
    pub switch: [f32; 4],
    /// Hide Awl from recordings.
    pub on: bool,
    /// "Print Screen opens Awl Capture": its row and switch.
    pub capture_row: [f32; 4],
    pub capture_switch: [f32; 4],
    pub capture_on: bool,
    /// "Start Awl when you sign in" (AWL_070.md H7): its row and switch.
    pub autostart_row: [f32; 4],
    pub autostart_switch: [f32; 4],
    pub autostart_on: bool,
    /// "Show recent apps" (AWL_110.md): its row and switch.
    pub recent_row: [f32; 4],
    pub recent_switch: [f32; 4],
    pub recent_on: bool,
    /// AWL_138: "Island always on" and "Island over fullscreen apps".
    pub island_row: [f32; 4],
    pub island_switch: [f32; 4],
    pub island_on: bool,
    pub island_top_row: [f32; 4],
    pub island_top_switch: [f32; 4],
    pub island_top_on: bool,
    pub sliders: Vec<SliderRow>,
    /// "Weather location" (AWL_120 D5): its row, the saved place (or the
    /// text being typed while `weather_editing`).
    pub weather_row: [f32; 4],
    pub weather_text: String,
    pub weather_editing: bool,
    /// AWL_148: the Weather location's caret and selection while editing.
    pub weather_mark: Option<crate::text_edit::Mark>,
    /// Highlighted row: 0 = the recording switch, 1 = the Print Screen
    /// switch, 2 = auto start, 3 = recent apps, 4.. = `sliders[n - 4]`.
    pub focus: usize,
    /// Scrolling (AWL_110.md): rows `first..first + shown` are on screen;
    /// the others have NaN rectangles (never hit, never drawn).
    pub first: usize,
    pub shown: usize,
}
impl SettingsView {
    pub fn visible(&self, row: usize) -> bool {
        (self.first..self.first + self.shown).contains(&row)
    }
    /// Whether rows are hidden above or below (the scroll indicator).
    pub fn scrolls(&self) -> bool {
        self.shown < SETTINGS_ROWS
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SliderRow {
    pub slider: crate::appearance::Slider,
    pub row: [f32; 4],
    pub track: [f32; 4],
    pub value: [f32; 4],
    /// Filled in by the app: position on the track and the value text.
    pub fraction: f32,
    pub text: String,
}
/// Rows in the Config view: four switches and the four sliders.
pub const SETTINGS_ROWS: usize = WEATHER_ROW + 1;
/// The weather location row comes after the sliders (AWL_120 D5).
pub const WEATHER_ROW: usize = FIRST_SLIDER_ROW + crate::appearance::SLIDERS.len();
/// The focus index of the auto-start switch, the recent-apps switch and
/// the first slider row.
pub const AUTOSTART_ROW: usize = 2;
pub const RECENT_ROW: usize = 3;
/// AWL_138: the island's two switches.
pub const ISLAND_ROW: usize = 4;
pub const ISLAND_TOP_ROW: usize = 5;
pub const FIRST_SLIDER_ROW: usize = 6;
/// Config row pitch and height, and the title band (AWL_CAPTURE_SCREENSHOTS.md:
/// seven rows fit the panel's 440 DIP limit).
pub const SETTINGS_PITCH: f32 = 44.;
pub const SETTINGS_ROW_HEIGHT: f32 = 40.;
pub const SETTINGS_TITLE: f32 = 30.;
impl View {
    pub fn hidden_button(&self) -> [f32; 4] {
        let y = (self.input[1] + self.input[3]) / 2.;
        [
            self.input[2] - 38. * self.scale,
            y - 18. * self.scale,
            self.input[2] - 2. * self.scale,
            y + 18. * self.scale,
        ]
    }
    pub fn action(&self, x: f32, y: f32) -> Option<Action> {
        if self.settings.is_some()
            || self.calculator.is_some()
            || self.tool.is_some()
            || self.browse.is_some()
            || self.extensions.is_some()
        {
            return None;
        }
        if !self.commands && contains(self.hidden_button(), x, y) {
            return Some(Action::HiddenView);
        }
        self.rows.iter().find_map(|(i, r)| {
            if !contains(*r, x, y) {
                return None;
            }
            if self.commands {
                return Some(Action::Command(*i));
            }
            let b = buttons(*r, self.scale);
            Some(if contains(b[0], x, y) {
                Action::Favorite(*i)
            } else if contains(b[1], x, y) {
                Action::Hide(*i)
            } else {
                Action::Launch(*i)
            })
        })
    }
    pub fn hit(&self, x: f32, y: f32) -> Option<usize> {
        self.rows
            .iter()
            .find(|(_, r)| contains(*r, x, y))
            .map(|(i, _)| *i)
    }
}
pub fn contains(r: [f32; 4], x: f32, y: f32) -> bool {
    x >= r[0] && x < r[2] && y >= r[1] && y < r[3]
}
pub struct State {
    pub open: bool,
    pub growth: Ease,
    pub query: String,
    pub selected: usize,
    first: std::cell::Cell<usize>,
    /// The first Config row shown (AWL_110.md).
    settings_first: std::cell::Cell<usize>,
    wheel_remainder: i32,
    pub hovered: Option<usize>,
    pub error: Option<String>,
    /// Wallpaper picker mode: the section widens and lists wallpapers.
    pub picker: bool,
    pub wide: Ease,
    /// Config mode (SEARCH_CONFIG.md): one settings row replaces the list.
    pub settings: bool,
    /// Calculator mode (AWL_070.md) and its sum.
    pub calculator: bool,
    pub calc: crate::calculator::Calc,
    /// Compressor or Converter mode (AWL_130.md).
    pub tool: Option<crate::tools::Tool>,
    /// Quick Browse mode (AWL_147.md): the query is the web search.
    pub browse: bool,
    /// Extensions mode (AWL_149.md): the query filters the list.
    pub extensions: bool,
}
impl Default for State {
    fn default() -> Self {
        Self {
            open: false,
            growth: Ease::spring(0., 0.18),
            query: String::new(),
            selected: 0,
            first: std::cell::Cell::new(0),
            settings_first: std::cell::Cell::new(0),
            wheel_remainder: 0,
            hovered: None,
            error: None,
            picker: false,
            wide: Ease::spring(0., WIDE_SECONDS),
            settings: false,
            calculator: false,
            calc: Default::default(),
            tool: None,
            browse: false,
            extensions: false,
        }
    }
}
impl State {
    pub fn reset_scroll(&mut self) {
        self.first.set(0);
        self.settings_first.set(0);
        self.wheel_remainder = 0;
    }
    pub fn scroll(&mut self, delta: i16, count: usize, capacity: usize) {
        self.wheel_remainder += delta as i32;
        let steps = self.wheel_remainder / 120;
        self.wheel_remainder %= 120;
        if steps == 0 {
            return;
        }
        let first = (self.first.get() as i64 - steps as i64 * 3)
            .clamp(0, count.saturating_sub(capacity) as i64) as usize;
        self.first.set(first);
        self.selected = self.selected.clamp(
            first,
            (first + capacity).min(count).saturating_sub(1).max(first),
        );
    }
    pub fn show(&mut self) {
        self.reset_scroll();
        self.open = true;
        self.query.clear();
        self.selected = 0;
        self.error = None;
        self.picker = false;
        self.settings = false;
        self.calculator = false;
        self.tool = None;
        self.browse = false;
        self.extensions = false;
        self.wide = Ease::spring(0., WIDE_SECONDS);
        self.growth.target(1.);
    }
    /// Enter or leave the Config view.
    /// Config scrolling (AWL_110.md): one row per wheel notch; `view`
    /// clamps it to the rows that fit.
    pub fn settings_scroll(&mut self, delta: i16) {
        self.wheel_remainder += delta as i32;
        let steps = self.wheel_remainder / 120;
        self.wheel_remainder %= 120;
        let first =
            (self.settings_first.get() as i64 - steps as i64).clamp(0, SETTINGS_ROWS as i64 - 1);
        self.settings_first.set(first as usize);
    }
    /// Scroll so Config row `row` is shown, given how many rows fit.
    pub fn settings_reveal(&mut self, row: usize, shown: usize) {
        let shown = shown.max(1);
        let first = self.settings_first.get();
        if row < first {
            self.settings_first.set(row);
        } else if row >= first + shown {
            self.settings_first.set(row + 1 - shown);
        }
    }
    pub fn set_settings(&mut self, on: bool) {
        self.settings = on;
        self.error = None;
        self.hovered = None;
        self.reset_scroll();
    }
    /// Enter or leave the Calculator; it opens with an empty sum.
    pub fn set_calculator(&mut self, on: bool) {
        self.calculator = on;
        self.calc = Default::default();
        self.error = None;
        self.hovered = None;
        self.reset_scroll();
    }
    /// Enter or leave a tool (AWL_130.md); the Converter opens on Units.
    pub fn set_tool(&mut self, kind: Option<crate::tools::ToolKind>) {
        self.tool = kind.map(crate::tools::Tool::new);
        self.error = None;
        self.hovered = None;
        self.reset_scroll();
    }
    /// Enter or leave Quick Browse (AWL_147.md): the section widens like
    /// the picker and the box starts empty.
    pub fn set_browse(&mut self, on: bool) {
        self.browse = on;
        self.query.clear();
        self.selected = 0;
        self.error = None;
        self.hovered = None;
        self.reset_scroll();
        self.wide.target(if on { 1. } else { 0. });
    }
    /// Enter or leave Extensions (AWL_149.md): the box starts empty and
    /// filters the list.
    pub fn set_extensions(&mut self, on: bool) {
        self.extensions = on;
        self.query.clear();
        self.selected = 0;
        self.error = None;
        self.hovered = None;
        self.reset_scroll();
    }
    /// Enter or leave the wallpaper picker; the section widens or narrows.
    pub fn set_picker(&mut self, on: bool) {
        self.picker = on;
        self.error = None;
        self.reset_scroll();
        self.wide.target(if on { 1. } else { 0. });
    }
    pub fn close(&mut self) {
        self.open = false;
        self.hovered = None;
        self.growth.target(0.);
    }
    pub fn text(&mut self, s: &str) {
        self.reset_scroll();
        for c in s.chars().filter(|c| !c.is_control()) {
            if self.query.chars().count() < 128 {
                self.query.push(c);
            }
        }
        self.selected = 0;
        self.error = None;
    }
    pub fn backspace(&mut self) {
        self.reset_scroll();
        self.query.pop();
        self.selected = 0;
        self.error = None;
    }
    pub fn navigate(&mut self, delta: i32, count: usize) {
        if count > 0 {
            self.selected = (self.selected as i64 + delta as i64).rem_euclid(count as i64) as usize;
        }
    }
    pub fn view(
        &self,
        w: f32,
        h: f32,
        scale: f32,
        matches: &[usize],
        loading: bool,
    ) -> Option<View> {
        if self.growth.value <= 0. {
            return None;
        }
        let [width, max_height] = dimensions(w, h);
        let capacity = ((max_height - 112.) / ROW_PITCH).floor().max(1.) as usize;
        let height = if self.picker {
            picker_height(w, h)
        } else if self.settings {
            (100. + SETTINGS_TITLE + SETTINGS_ROWS as f32 * SETTINGS_PITCH).min(max_height)
        } else if self.calculator {
            (100. + CALC_DISPLAY + 5. * CALC_PITCH).min(max_height)
        } else if let Some(tool) = self.tool {
            crate::tools::tool_height(tool, max_height)
        } else if self.browse || self.extensions {
            max_height
        } else if self.query.trim().is_empty() || loading {
            max_height
        } else {
            (100. + matches.len().min(capacity).max(1) as f32 * ROW_PITCH).min(max_height)
        };
        let (left, width) = if self.wide.value > 0. {
            let (from, to) = span(w as f64, h as f64, self.wide.value);
            (from as f32, (to - from) as f32)
        } else {
            ((w - width) / 2., width)
        };
        let top = h - height * self.growth.value;
        let rect = |r: [f32; 4]| r.map(|v| v * scale);
        let input = [
            left + 14.,
            top + height - 56.,
            left + width - 14.,
            top + height - 14.,
        ];
        let selected = self.selected.min(matches.len().saturating_sub(1));
        let mut first = self.first.get().min(matches.len().saturating_sub(capacity));
        if selected < first {
            first = selected;
        }
        if selected >= first + capacity {
            first = selected + 1 - capacity;
        }
        self.first.set(first);
        let visible = matches.len().saturating_sub(first).min(capacity);
        let rows_top = if self.query.trim().is_empty() {
            top + 20.
        } else {
            input[1] - 12. - visible as f32 * ROW_PITCH
        };
        let rows = matches
            .iter()
            .enumerate()
            .skip(first)
            .take(capacity)
            .map(|(row, i)| {
                (
                    *i,
                    rect([
                        left + 12.,
                        rows_top + (row - first) as f32 * ROW_PITCH,
                        left + width - 12.,
                        rows_top + (row - first) as f32 * ROW_PITCH + ROW_HEIGHT,
                    ]),
                )
            })
            .collect();
        Some(View {
            mark: None,
            paint_rows: None,
            hidden_mix: None,
            highlight: None,
            favorites: Vec::new(),
            hidden_view: false,
            focused: self.open,
            bounds: rect([left, top, left + width, top + height]),
            input: rect(input),
            rows,
            selected: matches.get(selected).copied(),
            query: self.query.clone(),
            total: matches.len(),
            scale,
            loading,
            error: self.error.clone(),
            catalog_revision: 0,
            commands: command_filter(&self.query).is_some()
                && !self.settings
                && !self.calculator
                && self.tool.is_none()
                && !self.browse
                && !self.extensions,
            wide: self.wide.value,
            picker: None,
            settings: self.settings.then(|| {
                // AWL_110.md: as many rows as fit (at least one), from
                // `first`; the last shown row sits just above the input.
                let shown = settings_capacity(height);
                let first = self.settings_first.get().min(SETTINGS_ROWS - shown);
                self.settings_first.set(first);
                let last = first + shown - 1;
                let bottom = |k: usize| input[1] - 12. - (last - k) as f32 * SETTINGS_PITCH;
                let row_at = |k: usize| {
                    if (first..=last).contains(&k) {
                        [
                            left + 12.,
                            bottom(k) - SETTINGS_ROW_HEIGHT,
                            left + width - 12.,
                            bottom(k),
                        ]
                    } else {
                        [f32::NAN; 4]
                    }
                };
                let switch_in = |r: [f32; 4]| {
                    let middle = (r[1] + r[3]) / 2.;
                    [
                        left + width - 28. - 44.,
                        middle - 12.,
                        left + width - 28.,
                        middle + 12.,
                    ]
                };
                let top_row = row_at(first);
                let row0 = row_at(0);
                let second = row_at(1);
                let third = row_at(AUTOSTART_ROW);
                let fourth = row_at(RECENT_ROW);
                let island = row_at(ISLAND_ROW);
                let island_top = row_at(ISLAND_TOP_ROW);
                let sliders = crate::appearance::SLIDERS
                    .iter()
                    .enumerate()
                    .map(|(n, &slider)| {
                        let r = row_at(n + FIRST_SLIDER_ROW);
                        let r = if r[0].is_nan() { [f32::NAN; 4] } else { r };
                        let mid = (r[1] + r[3]) / 2.;
                        let track_right = r[2] - 76.;
                        SliderRow {
                            slider,
                            row: rect(r),
                            track: rect([left + width * 0.5, mid - 3., track_right, mid + 3.]),
                            value: rect([track_right + 10., mid - 11., r[2] - 12., mid + 11.]),
                            fraction: 0.,
                            text: String::new(),
                        }
                    })
                    .collect();
                SettingsView {
                    // The title band just above the first row.
                    title: rect([
                        left + 24.,
                        top_row[1] - SETTINGS_TITLE - 2.,
                        left + width - 24.,
                        top_row[1] - 2.,
                    ]),
                    row: rect(row0),
                    switch: rect(switch_in(row0)),
                    on: false,
                    capture_row: rect(second),
                    capture_switch: rect(switch_in(second)),
                    capture_on: false,
                    autostart_row: rect(third),
                    autostart_switch: rect(switch_in(third)),
                    autostart_on: false,
                    recent_row: rect(fourth),
                    recent_switch: rect(switch_in(fourth)),
                    recent_on: false,
                    island_row: rect(island),
                    island_switch: rect(switch_in(island)),
                    island_on: false,
                    island_top_row: rect(island_top),
                    island_top_switch: rect(switch_in(island_top)),
                    island_top_on: false,
                    sliders,
                    weather_row: rect(row_at(WEATHER_ROW)),
                    weather_text: String::new(),
                    weather_editing: false,
                    weather_mark: None,
                    focus: 0,
                    first,
                    shown,
                }
            }),
            calculator: self.calculator.then(|| {
                // The keypad fills the space above the input; the display
                // sits on top. Rows shrink on a short section.
                let pad_bottom = input[1] - 12.;
                let room = (pad_bottom - (top + 14. + CALC_DISPLAY)).max(5. * 20.);
                let pitch = (room / 5.).min(CALC_PITCH);
                let pad_top = pad_bottom - 5. * pitch;
                let (x0, x1) = (left + 14., left + width - 14.);
                let col = (x1 - x0 + CALC_GAP) / 5.;
                let keys = crate::calculator::KEYS
                    .iter()
                    .map(|&(key, c, r, span)| {
                        let kx = x0 + f32::from(c) * col;
                        let ky = pad_top + f32::from(r) * pitch;
                        (
                            key,
                            rect([
                                kx,
                                ky,
                                kx + f32::from(span) * col - CALC_GAP,
                                ky + pitch - CALC_GAP,
                            ]),
                        )
                    })
                    .collect();
                CalculatorView {
                    display: rect([x0, (pad_top - CALC_DISPLAY).max(top + 8.), x1, pad_top - 6.]),
                    keys,
                    previous: String::new(),
                    answer: String::new(),
                    error: false,
                    hovered: None,
                    pressed: None,
                }
            }),
            tool: self.tool.map(|tool| {
                crate::tools::ToolView::layout(
                    tool,
                    left,
                    left + width,
                    top + 10.,
                    input[1] - 12.,
                    scale,
                )
            }),
            browse: None,
            extensions: None,
        })
    }
}
#[cfg(test)]
mod tool_layout_tests {
    use super::*;
    use crate::tools::{TABS, Tool, ToolHit, ToolKind};
    /// AWL_130 T2: every tool target inside the section and above the
    /// input, no overlaps, centres hit themselves; rows and app actions off.
    #[test]
    fn t2_tool_layout_in_section() {
        for (w, h) in [(1366., 768.), (1920., 1080.)] {
            for scale in [1f32, 1.25, 1.5, 2.] {
                for kind in [ToolKind::Compressor, ToolKind::Converter] {
                    for tab in TABS {
                        let mut state = State::default();
                        state.show();
                        state.growth.advance(1.);
                        state.set_tool(Some(kind));
                        state.tool.as_mut().unwrap().tab = tab;
                        let (dw, dh) = (w / scale, h / scale);
                        let view = state.view(dw, dh, scale, &[], false).unwrap();
                        assert!(!view.commands && view.rows.is_empty());
                        let tool = view.tool.as_ref().unwrap();
                        assert_eq!(tool.tool, Tool { kind, tab });
                        let b = view.bounds;
                        let mut all = tool.targets();
                        all.push((ToolHit::Button, tool.display));
                        for (hit, r) in &all {
                            assert!(
                                r[0] >= b[0]
                                    && r[2] <= b[2]
                                    && r[1] >= b[1] - 0.01
                                    && r[3] <= view.input[1] + 0.01,
                                "{kind:?} {tab:?} {scale} {w}: {hit:?} {r:?} outside {b:?}"
                            );
                            assert!(r[3] <= view.input[1]);
                        }
                        for (hit, r) in tool.targets() {
                            let c = [(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.];
                            assert_eq!(view.action(c[0], c[1]), None, "no app action");
                            match hit {
                                ToolHit::Track(n, _) => assert!(
                                    matches!(tool.hit(c[0], c[1]), Some(ToolHit::Track(m, _)) if m == n)
                                ),
                                _ => assert_eq!(tool.hit(c[0], c[1]), Some(hit)),
                            }
                        }
                    }
                }
            }
        }
    }
}
#[cfg(test)]
mod foreground_tests {
    use super::*;
    #[test]
    fn foreground_classifies_desktop_engine_and_other() {
        assert_eq!(classify_foreground(None), Foreground::Desktop);
        for class in ["Progman", "WorkerW"] {
            assert_eq!(
                classify_foreground(Some((class, r"C:\Windows\explorer.exe"))),
                Foreground::Desktop
            );
        }
        for exe in [
            r"C:\Program Files (x86)\Steam\steamapps\common\wallpaper_engine\wallpaper32.exe",
            r"D:\Games\wallpaper_engine\WALLPAPER64.EXE",
            "wallpaper32.exe",
        ] {
            assert_eq!(
                classify_foreground(Some(("SomeClass", exe))),
                Foreground::Engine
            );
        }
        for (class, exe) in [
            ("Notepad", r"C:\Windows\notepad.exe"),
            ("CabinetWClass", r"C:\Windows\explorer.exe"),
            ("X", r"C:\tools\not-wallpaper32.exe"),
            ("X", r"C:\wallpaper32.exe\other.exe"),
            ("progman", r"C:\Windows\explorer.exe"),
        ] {
            assert_eq!(
                classify_foreground(Some((class, exe))),
                Foreground::Other,
                "{class} {exe}"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blank_and_loading_open_full_height_and_only_queries_resize() {
        for scale in [1., 1.25, 1.5, 2.] {
            let mut state = State::default();
            state.show();
            state.growth.advance(1.);
            let max_height = dimensions(800., 600.)[1] * scale;
            let empty = state.view(800., 600., scale, &[], true).unwrap();
            assert_eq!(empty.bounds[3] - empty.bounds[1], max_height);
            let list = state.view(800., 600., scale, &[2, 0, 1], false).unwrap();
            assert_eq!(list.bounds[3] - list.bounds[1], max_height);
            assert_eq!(list.rows[0].0, 2);
            assert_eq!(list.rows[0].1[1], list.bounds[1] + 20. * scale);
            state.text("generated");
            let filtered = state.view(800., 600., scale, &[0], false).unwrap();
            assert!(filtered.bounds[3] - filtered.bounds[1] < max_height);
            let loading = state.view(800., 600., scale, &[], true).unwrap();
            assert_eq!(loading.bounds[3] - loading.bounds[1], max_height);
            state.show();
            state.growth.advance(1.);
            let reopened = state.view(800., 600., scale, &[2, 0, 1], false).unwrap();
            assert_eq!(reopened.bounds, list.bounds);
            assert!(reopened.query.is_empty());
        }
    }
    #[test]
    fn reference_landing_overshoots_rebounds_and_preserves_zero_time() {
        assert_eq!(landing(0.), 0.);
        assert_eq!(landing(1.), 1.);
        assert!(landing(0.32) > 1.1);
        assert!(landing(0.63) < 1.);
        let mut motion = RowEase::new(40.);
        motion.target(140.);
        assert!(motion.advance(0.02));
        let before = motion.value;
        assert!(motion.advance(0.));
        assert_eq!(motion.value, before);
        assert!(motion.advance(-0.1));
        assert_eq!(motion.value, before);
        assert!(!motion.advance(ROW_DROP_SECONDS));
        assert_eq!(motion.value, 140.);
    }
    #[test]
    fn sideways_departure_precedes_drop_and_content_resize() {
        for scale in [1., 1.25, 1.5, 2.] {
            let mut state = State::default();
            state.show();
            state.growth.advance(1.);
            state.text("generated");
            let mut motion = RowMotion::default();
            let mut initial = state.view(800., 600., scale, &[0, 1, 2], false).unwrap();
            motion.update(&mut initial, 0.3);
            let old = initial.rows[0].1;
            let mut exiting = state.view(800., 600., scale, &[0, 2], false).unwrap();
            let target_top = exiting.bounds[1];
            let target_row = exiting.rows[0].1;
            assert!(motion.update(&mut exiting, 0.04));
            assert_eq!(
                exiting.rows[0].1, old,
                "hold survivors until side exit completes"
            );
            assert_eq!(exiting.bounds[1], initial.bounds[1]);
            let ghost = exiting
                .paint_rows
                .as_ref()
                .unwrap()
                .iter()
                .find(|r| r.index == 1)
                .unwrap();
            assert!(ghost.rect[0] > initial.rows[1].1[0] + 100. * scale);
            assert!(exiting.rows.iter().all(|(i, _)| *i != 1));
            let mut peak = 0f32;
            for _ in 0..24 {
                let mut next = state.view(800., 600., scale, &[0, 2], false).unwrap();
                motion.update(&mut next, 0.01);
                peak = peak.max(next.rows[0].1[1] - target_row[1]);
            }
            assert!(peak > 0., "small downward landing overshoot");
            let mut settled = state.view(800., 600., scale, &[0, 2], false).unwrap();
            assert!(!motion.update(&mut settled, 0.01));
            assert_eq!(settled.rows[0].1, target_row);
            assert_eq!(settled.bounds[1], target_top);
            assert!(settled.bounds[1] > initial.bounds[1]);
        }
    }
    #[test]
    fn wheel_bounds_partial_deltas_keyboard_and_fitted_height() {
        let mut state = State::default();
        state.show();
        state.growth.advance(1.);
        let matches: Vec<_> = (0..40).collect();
        let full = state.view(800., 600., 1., &matches, false).unwrap();
        let capacity = full.rows.len();
        state.scroll(-60, matches.len(), capacity);
        assert_eq!(
            state.view(800., 600., 1., &matches, false).unwrap().rows[0].0,
            0
        );
        state.scroll(-60, matches.len(), capacity);
        assert_eq!(
            state.view(800., 600., 1., &matches, false).unwrap().rows[0].0,
            3
        );
        state.scroll(i16::MIN, matches.len(), capacity);
        let last = state.view(800., 600., 1., &matches, false).unwrap();
        assert_eq!(last.rows.last().unwrap().0, 39);
        state.navigate(1, matches.len());
        let next = state.view(800., 600., 1., &matches, false).unwrap();
        assert!(next.rows.iter().any(|(i, _)| Some(*i) == next.selected));
        state.text("generated");
        let one = state.view(800., 600., 1., &[9], false).unwrap();
        assert!(one.bounds[3] - one.bounds[1] < full.bounds[3] - full.bounds[1]);
        assert_eq!(one.bounds[3], full.bounds[3]);
        assert_eq!(one.input, full.input);
        assert!(one.rows[0].1[1] >= one.bounds[1] + 10.);
        state.scroll(-120, 0, 1);
        let empty = state.view(800., 600., 1., &[], false).unwrap();
        assert!(empty.rows.is_empty());
        assert!(empty.bounds[3] - empty.bounds[1] <= one.bounds[3] - one.bounds[1]);
    }
    #[test]
    fn side_exit_query_reversal_is_continuous_at_zero_dt() {
        let mut state = State::default();
        state.show();
        state.growth.advance(1.);
        let mut motion = RowMotion::default();
        let mut initial = state.view(800., 600., 1., &[0, 1, 2], false).unwrap();
        motion.update(&mut initial, 0.3);
        let mut removed = state.view(800., 600., 1., &[0, 2], false).unwrap();
        motion.update(&mut removed, 0.03);
        let ghost = removed
            .paint_rows
            .as_ref()
            .unwrap()
            .iter()
            .find(|r| r.index == 1)
            .unwrap()
            .rect;
        let mut restored = state.view(800., 600., 1., &[0, 1, 2], false).unwrap();
        motion.update(&mut restored, 0.);
        assert_eq!(restored.rows[1].1, ghost);
        assert_eq!(restored.bounds[1], removed.bounds[1]);
        assert!(!motion.update(
            &mut state.view(800., 600., 1., &[0, 1, 2], false).unwrap(),
            0.3
        ));
    }
    #[test]
    fn opening_source_controls_pointer_leave_at_all_dpis_and_offsets() {
        for dpi in [96, 120, 144, 192] {
            let scale = dpi as f32 / 96.;
            for (x, y, w, h) in [
                (-1920, -100, 960, 540),
                (300, 200, 640, 300),
                (0, 0, 1920, 1080),
            ] {
                let bounds = Rect {
                    x,
                    y,
                    width: (w as f32 * scale) as i32,
                    height: (h as f32 * scale) as i32,
                };
                let rect = panel_bounds(bounds, dpi);
                let bottom = [
                    bounds.x as f32 + bounds.width as f32 / 2.,
                    bounds.bottom() as f32 - 1.,
                ];
                assert!(!OpenOrigin::Edge.closes_on_leave(rect, bottom));
                for point in [
                    [rect[0] - 1., rect[1] + 5.],
                    [rect[2], rect[1] + 5.],
                    [(rect[0] + rect[2]) / 2., rect[1] - 1.],
                    bottom,
                ] {
                    assert!(!OpenOrigin::Keyboard.closes_on_leave(rect, point));
                }
                assert!(OpenOrigin::Edge.closes_on_leave(rect, [rect[2], rect[1] + 5.]));
                let [width, height] = dimensions(w as f32, h as f32);
                assert!((rect[2] - rect[0] - width * scale).abs() < 0.01);
                assert!((rect[3] - rect[1] - height * scale).abs() < 0.01);
            }
        }
        assert_eq!(edge_candidate(2, 2, false), Some(1));
        assert_eq!(edge_candidate(3, 2, false), Some(0));
        assert_eq!(
            edge_candidate(3, 2, true),
            None,
            "bottom contact cannot replace a sticky session"
        );
        assert_eq!(edge_candidate(4, 2, false), None);
        for dpi in [96, 120, 144, 192] {
            let b = Rect {
                x: -1365,
                y: 37,
                width: 1365,
                height: 767,
            };
            let trigger = trigger(b, dpi);
            let panel = panel_bounds(b, dpi);
            for x in [trigger.x, trigger.right() - 1] {
                assert!(
                    !OpenOrigin::Edge.closes_on_leave(panel, [x as f32, trigger.y as f32]),
                    "activation pixel must remain inside the panel"
                );
            }
        }
    }
    #[test]
    fn icon_transitions_are_continuous_and_hidden_ghosts_are_not_targets() {
        let mut state = State::default();
        state.show();
        state.growth.advance(1.);
        let mut motion = RowMotion::default();
        let mut view = state.view(800., 600., 1., &[0, 1], false).unwrap();
        view.favorites = vec![0];
        assert!(!motion.update(&mut view, 0.2));
        motion.click(0, None);
        let mut view = state.view(800., 600., 1., &[0, 1], false).unwrap();
        motion.update(&mut view, 0.04);
        let row = view
            .paint_rows
            .as_ref()
            .unwrap()
            .iter()
            .find(|r| r.index == 0)
            .unwrap();
        assert!(row.favorite > 0. && row.favorite < 1. && row.pulse > 0.);
        let before = row.favorite;
        let mut reversed = state.view(800., 600., 1., &[0, 1], false).unwrap();
        reversed.favorites = vec![0];
        motion.update(&mut reversed, 0.);
        assert_eq!(
            reversed
                .paint_rows
                .as_ref()
                .unwrap()
                .iter()
                .find(|r| r.index == 0)
                .unwrap()
                .favorite,
            before
        );
        motion.click(1, Some(true));
        let mut next = state.view(800., 600., 1., &[0], false).unwrap();
        next.favorites = vec![0];
        assert!(motion.update(&mut next, 0.04));
        let ghost = next
            .paint_rows
            .as_ref()
            .unwrap()
            .iter()
            .find(|r| r.index == 1)
            .unwrap();
        assert!(ghost.opacity > 0. && ghost.opacity < 1. && ghost.hidden > 0. && ghost.hidden < 1.);
        assert!(next.rows.iter().all(|(i, _)| *i != 1));
        assert_eq!(
            next.hit(
                (ghost.rect[0] + ghost.rect[2]) / 2.,
                (ghost.rect[1] + ghost.rect[3]) / 2.
            ),
            None
        );
        let mut settled = state.view(800., 600., 1., &[0], false).unwrap();
        settled.favorites = vec![0];
        assert!(!motion.update(&mut settled, 0.18));
        assert!(
            settled
                .paint_rows
                .as_ref()
                .unwrap()
                .iter()
                .all(|r| r.index != 1 && r.opacity == 1. && r.pulse == 0.)
        );
    }
    #[test]
    fn favorites_first_hidden_filter_unicode_and_action_targets() {
        let names = ["Alpha", "Beta", "Beta Tool", "Gamma"].map(String::from);
        let favorite = [false, true, false, true];
        let hidden = [false, false, true, true];
        assert_eq!(
            rank_flags(&names, "", &favorite, &hidden, false),
            vec![1, 0]
        );
        assert_eq!(
            rank_flags(&names, "beta", &favorite, &hidden, false),
            vec![1]
        );
        assert_eq!(rank_flags(&names, "", &favorite, &hidden, true), vec![3, 2]);
        assert_eq!(display_name("Short"), "Short");
        assert_eq!(
            display_name(&"🦉".repeat(37)),
            format!("{}...", "🦉".repeat(36))
        );
        for scale in [1., 1.25, 1.5, 2.] {
            let mut state = State::default();
            state.show();
            state.growth.advance(1.);
            let view = state.view(800., 600., scale, &[0, 1], false).unwrap();
            let r = view.rows[0].1;
            let b = buttons(r, scale);
            let center = |r: [f32; 4]| ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
            let (x, y) = center(b[0]);
            assert_eq!(view.action(x, y), Some(Action::Favorite(0)));
            let (x, y) = center(b[1]);
            assert_eq!(view.action(x, y), Some(Action::Hide(0)));
            assert_eq!(
                view.action(r[0] + 40. * scale, (r[1] + r[3]) / 2.),
                Some(Action::Launch(0))
            );
            let (x, y) = center(view.hidden_button());
            assert_eq!(view.action(x, y), Some(Action::HiddenView));
            assert!((r[3] - r[1] - ROW_HEIGHT * scale).abs() < 0.001);
        }
    }
    #[test]
    fn span_widens_from_search_width_to_screen_edges() {
        for (w, h) in [(640., 300.), (800., 600.), (1920., 1080.), (3840., 2160.)] {
            let old = section(w, h);
            assert_eq!(span(w, h, 0.), (old.from, old.to));
            // AWL_133.md S1 (replaces the old [0, w], owner decision).
            let (wf, wt) = span(w, h, 1.);
            assert_eq!(
                (wf, wt),
                (
                    old.from.min(PICKER_SIDE_MARGIN),
                    old.to.max(w - PICKER_SIDE_MARGIN)
                )
            );
            if w >= 680. {
                assert!(wf >= 66. && w - wt >= 66., "gap to the side borders at {w}");
            }
            let mut last = span(w, h, 0.);
            for step in 1..=20 {
                let next = span(w, h, step as f32 / 20.);
                assert!(next.0 <= last.0 && next.1 >= last.1);
                last = next;
            }
            for wide in [0., 0.5, 1.] {
                let (from, to) = span(w, h, wide);
                let mut s = section(w, h);
                s.from = from;
                s.to = to;
                crate::BorderField::new(w, h, crate::BorderSpec::default())
                    .unwrap()
                    .with_sections(vec![s], 40.)
                    .unwrap();
            }
            let mut state = State::default();
            state.show();
            state.growth.advance(1.);
            let narrow = state.view(w as f32, h as f32, 1., &[], false).unwrap();
            state.set_picker(true);
            while state.wide.advance(1. / 60.) {}
            let wide = state.view(w as f32, h as f32, 1., &[], false).unwrap();
            let (wf, wt) = span(w, h, 1.);
            assert_eq!([wide.bounds[0], wide.bounds[2]], [wf as f32, wt as f32]);
            assert_eq!(
                wide.bounds[3] - wide.bounds[1],
                picker_height(w as f32, h as f32)
            );
            assert!(wide.bounds[3] - wide.bounds[1] <= narrow.bounds[3] - narrow.bounds[1]);
            assert_eq!(wide.wide, 1.);
            state.set_picker(false);
            while state.wide.advance(1. / 60.) {}
            assert_eq!(
                state
                    .view(w as f32, h as f32, 1., &[], false)
                    .unwrap()
                    .bounds,
                narrow.bounds
            );
        }
    }
    #[test]
    fn placeholder_hints_commands_and_config_view_fits_the_section() {
        assert_eq!(PLACEHOLDER, "Search apps, or type > for commands");
        let inside = |r: [f32; 4], b: [f32; 4]| {
            r[0] >= b[0] && r[1] >= b[1] && r[2] <= b[2] && r[3] <= b[3] && r[0] < r[2]
        };
        for scale in [1., 1.25, 1.5, 2.] {
            let mut state = State::default();
            state.show();
            state.growth.advance(1.);
            state.text(">config");
            let list = state.view(800., 600., scale, &[5], false).unwrap();
            assert!(list.settings.is_none() && list.commands);
            state.set_settings(true);
            let view = state.view(800., 600., scale, &[], false).unwrap();
            let settings = view.settings.clone().unwrap();
            assert!(view.rows.is_empty() && !view.commands);
            assert_eq!(
                view.bounds[2] - view.bounds[0],
                list.bounds[2] - list.bounds[0]
            );
            for r in [settings.title, settings.row, settings.switch] {
                assert!(inside(r, view.bounds), "scale={scale} {r:?}");
                assert!(r[3] <= view.input[1], "above the input");
            }
            assert!(inside(settings.switch, settings.row));
            assert!(settings.title[3] <= settings.row[1]);
            let c = |r: [f32; 4]| ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
            let (x, y) = c(settings.row);
            assert_eq!(view.action(x, y), None);
            state.set_settings(false);
            let back = state.view(800., 600., scale, &[5], false).unwrap();
            assert!(back.settings.is_none() && back.commands);
        }
    }
    #[test]
    fn command_mode_lists_filters_and_targets_commands() {
        assert_eq!(command_filter(">con"), Some("con"));
        assert_eq!(command_filter("con"), None);
        assert_eq!(command_filter(" >con"), None);
        assert_eq!(rank_commands(""), vec![0, 1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(rank_commands("quit")[0], 8);
        assert_eq!(rank_commands("update")[0], 7);
        assert_eq!(rank_commands("ext")[0], 6);
        assert_eq!(
            rank_commands("")
                .iter()
                .map(|i| COMMANDS[*i])
                .collect::<Vec<_>>(),
            [
                Command::Calculator,
                Command::Compressor,
                Command::Converter,
                Command::Wallpaper,
                Command::QuickBrowse,
                Command::Config,
                Command::Extensions,
                Command::Update,
                Command::Quit
            ]
        );
        assert_eq!(rank_commands("conf"), vec![5]);
        assert_eq!(rank_commands("con"), vec![5, 2]);
        assert_eq!(rank_commands("CON"), vec![5, 2]);
        assert_eq!(rank_commands("quick")[0], 4);
        assert_eq!(rank_commands("browse")[0], 4);
        assert_eq!(rank_commands(" c"), vec![0, 1, 5, 2, 4]);
        assert!(rank_commands("zzz").is_empty());
        for c in COMMANDS {
            assert!(!c.name().is_empty() && !c.description().is_empty());
        }
        for scale in [1., 1.25, 1.5, 2.] {
            let mut state = State::default();
            state.show();
            state.growth.advance(1.);
            state.text("generated");
            assert!(!state.view(800., 600., scale, &[0], false).unwrap().commands);
            state.show();
            state.growth.advance(1.);
            state.text(">");
            let matches = rank_commands(command_filter(&state.query).unwrap());
            let view = state.view(800., 600., scale, &matches, false).unwrap();
            assert!(view.commands);
            // QUIT_COMMAND.md option A (owner): 6 rows show; Quit Awl, the
            // 7th, is reached by scrolling the wheel down one step.
            assert_eq!(view.rows.len(), 6);
            assert!(view.rows.iter().all(|(i, _)| *i < 6));
            let mut other = State::default();
            other.show();
            other.growth.advance(1.);
            other.text(">");
            other.scroll(-120, matches.len(), view.rows.len());
            let down = other.view(800., 600., scale, &matches, false).unwrap();
            // One wheel step shows Update Awl and Quit Awl (GLASS_HOVER_AND_UPDATE.md G1).
            let last: Vec<usize> = down.rows.iter().rev().take(2).map(|r| r.0).collect();
            assert_eq!(last, [8, 7], "Quit Awl and Update Awl");
            let center = |r: [f32; 4]| ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
            let (x, y) = center(view.hidden_button());
            assert_eq!(view.action(x, y), None, "no hidden-apps target");
            for (i, r) in &view.rows {
                assert!(r[1] >= view.bounds[1] && r[3] < view.input[1]);
                for b in buttons(*r, scale) {
                    let (x, y) = center(b);
                    assert_eq!(view.action(x, y), Some(Action::Command(*i)));
                }
                let (x, y) = center(*r);
                assert_eq!(view.action(x, y), Some(Action::Command(*i)));
                assert_eq!(
                    view.action(r[0] + 20. * scale, y),
                    Some(Action::Command(*i))
                );
            }
        }
    }
    #[test]
    fn stretched_highlight_reverses_continuously_and_settles() {
        let a = [0., 0., 300., 48.];
        let b = [0., 52., 300., 100.];
        let mut motion = Highlight::default();
        assert_eq!(motion.update(Some(a), 1., 0.), (Some(a), false));
        let (r, active) = motion.update(Some(b), 1., 0.04);
        let mid = r.unwrap();
        assert!(active);
        assert!(mid[3] - mid[1] > ROW_HEIGHT * 1.35);
        assert_eq!(motion.update(Some(a), 1., 0.).0, Some(mid));
        assert_eq!(motion.update(Some(a), 1., 0.18), (Some(a), false));
        assert_eq!(motion.update(None, 1., 1.), (None, false));
    }
    #[test]
    fn windows_tap_and_shortcut_routing() {
        use KeyRoute::*;
        let mut r = WinKeys::default();
        assert_eq!(r.event(0x5b, true, false), Block);
        assert_eq!(r.event(0x5b, true, false), Block);
        assert_eq!(r.event(0x5b, false, false), Toggle);
        r.acknowledge();
        assert_eq!(r.event(0x45, true, false), Pass);
        let mut r = WinKeys::default();
        assert_eq!(r.event(0x5b, true, false), Block);
        assert_eq!(
            r.event(0x45, true, false),
            Replay {
                keys: vec![(0x5b, true), (0x45, true)],
                start: true
            }
        );
        assert_eq!(
            r.event(0x45, false, false),
            Replay {
                keys: vec![(0x45, false)],
                start: false
            }
        );
        assert_eq!(
            r.event(0x5b, false, false),
            Replay {
                keys: vec![(0x5b, false)],
                start: false
            }
        );
        r.acknowledge();
        assert_eq!(r.event(0x41, true, false), Pass);
        let mut r = WinKeys::default();
        r.event(0x5c, true, false);
        r.event(0x10, true, false);
        r.event(0x53, true, true);
        r.event(0x53, false, true);
        r.event(0x5c, false, true);
        assert_eq!(
            r.event(0x10, false, false),
            Replay {
                keys: vec![(0x10, false)],
                start: false
            }
        );
        r.acknowledge();
        assert_eq!(r.event(0x41, true, false), Pass);
        let mut r = WinKeys::default();
        assert_eq!(r.event(0x5b, true, true), Block);
        assert_eq!(r.event(0x5b, false, true), Block);
    }
    #[test]
    fn closed_search_has_no_residual_border_shape() {
        let base = crate::BorderField::new(800., 600., crate::BorderSpec::default()).unwrap();
        let closed = base
            .clone()
            .with_sections(vec![section(800., 600.)], 40.)
            .unwrap()
            .with_section_depths(&[0.])
            .unwrap();
        for y in 500..600 {
            for x in 0..800 {
                assert_eq!(
                    base.sample(x as f64, y as f64),
                    closed.sample(x as f64, y as f64)
                );
            }
        }
    }
    #[test]
    fn ranking_unicode_and_navigation() {
        let names = vec![
            "Code".into(),
            "Visual Studio Code".into(),
            "Notepad".into(),
            "Café".into(),
        ];
        assert_eq!(rank(&names, "code"), vec![0, 1]);
        assert_eq!(rank(&names, "studio code"), vec![1]);
        assert_eq!(rank(&names, "CAFÉ"), vec![3]);
        let mut s = State::default();
        s.show();
        s.text("Café");
        s.backspace();
        assert_eq!(s.query, "Caf");
        s.navigate(-1, 3);
        assert_eq!(s.selected, 2);
        s.close();
        s.growth.advance(1.);
        assert!(s.view(800., 600., 1., &[], false).is_none());
    }
    #[test]
    fn fitted_rows_hit_and_screen_edge() {
        for dpi in [96, 120, 144, 192] {
            let mut s = State::default();
            s.show();
            s.growth.advance(1.);
            let scale = dpi as f32 / 96.;
            for h in [300., 480., 900., 1080.] {
                let v = s
                    .view(800., h, scale, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9], false)
                    .unwrap();
                for (i, r) in &v.rows {
                    assert!(r[3] < v.input[1]);
                    assert_eq!(v.hit((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.), Some(*i));
                }
            }
            let b = Rect {
                x: -1920,
                y: -100,
                width: 1920,
                height: 1080,
            };
            let t = trigger(b, dpi);
            assert_eq!(t.y, b.bottom() - 1);
            assert!(t.x < b.x + b.width / 2);
        }
    }
}

#[cfg(test)]
mod open_depth_tests {
    use super::*;
    use crate::{BorderField, BorderSpec};
    /// Owner report 2026-12-02 ("crash … when I open app search, randomly";
    /// log: "FAILED invalid active section depths"). Opening search the way
    /// the app does (spring growth, row-top motion, depth ratio clamp) must
    /// always give the field a depth it accepts, at any frame rate.
    #[test]
    fn opening_search_depth_is_always_accepted_by_the_field() {
        let (w, h) = (1600f32, 900f32);
        let nominal = section(w as f64, h as f64);
        let field = BorderField::new(w as f64, h as f64, BorderSpec::default())
            .unwrap()
            .with_sections(vec![nominal.clone()], 40.)
            .unwrap();
        let max = dimensions(w, h)[1];
        let matches: Vec<usize> = (0..40).collect();
        let mut worst = 0f32;
        // Regular rates, then irregular frames (stalls up to 120 ms, as when a
        // blur or snapshot completes mid-open), from a fixed pseudo-random seed.
        let mut seed = 0x2545_f491_u32;
        let mut cases: Vec<(f64, f64)> = vec![
            (1. / 60., 1. / 60.),
            (0.028, 1. / 60.),
            (1. / 30., 1. / 30.),
            (0.005, 0.011),
            (1. / 144., 1. / 144.),
        ];
        for _ in 0..400 {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let a = 0.004 + f64::from(seed % 1000) / 1000. * 0.116;
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            cases.push((a, 0.004 + f64::from(seed % 1000) / 1000. * 0.116));
        }
        for (first, rest) in cases {
            // Twice: the second open starts from the previous session's row top.
            let mut state = State::default();
            let mut motion = RowMotion::default();
            for _ in 0..2 {
                state.show();
                let mut dt = first;
                for _ in 0..200 {
                    state.growth.advance(dt);
                    if let Some(mut v) = state.view(w, h, 1., &matches, false) {
                        // Exactly the app's `Search::frame` and `depth_ratio` at 96 DPI.
                        if state.growth.active() {
                            motion.snap_top(&v);
                        }
                        motion.update(&mut v, dt);
                        let ratio =
                            ((h - v.bounds[1]) / max).clamp(0., 1. + crate::OVERSHOOT_ROOM as f32);
                        worst = worst.max(ratio);
                        let depth = section_depth(nominal.depth, ratio);
                        assert!(
                            field.clone().with_section_depths(&[depth]).is_ok(),
                            "rejected depth {depth} (ratio {ratio}) first_dt {first}"
                        );
                    }
                    dt = rest;
                }
                state.open = false;
                state.growth.target(0.);
                for _ in 0..60 {
                    state.growth.advance(1. / 60.);
                    if let Some(mut v) = state.view(w, h, 1., &matches, false) {
                        if state.growth.active() {
                            motion.snap_top(&v);
                        }
                        motion.update(&mut v, 1. / 60.);
                    }
                }
            }
        }
        println!("OPEN_DEPTH worst_ratio={worst}");
        assert!(
            f64::from(worst) <= 1. + crate::OVERSHOOT_ROOM,
            "the section spring alone fits the room"
        );
        // The cap itself: a ratio at the f32 clamp gives exactly the limit.
        let limit = nominal.depth * (1. + crate::OVERSHOOT_ROOM);
        assert_eq!(
            section_depth(nominal.depth, 1. + crate::OVERSHOOT_ROOM as f32),
            limit
        );
        assert!(field.clone().with_section_depths(&[limit]).is_ok());
    }
}

#[cfg(test)]
mod config_rows_tests {
    use super::*;
    fn inside(a: [f32; 4], b: [f32; 4]) -> bool {
        a[0] >= b[0] - 0.01 && a[1] >= b[1] - 0.01 && a[2] <= b[2] + 0.01 && a[3] <= b[3] + 0.01
    }
    fn overlap(a: [f32; 4], b: [f32; 4]) -> bool {
        a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
    }
    /// CONFIG_SLIDERS.md gate C5, with the Print Screen row added
    /// (AWL_CAPTURE_SCREENSHOTS.md K3) and, AWL_110 R4, the recent-apps
    /// row: eight rows, scrolling inside the 440 DIP limit.
    #[test]
    fn r4_config_rows_scroll_fit_without_overlap() {
        // 1.2.0 (AWL_120 D4, D5): Border outset slider and Weather location.
        // 1.8.0 (AWL_138): two island switches.
        assert_eq!(SETTINGS_ROWS, 12);
        for (w, h) in [(800f32, 600f32), (1920., 1080.), (800., 400.)] {
            for scale in [1f32, 1.25, 1.5, 2.] {
                let mut state = State::default();
                state.show();
                state.growth.advance(1.);
                state.text(">config");
                state.set_settings(true);
                let [_, max_height] = dimensions(w, h);
                assert!(max_height <= 440.);
                let mut seen = [false; SETTINGS_ROWS];
                for step in 0..=SETTINGS_ROWS {
                    let view = state.view(w, h, scale, &[], false).unwrap();
                    let s = view.settings.clone().unwrap();
                    assert!(view.bounds[3] - view.bounds[1] <= max_height * scale + 0.5);
                    assert!(s.shown >= 1 && s.first + s.shown <= SETTINGS_ROWS);
                    assert_eq!(s.sliders.len(), WEATHER_ROW - FIRST_SLIDER_ROW);
                    let mut rows = vec![
                        s.row,
                        s.capture_row,
                        s.autostart_row,
                        s.recent_row,
                        s.island_row,
                        s.island_top_row,
                    ];
                    rows.extend(s.sliders.iter().map(|r| r.row));
                    rows.push(s.weather_row);
                    assert_eq!(rows.len(), SETTINGS_ROWS);
                    let shown: Vec<_> = (0..SETTINGS_ROWS).filter(|k| s.visible(*k)).collect();
                    assert_eq!(shown.len(), s.shown);
                    for (k, r) in rows.iter().enumerate() {
                        if s.visible(k) {
                            seen[k] = true;
                            assert!(inside(*r, view.bounds), "{w}x{h}@{scale} row {k}");
                            assert!(r[3] <= view.input[1], "above the input");
                            assert!(!overlap(*r, s.title), "title clear of row {k}");
                        } else {
                            // Hidden rows can't be hit anywhere.
                            let c = [
                                (view.bounds[0] + view.bounds[2]) / 2.,
                                (view.bounds[1] + view.bounds[3]) / 2.,
                            ];
                            assert!(!contains(*r, c[0], c[1]) && !contains(*r, r[0], r[1]));
                        }
                    }
                    for (i, a) in shown.iter().enumerate() {
                        for b in &shown[i + 1..] {
                            assert!(!overlap(rows[*a], rows[*b]), "{w}x{h}@{scale} rows overlap");
                        }
                    }
                    assert!(inside(s.title, view.bounds));
                    if s.visible(0) {
                        assert!(inside(s.switch, s.row));
                    }
                    if s.visible(RECENT_ROW) {
                        assert!(inside(s.recent_switch, s.recent_row));
                    }
                    for (n, r) in s.sliders.iter().enumerate() {
                        if s.visible(n + FIRST_SLIDER_ROW) {
                            assert!(inside(r.track, r.row) && inside(r.value, r.row));
                            assert!(r.track[2] <= r.value[0], "value text right of the track");
                        }
                    }
                    if step == 0 {
                        // 800x600 and larger: seven of the eight fit.
                        if h >= 600. {
                            assert_eq!(s.shown, 7, "{w}x{h}@{scale}");
                            assert!(s.scrolls());
                        }
                    }
                    // One notch down per step.
                    state.settings_scroll(-120);
                }
                // Scrolling reaches the last row.
                assert!(seen.iter().all(|s| *s), "{w}x{h}@{scale} {seen:?}");
                // Keyboard focus on any row brings it into view.
                for row in (0..SETTINGS_ROWS).chain((0..SETTINGS_ROWS).rev()) {
                    let shown = state
                        .view(w, h, scale, &[], false)
                        .unwrap()
                        .settings
                        .unwrap()
                        .shown;
                    state.settings_reveal(row, shown);
                    let s = state
                        .view(w, h, scale, &[], false)
                        .unwrap()
                        .settings
                        .unwrap();
                    assert!(s.visible(row), "{w}x{h}@{scale} focus {row}");
                }
                // Scrolling up past the top stops at the first row.
                for _ in 0..20 {
                    state.settings_scroll(120);
                }
                assert_eq!(
                    state
                        .view(w, h, scale, &[], false)
                        .unwrap()
                        .settings
                        .unwrap()
                        .first,
                    0
                );
            }
        }
    }

    /// AWL_070.md H5: the keypad lies inside the section, above the input,
    /// below the display, without overlaps; it fits the 440 DIP limit.
    #[test]
    fn h5_calculator_layout_fits() {
        for (w, h) in [(800f32, 600f32), (1920., 1080.)] {
            for scale in [1f32, 1.25, 1.5, 2.] {
                let mut state = State::default();
                state.show();
                state.growth.advance(1.);
                state.set_calculator(true);
                let view = state.view(w, h, scale, &[], false).unwrap();
                assert!(
                    view.action(view.bounds[0] + 20., view.bounds[1] + 20.)
                        .is_none()
                );
                assert!(!view.commands);
                let c = view.calculator.clone().unwrap();
                let [_, max_height] = dimensions(w, h);
                assert!(view.bounds[3] - view.bounds[1] <= max_height * scale + 0.5);
                assert!(max_height <= 440.);
                assert_eq!(c.keys.len(), crate::calculator::KEYS.len());
                assert!(inside(c.display, view.bounds));
                for (i, (k, r)) in c.keys.iter().enumerate() {
                    assert!(inside(*r, view.bounds), "{w}x{h}@{scale} {k:?}");
                    assert!(r[3] <= view.input[1], "above the input");
                    assert!(r[1] >= c.display[3], "below the display");
                    assert!(r[3] - r[1] >= 20. * scale - 0.01, "tall enough");
                    for (_, other) in &c.keys[i + 1..] {
                        assert!(!overlap(*r, *other), "{w}x{h}@{scale} keys overlap");
                    }
                    let centre = [(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.];
                    assert_eq!(c.key_at(centre[0], centre[1]), Some(*k));
                }
            }
        }
    }
}
