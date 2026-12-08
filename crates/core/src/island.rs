//! The island (AWL_138): a pill that floats on the main monitor, drawn as a
//! free section of the border's one field. Hidden unless music plays, a
//! notification arrives, or "always on" is set in Config. Music shows the
//! art in a circle and previous / play-pause / next; a notification swaps
//! the art for the app's logo and the buttons for the app's name. It opens
//! as a dot that grows into the icon, then a pill that stretches out to
//! both sides. It can be dragged anywhere; the place is kept. Pure: state,
//! geometry in DIP, the view in pixels.
use crate::dashboard::{Art, Media};
use crate::ui_motion::Ease;
use std::sync::Arc;

pub const ID: &str = "__awl_island";
/// Pill height, icon circle and button size (DIP).
pub const H: f64 = 44.;
pub const ICON: f64 = 34.;
pub const BUTTON: f64 = 34.;
pub const PAD: f64 = 5.;
/// The default centre's distance from the top (DIP).
pub const TOP: f64 = 46.;
pub const OPEN_SECONDS: f64 = 0.7;
pub const SWAP_SECONDS: f64 = 0.4;
/// How long a notification shows, and how long a paused song lingers.
pub const NOTICE_MS: u64 = 5_000;
pub const LINGER_MS: u64 = 3_000;
/// Movement (DIP) before a press becomes a drag.
pub const SLOP: f64 = 6.;
/// The share of the opening spent growing the dot.
pub const DOT_SHARE: f32 = 0.35;
/// The longest app name shown (DIP of text).
pub const NAME_MAX: f64 = 220.;

/// The island's section, reserved at the front of a monitor's sections
/// (end-relative indices unchanged). `radius` follows the pill's size.
pub fn reserve(sections: &mut Vec<crate::Section>, radius: f64) {
    match sections.iter_mut().find(|s| s.id == ID) {
        Some(s) => s.corner_radius = radius,
        None => sections.insert(
            0,
            crate::Section {
                id: ID.into(),
                edge: crate::Edge::Top,
                from: 0.,
                to: 2.,
                depth: 0.,
                corner_radius: radius,
                label: String::new(),
            },
        ),
    }
}

