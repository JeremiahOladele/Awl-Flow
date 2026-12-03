//! Awl Capture, step 1: screenshots and the review page
//! (AWL_CAPTURE_SCREENSHOTS.md). Pure model: layout in physical pixels,
//! picking, and the review page. The app grabs, crops, saves and draws.
use crate::ui_motion::Ease;

/// `[x0, y0, x1, y1]` in physical pixels of one monitor.
pub type Area = [f32; 4];

/// Windows virtual-key code of Print Screen.
pub const VK_SNAPSHOT: u16 = 0x2C;
/// The smallest region Capture accepts, in pixels per side.
pub const MIN_REGION: f32 = 8.;
/// Seconds for the bar or the review page to slide out of the border.
pub const SLIDE_SECONDS: f64 = 0.32;

/// What the keyboard hook does with a key (AWL_CAPTURE_SCREENSHOTS.md K4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyRoute {
    Pass,
    Block,
    Open,
}
/// Plain Print Screen opens Awl Capture when `enabled`; its release is
/// blocked too so Windows never sees half of it. With Ctrl, Alt, Shift or
/// Win held (`modified`, only asked for Print Screen), or when off, it passes.
pub fn print_screen_route(
    vk: u16,
    down: bool,
    injected: bool,
    enabled: bool,
    modified: impl FnOnce() -> bool,
) -> KeyRoute {
    if vk != VK_SNAPSHOT || injected || !enabled || modified() {
        return KeyRoute::Pass;
    }
    if down {
        KeyRoute::Open
    } else {
        KeyRoute::Block
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Full,
    Window,
    Region,
}
pub const TARGETS: [Target; 3] = [Target::Full, Target::Window, Target::Region];
impl Target {
    pub fn label(self) -> &'static str {
        match self {
            Self::Full => "Full screen",
            Self::Window => "Window",
            Self::Region => "Region",
        }
    }
    pub fn hint(self) -> &'static str {
        match self {
            Self::Full => "The whole screen, Awl included. Esc cancels.",
            Self::Window => "Point at a window and click to take it. Esc cancels.",
            Self::Region => "Drag to draw the area. Drag a corner to adjust. Esc cancels.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Target(Target),
    Capture,
    Close,
    Copy,
    SaveAs,
    Compressor,
    Converter,
    Done,
}
impl Button {
    pub fn label(self) -> &'static str {
        match self {
            Self::Target(t) => t.label(),
            Self::Capture => "Capture",
            Self::Close => "",
            Self::Copy => "Copy",
            Self::SaveAs => "Save as…",
            Self::Compressor => "Compressor",
            Self::Converter => "Converter",
            Self::Done => "Done",
        }
    }
}

pub fn contains(r: Area, x: f32, y: f32) -> bool {
    x >= r[0] && x < r[2] && y >= r[1] && y < r[3]
}

