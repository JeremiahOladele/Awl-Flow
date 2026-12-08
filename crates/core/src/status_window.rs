//! Bottom-right status window (AWL_133.md): a bottom-edge section pulled up
//! out of the border near the bottom-right corner. Mode (Regular / Gaming),
//! Keep awake, and a Screen recording card while Awl Capture records.
//! Pure: geometry in DIP, the view in pixels; the app runs the actions and
//! the platform implements [`Power`].
use crate::{Edge, Section, ui_motion::Ease};

pub const ID: &str = "__awl_status";
pub const WIDTH: f64 = 340.;
/// Gap to the right screen edge (DIP), like the drawer's margins.
pub const MARGIN: f64 = 8.;
pub const RADIUS: f64 = 20.;
pub const PAD: f64 = 12.;
pub const GAP: f64 = 8.;
pub const MODE_H: f64 = 84.;
pub const CARD_H: f64 = 64.;
pub const REC_H: f64 = 112.;
pub const OPEN_SECONDS: f64 = 0.26;
/// Release at this pull fraction (or more) opens; a drag down this far closes.
pub const COMMIT: f64 = 0.35;
/// Movement (DIP) before a press becomes a drag.
pub const SLOP: f64 = 6.;

/// The section's span along the bottom edge (DIP).
pub fn span(w: f64) -> (f64, f64) {
    let to = (w - MARGIN).max(2.);
    ((to - WIDTH).max(0.), to)
}
/// Content height: padding, the mode and keep-awake cards, and the recording
/// card when there is one.
pub fn content(recording: bool) -> f64 {
    PAD + MODE_H + GAP + CARD_H + if recording { GAP + REC_H } else { 0. } + PAD
}
/// Never deeper than search's own panel, so the bottom strip's reservation
/// does not grow.
pub fn cap(w: f64, h: f64) -> f64 {
    crate::app_search::dimensions(w as f32, h as f32)[1] as f64
}
/// Whether the recording card fits on this screen.
pub fn recording_fits(w: f64, h: f64) -> bool {
    content(true) <= cap(w, h)
}
pub fn full_depth(w: f64, h: f64, recording: bool) -> f64 {
    content(recording && recording_fits(w, h)).min(cap(w, h))
}
/// The nominal section: full depth with the recording card.
pub fn section(w: f64, h: f64) -> Section {
    let (from, to) = span(w);
    Section {
        id: ID.into(),
        edge: Edge::Bottom,
        from,
        to,
        depth: full_depth(w, h, true),
        corner_radius: RADIUS,
        label: String::new(),
    }
}
/// Reserve the (closed) section at the front of a monitor's sections, like
/// the topdash and the capture section (end-relative indices unchanged).
pub fn reserve(sections: &mut Vec<Section>, w: f64, h: f64) {
    if !sections.iter().any(|s| s.id == ID) {
        sections.insert(0, section(w, h));
    }
}
/// The bottom-border strip a drag starts from (DIP).
pub fn trigger(w: f64, h: f64, border: f64) -> [f64; 4] {
    let (from, to) = span(w);
    [from, h - border.max(2.), to, h]
}
fn contains(r: [f64; 4], x: f64, y: f64) -> bool {
    x >= r[0] && x < r[2] && y >= r[1] && y < r[3]
}