/// A notification to show.
#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub app: String,
    /// LOGO-square premultiplied BGRA, when Windows gave one.
    pub logo: Option<Arc<[u8]>>,
}
/// What the island holds.
#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    /// Always on with nothing to show: a small dot-pill.
    Idle,
    Media {
        playing: bool,
        can_previous: bool,
        can_next: bool,
        art: Option<Art>,
        /// AWL_140: shown in place of the buttons while the art is hovered.
        title: String,
    },
    Notice(Notice),
}
/// Estimated width (DIP) of `text` at the island's 14 DIP semibold.
pub fn text_width(text: &str) -> f64 {
    (text.chars().count() as f64 * 7.8).min(NAME_MAX)
}
/// The pill's full width (DIP) for `content`.
pub fn width(content: &Content) -> f64 {
    match content {
        Content::Idle => H,
        Content::Media { .. } => PAD + ICON + 10. + 3. * BUTTON + 4. + PAD + 4.,
        Content::Notice(n) => PAD + ICON + 12. + text_width(&n.app).max(40.) + 18.,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Previous,
    PlayPause,
    Next,
}
pub const BUTTONS: [Button; 3] = [Button::Previous, Button::PlayPause, Button::Next];
/// What a pointer event did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Not the island's.
    Pass,
    /// Taken (hover, drag motion, a press on the body).
    Taken,
    Press(Button),
    /// A drag ended: the new centre as fractions of the monitor.
    Moved([f64; 2]),
    /// AWL_140: the art was clicked (pressed and let go without a drag).
    OpenMedia,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pointer {
    Down,
    Move,
    Up,
    Leave,
}
#[derive(Clone, Copy, Debug)]
struct Drag {
    from: [f64; 2],
    grab: [f64; 2],
    moved: bool,
    /// Pressed on the art of a song: a click opens the Media tab.
    on_art: bool,
}

#[derive(Clone, Debug)]
pub struct Island {
    /// Config: always shown, and shown over fullscreen apps.
    pub always_on: bool,
    pub above_fullscreen: bool,
    /// The centre as fractions of the monitor (None = top middle).
    pub place: Option<[f64; 2]>,
    /// Hidden while the top panel is open (it opens where the island sits).
    pub blocked: bool,
    pub content: Content,
    pub open: Ease,
    pub width: Ease,
    pub swap: Ease,
    notice: Option<(Notice, u64)>,
    linger_until: u64,
    was_playing: bool,
    drag: Option<Drag>,
    /// The centre while dragging (DIP).
    dragged: Option<[f64; 2]>,
    pub hover: Option<Button>,
    /// AWL_140: the pointer is over the art of a song.
    pub art_hover: bool,
    /// AWL_145: Ctrl is held: a drag snaps to the grid's points.
    pub snap: bool,
    /// Opening or open (presses count), not closing.
    wanted_open: bool,
}
impl Default for Island {
    fn default() -> Self {
        Self {
            always_on: false,
            above_fullscreen: false,
            place: None,
            blocked: false,
            content: Content::Idle,
            open: Ease::spring(0., OPEN_SECONDS),
            width: Ease::spring(H as f32, SWAP_SECONDS),
            swap: Ease::new(1., SWAP_SECONDS),
            notice: None,
            linger_until: 0,
            was_playing: false,
            drag: None,
            dragged: None,
            hover: None,
            art_hover: false,
            snap: false,
            wanted_open: false,
        }
    }
}
fn contains(r: [f64; 4], x: f64, y: f64) -> bool {
    x >= r[0] && x < r[2] && y >= r[1] && y < r[3]
}
impl Island {
    /// A notification arrived (shown for NOTICE_MS from `now_ms`).
    pub fn notify(&mut self, notice: Notice, now_ms: u64) {
        self.notice = Some((notice, now_ms + NOTICE_MS));
    }
    /// What should show now, if anything.
    fn wanted(&self, media: Option<&Media>, now_ms: u64) -> Option<Content> {
        if self.blocked {
            return None;
        }
        if let Some((n, until)) = &self.notice {
            if now_ms < *until {
                return Some(Content::Notice(n.clone()));
            }
        }
        let media_content = |m: &Media| Content::Media {
            playing: m.playing,
            can_previous: m.can_previous,
            can_next: m.can_next,
            art: m.art.clone(),
            title: m.title.clone(),
        };
        match media {
            Some(m) if m.playing || now_ms < self.linger_until || self.always_on => {
                Some(media_content(m))
            }
            _ if self.always_on => Some(Content::Idle),
            _ => None,
        }
    }
    /// Follow the music and the clock; returns whether anything changed.
    pub fn update(&mut self, media: Option<&Media>, now_ms: u64) -> bool {
        let playing = media.is_some_and(|m| m.playing);
        if self.was_playing && !playing {
            self.linger_until = now_ms + LINGER_MS;
        }
        self.was_playing = playing;
        if self.notice.as_ref().is_some_and(|(_, until)| now_ms >= *until) {
            self.notice = None;
        }
        let before = (self.content.clone(), self.open.value, self.width.value);
        match self.wanted(media, now_ms) {
            Some(content) => {
                let kind = std::mem::discriminant(&content);
                let fresh = self.open.value == 0. && !self.open.active();
                if kind != std::mem::discriminant(&self.content) && !fresh {
                    // A swap while showing: the new content fades in.
                    self.swap = Ease::new(0., SWAP_SECONDS);
                    self.swap.target(1.);
                }
                let w = width(&content) as f32;
                if fresh {
                    self.width = Ease::spring(w, SWAP_SECONDS);
                    self.swap = Ease::new(1., SWAP_SECONDS);
                } else {
                    self.width.target(w);
                }
                self.content = content;
                self.open.target(1.);
                self.wanted_open = true;
            }
            None => {
                self.open.target(0.);
                self.hover = None;
                self.art_hover = false;
                self.wanted_open = false;
            }
        }
        before != (self.content.clone(), self.open.value, self.width.value)
            || self.open.active()
    }
    pub fn advance(&mut self, dt: f64) -> bool {
        let a = self.open.advance(dt);
        let b = self.width.advance(dt);
        let c = self.swap.advance(dt);
        a | b | c
    }
    pub fn moving(&self) -> bool {
        self.open.active() || self.width.active() || self.swap.active()
    }
    pub fn visible(&self) -> bool {
        self.open.value > 0. || self.open.active()
    }
    /// When the content must next change on its own (a notification ends,
    /// a paused song stops lingering), tick clock ms.
    pub fn next_change(&self, now_ms: u64) -> Option<u64> {
        let notice = self.notice.as_ref().map(|(_, until)| *until);
        let linger = (self.linger_until > now_ms).then_some(self.linger_until);
        match (notice, linger) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }
    /// The centre (DIP) on a `w` × `h` monitor.
    pub fn center(&self, w: f64, h: f64) -> [f64; 2] {
        if let Some(c) = self.dragged {
            return c;
        }
        let c = match self.place {
            Some([fx, fy]) => [fx * w, fy * h],
            None => [w / 2., TOP],
        };
        clamp_center(c, w, h)
    }
    /// The pill's size (DIP) now: a dot growing to the icon, then a pill
    /// stretching out to both sides.
    pub fn size(&self) -> [f64; 2] {
        let p = self.open.value.max(0.);
        if p <= DOT_SHARE {
            let d = H * f64::from(p / DOT_SHARE);
            return [d.max(2.), d.max(2.)];
        }
        let q = f64::from((p - DOT_SHARE) / (1. - DOT_SHARE));
        let w = f64::from(self.width.value);
        [H + (w - H) * q, H]
    }
    /// The pill's rectangle (DIP), when showing.
    pub fn rect(&self, w: f64, h: f64) -> Option<[f64; 4]> {
        if !self.visible() {
            return None;
        }
        let [cx, cy] = self.center(w, h);
        let [sw, sh] = self.size();
        Some([cx - sw / 2., cy - sh / 2., cx + sw / 2., cy + sh / 2.])
    }
    /// The section's corner radius for the current size.
    pub fn radius(&self) -> f64 {
        let [sw, sh] = self.size();
        (sw.min(sh) / 2.).clamp(1., H / 2.)
    }
    fn layout(&self, w: f64, h: f64) -> Option<Layout> {
        let r = self.rect(w, h)?;
        Some(layout(r))
    }
    /// A pointer event at DIP `(x, y)`.
    pub fn pointer(&mut self, kind: Pointer, x: f64, y: f64, w: f64, h: f64) -> Step {
        if let Some(d) = self.drag.as_mut() {
            match kind {
                Pointer::Move => {
                    if !d.moved && (x - d.from[0]).hypot(y - d.from[1]) >= SLOP {
                        d.moved = true;
                    }
                    if d.moved {
                        let free = [x - d.grab[0], y - d.grab[1]];
                        let c = if self.snap { snap_point(free, w, h) } else { free };
                        self.dragged = Some(clamp_center(c, w, h));
                    }
                    return Step::Taken;
                }
                Pointer::Up | Pointer::Leave => {
                    let d = self.drag.take().unwrap();
                    if let Some(c) = self.dragged.take().filter(|_| d.moved) {
                        let place = [c[0] / w, c[1] / h];
                        self.place = Some(place);
                        return Step::Moved(place);
                    }
                    if kind == Pointer::Up && d.on_art && !d.moved {
                        return Step::OpenMedia;
                    }
                    return Step::Taken;
                }
                Pointer::Down => {}
            }
        }
        let Some(l) = self.layout(w, h).filter(|_| self.wanted_open) else {
            return Step::Pass;
        };
        let on = contains(l.pill, x, y);
        let button = match &self.content {
            Content::Media {
                can_previous,
                can_next,
                ..
            } => (0..3)
                .find(|&i| contains(l.buttons[i], x, y) && [*can_previous, true, *can_next][i])
                .map(|i| BUTTONS[i]),
            _ => None,
        };
        let art = matches!(self.content, Content::Media { .. }) && contains(l.icon, x, y);
        match kind {
            Pointer::Move | Pointer::Leave => {
                let moving = kind == Pointer::Move;
                let hover = if moving { button } else { None };
                let art = moving && art;
                let changed = (std::mem::replace(&mut self.hover, hover) != hover)
                    | (std::mem::replace(&mut self.art_hover, art) != art);
                if on || changed {
                    Step::Taken
                } else {
                    Step::Pass
                }
            }
            Pointer::Down if on => match button {
                Some(b) => Step::Press(b),
                None => {
                    let c = self.center(w, h);
                    self.drag = Some(Drag {
                        from: [x, y],
                        grab: [x - c[0], y - c[1]],
                        moved: false,
                        on_art: art,
                    });
                    Step::Taken
                }
            },
            Pointer::Up if on => Step::Taken,
            _ => Step::Pass,
        }
    }
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    /// Drawing data in pixels.
    pub fn view(&self, w: f64, h: f64, scale: f64) -> Option<View> {
        let l = self.layout(w, h)?;
        let px = |r: [f64; 4]| r.map(|v| (v * scale) as f32);
        let p = self.open.value.max(0.);
        // The icon shows from the dot's start; the rest after the stretch.
        let icon_alpha = (p / (DOT_SHARE * 0.6)).min(1.);
        let rest = ((p - 0.75) / 0.25).clamp(0., 1.) * self.swap.value.clamp(0., 1.);
        Some(View {
            pill: px(l.pill),
            icon: px(l.icon),
            buttons: l.buttons.map(px),
            name: px(l.name),
            icon_alpha,
            content_alpha: rest,
            content: self.content.clone(),
            hover: self.hover,
            art_hover: self.art_hover && !self.dragging(),
            scale: scale as f32,
        })
    }
}
/// AWL_145: the snapping grid: the monitor split into GRID_COLUMNS ×
/// GRID_ROWS cells; the island snaps to the nearest corner of a cell.
pub const GRID_COLUMNS: f64 = 12.;
pub const GRID_ROWS: f64 = 8.;
pub fn snap_point(c: [f64; 2], w: f64, h: f64) -> [f64; 2] {
    let (cw, ch) = (w / GRID_COLUMNS, h / GRID_ROWS);
    if cw <= 0. || ch <= 0. {
        return c;
    }
    [(c[0] / cw).round() * cw, (c[1] / ch).round() * ch]
}
/// Keep the whole pill on the monitor.
fn clamp_center(c: [f64; 2], w: f64, h: f64) -> [f64; 2] {
    let half = H / 2. + 4.;
    [c[0].clamp(half, (w - half).max(half)), c[1].clamp(half, (h - half).max(half))]
}
/// Rectangles inside a pill rectangle (DIP).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub pill: [f64; 4],
    pub icon: [f64; 4],
    pub buttons: [[f64; 4]; 3],
    pub name: [f64; 4],
}
pub fn layout(pill: [f64; 4]) -> Layout {
    let cy = (pill[1] + pill[3]) / 2.;
    let ph = pill[3] - pill[1];
    let icon_d = ICON.min(ph - 2. * PAD).max(0.);
    let ix = pill[0] + ((ph - icon_d) / 2.).max(0.).min(PAD);
    // A dot: the icon sits in its middle, scaled with it.
    let icon = if pill[2] - pill[0] < H - 0.5 {
        let d = (pill[2] - pill[0]) * ICON / H;
        let cx = (pill[0] + pill[2]) / 2.;
        [cx - d / 2., cy - d / 2., cx + d / 2., cy + d / 2.]
    } else {
        [ix, cy - icon_d / 2., ix + icon_d, cy + icon_d / 2.]
    };
    let right = pill[2] - PAD - 4.;
    let buttons = std::array::from_fn(|i| {
        let x1 = right - (2 - i) as f64 * (BUTTON + 2.);
        [x1 - BUTTON, cy - BUTTON / 2., x1, cy + BUTTON / 2.]
    });
    let name = [icon[2] + 12., pill[1], pill[2] - 14., pill[3]];
    Layout {
        pill,
        icon,
        buttons,
        name,
    }
}
/// What the overlay draws (pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub pill: [f32; 4],
    pub icon: [f32; 4],
    pub buttons: [[f32; 4]; 3],
    pub name: [f32; 4],
    pub icon_alpha: f32,
    /// The buttons or the name (after the stretch, and after a swap).
    pub content_alpha: f32,
    pub content: Content,
    pub hover: Option<Button>,
    /// AWL_140: the song's title shows instead of the buttons.
    pub art_hover: bool,
    pub scale: f32,
}
/// Where a fullscreen app leaves the overlay: the island alone stays up
/// when "above fullscreen" is on and it shows.
pub fn over_fullscreen(island: &Island) -> bool {
    island.above_fullscreen && island.visible()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(playing: bool) -> Media {
        Media {
            title: "t".into(),
            playing,
            can_previous: true,
            can_next: true,
            ..Default::default()
        }
    }
    fn settle(i: &mut Island) {
        while i.advance(1. / 60.) {}
    }
    /// I1: hidden by default; music shows it; a pause lingers, then hides;
    /// always on keeps it.
    #[test]
    fn i1_when_it_shows() {
        let mut i = Island::default();
        i.update(None, 0);
        settle(&mut i);
        assert!(!i.visible() && i.rect(1920., 1080.).is_none());
        i.update(Some(&song(true)), 1_000);
        settle(&mut i);
        assert!(i.visible());
        assert!(matches!(i.content, Content::Media { playing: true, .. }));
        i.update(Some(&song(false)), 2_000);
        settle(&mut i);
        assert!(i.visible(), "lingers after a pause");
        assert_eq!(i.next_change(2_000), Some(2_000 + LINGER_MS));
        i.update(Some(&song(false)), 2_000 + LINGER_MS);
        settle(&mut i);
        assert!(!i.visible(), "hidden after the linger");
        i.always_on = true;
        i.update(Some(&song(false)), 9_000);
        settle(&mut i);
        assert!(i.visible() && matches!(i.content, Content::Media { playing: false, .. }));
        i.update(None, 9_500);
        settle(&mut i);
        assert_eq!(i.content, Content::Idle);
        assert_eq!(i.size(), [H, H], "idle is a dot-pill");
        i.blocked = true;
        i.update(None, 9_600);
        settle(&mut i);
        assert!(!i.visible(), "the open top panel hides it");
    }
    /// I2: a notification swaps in for NOTICE_MS, then music returns.
    #[test]
    fn i2_notification_swaps() {
        let mut i = Island::default();
        i.update(Some(&song(true)), 0);
        settle(&mut i);
        let media_w = i.size()[0];
        i.notify(
            Notice {
                app: "Messages".into(),
                logo: None,
            },
            100,
        );
        i.update(Some(&song(true)), 100);
        assert!(matches!(i.content, Content::Notice(_)));
        assert!(i.swap.value < 0.5, "the new content fades in");
        settle(&mut i);
        assert!((i.size()[0] - width(&i.content)).abs() < 1e-3);
        assert_ne!(i.size()[0], media_w);
        assert_eq!(i.next_change(200), Some(100 + NOTICE_MS));
        i.update(Some(&song(true)), 100 + NOTICE_MS);
        settle(&mut i);
        assert!(matches!(i.content, Content::Media { .. }));
        assert!((i.size()[0] - media_w).abs() < 1e-3);
        // With nothing else, a notification shows and then hides.
        let mut j = Island::default();
        j.notify(Notice { app: "Mail".into(), logo: None }, 0);
        j.update(None, 0);
        settle(&mut j);
        assert!(j.visible());
        j.update(None, NOTICE_MS);
        settle(&mut j);
        assert!(!j.visible());
        assert!(width(&Content::Notice(Notice { app: "x".repeat(400), logo: None })) < 320.);
    }
    /// I3: the opening is a dot growing to the icon, then a pill growing
    /// to both sides around a fixed centre.
    #[test]
    fn i3_opening_shape() {
        let mut i = Island::default();
        i.update(Some(&song(true)), 0);
        let c = i.center(1920., 1080.);
        assert_eq!(c, [960., TOP]);
        let mut sizes = Vec::new();
        while i.advance(1. / 120.) {
            let s = i.size();
            let r = i.rect(1920., 1080.).unwrap();
            assert!(((r[0] + r[2]) / 2. - c[0]).abs() < 1e-9, "centred");
            assert!(i.radius() <= s[0].min(s[1]) / 2. + 1e-9 || i.radius() == 1.);
            sizes.push(s);
        }
        let dot = sizes.iter().position(|s| s[0] > 2.).unwrap();
        assert_eq!(sizes[dot][0], sizes[dot][1], "a round dot first");
        let pill = sizes.iter().position(|s| s[0] > H + 1.).unwrap();
        assert!(pill > dot);
        for s in &sizes[pill..] {
            assert_eq!(s[1], H, "then only the width grows");
        }
        let v = i.view(1920., 1080., 1.5).unwrap();
        assert_eq!(v.content_alpha, 1.);
        assert_eq!(v.icon_alpha, 1.);
        let w = width(&i.content);
        assert!((f64::from(v.pill[2] - v.pill[0]) - w * 1.5).abs() < 0.01);
        // The icon and buttons sit inside the pill, apart.
        let l = layout(i.rect(1920., 1080.).unwrap());
        let inside = |a: [f64; 4], b: [f64; 4]| {
            a[0] >= b[0] - 1e-9 && a[1] >= b[1] - 1e-9 && a[2] <= b[2] + 1e-9 && a[3] <= b[3] + 1e-9
        };
        assert!(inside(l.icon, l.pill));
        for b in l.buttons {
            assert!(inside(b, l.pill) && b[0] >= l.icon[2]);
        }
        assert!(l.buttons[0][2] <= l.buttons[1][0] && l.buttons[1][2] <= l.buttons[2][0]);
    }
    /// I4: buttons press; the body drags; the place is kept as fractions
    /// and clamped on screen.
    #[test]
    fn i4_press_and_drag() {
        let (w, h) = (1920., 1080.);
        let mut i = Island::default();
        i.update(Some(&song(true)), 0);
        settle(&mut i);
        let l = layout(i.rect(w, h).unwrap());
        let mid = |r: [f64; 4]| ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
        for (k, b) in BUTTONS.iter().enumerate() {
            let (x, y) = mid(l.buttons[k]);
            assert_eq!(i.pointer(Pointer::Down, x, y, w, h), Step::Press(*b));
        }
        let (x, y) = mid(l.buttons[1]);
        i.pointer(Pointer::Move, x, y, w, h);
        assert_eq!(i.hover, Some(Button::PlayPause));
        assert_eq!(i.pointer(Pointer::Down, 5., 900., w, h), Step::Pass, "elsewhere");
        let (x, y) = mid(l.icon);
        assert_eq!(i.pointer(Pointer::Down, x, y, w, h), Step::Taken);
        assert_eq!(i.pointer(Pointer::Move, x + 2., y, w, h), Step::Taken);
        assert_eq!(i.center(w, h), [960., TOP], "within the slop: no move");
        i.pointer(Pointer::Move, x + 400., y + 300., w, h);
        assert!((i.center(w, h)[0] - 1360.).abs() < 1e-9);
        let Step::Moved(place) = i.pointer(Pointer::Up, x + 400., y + 300., w, h) else {
            panic!("moved");
        };
        assert!((place[0] - 1360. / w).abs() < 1e-9);
        assert_eq!(i.place, Some(place));
        // On another monitor size it keeps the same fractions.
        let c = i.center(1366., 768.);
        assert!((c[0] - place[0] * 1366.).abs() < 1e-9);
        // Dragged off screen: clamped.
        let r = i.rect(w, h).unwrap();
        let (x, y) = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
        let (bx, _) = mid(layout(r).icon);
        i.pointer(Pointer::Down, bx, y, w, h);
        i.pointer(Pointer::Move, -5000., -5000., w, h);
        let c = i.center(w, h);
        assert!(c[0] >= H / 2. && c[1] >= H / 2.);
        i.pointer(Pointer::Up, -5000., -5000., w, h);
        let _ = x;
        // A press on a closing island passes through.
        let mut j = Island::default();
        j.update(Some(&song(true)), 0);
        settle(&mut j);
        let r = j.rect(w, h).unwrap();
        j.update(None, 10_000);
        j.advance(0.05);
        assert_eq!(j.pointer(Pointer::Down, (r[0] + r[2]) / 2., (r[1] + r[3]) / 2., w, h), Step::Pass);
    }
    /// I7 (AWL_140): hovering the art swaps the buttons for the title; a
    /// click on the art opens the Media tab; a drag from the art still moves.
    #[test]
    fn i7_art_hover_and_click() {
        let (w, h) = (1920., 1080.);
        let mut i = Island::default();
        i.update(Some(&song(true)), 0);
        settle(&mut i);
        assert!(matches!(&i.content, Content::Media { title, .. } if title == "t"));
        let l = layout(i.rect(w, h).unwrap());
        let (x, y) = ((l.icon[0] + l.icon[2]) / 2., (l.icon[1] + l.icon[3]) / 2.);
        assert_eq!(i.pointer(Pointer::Move, x, y, w, h), Step::Taken);
        assert!(i.art_hover && i.view(w, h, 1.).unwrap().art_hover);
        let (bx, by) = ((l.buttons[1][0] + l.buttons[1][2]) / 2., y);
        i.pointer(Pointer::Move, bx, by, w, h);
        assert!(!i.art_hover, "off the art: buttons again");
        i.pointer(Pointer::Move, x, y, w, h);
        i.pointer(Pointer::Leave, 0., 0., w, h);
        assert!(!i.art_hover, "leaving clears it");
        assert_eq!(i.pointer(Pointer::Down, x, y, w, h), Step::Taken);
        assert_eq!(i.pointer(Pointer::Up, x + 1., y, w, h), Step::OpenMedia);
        i.pointer(Pointer::Down, x, y, w, h);
        i.pointer(Pointer::Move, x + 100., y + 100., w, h);
        assert!(matches!(i.pointer(Pointer::Up, x + 100., y + 100., w, h), Step::Moved(_)));
        // A press on a notification's logo is not a click to open.
        let mut j = Island::default();
        j.notify(Notice { app: "Mail".into(), logo: None }, 0);
        j.update(None, 0);
        settle(&mut j);
        let l = layout(j.rect(w, h).unwrap());
        let (x, y) = ((l.icon[0] + l.icon[2]) / 2., (l.icon[1] + l.icon[3]) / 2.);
        j.pointer(Pointer::Down, x, y, w, h);
        assert_eq!(j.pointer(Pointer::Up, x, y, w, h), Step::Taken);
        assert!(!j.art_hover);
    }
    /// I5: the section: reserved at the front once, radius follows.
    #[test]
    fn i5_section() {
        let mut s = vec![crate::Section {
            id: "x".into(),
            edge: crate::Edge::Top,
            from: 0.,
            to: 10.,
            depth: 5.,
            corner_radius: 3.,
            label: String::new(),
        }];
        reserve(&mut s, 22.);
        reserve(&mut s, 7.);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].id, ID);
        assert_eq!(s[0].corner_radius, 7.);
        assert_eq!(s[1].id, "x");
        let mut i = Island::default();
        assert!(!over_fullscreen(&i));
        i.above_fullscreen = true;
        i.update(Some(&song(true)), 0);
        assert!(over_fullscreen(&i));
    }
    /// I6: in the border field: hidden adds nothing near the top middle;
    /// every opening size (dot to pill) is filled at its centre and empty
    /// just outside it, wherever it is placed.
    #[test]
    fn i6_field_shape() {
        let (w, h) = (1920., 1080.);
        let build = |i: &Island| {
            let mut sections = Vec::new();
            reserve(&mut sections, i.radius());
            let field = crate::BorderField::new(w, h, crate::BorderSpec::default())
                .unwrap()
                .with_sections(sections, 16.)
                .unwrap();
            match i.rect(w, h) {
                Some(r) => field
                    .with_free_section(
                        0,
                        [(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.],
                        [r[2] - r[0], r[3] - r[1]],
                    )
                    .unwrap(),
                None => field,
            }
        };
        let mut i = Island::default();
        i.place = Some([0.5, 0.5]);
        let hidden = build(&i);
        assert!(hidden.sample(960., 540.) > 0., "nothing in the middle while hidden");
        i.update(Some(&song(true)), 0);
        let mut checked = 0;
        loop {
            let moving = i.advance(1. / 60.);
            let [sw, sh] = i.size();
            if sw >= 8. {
                let f = build(&i);
                assert!(f.sample(960., 540.) < 0., "filled at the centre ({sw}x{sh})");
                assert!(f.sample(960. + sw / 2. + 30., 540.) > 0., "empty beside it");
                assert!(f.sample(960., 540. + sh / 2. + 30.) > 0., "empty below it");
                checked += 1;
            }
            if !moving {
                break;
            }
        }
        assert!(checked > 10);
    }
    /// AWL_145 N1: with Ctrl held, a drag snaps the centre to the grid's
    /// nearest point (kept on the monitor); without it, it moves freely.
    #[test]
    fn n1_ctrl_snaps_to_grid() {
        let (w, h) = (1200., 800.);
        assert_eq!(snap_point([130., 95.], w, h), [100., 100.]);
        assert_eq!(snap_point([651., 349.], w, h), [700., 300.]);
        let mut i = Island::default();
        i.update(Some(&song(true)), 0);
        settle(&mut i);
        let c = i.center(w, h);
        let l = layout(i.rect(w, h).unwrap());
        let (x, y) = ((l.icon[0] + l.icon[2]) / 2., (l.icon[1] + l.icon[3]) / 2.);
        let g = [x - c[0], y - c[1]];
        assert_eq!(i.pointer(Pointer::Down, x, y, w, h), Step::Taken);
        i.snap = true;
        i.pointer(Pointer::Move, 620. + g[0], 390. + g[1], w, h);
        assert_eq!(i.center(w, h), [600., 400.]);
        i.snap = false;
        i.pointer(Pointer::Move, 561. + g[0], 395. + g[1], w, h);
        assert_eq!(i.center(w, h), [561., 395.]);
        i.snap = true;
        i.pointer(Pointer::Move, 620. + g[0], 390. + g[1], w, h);
        assert_eq!(i.pointer(Pointer::Up, 620. + g[0], 390. + g[1], w, h), Step::Moved([0.5, 0.5]));
    }
}