/// The picking bar hanging from the top border (pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    /// Drawn area: from the border's inner edge down (clipped above it).
    pub bounds: Area,
    /// The bar's full shape, which may start above the border while sliding.
    pub shape: Area,
    pub buttons: Vec<(Button, Area)>,
    pub separator: Area,
    pub hint: Area,
    /// Target buttons show their labels (false on narrow screens: icons only).
    pub labels: bool,
}
/// The bar for a `w`×`h` pixel monitor at `scale`, under a top border of
/// `top` DIP, `slide` 0 (hidden behind the border) to 1 (shown).
pub fn bar(w: f32, h: f32, scale: f32, top: f32, slide: f32) -> Bar {
    let s = scale;
    let wd = w / s;
    let wide = 12. + 128. + 4. + 106. + 4. + 102. + 10. + 1. + 10. + 112. + 6. + 40. + 12.;
    let labels = wd - 32. >= wide;
    let widths: [f32; 3] = if labels {
        [128., 106., 102.]
    } else {
        [44., 44., 44.]
    };
    let total = 12. + widths.iter().sum::<f32>() + 8. + 21. + 112. + 6. + 40. + 12.;
    let height = 62.;
    let x0 = (wd - total) / 2.;
    let y0 = top - (1. - slide) * (height + 30. + 8.);
    let mut buttons = Vec::new();
    let mut x = x0 + 12.;
    for (t, width) in TARGETS.iter().zip(widths) {
        buttons.push((Button::Target(*t), [x, y0 + 11., x + width, y0 + 49.]));
        x += width + 4.;
    }
    x += 6.;
    let separator = [x, y0 + 16., x + 1., y0 + 44.];
    x += 11.;
    buttons.push((Button::Capture, [x, y0 + 10., x + 112., y0 + 50.]));
    x += 118.;
    buttons.push((Button::Close, [x, y0 + 11., x + 40., y0 + 49.]));
    let hint_w = (wd - 32.).min(440.);
    let hint = [
        (wd - hint_w) / 2.,
        y0 + height + 8.,
        (wd + hint_w) / 2.,
        y0 + height + 38.,
    ];
    let px = |r: Area| r.map(|v| v * s);
    let _ = h;
    Bar {
        bounds: px([x0, top, x0 + total, (y0 + height).max(top)]),
        shape: px([x0, y0, x0 + total, y0 + height]),
        buttons: buttons.into_iter().map(|(b, r)| (b, px(r))).collect(),
        separator: px(separator),
        hint: px(hint),
        labels,
    }
}

/// The review page hanging from the top border (pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct Review {
    /// Drawn area from the border's inner edge down.
    pub bounds: Area,
    pub shape: Area,
    pub title: Area,
    pub meta: Area,
    /// The preview box and, inside it, the image fitted with its aspect kept.
    pub frame: Area,
    pub image: Area,
    pub buttons: Vec<(Button, Area)>,
    pub separator: Option<Area>,
    pub send_label: Area,
}
/// The review page for an `image` (pixels) on a `w`×`h` pixel monitor.
pub fn review(w: f32, h: f32, scale: f32, top: f32, slide: f32, image: [u32; 2]) -> Review {
    let s = scale;
    let (wd, hd) = (w / s, h / s);
    let page_w = (wd - 32.).min(780.);
    let inner = page_w - 40.;
    let one_row = 92. + 8. + 112. + 29. + 58. + 124. + 8. + 114.;
    let single = inner >= one_row;
    let actions = if single { 40. } else { 88. };
    let fixed = 14. + 40. + 14. + 14. + actions + 18.;
    let box_h = (inner * 9. / 16.).min(hd - top - fixed - 16.).max(40.);
    let height = fixed + box_h;
    let x0 = (wd - page_w) / 2.;
    let y0 = top - (1. - slide) * (height + 8.);
    let (l, r) = (x0 + 20., x0 + page_w - 20.);
    let done = [r - 84., y0 + 17., r, y0 + 51.];
    let title = [l, y0 + 14., done[0] - 12., y0 + 36.];
    let meta = [l, y0 + 36., done[0] - 12., y0 + 54.];
    let frame = [l, y0 + 68., r, y0 + 68. + box_h];
    let ay = frame[3] + 14.;
    let mut buttons = vec![
        (Button::Done, done),
        (Button::Copy, [l, ay, l + 92., ay + 40.]),
        (Button::SaveAs, [l + 100., ay, l + 212., ay + 40.]),
    ];
    let (separator, sx, sy) = if single {
        let x = l + 212. + 14.;
        (Some([x, ay + 6., x + 1., ay + 34.]), x + 15., ay)
    } else {
        (None, l, ay + 48.)
    };
    let send_label = [sx, sy, sx + 58., sy + 40.];
    buttons.push((Button::Compressor, [sx + 58., sy, sx + 182., sy + 40.]));
    buttons.push((Button::Converter, [sx + 190., sy, sx + 304., sy + 40.]));
    let px = |a: Area| a.map(|v| v * s);
    let frame = px(frame);
    // The image at most 1:1, fitted inside the box with its aspect kept.
    let (iw, ih) = (image[0].max(1) as f32, image[1].max(1) as f32);
    let fit = ((frame[2] - frame[0]) / iw)
        .min((frame[3] - frame[1]) / ih)
        .min(1.);
    let (fw, fh) = (iw * fit, ih * fit);
    let (cx, cy) = ((frame[0] + frame[2]) / 2., (frame[1] + frame[3]) / 2.);
    Review {
        bounds: px([x0, top, x0 + page_w, (y0 + height).max(top)]),
        shape: px([x0, y0, x0 + page_w, y0 + height]),
        title: px(title),
        meta: px(meta),
        frame,
        image: [cx - fw / 2., cy - fh / 2., cx + fw / 2., cy + fh / 2.],
        buttons: buttons.into_iter().map(|(b, a)| (b, px(a))).collect(),
        separator: separator.map(px),
        send_label: px(send_label),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pointer {
    Down,
    Move,
    Up,
    Cancel,
    Leave,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Picking,
    Review,
}
/// The taken screenshot as the review page shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shot {
    pub size: [u32; 2],
    /// PNG size on disk; None when saving failed.
    pub bytes: Option<u64>,
    /// A one-line result of the last action ("Copied", "Comes later", …).
    pub note: Option<String>,
}
#[derive(Clone, Copy, Debug)]
enum Drag {
    New([f32; 2]),
    Corner([f32; 2]),
    Move([f32; 2], Area),
}
/// What a pointer event asks the app to do.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub changed: bool,
    /// Take this monitor-relative pixel rectangle of the frozen screen.
    pub take: Option<[i32; 4]>,
    pub close: bool,
    /// A review-page action: Copy, SaveAs, Compressor or Converter.
    pub action: Option<Button>,
}