/// Whether outside presses must be watched: a status window is open (1.6.2).
pub fn wants_presses(panels: &[Panel]) -> bool {
    panels.iter().any(|p| p.open)
}
/// Keep awake, behind a trait so tests use a fake. Returns whether Windows
/// took the request.
pub trait Power {
    fn keep_awake(&mut self, on: bool) -> bool;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Regular,
    Gaming,
    KeepAwake,
    Pause,
    Stop,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Turn AWL_110 game mode on (Awl hides; Ctrl+Alt+Shift+G brings it back).
    SetGaming(bool),
    PauseRecording,
    StopRecording,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recording {
    /// Recorded seconds (pauses left out).
    pub elapsed: f64,
    pub paused: bool,
}

/// Card and button rectangles (DIP) for a given panel top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub panel: [f64; 4],
    pub mode: [f64; 4],
    pub regular: [f64; 4],
    pub gaming: [f64; 4],
    pub awake: [f64; 4],
    pub toggle: [f64; 4],
    pub recording: Option<RecordingLayout>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecordingLayout {
    pub card: [f64; 4],
    pub badge: [f64; 4],
    pub time: [f64; 4],
    pub pause: [f64; 4],
    pub stop: [f64; 4],
}
pub fn layout(w: f64, h: f64, depth: f64, recording: bool) -> Layout {
    let (from, to) = span(w);
    let top = h - depth;
    let (l, r) = (from + PAD, to - PAD);
    let mode = [l, top + PAD, r, top + PAD + MODE_H];
    let seg = [r - 12. - 160., mode[1] + 12., r - 12., mode[1] + 44.];
    let mid = (seg[0] + seg[2]) / 2.;
    let awake = [l, mode[3] + GAP, r, mode[3] + GAP + CARD_H];
    let cy = (awake[1] + awake[3]) / 2.;
    let recording = (recording && recording_fits(w, h)).then(|| {
        let card = [l, awake[3] + GAP, r, awake[3] + GAP + REC_H];
        let y = card[1] + 64.;
        let stop = [r - 12. - 44., y, r - 12., y + 34.];
        let pause = [stop[0] - 8. - 44., y, stop[0] - 8., y + 34.];
        RecordingLayout {
            card,
            badge: [l + 12., y + 4., l + 60., y + 30.],
            time: [l + 68., y, pause[0] - 8., y + 34.],
            pause,
            stop,
        }
    });
    Layout {
        panel: [from, top, to, h],
        mode,
        regular: [seg[0], seg[1], mid, seg[3]],
        gaming: [mid, seg[1], seg[2], seg[3]],
        awake,
        toggle: [r - 12. - 44., cy - 11., r - 12., cy + 11.],
        recording,
    }
}
impl Layout {
    pub fn hit(&self, x: f64, y: f64) -> Option<Hit> {
        if let Some(rec) = &self.recording {
            if contains(rec.pause, x, y) {
                return Some(Hit::Pause);
            }
            if contains(rec.stop, x, y) {
                return Some(Hit::Stop);
            }
        }
        if contains(self.regular, x, y) {
            return Some(Hit::Regular);
        }
        if contains(self.gaming, x, y) {
            return Some(Hit::Gaming);
        }
        // The whole keep-awake card toggles.
        contains(self.awake, x, y).then_some(Hit::KeepAwake)
    }
}

/// "m:ss", or "h:mm:ss" from an hour.
pub fn clock(seconds: f64) -> String {
    let t = seconds.max(0.) as u64;
    let (h, m, s) = (t / 3600, t / 60 % 60, t % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

struct Gesture {
    start_y: f64,
    from: f64,
    moved: bool,
}

pub struct Panel {
    progress: Ease,
    /// The committed state: open (eased to 1) or closed (0).
    pub open: bool,
    gesture: Option<Gesture>,
    pressed: Option<Hit>,
    pub hover: Option<Hit>,
    pub keep_awake: bool,
    /// The last keep-awake change failed (shown on the card).
    pub power_error: bool,
    pub recording: Option<Recording>,
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            progress: Ease::new(0., OPEN_SECONDS),
            open: false,
            gesture: None,
            pressed: None,
            hover: None,
            keep_awake: false,
            power_error: false,
            recording: None,
        }
    }
}
impl Panel {
    pub fn progress(&self) -> f64 {
        f64::from(self.progress.value)
    }
    pub fn dragging(&self) -> bool {
        self.gesture.is_some()
    }
    /// A press of the window's (a drag or a button) is in progress.
    pub fn holding(&self) -> bool {
        self.gesture.is_some() || self.pressed.is_some()
    }
    pub fn visible(&self) -> bool {
        self.progress.value > 0. || self.gesture.is_some()
    }
    /// Current depth. The opening spring may overshoot, but never past the
    /// section's nominal depth (1.6.2), so the cards stay under the drawn top.
    pub fn depth(&self, w: f64, h: f64) -> f64 {
        (full_depth(w, h, self.recording.is_some()) * self.progress().max(0.))
            .min(full_depth(w, h, true))
    }
    pub fn layout(&self, w: f64, h: f64) -> Layout {
        layout(w, h, self.depth(w, h), self.recording.is_some())
    }
    /// Ease to open (spring: Animation speed and Springiness apply) or closed
    /// (ease-out, so the close never bounces back up; 1.6.2).
    fn settle(&mut self, open: bool) {
        self.open = open;
        let value = self.progress.value;
        let target = if open { 1. } else { 0. };
        if value != target {
            self.progress = if open {
                Ease::spring(value, OPEN_SECONDS)
            } else {
                Ease::new(value, OPEN_SECONDS)
            };
        }
        self.progress.target(target);
    }
    /// A press (DIP). True when the status window takes it.
    pub fn press(&mut self, x: f64, y: f64, w: f64, h: f64, border: f64) -> bool {
        if self.visible() && contains(self.layout(w, h).panel, x, y) {
            match self.layout(w, h).hit(x, y) {
                Some(hit) => self.pressed = Some(hit),
                None => {
                    self.gesture = Some(Gesture {
                        start_y: y,
                        from: self.progress(),
                        moved: false,
                    })
                }
            }
            return true;
        }
        if contains(trigger(w, h, border), x, y) {
            self.gesture = Some(Gesture {
                start_y: y,
                from: self.progress(),
                moved: false,
            });
            return true;
        }
        false
    }
    /// Pointer motion (DIP). True when the drawn window changed.
    pub fn drag(&mut self, y: f64, w: f64, h: f64) -> bool {
        let full = full_depth(w, h, self.recording.is_some()).max(1.);
        let Some(g) = &mut self.gesture else {
            return false;
        };
        let dy = g.start_y - y;
        if dy.abs() > SLOP {
            g.moved = true;
        }
        if !g.moved {
            return false;
        }
        let value = (g.from + dy / full).clamp(0., 1.) as f32;
        let changed = value != self.progress.value;
        self.progress = Ease::new(value, OPEN_SECONDS);
        changed
    }
    /// The press ends (DIP). A drag commits open or closed; a click on a
    /// button runs it when the release is on the same button.
    pub fn release(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        power: &mut dyn Power,
    ) -> Option<Action> {
        if let Some(g) = self.gesture.take() {
            if g.moved {
                let p = self.progress();
                let open = if g.from < 0.5 {
                    p >= COMMIT
                } else {
                    p > 1. - COMMIT
                };
                self.settle(open);
            }
            return None;
        }
        let pressed = self.pressed.take()?;
        if self.layout(w, h).hit(x, y) != Some(pressed) {
            return None;
        }
        self.act(pressed, power)
    }
    /// Cancel or capture loss: back to the state before the press.
    pub fn cancel(&mut self) {
        self.pressed = None;
        if self.gesture.take().is_some() {
            let open = self.open;
            self.settle(open);
        }
    }
    /// A press outside Awl closes the window. True when that changed it.
    pub fn outside(&mut self) -> bool {
        if !self.visible() && !self.open {
            return false;
        }
        self.gesture = None;
        self.pressed = None;
        self.settle(false);
        true
    }
    /// A press anywhere (DIP, this monitor's frame; the outside-press hook
    /// also reports presses on Awl itself): one outside the open window
    /// closes it. True when that changed it (1.6.2).
    pub fn outside_press(&mut self, x: f64, y: f64, w: f64, h: f64) -> bool {
        if !self.open || self.holding() || contains(self.layout(w, h).panel, x, y) {
            return false;
        }
        self.outside()
    }
    /// Hover (DIP), None when the pointer left. True when it changed.
    pub fn set_hover(&mut self, point: Option<(f64, f64)>, w: f64, h: f64) -> bool {
        let hit = point
            .filter(|_| self.visible())
            .and_then(|(x, y)| self.layout(w, h).hit(x, y));
        std::mem::replace(&mut self.hover, hit) != hit
    }
    fn act(&mut self, hit: Hit, power: &mut dyn Power) -> Option<Action> {
        match hit {
            Hit::Regular => None,
            Hit::Gaming => {
                // Awl hides at once: the window closes without motion.
                self.open = false;
                self.progress = Ease::new(0., OPEN_SECONDS);
                self.hover = None;
                Some(Action::SetGaming(true))
            }
            Hit::KeepAwake => {
                let want = !self.keep_awake;
                if power.keep_awake(want) {
                    self.keep_awake = want;
                    self.power_error = false;
                } else {
                    self.power_error = true;
                }
                None
            }
            Hit::Pause => self.recording.map(|_| Action::PauseRecording),
            Hit::Stop => self.recording.map(|_| Action::StopRecording),
        }
    }
    /// The recording as Awl Capture reports it. True when it changed.
    pub fn set_recording(&mut self, recording: Option<Recording>) -> bool {
        if recording.is_none()
            && self
                .pressed
                .is_some_and(|p| matches!(p, Hit::Pause | Hit::Stop))
        {
            self.pressed = None;
        }
        std::mem::replace(&mut self.recording, recording) != recording
    }
    /// Advance the open/close easing; true while it moves. A drag follows
    /// the pointer instead.
    pub fn advance(&mut self, dt: f64) -> bool {
        if self.gesture.is_some() {
            return false;
        }
        self.progress.advance(dt)
    }
    pub fn view(&self, w: f64, h: f64, scale: f32) -> Option<View> {
        if !self.visible() {
            return None;
        }
        let l = self.layout(w, h);
        let px = |r: [f64; 4]| r.map(|v| v as f32 * scale);
        Some(View {
            scale,
            panel: px(l.panel),
            mode: px(l.mode),
            regular: px(l.regular),
            gaming: px(l.gaming),
            awake: px(l.awake),
            toggle: px(l.toggle),
            keep_awake: self.keep_awake,
            awake_detail: if self.power_error {
                "Couldn't change power state"
            } else if self.keep_awake {
                "Screen and PC stay on"
            } else {
                "Normal power management"
            },
            recording: l
                .recording
                .zip(self.recording)
                .map(|(r, rec)| RecordingView {
                    card: px(r.card),
                    badge: px(r.badge),
                    time: px(r.time),
                    pause: px(r.pause),
                    stop: px(r.stop),
                    paused: rec.paused,
                    text: format!("Recording for {}", clock(rec.elapsed)),
                }),
            hover: self.hover,
            pressed: self.pressed,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub scale: f32,
    pub panel: [f32; 4],
    pub mode: [f32; 4],
    pub regular: [f32; 4],
    pub gaming: [f32; 4],
    pub awake: [f32; 4],
    pub toggle: [f32; 4],
    pub keep_awake: bool,
    pub awake_detail: &'static str,
    pub recording: Option<RecordingView>,
    pub hover: Option<Hit>,
    pub pressed: Option<Hit>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct RecordingView {
    pub card: [f32; 4],
    pub badge: [f32; 4],
    pub time: [f32; 4],
    pub pause: [f32; 4],
    pub stop: [f32; 4],
    pub paused: bool,
    pub text: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    const SIZES: [(f64, f64); 4] = [(640., 300.), (800., 600.), (1920., 1080.), (3840., 2160.)];
    /// Records every keep-awake request; `ok` decides the answer.
    struct FakePower {
        calls: Vec<bool>,
        ok: bool,
    }
    impl Power for FakePower {
        fn keep_awake(&mut self, on: bool) -> bool {
            self.calls.push(on);
            self.ok
        }
    }
    fn fake() -> FakePower {
        FakePower {
            calls: Vec::new(),
            ok: true,
        }
    }
    fn settle(p: &mut Panel) {
        while p.advance(1. / 60.) {}
    }
    fn centre(r: [f64; 4]) -> (f64, f64) {
        ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.)
    }
    /// Open by a full drag from the trigger.
    fn opened(w: f64, h: f64) -> Panel {
        let mut p = Panel::default();
        let (x, _) = centre(trigger(w, h, 26.));
        assert!(p.press(x, h - 2., w, h, 26.));
        p.drag(h - 2. - full_depth(w, h, false), w, h);
        assert!(p.release(x, 0., w, h, &mut fake()).is_none());
        settle(&mut p);
        assert!(p.open && p.progress() == 1.);
        p
    }

    /// AWL_133.md gate S5.
    #[test]
    fn s5_geometry_fits_the_screen_and_the_field() {
        for w in [640., 800., 1280., 1600., 1920., 3840.] {
            let (from, to) = span(w);
            assert!(from >= 0. && to <= w && to - from > 100., "span {w}");
        }
        for (w, h) in SIZES {
            assert!(section(w, h).depth <= cap(w, h));
            for recording in [false, true] {
                let full = full_depth(w, h, recording);
                for depth in [0., full / 2., full] {
                    let mut s = section(w, h);
                    s.depth = full_depth(w, h, true);
                    let field = crate::BorderField::new(w, h, crate::BorderSpec::default())
                        .unwrap()
                        .with_sections(vec![s], 40.)
                        .unwrap()
                        .with_section_depths(&[depth])
                        .unwrap();
                    if depth == 0. {
                        // No bump at rest: the closed section changes nothing.
                        let bare =
                            crate::BorderField::new(w, h, crate::BorderSpec::default()).unwrap();
                        for x in [
                            section(w, h).from,
                            (section(w, h).from + section(w, h).to) / 2.,
                        ] {
                            for y in [h - 60., h - 30., h - 27.] {
                                assert_eq!(
                                    field.sample(x, y) <= 0.,
                                    bare.sample(x, y) <= 0.,
                                    "closed {w}x{h} at {x},{y}"
                                );
                            }
                        }
                    }
                }
                // Cards inside the open panel and not overlapping.
                let l = layout(w, h, full, recording);
                let mut cards = vec![l.mode, l.awake];
                if let Some(r) = l.recording {
                    cards.push(r.card);
                    for b in [r.badge, r.time, r.pause, r.stop] {
                        assert!(b[0] >= r.card[0] && b[2] <= r.card[2] && b[3] <= r.card[3]);
                    }
                }
                for (k, c) in cards.iter().enumerate() {
                    assert!(c[0] >= l.panel[0] && c[2] <= l.panel[2], "{w}x{h}");
                    assert!(
                        c[1] >= l.panel[1] && c[3] <= l.panel[3] + 1e-9,
                        "{w}x{h} {k}"
                    );
                    if k > 0 {
                        assert!(cards[k - 1][3] <= c[1]);
                    }
                }
                assert!(l.regular[0] > l.mode[0] + 100. && l.gaming[2] <= l.mode[2]);
                assert!(l.toggle[0] > l.awake[0] && l.toggle[2] <= l.awake[2]);
            }
        }
        assert!(!recording_fits(640., 300.) && recording_fits(1920., 1080.));
        assert_eq!(clock(0.), "0:00");
        assert_eq!(clock(75.4), "1:15");
        assert_eq!(clock(3725.), "1:02:05");
    }

    /// 1.6.1 bug fix (owner, 2026-12-08): without the recording card the
    /// open window's drawn top must be where its cards start (it was cut off).
    #[test]
    fn open_without_recording_draws_its_full_top() {
        for (w, h) in SIZES {
            for recording in [false, true] {
                let depth = full_depth(w, h, recording);
                let field = crate::BorderField::new(w, h, crate::BorderSpec::default())
                    .unwrap()
                    .with_sections(vec![section(w, h)], 40.)
                    .unwrap()
                    .with_section_depths(&[depth])
                    .unwrap();
                let x = (span(w).0 + span(w).1) / 2.;
                let top = h - depth;
                assert!(
                    field.sample(x, top + 2.) <= 0.,
                    "inside just under the top {w}x{h} recording={recording}"
                );
                assert!(
                    field.sample(x, top - 2.) > 0.,
                    "outside just above the top {w}x{h} recording={recording}"
                );
            }
        }
    }
    /// AWL_133.md 1.6.2 gates O1–O3: an outside press closes the open
    /// window with the spring close; a press on it does not.
    #[test]
    fn o1_o3_outside_press_closes_smoothly() {
        let (w, h) = (1920., 1080.);
        let full = full_depth(w, h, false);
        let mut p = opened(w, h);
        assert!(wants_presses(&[Panel::default(), opened(w, h)]));
        assert!(!wants_presses(&[Panel::default()]));
        let l = p.layout(w, h);
        // O1: inside does nothing.
        assert!(!p.outside_press(l.panel[0] + 4., l.panel[1] + 4., w, h));
        assert!(!p.outside_press((l.awake[0] + l.awake[2]) / 2., l.awake[1] + 2., w, h));
        assert!(p.open && !p.advance(1. / 60.));
        // Outside starts closing; one frame later it is still on screen.
        assert!(p.outside_press(100., 100., w, h));
        assert!(!p.open && !wants_presses(std::slice::from_ref(&p)));
        assert!(p.advance(1. / 60.));
        let d = p.depth(w, h);
        assert!(p.visible() && d > 0. && d < full, "not instant: {d}");
        // O3: falls monotonically to 0 within OPEN_SECONDS, then stops.
        let mut last = d;
        let mut t = 1. / 60.;
        while p.advance(1. / 60.) {
            t += 1. / 60.;
            let d = p.depth(w, h);
            assert!(d <= last + 1e-9 && d >= 0., "monotonic {d} after {last}");
            last = d;
        }
        assert!(t <= OPEN_SECONDS + 1e-9);
        assert_eq!(p.depth(w, h), 0.);
        assert!(!p.visible() && !p.advance(1. / 60.));
        // Closed: an outside press changes nothing.
        assert!(!p.outside_press(100., 100., w, h));
    }
    /// AWL_133.md gate S6.
    #[test]
    fn s6_drag_opens_and_closes_click_does_not() {
        let (w, h) = (1920., 1080.);
        let full = full_depth(w, h, false);
        let (x, _) = centre(trigger(w, h, 26.));
        // A press outside the trigger is not taken.
        assert!(!Panel::default().press(100., h - 2., w, h, 26.));
        assert!(!Panel::default().press(x, h - 40., w, h, 26.));
        // A click without movement leaves it closed.
        let mut p = Panel::default();
        assert!(p.press(x, h - 2., w, h, 26.));
        assert!(!p.drag(h - 2. - SLOP, w, h));
        p.release(x, h - 2., w, h, &mut fake());
        settle(&mut p);
        assert!(!p.open && !p.visible());
        // Under 35%: it falls back closed.
        let mut p = Panel::default();
        p.press(x, h - 2., w, h, 26.);
        assert!(p.drag(h - 2. - full * 0.3, w, h));
        assert!(p.visible() && p.dragging());
        assert!((p.depth(w, h) - full * 0.3).abs() < 0.01);
        p.release(x, 0., w, h, &mut fake());
        settle(&mut p);
        assert!(!p.open && !p.visible());
        // 35% or more: it opens fully.
        let mut p = Panel::default();
        p.press(x, h - 2., w, h, 26.);
        p.drag(h - 2. - full * 0.36, w, h);
        p.release(x, 0., w, h, &mut fake());
        assert!(p.open);
        settle(&mut p);
        assert_eq!(p.progress(), 1.);
        // Drag down on the open window's background: ≥ 35% closes.
        let l = p.layout(w, h);
        let bg = (l.panel[0] + 4., l.panel[1] + 4.);
        assert_eq!(l.hit(bg.0, bg.1), None);
        assert!(p.press(bg.0, bg.1, w, h, 26.));
        p.drag(bg.1 + full * 0.2, w, h);
        p.release(bg.0, 0., w, h, &mut fake());
        settle(&mut p);
        assert!(p.open && p.progress() == 1., "20% down stays open");
        assert!(p.press(bg.0, bg.1, w, h, 26.));
        p.drag(bg.1 + full * 0.4, w, h);
        p.release(bg.0, 0., w, h, &mut fake());
        settle(&mut p);
        assert!(!p.open && !p.visible());
        // Cancel restores the state before the press.
        let mut p = opened(w, h);
        let l = p.layout(w, h);
        p.press(l.panel[0] + 4., l.panel[1] + 4., w, h, 26.);
        p.drag(h, w, h);
        p.cancel();
        settle(&mut p);
        assert!(p.open && p.progress() == 1.);
        let mut q = Panel::default();
        q.press(x, h - 2., w, h, 26.);
        q.drag(h - 200., w, h);
        q.cancel();
        settle(&mut q);
        assert!(!q.visible());
        // An outside press closes.
        assert!(p.outside());
        settle(&mut p);
        assert!(!p.visible() && !p.outside());
        // Presses on buttons do not drag.
        let mut p = opened(w, h);
        let l = p.layout(w, h);
        let (bx, by) = centre(l.toggle);
        p.press(bx, by, w, h, 26.);
        assert!(!p.dragging());
        assert!(!p.drag(by + 200., w, h));
        assert_eq!(p.progress(), 1.);
    }

    /// AWL_133.md gate S7.
    #[test]
    fn s7_actions_go_through_the_fake_and_show_actual_state() {
        let (w, h) = (1920., 1080.);
        let mut power = fake();
        let mut p = opened(w, h);
        let click = |p: &mut Panel, r: [f64; 4], power: &mut FakePower| {
            let (x, y) = centre(r);
            assert!(p.press(x, y, w, h, 26.));
            p.release(x, y, w, h, power)
        };
        // Keep awake: one call per click, the actual state shows.
        let l = p.layout(w, h);
        assert_eq!(click(&mut p, l.toggle, &mut power), None);
        assert_eq!(power.calls, vec![true]);
        assert!(p.keep_awake);
        assert_eq!(
            p.view(w, h, 1.).unwrap().awake_detail,
            "Screen and PC stay on"
        );
        assert_eq!(click(&mut p, l.awake, &mut power), None);
        assert_eq!(power.calls, vec![true, false]);
        assert!(!p.keep_awake);
        // A failure keeps the old state and says so.
        power.ok = false;
        click(&mut p, l.awake, &mut power);
        assert_eq!(power.calls, vec![true, false, true]);
        assert!(!p.keep_awake && p.power_error);
        assert_eq!(
            p.view(w, h, 1.).unwrap().awake_detail,
            "Couldn't change power state"
        );
        power.ok = true;
        // Release off the button does nothing.
        let (x, y) = centre(l.awake);
        p.press(x, y, w, h, 26.);
        assert_eq!(p.release(x, l.panel[1] + 2., w, h, &mut power), None);
        assert_eq!(power.calls.len(), 3);
        // Regular does nothing (it is the mode while Awl shows).
        assert_eq!(click(&mut p, l.regular, &mut power), None);
        // No recording: no card, pause/stop not reachable.
        assert!(p.view(w, h, 1.).unwrap().recording.is_none());
        assert!(p.layout(w, h).recording.is_none());
        // Recording: the card appears; pause and stop emit their actions.
        assert!(p.set_recording(Some(Recording {
            elapsed: 65.,
            paused: false
        })));
        assert!(!p.set_recording(Some(Recording {
            elapsed: 65.,
            paused: false
        })));
        // The full depth grew: the panel eases there only through the
        // section; the layout follows the new depth.
        let l = p.layout(w, h);
        let rec = l.recording.unwrap();
        assert_eq!(
            p.view(w, h, 1.).unwrap().recording.unwrap().text,
            "Recording for 1:05"
        );
        assert_eq!(
            click(&mut p, rec.pause, &mut power),
            Some(Action::PauseRecording)
        );
        assert_eq!(
            click(&mut p, rec.stop, &mut power),
            Some(Action::StopRecording)
        );
        assert!(p.set_recording(None));
        assert!(p.view(w, h, 1.).unwrap().recording.is_none());
        // Gaming: the action, and the window is gone at once.
        let l = p.layout(w, h);
        assert_eq!(
            click(&mut p, l.gaming, &mut power),
            Some(Action::SetGaming(true))
        );
        assert!(!p.open && !p.visible() && p.view(w, h, 1.).is_none());
        assert_eq!(power.calls.len(), 3, "only the keep-awake clicks called");
    }

    /// AWL_133.md gate S8.
    #[test]
    fn s8_idle_when_settled() {
        let (w, h) = (1920., 1080.);
        let mut p = Panel::default();
        assert!(!p.advance(1. / 60.) && p.view(w, h, 1.).is_none());
        let mut p = opened(w, h);
        assert!(!p.advance(1. / 60.));
        assert!(p.outside());
        assert!(p.advance(1. / 60.));
        settle(&mut p);
        assert!(!p.advance(1. / 60.));
        // Hover changes report once.
        let mut p = opened(w, h);
        let l = p.layout(w, h);
        assert!(p.set_hover(Some(centre(l.gaming)), w, h));
        assert!(!p.set_hover(Some(centre(l.gaming)), w, h));
        assert_eq!(p.hover, Some(Hit::Gaming));
        assert!(p.set_hover(None, w, h));
    }
}