#[derive(Clone, Debug)]
pub struct Capture {
    /// Monitor size in pixels, DPI scale and the top border in DIP.
    pub size: [f32; 2],
    pub scale: f32,
    pub top: f32,
    pub target: Target,
    pub region: Option<Area>,
    drag: Option<Drag>,
    /// Pickable windows, monitor-relative pixels, topmost first.
    pub windows: Vec<Area>,
    pub pointer: Option<[f32; 2]>,
    pub phase: Phase,
    pub slide: Ease,
    pub shot: Option<Shot>,
}
impl Capture {
    pub fn new(size: [f32; 2], scale: f32, top: f32, windows: Vec<Area>) -> Self {
        let mut slide = Ease::spring(0., SLIDE_SECONDS);
        slide.target(1.);
        Self {
            size,
            scale,
            top,
            target: Target::Region,
            region: None,
            drag: None,
            windows,
            pointer: None,
            phase: Phase::Picking,
            slide,
            shot: None,
        }
    }
    pub fn advance(&mut self, dt: f64) -> bool {
        self.slide.advance(dt)
    }
    pub fn active(&self) -> bool {
        self.slide.active()
    }
    pub fn bar(&self) -> Bar {
        bar(
            self.size[0],
            self.size[1],
            self.scale,
            self.top,
            self.slide.value,
        )
    }
    pub fn review(&self) -> Review {
        let image = self.shot.as_ref().map_or([1, 1], |s| s.size);
        review(
            self.size[0],
            self.size[1],
            self.scale,
            self.top,
            self.slide.value,
            image,
        )
    }
    fn screen(&self) -> Area {
        [0., 0., self.size[0], self.size[1]]
    }
    fn clamp(&self, p: [f32; 2]) -> [f32; 2] {
        [p[0].clamp(0., self.size[0]), p[1].clamp(0., self.size[1])]
    }
    /// The panel (bar or review page) under the point, as a drawn area.
    fn on_panel(&self, x: f32, y: f32) -> bool {
        match self.phase {
            Phase::Picking => contains(self.bar().bounds, x, y),
            Phase::Review => contains(self.review().bounds, x, y),
        }
    }
    fn button_at(&self, x: f32, y: f32) -> Option<Button> {
        let buttons = match self.phase {
            Phase::Picking => self.bar().buttons,
            Phase::Review => self.review().buttons,
        };
        buttons
            .into_iter()
            .find(|(_, r)| contains(*r, x, y))
            .map(|(b, _)| b)
    }
    /// The button under the pointer (for its hover highlight).
    pub fn hovered_button(&self) -> Option<Button> {
        self.pointer.and_then(|[x, y]| self.button_at(x, y))
    }
    /// The topmost listed window under the pointer while picking a window.
    pub fn hovered_window(&self) -> Option<usize> {
        let [x, y] = self.pointer?;
        if self.phase != Phase::Picking || self.target != Target::Window || self.on_panel(x, y) {
            return None;
        }
        self.windows.iter().position(|r| contains(*r, x, y))
    }
    /// What is outlined: the region, the window under the pointer or the screen.
    pub fn selection(&self) -> Option<Area> {
        let s = self.screen();
        match self.target {
            Target::Full => Some(s),
            Target::Region => self.region,
            Target::Window => self.hovered_window().map(|i| {
                let r = self.windows[i];
                [
                    r[0].max(s[0]),
                    r[1].max(s[1]),
                    r[2].min(s[2]),
                    r[3].min(s[3]),
                ]
            }),
        }
    }
    pub fn capture_enabled(&self) -> bool {
        match self.target {
            Target::Full => true,
            Target::Window => false,
            Target::Region => self
                .region
                .is_some_and(|r| r[2] - r[0] >= MIN_REGION && r[3] - r[1] >= MIN_REGION),
        }
    }
    fn take(area: Area) -> [i32; 4] {
        [
            area[0].floor() as i32,
            area[1].floor() as i32,
            area[2].ceil() as i32,
            area[3].ceil() as i32,
        ]
    }
    pub fn escape(&mut self) -> Outcome {
        Outcome {
            changed: true,
            close: true,
            ..Default::default()
        }
    }
    /// Show the review page for a taken screenshot.
    pub fn show_review(&mut self, shot: Shot) {
        self.phase = Phase::Review;
        self.shot = Some(shot);
        self.drag = None;
        self.slide = Ease::spring(0., SLIDE_SECONDS);
        self.slide.target(1.);
    }
    pub fn note(&mut self, note: impl Into<String>) {
        if let Some(shot) = &mut self.shot {
            shot.note = Some(note.into());
        }
    }
    fn hover_state(&self) -> (Option<usize>, Option<Button>) {
        (self.hovered_window(), self.hovered_button())
    }
    pub fn pointer(&mut self, kind: Pointer, x: f32, y: f32) -> Outcome {
        let before = self.hover_state();
        let mut out = Outcome::default();
        self.pointer = (kind != Pointer::Leave).then_some([x, y]);
        match self.phase {
            Phase::Picking => self.picking(kind, x, y, &mut out),
            Phase::Review => {
                if kind == Pointer::Down {
                    match self.button_at(x, y) {
                        Some(Button::Done) => out.close = true,
                        Some(b) => out.action = Some(b),
                        None if !self.on_panel(x, y) => out.close = true,
                        None => {}
                    }
                }
            }
        }
        out.changed |= out.close || out.action.is_some() || self.hover_state() != before;
        out
    }
    fn picking(&mut self, kind: Pointer, x: f32, y: f32, out: &mut Outcome) {
        let p = self.clamp([x, y]);
        match kind {
            Pointer::Down => {
                if self.on_panel(x, y) {
                    match self.button_at(x, y) {
                        Some(Button::Target(t)) => {
                            out.changed = self.target != t;
                            self.target = t;
                        }
                        Some(Button::Capture) if self.capture_enabled() => {
                            out.take = self.selection().map(Self::take);
                        }
                        Some(Button::Close) => out.close = true,
                        _ => {}
                    }
                    return;
                }
                match self.target {
                    Target::Region => {
                        let grip = 12. * self.scale;
                        let corner = self.region.and_then(|r| {
                            [
                                ([r[0], r[1]], [r[2], r[3]]),
                                ([r[2], r[1]], [r[0], r[3]]),
                                ([r[0], r[3]], [r[2], r[1]]),
                                ([r[2], r[3]], [r[0], r[1]]),
                            ]
                            .into_iter()
                            .find(|(c, _)| (c[0] - x).abs() <= grip && (c[1] - y).abs() <= grip)
                            .map(|(_, anchor)| anchor)
                        });
                        self.drag = Some(match (corner, self.region) {
                            (Some(anchor), _) => Drag::Corner(anchor),
                            (None, Some(r)) if contains(r, x, y) => Drag::Move(p, r),
                            _ => {
                                self.region = Some([p[0], p[1], p[0], p[1]]);
                                Drag::New(p)
                            }
                        });
                        out.changed = true;
                    }
                    Target::Window => {
                        out.take = self.selection().map(Self::take);
                    }
                    Target::Full => {}
                }
            }
            Pointer::Move => {
                if let Some(drag) = self.drag {
                    let next = match drag {
                        Drag::New(a) | Drag::Corner(a) => norm(a, p),
                        Drag::Move(grab, from) => {
                            let (w, h) = (from[2] - from[0], from[3] - from[1]);
                            let x0 = (from[0] + p[0] - grab[0]).clamp(0., self.size[0] - w);
                            let y0 = (from[1] + p[1] - grab[1]).clamp(0., self.size[1] - h);
                            [x0, y0, x0 + w, y0 + h]
                        }
                    };
                    out.changed |= self.region != Some(next);
                    self.region = Some(next);
                }
            }
            Pointer::Up | Pointer::Cancel => {
                if let Some(Drag::New(_)) = self.drag.take() {
                    if kind == Pointer::Up && !self.capture_enabled() {
                        self.region = None;
                        out.changed = true;
                    }
                }
            }
            Pointer::Leave => {}
        }
    }
}
fn norm(a: [f32; 2], b: [f32; 2]) -> Area {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[0].max(b[0]),
        a[1].max(b[1]),
    ]
}
/// "1280 × 720" for a pixel size.
pub fn size_text(w: u32, h: u32) -> String {
    format!("{w} × {h}")
}
/// "0.4 MB", "12 MB" or "820 KB" for a file size.
pub fn bytes_text(bytes: u64) -> String {
    let mb = bytes as f64 / 1_048_576.;
    if mb >= 10. {
        format!("{mb:.0} MB")
    } else if mb >= 0.1 {
        format!("{mb:.1} MB")
    } else {
        format!("{} KB", (bytes as f64 / 1024.).ceil().max(1.))
    }
}
/// The review page's second line.
pub fn meta_text(shot: &Shot) -> String {
    if let Some(note) = &shot.note {
        return note.clone();
    }
    let size = size_text(shot.size[0], shot.size[1]);
    match shot.bytes {
        Some(b) => format!(
            "{size} · PNG · {} · saved in Pictures › Screenshots",
            bytes_text(b)
        ),
        None => format!("{size} · couldn't be saved"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn inside(a: Area, b: Area) -> bool {
        a[0] >= b[0] - 0.01 && a[1] >= b[1] - 0.01 && a[2] <= b[2] + 0.01 && a[3] <= b[3] + 0.01
    }
    fn overlap(a: Area, b: Area) -> bool {
        a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
    }
    fn centre(r: Area) -> (f32, f32) {
        ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.)
    }
    const MONITORS: [[f32; 2]; 3] = [[800., 600.], [1920., 1080.], [2560., 1440.]];
    const SCALES: [f32; 4] = [1., 1.25, 1.5, 2.];

    #[test]
    fn print_screen_route_opens_blocks_and_passes() {
        use KeyRoute::*;
        assert_eq!(
            print_screen_route(VK_SNAPSHOT, true, false, true, || false),
            Open
        );
        assert_eq!(
            print_screen_route(VK_SNAPSHOT, false, false, true, || false),
            Block
        );
        assert_eq!(
            print_screen_route(VK_SNAPSHOT, true, false, true, || true),
            Pass
        );
        assert_eq!(
            print_screen_route(VK_SNAPSHOT, false, false, true, || true),
            Pass
        );
        assert_eq!(
            print_screen_route(VK_SNAPSHOT, true, false, false, || false),
            Pass
        );
        assert_eq!(
            print_screen_route(VK_SNAPSHOT, true, true, true, || false),
            Pass
        );
        for vk in [0x41u16, 0x5b, 0x1b, 0x2d] {
            assert_eq!(print_screen_route(vk, true, false, true, || false), Pass);
        }
        // Other keys never ask about modifiers.
        assert_eq!(
            print_screen_route(0x41, true, false, true, || panic!("asked")),
            Pass
        );
    }

    #[test]
    fn bar_fits_below_the_border_centred_without_overlaps() {
        for [w, h] in MONITORS {
            for s in SCALES {
                let b = bar(w, h, s, 12., 1.);
                let screen = [0., 0., w, h];
                assert!(
                    inside(b.bounds, screen) && inside(b.hint, screen),
                    "{w} {s}"
                );
                assert!((b.bounds[1] - 12. * s).abs() < 0.01, "below the border");
                assert_eq!(b.bounds, b.shape, "settled: the whole shape shows");
                assert!(((b.bounds[0] + b.bounds[2]) / 2. - w / 2.).abs() < 0.5);
                assert!(b.hint[1] >= b.bounds[3]);
                let mut parts: Vec<Area> = b.buttons.iter().map(|x| x.1).collect();
                parts.push(b.separator);
                for (i, r) in parts.iter().enumerate() {
                    assert!(inside(*r, b.bounds), "{w} {s} part {i}");
                    for o in &parts[i + 1..] {
                        assert!(!overlap(*r, *o), "{w} {s} overlap");
                    }
                }
                assert_eq!(b.buttons.len(), 5);
            }
        }
        assert!(bar(1920., 1080., 1., 12., 1.).labels);
        assert!(
            !bar(800., 600., 2., 12., 1.).labels,
            "icons only when narrow"
        );
        // Hidden: nothing below the border.
        let hidden = bar(1920., 1080., 1., 12., 0.);
        assert!(hidden.shape[3] <= 12. && hidden.bounds[3] - hidden.bounds[1] <= 0.01);
    }

    #[test]
    fn review_fits_and_keeps_the_aspect() {
        for [w, h] in MONITORS {
            for s in SCALES {
                for image in [[1280, 720], [400, 900], [2560, 1440], [20, 10]] {
                    let r = review(w, h, s, 12., 1., image);
                    let screen = [0., 0., w, h];
                    assert!(inside(r.bounds, screen), "{w} {s} {image:?}");
                    assert!((r.bounds[1] - 12. * s).abs() < 0.01);
                    let mut parts: Vec<Area> = r.buttons.iter().map(|x| x.1).collect();
                    parts.extend([r.title, r.meta, r.frame, r.send_label]);
                    parts.extend(r.separator);
                    for (i, p) in parts.iter().enumerate() {
                        assert!(inside(*p, r.bounds), "{w} {s} part {i}");
                        for o in &parts[i + 1..] {
                            assert!(!overlap(*p, *o), "{w} {s} {image:?} overlap {i}");
                        }
                    }
                    assert!(inside(r.image, r.frame));
                    let (fw, fh) = (r.image[2] - r.image[0], r.image[3] - r.image[1]);
                    let ratio = image[0] as f32 / image[1] as f32;
                    assert!((fw - fh * ratio).abs() <= 1., "aspect {image:?}");
                    assert!(fw <= image[0] as f32 + 0.01, "never enlarged");
                }
            }
        }
    }

    fn capture() -> Capture {
        let mut c = Capture::new(
            [1920., 1080.],
            1.,
            12.,
            vec![[100., 200., 900., 800.], [50., 150., 1000., 900.]],
        );
        c.slide = Ease::new(1., 0.);
        c
    }

    #[test]
    fn region_drag_new_corner_move_and_clamp() {
        let mut c = capture();
        assert_eq!(c.target, Target::Region);
        assert!(!c.capture_enabled());
        c.pointer(Pointer::Down, 600., 500.);
        c.pointer(Pointer::Move, 400., 300.);
        c.pointer(Pointer::Up, 400., 300.);
        assert_eq!(c.region, Some([400., 300., 600., 500.]), "normalised");
        assert!(c.capture_enabled());
        // Each corner resizes from the opposite one.
        for (corner, to, expect) in [
            ([400., 300.], [350., 250.], [350., 250., 600., 500.]),
            ([600., 250.], [700., 200.], [350., 200., 700., 500.]),
            ([350., 500.], [300., 600.], [300., 200., 700., 600.]),
            ([700., 600.], [800., 650.], [300., 200., 800., 650.]),
        ] {
            c.pointer(Pointer::Down, corner[0] + 3., corner[1] - 3.);
            c.pointer(Pointer::Move, to[0], to[1]);
            c.pointer(Pointer::Up, to[0], to[1]);
            assert_eq!(c.region, Some(expect), "corner {corner:?}");
        }
        // Move, clamped to the monitor.
        c.pointer(Pointer::Down, 500., 400.);
        c.pointer(Pointer::Move, 5000., -5000.);
        c.pointer(Pointer::Up, 5000., -5000.);
        assert_eq!(c.region, Some([1420., 0., 1920., 450.]));
        // A new box outside, clamped to the screen.
        c.pointer(Pointer::Down, 100., 900.);
        c.pointer(Pointer::Move, -50., 5000.);
        c.pointer(Pointer::Up, -50., 5000.);
        assert_eq!(c.region, Some([0., 900., 100., 1080.]));
        // A click (tiny box) leaves no region; Capture is disabled.
        c.pointer(Pointer::Down, 300., 700.);
        c.pointer(Pointer::Up, 304., 703.);
        assert_eq!(c.region, None);
        assert!(!c.capture_enabled());
        // 8 x 8 is enough.
        c.pointer(Pointer::Down, 300., 700.);
        c.pointer(Pointer::Move, 308., 708.);
        c.pointer(Pointer::Up, 308., 708.);
        assert!(c.capture_enabled());
        // Capture takes the region, in whole pixels.
        let (x, y) = centre(button(&c, Button::Capture));
        let out = c.pointer(Pointer::Down, x, y);
        assert_eq!(out.take, Some([300, 700, 308, 708]));
    }

    fn button(c: &Capture, b: Button) -> Area {
        let list = match c.phase {
            Phase::Picking => c.bar().buttons,
            Phase::Review => c.review().buttons,
        };
        list.into_iter().find(|x| x.0 == b).unwrap().1
    }

    #[test]
    fn window_pick_takes_the_topmost_window_under_the_point() {
        let mut c = capture();
        let (x, y) = centre(button(&c, Button::Target(Target::Window)));
        c.pointer(Pointer::Down, x, y);
        c.pointer(Pointer::Up, x, y);
        assert_eq!(c.target, Target::Window);
        c.pointer(Pointer::Move, 120., 500.);
        assert_eq!(c.hovered_window(), Some(0), "topmost first");
        c.pointer(Pointer::Move, 60., 160.);
        assert_eq!(c.hovered_window(), Some(1));
        c.pointer(Pointer::Move, 1500., 1000.);
        assert_eq!(c.hovered_window(), None);
        assert_eq!(c.pointer(Pointer::Down, 1500., 1000.).take, None);
        let out = c.pointer(Pointer::Down, 120., 500.);
        assert_eq!(out.take, Some([100, 200, 900, 800]));
        // A window partly off the monitor is cropped to it.
        c.windows = vec![[-100., -50., 300., 400.]];
        assert_eq!(
            c.pointer(Pointer::Down, 10., 10.).take,
            Some([0, 0, 300, 400])
        );
    }

    #[test]
    fn full_screen_close_escape_and_bar_clicks() {
        let mut c = capture();
        let (x, y) = centre(button(&c, Button::Target(Target::Full)));
        c.pointer(Pointer::Down, x, y);
        assert_eq!(c.target, Target::Full);
        assert!(c.region.is_none(), "a bar click never draws a region");
        assert_eq!(c.pointer(Pointer::Down, 900., 700.).take, None);
        let (x, y) = centre(button(&c, Button::Capture));
        assert_eq!(
            c.pointer(Pointer::Down, x, y).take,
            Some([0, 0, 1920, 1080])
        );
        let (x, y) = centre(button(&c, Button::Close));
        assert!(c.pointer(Pointer::Down, x, y).close);
        assert!(c.escape().close);
        // Region mode: a press on the bar's empty part draws nothing.
        let mut c = capture();
        let b = c.bar();
        c.pointer(Pointer::Down, b.separator[0], b.separator[1]);
        assert!(c.region.is_none());
    }

    #[test]
    fn review_buttons_done_and_outside_close() {
        let mut c = capture();
        c.show_review(Shot {
            size: [1280, 720],
            bytes: Some(400_000),
            note: None,
        });
        c.slide = Ease::new(1., 0.);
        for b in [
            Button::Copy,
            Button::SaveAs,
            Button::Compressor,
            Button::Converter,
        ] {
            let (x, y) = centre(button(&c, b));
            let out = c.pointer(Pointer::Down, x, y);
            assert_eq!(out.action, Some(b));
            assert!(!out.close);
        }
        let r = c.review();
        let out = c.pointer(Pointer::Down, r.frame[0] + 5., r.frame[1] + 5.);
        assert!(!out.close && out.action.is_none(), "inside the page");
        let (x, y) = centre(button(&c, Button::Done));
        assert!(c.pointer(Pointer::Down, x, y).close);
        assert!(c.pointer(Pointer::Down, 5., 1070.).close, "outside");
        assert!(c.escape().close);
        assert_eq!(
            meta_text(c.shot.as_ref().unwrap()),
            "1280 × 720 · PNG · 0.4 MB · saved in Pictures › Screenshots"
        );
        c.note("Copied to the clipboard");
        assert_eq!(
            meta_text(c.shot.as_ref().unwrap()),
            "Copied to the clipboard"
        );
    }

    #[test]
    fn slide_settles_and_hover_reports_changes() {
        let mut c = Capture::new([1920., 1080.], 1., 12., Vec::new());
        assert_eq!(c.slide.value, 0.);
        let mut t = 0.;
        while c.advance(1. / 60.) {
            t += 1. / 60.;
            assert!(t < 2., "settles");
        }
        assert_eq!(c.slide.value, 1.);
        assert!(!c.active());
        let (x, y) = centre(button(&c, Button::Capture));
        assert!(c.pointer(Pointer::Move, x, y).changed, "hover on a button");
        assert!(!c.pointer(Pointer::Move, x + 1., y).changed, "same button");
        assert_eq!(bytes_text(500), "1 KB");
        assert_eq!(bytes_text(12 * 1_048_576), "12 MB");
    }
}
