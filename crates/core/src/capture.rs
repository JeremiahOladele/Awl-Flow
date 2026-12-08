//! Awl Capture (AWL_CAPTURE_SCREENSHOTS.md): screenshots, recording and the
//! review page. Pure model: layout in physical pixels, picking, the
//! recording pill, quality sizes and frame conversion. The app grabs,
//! records, saves and draws.
use crate::ui_motion::Ease;

/// `[x0, y0, x1, y1]` in physical pixels of one monitor.
pub type Area = [f32; 4];

/// The one runtime border section Awl Capture shapes (AWL_CAPTURE_ATTACHED.md).
pub const SECTION_ID: &str = "__awl_capture";
/// Its corner radius (DIP).
pub const SECTION_RADIUS: f64 = 20.;
/// How far above the screen the placed section starts (DIP), so it joins
/// the top border like an attached section.
pub const SECTION_ABOVE: f64 = 40.;

/// Reserve the (closed) capture section at the front of a monitor's
/// sections, like the topdash (end-relative indices unchanged).
pub fn reserve(sections: &mut Vec<crate::Section>) {
    if !sections.iter().any(|s| s.id == SECTION_ID) {
        sections.insert(
            0,
            crate::Section {
                id: SECTION_ID.into(),
                edge: crate::Edge::Top,
                from: 0.,
                to: 2.,
                depth: 0.,
                corner_radius: SECTION_RADIUS,
                label: String::new(),
            },
        );
    }
}

/// Windows virtual-key code of Print Screen.
pub const VK_SNAPSHOT: u16 = 0x2C;
/// The smallest region Capture accepts, in pixels per side.
pub const MIN_REGION: f32 = 8.;
/// Seconds for the bar or the review page to slide out of the border.
pub const SLIDE_SECONDS: f64 = 0.32;
/// Seconds the pill stays expanded after the start or after the pointer leaves.
pub const PILL_SECONDS: f64 = 3.;
/// Standard recording heights offered up to the monitor's height.
pub const QUALITIES: [u32; 8] = [144, 240, 360, 480, 720, 1080, 1440, 2160];
/// Widest video the encoder is given.
pub const MAX_VIDEO_WIDTH: u32 = 4096;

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
pub enum Mode {
    Screenshot,
    Record,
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
    pub fn record_hint(self) -> &'static str {
        match self {
            Self::Full => "Records the whole screen, Awl included. Esc cancels.",
            Self::Window => "Click a window to record its area. Esc cancels.",
            Self::Region => "Drag to draw the area, then Record. Esc cancels.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Mode(Mode),
    Target(Target),
    Capture,
    Record,
    Quality,
    Mic,
    QualityItem(u32),
    Close,
    Copy,
    SaveAs,
    Compressor,
    Converter,
    Done,
    Play,
    Pause,
    Stop,
    /// The review player's seek bar.
    Seek,
}
impl Button {
    pub fn label(self) -> &'static str {
        match self {
            Self::Mode(Mode::Screenshot) => "Screenshot",
            Self::Mode(Mode::Record) => "Record",
            Self::Target(t) => t.label(),
            Self::Capture => "Capture",
            Self::Record => "Record",
            Self::Mic => "Mic",
            Self::Quality | Self::QualityItem(_) | Self::Close | Self::Play | Self::Seek => "",
            Self::Copy => "Copy",
            Self::SaveAs => "Save as…",
            Self::Compressor => "Compressor",
            Self::Converter => "Converter",
            Self::Done => "Done",
            Self::Pause => "Pause",
            Self::Stop => "Stop",
        }
    }
}

pub fn contains(r: Area, x: f32, y: f32) -> bool {
    x >= r[0] && x < r[2] && y >= r[1] && y < r[3]
}

/// Recording heights for a monitor `height` pixels tall: the standard
/// heights below it, then its own height. Ascending, no duplicates.
pub fn qualities(height: u32) -> Vec<u32> {
    let mut list: Vec<u32> = QUALITIES.into_iter().filter(|q| *q < height).collect();
    list.push(height);
    list
}
/// 1080p, or the monitor's own height when that is smaller.
pub fn default_quality(list: &[u32]) -> u32 {
    list.iter()
        .copied()
        .find(|q| *q == 1080)
        .unwrap_or_else(|| list.last().copied().unwrap_or(1080).min(1080))
}
/// The video size for an `area` (pixels) at `quality`: the area's aspect,
/// never enlarged, even sides, at most `MAX_VIDEO_WIDTH` wide.
pub fn output_size(area: [u32; 2], quality: u32) -> [u32; 2] {
    let (aw, ah) = (area[0].max(2) as f64, area[1].max(2) as f64);
    let mut scale = (quality as f64 / ah).min(1.);
    if aw * scale > MAX_VIDEO_WIDTH as f64 {
        scale = MAX_VIDEO_WIDTH as f64 / aw;
    }
    let even = |v: f64| ((v.round() as u32) & !1).max(2);
    let w = even(aw * scale).min(area[0].max(2) & !1).max(2);
    let h = even(ah * scale).min(area[1].max(2) & !1).max(2);
    [w, h]
}

enum Slot {
    B(Button, f32, f32),
    Sep,
}
fn slots_width(slots: &[Slot], labels: bool) -> f32 {
    let mut w = 24.;
    let mut last_button = false;
    for s in slots {
        match s {
            Slot::B(_, l, i) => {
                if last_button {
                    w += 4.;
                }
                w += if labels { *l } else { *i };
                last_button = true;
            }
            Slot::Sep => {
                w += 21.;
                last_button = false;
            }
        }
    }
    w
}
/// Place `slots` from `x`, buttons on the row starting at `y`.
fn place(
    slots: &[Slot],
    labels: bool,
    mut x: f32,
    y: f32,
    buttons: &mut Vec<(Button, Area)>,
    seps: &mut Vec<Area>,
) {
    x += 12.;
    let mut last_button = false;
    for s in slots {
        match s {
            Slot::B(b, l, i) => {
                if last_button {
                    x += 4.;
                }
                let width = if labels { *l } else { *i };
                let primary = matches!(b, Button::Capture | Button::Record);
                let (t, bottom) = if primary { (10., 50.) } else { (11., 49.) };
                buttons.push((*b, [x, y + t, x + width, y + bottom]));
                x += width;
                last_button = true;
            }
            Slot::Sep => {
                seps.push([x + 10., y + 16., x + 11., y + 44.]);
                x += 21.;
                last_button = false;
            }
        }
    }
}

/// The picking bar hanging from the top border (pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    /// Drawn area: from the border's inner edge down (clipped above it).
    pub bounds: Area,
    /// The bar's full shape, which may start above the border while sliding.
    pub shape: Area,
    pub buttons: Vec<(Button, Area)>,
    /// The separator before the primary button (or after the mode switch).
    pub separator: Area,
    pub separators: Vec<Area>,
    pub hint: Area,
    /// Buttons show their labels (false on narrow screens: icons only).
    pub labels: bool,
    /// 1; 2 when even icons do not fit on one row; 3 on the narrowest.
    pub rows: u32,
}
/// The Screenshot-mode bar under 12 DIP side borders (step 1's call).
pub fn bar(w: f32, h: f32, scale: f32, top: f32, slide: f32) -> Bar {
    bar_in(w, h, scale, top, slide, Mode::Screenshot, 12.)
}
/// The bar for a `w`×`h` pixel monitor at `scale`, hanging from the line
/// `top` DIP down, `slide` 0 (hidden behind the border) to 1 (shown). It
/// stays 8 DIP inside side borders of `side` DIP (the larger of left and
/// right), centred on the monitor.
pub fn bar_in(w: f32, h: f32, scale: f32, top: f32, slide: f32, mode: Mode, side: f32) -> Bar {
    let s = scale;
    let wd = w / s;
    let _ = h;
    let modes = [
        Slot::B(Button::Mode(Mode::Screenshot), 124., 44.),
        Slot::B(Button::Mode(Mode::Record), 100., 44.),
    ];
    let targets = [
        Slot::B(Button::Target(Target::Full), 128., 44.),
        Slot::B(Button::Target(Target::Window), 106., 44.),
        Slot::B(Button::Target(Target::Region), 102., 44.),
    ];
    let mut options = Vec::new();
    if mode == Mode::Record {
        options.push(Slot::B(Button::Quality, 100., 72.));
        options.push(Slot::B(Button::Mic, 96., 44.));
    }
    let primary = if mode == Mode::Record {
        Button::Record
    } else {
        Button::Capture
    };
    let head = || -> Vec<Slot> {
        let mut v: Vec<Slot> = modes.iter().map(copy).collect();
        v.push(Slot::Sep);
        v.extend(targets.iter().map(copy));
        v
    };
    let tail = || -> Vec<Slot> {
        let mut v: Vec<Slot> = options.iter().map(copy).collect();
        if !v.is_empty() {
            v.push(Slot::Sep);
        }
        v.push(Slot::B(primary, 112., 112.));
        v
    };
    let mut single = head();
    single.push(Slot::Sep);
    single.extend(tail());
    single.push(Slot::B(Button::Close, 40., 40.));
    let mut first2 = head();
    first2.push(Slot::B(Button::Close, 40., 40.));
    let mut first3: Vec<Slot> = modes.iter().map(copy).collect();
    first3.push(Slot::Sep);
    first3.push(Slot::B(Button::Close, 40., 40.));
    let second3: Vec<Slot> = targets.iter().map(copy).collect();
    let room = wd - 2. * side - 16.;
    let (labels, rows): (bool, Vec<Vec<Slot>>) = if slots_width(&single, true) <= room {
        (true, vec![single])
    } else if slots_width(&single, false) <= room {
        (false, vec![single])
    } else if slots_width(&first2, false).max(slots_width(&tail(), false)) <= room {
        (false, vec![first2, tail()])
    } else {
        (false, vec![first3, second3, tail()])
    };
    let row_h = 48.;
    let height = 62. + (rows.len() as f32 - 1.) * row_h;
    let y0 = top - (1. - slide) * (height + 30. + 8.);
    let total = rows
        .iter()
        .map(|r| slots_width(r, labels))
        .fold(0., f32::max);
    let x0 = (wd - total) / 2.;
    let mut buttons = Vec::new();
    let mut seps = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let rw = slots_width(row, labels);
        place(
            row,
            labels,
            x0 + (total - rw) / 2.,
            y0 + i as f32 * row_h,
            &mut buttons,
            &mut seps,
        );
    }
    // The separator before the primary button.
    let primary_at = buttons
        .iter()
        .find(|b| b.0 == primary)
        .map_or([0.; 4], |b| b.1);
    let separator = seps
        .iter()
        .copied()
        .rfind(|r| r[0] < primary_at[0] && r[1] < primary_at[3] && r[3] > primary_at[1])
        .unwrap_or(seps[0]);
    let hint_w = room.min(440.);
    let hint = [
        (wd - hint_w) / 2.,
        y0 + height + 8.,
        (wd + hint_w) / 2.,
        y0 + height + 38.,
    ];
    let px = |r: Area| r.map(|v| v * s);
    Bar {
        bounds: px([x0, top, x0 + total, (y0 + height).max(top)]),
        shape: px([x0, y0, x0 + total, y0 + height]),
        buttons: buttons.into_iter().map(|(b, r)| (b, px(r))).collect(),
        separator: px(separator),
        separators: seps.into_iter().map(px).collect(),
        hint: px(hint),
        labels,
        rows: rows.len() as u32,
    }
}
fn copy(s: &Slot) -> Slot {
    match s {
        Slot::B(b, l, i) => Slot::B(*b, *l, *i),
        Slot::Sep => Slot::Sep,
    }
}

/// The open quality list under the quality button (pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
    pub bounds: Area,
    /// Highest quality first.
    pub items: Vec<(Button, Area)>,
}
pub fn menu(bar: &Bar, w: f32, scale: f32, list: &[u32]) -> Option<Menu> {
    let s = scale;
    let button = bar.buttons.iter().find(|b| b.0 == Button::Quality)?.1;
    // Wide enough for "1440p (screen)" and its check mark.
    let mw = (button[2] - button[0]).max(150. * s);
    let x0 = button[0].min(w - mw).max(0.);
    let y0 = bar.shape[3] + 8. * s;
    let row = 30. * s;
    let pad = 6. * s;
    let items = list
        .iter()
        .rev()
        .enumerate()
        .map(|(i, q)| {
            let y = y0 + pad + i as f32 * row;
            (
                Button::QualityItem(*q),
                [x0 + pad, y, x0 + mw - pad, y + row],
            )
        })
        .collect::<Vec<_>>();
    Some(Menu {
        bounds: [x0, y0, x0 + mw, y0 + 2. * pad + list.len() as f32 * row],
        items,
    })
}

/// The player controls under a recording's preview (pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct Transport {
    pub play: Area,
    /// The seek bar's hit area (the whole row height); the track is drawn
    /// along its middle.
    pub seek: Area,
    pub time: Area,
}
/// The review page hanging from the top border (pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct Review {
    /// Drawn area from the attach line down.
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
    /// Action buttons show their labels (false: icons only, narrow screens).
    pub labels: bool,
    /// Play/pause, seek bar and time, for recordings.
    pub transport: Option<Transport>,
}
/// Action rows: one row with labels, two rows with labels, one row of icons.
const REVIEW_ONE_ROW: f32 = 92. + 8. + 112. + 29. + 58. + 124. + 8. + 114.;
const REVIEW_TWO_ROWS: f32 = 304.;
fn review_fixed(inner: f32, video: bool) -> f32 {
    let actions = if !(REVIEW_TWO_ROWS..REVIEW_ONE_ROW).contains(&inner) {
        40.
    } else {
        88.
    };
    14. + 40. + 14. + 14. + actions + 18. + if video { 44. } else { 0. }
}
fn review_page_width(wd: f32, side: f32) -> f32 {
    (wd - 2. * side - 16.).min(780.)
}
/// The smallest the review page gets (DIP): its preview box at 40 DIP.
pub fn review_min_height(w: f32, scale: f32, side: f32, video: bool) -> f32 {
    review_fixed(review_page_width(w / scale, side) - 40., video) + 40.
}
/// The screenshot review page under 12 DIP borders (step 1's call).
pub fn review(w: f32, h: f32, scale: f32, top: f32, slide: f32, image: [u32; 2]) -> Review {
    review_in(w, h, scale, top, slide, image, 12., 12., false)
}
/// The review page for an `image` (pixels) on a `w`×`h` pixel monitor,
/// hanging from the line `top` DIP down, inside side borders of `side` DIP
/// and above a bottom border of `bottom` DIP. `video` adds the player row.
#[allow(clippy::too_many_arguments)]
pub fn review_in(
    w: f32,
    h: f32,
    scale: f32,
    top: f32,
    slide: f32,
    image: [u32; 2],
    side: f32,
    bottom: f32,
    video: bool,
) -> Review {
    let s = scale;
    let (wd, hd) = (w / s, h / s);
    let page_w = review_page_width(wd, side);
    let inner = page_w - 40.;
    let fixed = review_fixed(inner, video);
    let box_h = (inner * 9. / 16.)
        .min(hd - bottom - top - fixed - 16.)
        .max(40.);
    let height = fixed + box_h;
    let x0 = (wd - page_w) / 2.;
    let y0 = top - (1. - slide) * (height + 8.);
    let (l, r) = (x0 + 20., x0 + page_w - 20.);
    let close = [r - 36., y0 + 17., r, y0 + 51.];
    let done = [close[0] - 92., y0 + 17., close[0] - 8., y0 + 51.];
    let title = [l, y0 + 14., done[0] - 12., y0 + 36.];
    let meta = [l, y0 + 36., done[0] - 12., y0 + 54.];
    let frame = [l, y0 + 68., r, y0 + 68. + box_h];
    let transport = video.then(|| {
        let (t, b) = (frame[3] + 8., frame[3] + 44.);
        Transport {
            play: [l, t, l + 36., b],
            seek: [l + 46., t, r - 120., b],
            time: [r - 110., t, r, b],
        }
    });
    let ay = transport.as_ref().map_or(frame[3], |t| t.play[3]) + 14.;
    let mut buttons = vec![(Button::Close, close), (Button::Done, done)];
    let labels = inner >= REVIEW_TWO_ROWS;
    let (separator, sx, sy, send_w) = if inner >= REVIEW_ONE_ROW {
        buttons.push((Button::Copy, [l, ay, l + 92., ay + 40.]));
        buttons.push((Button::SaveAs, [l + 100., ay, l + 212., ay + 40.]));
        let x = l + 212. + 14.;
        (Some([x, ay + 6., x + 1., ay + 34.]), x + 15., ay, 58.)
    } else if labels {
        buttons.push((Button::Copy, [l, ay, l + 92., ay + 40.]));
        buttons.push((Button::SaveAs, [l + 100., ay, l + 212., ay + 40.]));
        (None, l, ay + 48., 58.)
    } else {
        buttons.push((Button::Copy, [l, ay, l + 44., ay + 40.]));
        buttons.push((Button::SaveAs, [l + 52., ay, l + 96., ay + 40.]));
        let x = l + 96. + 14.;
        (Some([x, ay + 6., x + 1., ay + 34.]), x + 15., ay, 0.)
    };
    let send_label = [sx, sy, sx + send_w, sy + 40.];
    let (cw, vw, gap) = if labels {
        (124., 114., 8.)
    } else {
        (44., 44., 8.)
    };
    let cx = sx + send_w;
    buttons.push((Button::Compressor, [cx, sy, cx + cw, sy + 40.]));
    buttons.push((
        Button::Converter,
        [cx + cw + gap, sy, cx + cw + gap + vw, sy + 40.],
    ));
    let px = |a: Area| a.map(|v| v * s);
    let frame = px(frame);
    // The image at most 1:1, fitted inside the box with its aspect kept.
    let (iw, ih) = (image[0].max(1) as f32, image[1].max(1) as f32);
    let fit = ((frame[2] - frame[0]) / iw)
        .min((frame[3] - frame[1]) / ih)
        .min(1.);
    let (fw, fh) = (iw * fit, ih * fit);
    let (fx, fy) = ((frame[0] + frame[2]) / 2., (frame[1] + frame[3]) / 2.);
    let image = [fx - fw / 2., fy - fh / 2., fx + fw / 2., fy + fh / 2.];
    let transport = transport.map(|t| Transport {
        play: px(t.play),
        seek: px(t.seek),
        time: px(t.time),
    });
    let mut buttons: Vec<(Button, Area)> = buttons.into_iter().map(|(b, a)| (b, px(a))).collect();
    if let Some(t) = &transport {
        // The preview itself plays and pauses; so does the button.
        buttons.insert(0, (Button::Play, image));
        buttons.push((Button::Play, t.play));
        buttons.push((Button::Seek, t.seek));
    }
    Review {
        bounds: px([x0, top, x0 + page_w, (y0 + height).max(top)]),
        shape: px([x0, y0, x0 + page_w, y0 + height]),
        title: px(title),
        meta: px(meta),
        frame,
        image,
        buttons,
        separator: separator.map(px),
        send_label: px(send_label),
        labels,
        transport,
    }
}

/// The recording report (pill) hanging from the top border at the top
/// right (pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct PillLayout {
    pub bounds: Area,
    /// AWL_120 D2: the inner pill (fill + thin outline) inside the section,
    /// `PILL_INSET` DIP in from its bounds; it holds everything else.
    pub inner: Area,
    pub dot: Area,
    pub title: Area,
    pub detail: Area,
    /// Pause and Stop, only when expanded.
    pub buttons: Vec<(Button, Area)>,
}
/// DIP the inner pill sits inside the pill's section.
pub const PILL_INSET: f32 = 4.;
/// The largest the pill gets, in DIP (one row).
pub const PILL_SIZE: [f32; 2] = [300., 56.];
/// DIP a pill press must move before it drags the pill.
pub const PILL_DEAD_ZONE: f32 = 6.;
/// A pill released this close (DIP) to its corner glides home.
pub const PILL_SNAP: f32 = 48.;
/// DIP the corner section reaches past the right screen edge (joins the
/// right border as the part above the screen joins the top border).
pub const CORNER_OVER: f64 = 40.;
/// The pill for a monitor `w` pixels wide, in the top-right corner (0.6.0,
/// owner): hanging from the line `top` DIP down, its right end on the
/// inner edge of a right border of `right` DIP, staying in the right half
/// (narrow screens: Pause and Stop on a second row).
fn inset(a: Area) -> Area {
    [
        a[0] + PILL_INSET,
        a[1] + PILL_INSET,
        a[2] - PILL_INSET,
        a[3] - PILL_INSET,
    ]
}
pub fn pill(w: f32, scale: f32, right: f32, top: f32, expanded: bool) -> PillLayout {
    let s = scale;
    let wd = w / s;
    let x1 = wd - right;
    let px = |a: Area| a.map(|v| v * s);
    if !expanded {
        let x0 = x1 - 48.;
        return PillLayout {
            bounds: px([x0, top, x1, top + 40.]),
            inner: px(inset([x0, top, x1, top + 40.])),
            dot: px([x0 + 17., top + 13., x0 + 31., top + 27.]),
            title: px([x0, top, x0, top]),
            detail: px([x0, top, x0, top]),
            buttons: Vec::new(),
        };
    }
    let width = (wd / 2. - right).clamp(120., PILL_SIZE[0]);
    let x0 = x1 - width;
    let two_rows = width < 236.;
    let text_r = if two_rows { x1 - 12. } else { x1 - 100. };
    let (by, height) = if two_rows {
        (top + 54., 98.)
    } else {
        (top + 10., PILL_SIZE[1])
    };
    PillLayout {
        bounds: px([x0, top, x1, top + height]),
        inner: px(inset([x0, top, x1, top + height])),
        dot: px([x0 + 16., top + 21., x0 + 30., top + 35.]),
        title: px([x0 + 42., top + 8., text_r, top + 29.]),
        detail: px([x0 + 42., top + 29., text_r, top + 48.]),
        buttons: vec![
            (Button::Pause, px([x1 - 92., by, x1 - 54., by + 36.])),
            (Button::Stop, px([x1 - 48., by, x1 - 10., by + 36.])),
        ],
    }
}

/// The pill's state while recording. Times are seconds since the start on
/// the wall clock (pauses included).
#[derive(Clone, Debug, PartialEq)]
pub struct Pill {
    pub expanded: bool,
    pub paused: bool,
    pub hovered: bool,
    /// Seconds since the start, as last told by `set_clock`.
    pub clock: f64,
    collapse_at: Option<f64>,
    /// Recorded seconds (pauses left out) and bytes on disk, for the text.
    pub elapsed: f64,
    pub bytes: u64,
}
impl Pill {
    fn new() -> Self {
        Self {
            expanded: true,
            paused: false,
            hovered: false,
            clock: 0.,
            collapse_at: Some(PILL_SECONDS),
            elapsed: 0.,
            bytes: 0,
        }
    }
    /// "Recording started" for the first 3 s, then "Recording" or "Paused".
    pub fn title(&self) -> &'static str {
        if self.paused {
            "Paused"
        } else if self.clock < PILL_SECONDS {
            "Recording started"
        } else {
            "Recording"
        }
    }
    pub fn detail(&self) -> String {
        pill_detail(self.elapsed, self.bytes)
    }
    /// Ticks are wanted only while expanded (time and size are showing).
    pub fn wants_ticks(&self) -> bool {
        self.expanded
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
/// The pointer's look over the overlay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cursor {
    #[default]
    Arrow,
    Move,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Picking,
    Recording,
    Review,
}
/// The taken screenshot or recording as the review page shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shot {
    pub size: [u32; 2],
    /// Size on disk; None when saving failed.
    pub bytes: Option<u64>,
    /// A one-line result of the last action ("Copied", "Comes later", …).
    pub note: Option<String>,
    /// A recording: its length in milliseconds.
    pub video: Option<u64>,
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
    /// Start recording this monitor-relative pixel rectangle.
    pub record: Option<[i32; 4]>,
    pub close: bool,
    /// A review-page action: Copy, SaveAs, Compressor, Converter or Play.
    pub action: Option<Button>,
    /// The quality or the microphone changed (to be saved).
    pub prefs: bool,
    /// Pause (true) or resume (false) the recording.
    pub pause: Option<bool>,
    pub stop: bool,
    /// Review player: play (true) or pause (false).
    pub play: Option<bool>,
    /// Review player: seek to this many seconds.
    pub seek: Option<f64>,
}

/// The review player's state as drawn (position in quarter seconds).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Playback {
    pub playing: bool,
    pub position: f64,
    pub duration: f64,
}
impl Playback {
    /// The played share, 0..=1.
    pub fn fraction(&self) -> f32 {
        if self.duration <= 0. {
            0.
        } else {
            (self.position / self.duration).clamp(0., 1.) as f32
        }
    }
}
/// "0:12 / 0:42".
pub fn play_text(p: &Playback) -> String {
    format!("{} / {}", clock_text(p.position), clock_text(p.duration))
}
/// The pill as drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct PillView {
    pub layout: PillLayout,
    pub expanded: bool,
    pub paused: bool,
    pub title: &'static str,
    pub detail: String,
}
/// Everything the border's capture section draws (AWL_CAPTURE_ATTACHED.md);
/// compared to decide repaints. Pixels of the monitor.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub scale: f32,
    /// The attach line: nothing is drawn above it (it is border or topdash).
    pub clip_top: f32,
    pub phase: Phase,
    pub mode: Mode,
    pub target: Target,
    pub quality: u32,
    pub mic: bool,
    pub enabled: bool,
    pub menu_open: bool,
    pub hovered: Option<Button>,
    pub bar: Option<Bar>,
    pub review: Option<Review>,
    pub shot: Option<Shot>,
    pub pill: Option<PillView>,
    pub play: Option<Playback>,
}

#[derive(Clone, Debug)]
pub struct Capture {
    /// Monitor size in pixels, DPI scale and the borders in DIP.
    pub size: [f32; 2],
    pub scale: f32,
    pub top: f32,
    pub left: f32,
    pub right: f32,
    pub bottom: f32,
    /// How far (DIP) the open topdash pushes the section down (0: none).
    pub ride: f32,
    pub mode: Mode,
    pub target: Target,
    pub region: Option<Area>,
    drag: Option<Drag>,
    /// Pickable windows, monitor-relative pixels, topmost first.
    pub windows: Vec<Area>,
    pub pointer: Option<[f32; 2]>,
    pub phase: Phase,
    pub slide: Ease,
    pub shot: Option<Shot>,
    pub qualities: Vec<u32>,
    pub quality: u32,
    pub mic: bool,
    pub menu_open: bool,
    pub pill: Pill,
    /// The review player, for a recording.
    pub play: Option<Playback>,
    seeking: bool,
    /// The report's drag away from its corner (DIP; zero at home).
    pub pill_offset: [f32; 2],
    pill_press: Option<PillPress>,
    /// Released near home: gliding back.
    pill_return: bool,
}
/// A press on the report: a click, or past the dead zone a drag.
#[derive(Clone, Copy, Debug, PartialEq)]
struct PillPress {
    /// Pointer at the press (pixels) and the offset then (DIP).
    start: [f32; 2],
    origin: [f32; 2],
    moved: bool,
}
impl Capture {
    pub fn new(size: [f32; 2], scale: f32, top: f32, windows: Vec<Area>) -> Self {
        let mut slide = Ease::spring(0., SLIDE_SECONDS);
        slide.target(1.);
        let qualities = qualities(size[1].round().max(2.) as u32);
        let quality = default_quality(&qualities);
        Self {
            size,
            scale,
            top,
            left: top,
            right: top,
            bottom: top,
            ride: 0.,
            mode: Mode::Screenshot,
            target: Target::Region,
            region: None,
            drag: None,
            windows,
            pointer: None,
            phase: Phase::Picking,
            slide,
            shot: None,
            qualities,
            quality,
            mic: true,
            menu_open: false,
            pill: Pill::new(),
            play: None,
            seeking: false,
            pill_offset: [0., 0.],
            pill_press: None,
            pill_return: false,
        }
    }
    /// Restore the saved quality (when the monitor offers it) and microphone.
    pub fn set_prefs(&mut self, quality: Option<u32>, mic: bool) {
        if let Some(q) = quality.filter(|q| self.qualities.contains(q)) {
            self.quality = q;
        }
        self.mic = mic;
    }
    pub fn advance(&mut self, dt: f64) -> bool {
        let mut changed = self.slide.advance(dt);
        if self.pill_return {
            // The same glide as other sections: 90 % in about 150 ms.
            let decay = 0.78_f32.powf(60. * dt.max(0.) as f32);
            self.pill_offset = self.pill_offset.map(|v| v * decay);
            if self.pill_offset[0].abs() + self.pill_offset[1].abs() < 0.4 {
                self.pill_offset = [0., 0.];
                self.pill_return = false;
            }
            changed = true;
        }
        changed
    }
    pub fn active(&self) -> bool {
        self.slide.active() || self.pill_return
    }
    /// The anchor (the opposite corner) when `(x, y)` is on one of the
    /// region's corner grips.
    fn corner_anchor(&self, x: f32, y: f32) -> Option<[f32; 2]> {
        let grip = 12. * self.scale;
        self.region.and_then(|r| {
            [
                ([r[0], r[1]], [r[2], r[3]]),
                ([r[2], r[1]], [r[0], r[3]]),
                ([r[0], r[3]], [r[2], r[1]]),
                ([r[2], r[3]], [r[0], r[1]]),
            ]
            .into_iter()
            .find(|(c, _)| (c[0] - x).abs() <= grip && (c[1] - y).abs() <= grip)
            .map(|(_, anchor)| anchor)
        })
    }
    /// The pointer's look (0.6.0, owner): the move cursor over the drawn
    /// region's inside, away from its corner grips, and while moving it.
    pub fn cursor(&self) -> Cursor {
        if self.phase != Phase::Picking || self.target != Target::Region || self.menu_open {
            return Cursor::Arrow;
        }
        if matches!(self.drag, Some(Drag::Move(..))) {
            return Cursor::Move;
        }
        let (Some(p), Some(r)) = (self.pointer, self.region) else {
            return Cursor::Arrow;
        };
        if self.drag.is_some()
            || contains(self.bar().shape, p[0], p[1])
            || self.corner_anchor(p[0], p[1]).is_some()
            || !contains(r, p[0], p[1])
        {
            return Cursor::Arrow;
        }
        Cursor::Move
    }
    /// The report is being pressed or dragged (it keeps the pointer).
    pub fn pill_pressed(&self) -> bool {
        self.pill_press.is_some()
    }
    /// The report sits in its corner (joined to the borders).
    pub fn pill_home(&self) -> bool {
        self.pill_offset == [0., 0.]
    }
    /// The larger side border (DIP): panels stay inside both.
    fn side(&self) -> f32 {
        self.left.max(self.right)
    }
    fn video(&self) -> bool {
        self.shot.as_ref().is_some_and(|s| s.video.is_some())
    }
    /// How far the section may ride and still end above the bottom border
    /// (DIP). Picking never rides.
    pub fn ride_room(&self) -> f32 {
        let hd = self.size[1] / self.scale;
        let height = match self.phase {
            Phase::Picking => return 0.,
            Phase::Review => review_min_height(self.size[0], self.scale, self.side(), self.video()),
            Phase::Recording => {
                let p = pill(self.size[0], self.scale, self.right, 0., true);
                (p.bounds[3] - p.bounds[1]) / self.scale
            }
        };
        (hd - self.bottom - 16. - self.top - height).max(0.)
    }
    /// The line (DIP) the section hangs from: the top border's inner edge,
    /// or the open topdash's bottom when riding.
    pub fn attach(&self) -> f32 {
        self.top + self.ride.min(self.ride_room())
    }
    /// Ride `depth` DIP below the top border (the open topdash); true when
    /// the layout moved.
    pub fn set_ride(&mut self, depth: f32) -> bool {
        let depth = depth.max(0.);
        let before = self.attach();
        self.ride = depth;
        self.attach() != before
    }
    pub fn bar(&self) -> Bar {
        bar_in(
            self.size[0],
            self.size[1],
            self.scale,
            self.top,
            self.slide.value,
            self.mode,
            self.side(),
        )
    }
    /// The open quality list, if open.
    pub fn menu(&self) -> Option<Menu> {
        if !self.menu_open || self.mode != Mode::Record || self.phase != Phase::Picking {
            return None;
        }
        menu(&self.bar(), self.size[0], self.scale, &self.qualities)
    }
    pub fn review(&self) -> Review {
        let image = self.shot.as_ref().map_or([1, 1], |s| s.size);
        review_in(
            self.size[0],
            self.size[1],
            self.scale,
            self.attach(),
            self.slide.value,
            image,
            self.side(),
            self.bottom,
            self.video(),
        )
    }
    /// The report at home in the corner (no drag).
    fn pill_at_home(&self) -> PillLayout {
        pill(
            self.size[0],
            self.scale,
            self.right,
            self.attach(),
            self.pill.expanded,
        )
    }
    pub fn pill_layout(&self) -> PillLayout {
        let mut p = self.pill_at_home();
        if self.pill_home() {
            return p;
        }
        let d = self.pill_offset.map(|v| v * self.scale);
        let shift = |a: &mut Area| {
            a[0] += d[0];
            a[1] += d[1];
            a[2] += d[0];
            a[3] += d[1];
        };
        for a in [
            &mut p.bounds,
            &mut p.inner,
            &mut p.dot,
            &mut p.title,
            &mut p.detail,
        ] {
            shift(a);
        }
        for (_, a) in &mut p.buttons {
            shift(a);
        }
        p
    }
    /// The offset `o` (DIP) kept so the report stays inside the borders.
    fn clamp_pill(&self, o: [f32; 2]) -> [f32; 2] {
        let b = self.pill_at_home().bounds.map(|v| v / self.scale);
        let (wd, hd) = (self.size[0] / self.scale, self.size[1] / self.scale);
        [
            o[0].clamp(
                self.left - b[0],
                (wd - self.right - b[2]).max(self.left - b[0]),
            ),
            o[1].clamp(
                self.top - b[1],
                (hd - self.bottom - b[3]).max(self.top - b[1]),
            ),
        ]
    }
    /// The shape this phase gives the border's capture section (pixels).
    fn shape(&self) -> Area {
        match self.phase {
            Phase::Picking => self.bar().shape,
            Phase::Review => self.review().shape,
            Phase::Recording => self.pill_layout().bounds,
        }
    }
    /// The capture section's rectangle in DIP `[x0, y0, x1, y1]`: from above
    /// the screen down to the panel's bottom, so the field joins it to the
    /// border (or to the topdash it rides under).
    pub fn section(&self) -> [f64; 4] {
        let s = f64::from(self.scale);
        let r = self.shape().map(|v| f64::from(v) / s);
        if self.phase == Phase::Recording && !self.pill_home() {
            // Dragged away: the report floats on its own.
            return r;
        }
        let bottom = r[3].max(-SECTION_ABOVE + 2.);
        // A placed section is at most the screen's height: a tall panel
        // starts less far above the screen (still above it).
        let above = SECTION_ABOVE.min(f64::from(self.size[1]) / s - bottom);
        if self.phase == Phase::Recording {
            // The corner: past the right screen edge too, so the field
            // joins it to the top and the right border.
            let wd = f64::from(self.size[0]) / s;
            return [r[0], -above, wd + CORNER_OVER, bottom];
        }
        [r[0], -above, r[2], bottom]
    }
    /// Whether the section's span meets the topdash's `span` (DIP), widened
    /// by the blend radius `merge`: then it rides under the open topdash.
    pub fn rides(&self, span: (f64, f64), merge: f64) -> bool {
        if self.phase == Phase::Recording && !self.pill_home() {
            return false;
        }
        let r = self.section();
        r[0] < span.1 + merge && r[2] > span.0 - merge
    }
    /// The visible box that takes input while recording or reviewing
    /// (pixels): from the attach line down. Picking owns the whole monitor.
    pub fn owns(&self, x: f32, y: f32) -> bool {
        match self.phase {
            Phase::Picking => true,
            Phase::Review => contains(self.review().bounds, x, y),
            Phase::Recording => self.pill_pressed() || contains(self.pill_layout().bounds, x, y),
        }
    }
    /// What the border's section draws.
    pub fn view(&self) -> View {
        let pill = (self.phase == Phase::Recording).then(|| PillView {
            layout: self.pill_layout(),
            expanded: self.pill.expanded,
            paused: self.pill.paused,
            title: self.pill.title(),
            detail: self.pill.detail(),
        });
        View {
            scale: self.scale,
            clip_top: self.attach() * self.scale,
            phase: self.phase,
            mode: self.mode,
            target: self.target,
            quality: self.quality,
            mic: self.mic,
            enabled: self.capture_enabled(),
            menu_open: self.menu_open,
            hovered: self.hovered_button(),
            bar: (self.phase == Phase::Picking).then(|| self.bar()),
            review: (self.phase == Phase::Review).then(|| self.review()),
            shot: self.shot.clone(),
            pill,
            play: self.play,
        }
    }
    /// The player's state (seconds); true when the drawn state changed. The
    /// position is drawn in quarter seconds.
    pub fn set_playback(&mut self, playing: bool, position: f64, duration: f64) -> bool {
        let Some(p) = &mut self.play else {
            return false;
        };
        let before = *p;
        p.playing = playing;
        if duration > 0. {
            p.duration = duration;
        }
        if !self.seeking {
            p.position = (position.clamp(0., p.duration) * 4.).floor() / 4.;
        }
        *p != before
    }
    /// The time under `x` on the seek bar (seconds, clamped).
    fn seek_time(&self, x: f32) -> Option<f64> {
        let t = self.review().transport?;
        let p = self.play?;
        let f = ((x - t.seek[0]) / (t.seek[2] - t.seek[0]).max(1.)).clamp(0., 1.);
        Some(f64::from(f) * p.duration)
    }
    fn screen(&self) -> Area {
        [0., 0., self.size[0], self.size[1]]
    }
    fn clamp(&self, p: [f32; 2]) -> [f32; 2] {
        [p[0].clamp(0., self.size[0]), p[1].clamp(0., self.size[1])]
    }
    /// The panel (bar, open list or review page) under the point.
    fn on_panel(&self, x: f32, y: f32) -> bool {
        match self.phase {
            Phase::Picking => {
                contains(self.bar().bounds, x, y)
                    || self.menu().is_some_and(|m| contains(m.bounds, x, y))
            }
            Phase::Review => contains(self.review().bounds, x, y),
            Phase::Recording => contains(self.pill_layout().bounds, x, y),
        }
    }
    fn button_at(&self, x: f32, y: f32) -> Option<Button> {
        let buttons = match self.phase {
            Phase::Picking => {
                let mut b = self.menu().map(|m| m.items).unwrap_or_default();
                b.extend(self.bar().buttons);
                b
            }
            Phase::Review => self.review().buttons,
            Phase::Recording => self.pill_layout().buttons,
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
    /// Capture (or Record) can be pressed.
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
    /// Show the review page for a taken screenshot or a finished recording.
    pub fn show_review(&mut self, shot: Shot) {
        self.phase = Phase::Review;
        self.play = shot.video.map(|ms| Playback {
            playing: false,
            position: 0.,
            duration: ms as f64 / 1000.,
        });
        self.seeking = false;
        self.ride = 0.;
        self.shot = Some(shot);
        self.drag = None;
        self.menu_open = false;
        self.slide = Ease::spring(0., SLIDE_SECONDS);
        self.slide.target(1.);
    }
    /// Recording began: the pill shows, expanded, for 3 s.
    pub fn start_recording(&mut self) {
        self.phase = Phase::Recording;
        self.drag = None;
        self.menu_open = false;
        self.pointer = None;
        self.pill = Pill::new();
    }
    /// Seconds since the start (wall clock), recorded seconds and bytes.
    /// True when the pill must be redrawn.
    pub fn set_clock(&mut self, clock: f64, elapsed: f64, bytes: u64) -> bool {
        let before = (self.pill.expanded, self.pill.title(), self.pill.detail());
        self.pill.clock = clock;
        self.pill.elapsed = elapsed;
        self.pill.bytes = bytes;
        if self.pill.expanded
            && !self.pill.hovered
            && self.pill.collapse_at.is_some_and(|t| clock >= t)
        {
            self.pill.expanded = false;
            self.pill.collapse_at = None;
        }
        (self.pill.expanded, self.pill.title(), self.pill.detail()) != before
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
            Phase::Recording => self.recording(kind, x, y, &mut out),
            Phase::Review => self.reviewing(kind, x, &mut out),
        }
        out.changed |= out.close
            || out.play.is_some()
            || out.seek.is_some()
            || out.action.is_some()
            || out.stop
            || out.pause.is_some()
            || self.hover_state() != before;
        out
    }
    /// The review page: its buttons and player. A press outside it is not
    /// its own (the desktop is live) and closes nothing.
    fn reviewing(&mut self, kind: Pointer, x: f32, out: &mut Outcome) {
        let [px, py] = self.pointer.unwrap_or([x, f32::NAN]);
        match kind {
            Pointer::Down => match self.button_at(px, py) {
                Some(Button::Done | Button::Close) => out.close = true,
                Some(Button::Play) => {
                    if let Some(p) = &mut self.play {
                        p.playing = !p.playing;
                        out.play = Some(p.playing);
                    }
                }
                Some(Button::Seek) => {
                    self.seeking = true;
                    out.seek = self.seek_time(x);
                    if let (Some(p), Some(t)) = (&mut self.play, out.seek) {
                        p.position = t;
                    }
                }
                Some(b) => out.action = Some(b),
                None => {}
            },
            Pointer::Move if self.seeking => {
                out.seek = self.seek_time(x);
                if let (Some(p), Some(t)) = (&mut self.play, out.seek) {
                    p.position = t;
                }
            }
            Pointer::Up | Pointer::Cancel | Pointer::Leave => self.seeking = false,
            Pointer::Move => {}
        }
    }
    fn recording(&mut self, kind: Pointer, x: f32, y: f32, out: &mut Outcome) {
        if let Some(mut press) = self.pill_press {
            // A press on the report: a drag past the dead zone, else a click.
            match kind {
                Pointer::Move => {
                    let d = [
                        (x - press.start[0]) / self.scale,
                        (y - press.start[1]) / self.scale,
                    ];
                    if press.moved || d[0].hypot(d[1]) > PILL_DEAD_ZONE {
                        press.moved = true;
                        let o = self.clamp_pill([press.origin[0] + d[0], press.origin[1] + d[1]]);
                        if o != self.pill_offset {
                            self.pill_offset = o;
                            out.changed = true;
                        }
                    }
                    self.pill_press = Some(press);
                    return;
                }
                Pointer::Up | Pointer::Cancel | Pointer::Leave => {
                    self.pill_press = None;
                    if press.moved {
                        let o = self.pill_offset;
                        self.pill_return = o[0].hypot(o[1]) <= PILL_SNAP && !self.pill_home();
                        out.changed = true;
                        return;
                    }
                    if kind == Pointer::Up {
                        self.pill.expanded = !self.pill.expanded;
                        self.pill.collapse_at = None;
                        out.changed = true;
                    }
                    return;
                }
                Pointer::Down => {}
            }
        }
        let inside = kind != Pointer::Leave && contains(self.pill_layout().bounds, x, y);
        if inside != self.pill.hovered {
            self.pill.hovered = inside;
            out.changed = true;
            if !inside && self.pill.expanded {
                self.pill.collapse_at = Some(self.pill.clock + PILL_SECONDS);
            }
        }
        if kind != Pointer::Down || !inside {
            return;
        }
        match self.button_at(x, y).filter(|_| self.pill.expanded) {
            Some(Button::Pause) => {
                self.pill.paused = !self.pill.paused;
                out.pause = Some(self.pill.paused);
            }
            Some(Button::Stop) => out.stop = true,
            // Elsewhere on the report: a click (expand or collapse on
            // release) or a drag (0.6.0, owner).
            _ => {
                self.pill_return = false;
                self.pill_press = Some(PillPress {
                    start: [x, y],
                    origin: self.pill_offset,
                    moved: false,
                });
            }
        }
    }
    /// Stop asked from outside the pill (Print Screen again).
    pub fn stop(&mut self) -> Outcome {
        Outcome {
            changed: true,
            stop: true,
            ..Default::default()
        }
    }
    fn picking(&mut self, kind: Pointer, x: f32, y: f32, out: &mut Outcome) {
        let p = self.clamp([x, y]);
        if self.menu_open && kind == Pointer::Down {
            // The open list takes the press: a quality, or closing it.
            if let Some(Button::QualityItem(q)) = self.button_at(x, y) {
                out.prefs = self.quality != q;
                self.quality = q;
            }
            self.menu_open = false;
            out.changed = true;
            return;
        }
        match kind {
            Pointer::Down => {
                if self.on_panel(x, y) {
                    match self.button_at(x, y) {
                        Some(Button::Mode(m)) => {
                            out.changed = self.mode != m;
                            self.mode = m;
                        }
                        Some(Button::Target(t)) => {
                            out.changed = self.target != t;
                            self.target = t;
                        }
                        Some(Button::Quality) => {
                            self.menu_open = true;
                            out.changed = true;
                        }
                        Some(Button::Mic) => {
                            self.mic = !self.mic;
                            out.prefs = true;
                            out.changed = true;
                        }
                        Some(Button::Capture) if self.capture_enabled() => {
                            out.take = self.selection().map(Self::take);
                        }
                        Some(Button::Record) if self.capture_enabled() => {
                            out.record = self.selection().map(Self::take);
                        }
                        Some(Button::Close) => out.close = true,
                        _ => {}
                    }
                    return;
                }
                match self.target {
                    Target::Region => {
                        let corner = self.corner_anchor(x, y);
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
                        let area = self.selection().map(Self::take);
                        match self.mode {
                            Mode::Screenshot => out.take = area,
                            Mode::Record => out.record = area,
                        }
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
/// "0:07", "12:30" or "1:02:03" for whole seconds.
pub fn clock_text(seconds: f64) -> String {
    let t = seconds.max(0.).floor() as u64;
    let (h, m, s) = (t / 3600, (t / 60) % 60, t % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}
/// The pill's second line: "0:07 · 2.1 MB".
pub fn pill_detail(elapsed: f64, bytes: u64) -> String {
    format!("{} · {}", clock_text(elapsed), bytes_text(bytes))
}
/// The review page's second line.
pub fn meta_text(shot: &Shot) -> String {
    if let Some(note) = &shot.note {
        return note.clone();
    }
    let size = size_text(shot.size[0], shot.size[1]);
    match (shot.video, shot.bytes) {
        (Some(ms), Some(b)) => format!(
            "{size} · MP4 · {} · {} · saved in Videos › Screen Recordings",
            clock_text(ms as f64 / 1000.),
            bytes_text(b)
        ),
        (None, Some(b)) => format!(
            "{size} · PNG · {} · saved in Pictures › Screenshots",
            bytes_text(b)
        ),
        _ => format!("{size} · couldn't be saved"),
    }
}

/// BGRA (top row first, `stride` bytes a row) to NV12 at `dw`×`dh` (even),
/// BT.709 limited range. Downscaling averages the covered source pixels.
/// `scratch` is reused between frames.
pub fn nv12(
    src: &[u8],
    sw: u32,
    sh: u32,
    stride: usize,
    dw: u32,
    dh: u32,
    scratch: &mut Vec<[u8; 3]>,
) -> Vec<u8> {
    let (sw, sh, dw, dh) = (sw as usize, sh as usize, dw as usize, dh as usize);
    let ranges = |s: usize, d: usize| -> Vec<(usize, usize)> {
        (0..d)
            .map(|i| {
                let a = i * s / d;
                let b = ((i + 1) * s).div_ceil(d).max(a + 1).min(s);
                (a, b)
            })
            .collect()
    };
    let xs = ranges(sw, dw);
    let ys = ranges(sh, dh);
    scratch.clear();
    scratch.reserve(dw * dh);
    for &(y0, y1) in &ys {
        for &(x0, x1) in &xs {
            if x1 - x0 == 1 && y1 - y0 == 1 {
                let p = y0 * stride + x0 * 4;
                scratch.push([src[p + 2], src[p + 1], src[p]]);
                continue;
            }
            let mut sum = [0u32; 3];
            for y in y0..y1 {
                let row = &src[y * stride..];
                for x in x0..x1 {
                    let p = x * 4;
                    sum[0] += u32::from(row[p + 2]);
                    sum[1] += u32::from(row[p + 1]);
                    sum[2] += u32::from(row[p]);
                }
            }
            let n = ((x1 - x0) * (y1 - y0)) as u32;
            scratch.push(sum.map(|v| ((v + n / 2) / n) as u8));
        }
    }
    let mut out = vec![0u8; dw * dh * 3 / 2];
    for (i, rgb) in scratch.iter().enumerate() {
        out[i] = luma(*rgb);
    }
    let uv = &mut out[dw * dh..];
    for by in 0..dh / 2 {
        for bx in 0..dw / 2 {
            let mut sum = [0u32; 3];
            for (dy, dx) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                let c = scratch[(by * 2 + dy) * dw + bx * 2 + dx];
                for k in 0..3 {
                    sum[k] += u32::from(c[k]);
                }
            }
            let c = sum.map(|v| ((v + 2) / 4) as u8);
            let (u, v) = chroma(c);
            uv[by * dw + bx * 2] = u;
            uv[by * dw + bx * 2 + 1] = v;
        }
    }
    out
}
/// BT.709 limited-range luma of an RGB colour.
pub fn luma(c: [u8; 3]) -> u8 {
    let [r, g, b] = c.map(f32::from);
    (16. + 0.1826 * r + 0.6142 * g + 0.0620 * b)
        .round()
        .clamp(0., 255.) as u8
}
/// BT.709 limited-range chroma (U, V) of an RGB colour.
pub fn chroma(c: [u8; 3]) -> (u8, u8) {
    let [r, g, b] = c.map(f32::from);
    let u = 128. - 0.1006 * r - 0.3386 * g + 0.4392 * b;
    let v = 128. + 0.4392 * r - 0.3989 * g - 0.0403 * b;
    (
        u.round().clamp(0., 255.) as u8,
        v.round().clamp(0., 255.) as u8,
    )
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
                // 0.4.0 step 2 added the Screenshot/Record switch (2 buttons).
                assert_eq!(b.buttons.len(), 7);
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
            Phase::Recording => c.pill_layout().buttons,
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
            video: None,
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
        // 0.5.0 (owner): the desktop is live; a press outside closes nothing.
        assert!(!c.pointer(Pointer::Down, 5., 1070.).close, "outside");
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

    // ---- Step 2: recording (AWL_CAPTURE_SCREENSHOTS.md R1 to R4) ----

    #[test]
    fn r1_bars_fit_in_every_tier_and_mode() {
        let mut tiers = std::collections::BTreeSet::new();
        for [w, h] in MONITORS {
            for s in SCALES {
                for mode in [Mode::Screenshot, Mode::Record] {
                    let b = bar_in(w, h, s, 12., 1., mode, 12.);
                    tiers.insert((b.labels, b.rows));
                    let screen = [0., 0., w, h];
                    assert!(inside(b.bounds, screen), "{w} {s} {mode:?}");
                    assert!((b.bounds[1] - 12. * s).abs() < 0.01);
                    assert!(b.hint[1] >= b.bounds[3] && inside(b.hint, screen));
                    let mut parts: Vec<Area> = b.buttons.iter().map(|x| x.1).collect();
                    parts.extend(b.separators.iter().copied());
                    for (i, r) in parts.iter().enumerate() {
                        assert!(inside(*r, b.bounds), "{w} {s} {mode:?} part {i}");
                        for o in &parts[i + 1..] {
                            assert!(!overlap(*r, *o), "{w} {s} {mode:?} overlap {i}");
                        }
                    }
                    let has = |x: Button| b.buttons.iter().any(|y| y.0 == x);
                    assert_eq!(has(Button::Record), mode == Mode::Record);
                    assert_eq!(has(Button::Capture), mode == Mode::Screenshot);
                    assert_eq!(has(Button::Quality), mode == Mode::Record);
                    assert_eq!(has(Button::Mic), mode == Mode::Record);
                    if mode == Mode::Record {
                        let list = qualities(h as u32);
                        let m = menu(&b, w, s, &list).unwrap();
                        assert!(inside(m.bounds, screen), "menu {w} {s}");
                        assert!(m.bounds[1] >= b.bounds[3]);
                        assert_eq!(m.items.len(), list.len());
                        for (i, (_, r)) in m.items.iter().enumerate() {
                            assert!(inside(*r, m.bounds));
                            for o in &m.items[i + 1..] {
                                assert!(!overlap(*r, o.1));
                            }
                        }
                    }
                }
            }
        }
        assert!(tiers.contains(&(true, 1)), "labels used");
        assert!(tiers.contains(&(false, 1)), "icons used");
        assert!(tiers.contains(&(false, 2)), "two rows used");
    }

    #[test]
    fn r1_record_picking_mode_mic_quality_and_start() {
        let mut c = capture();
        c.pointer(Pointer::Down, 600., 500.);
        c.pointer(Pointer::Move, 400., 300.);
        c.pointer(Pointer::Up, 400., 300.);
        let region = c.region;
        let (x, y) = centre(button(&c, Button::Mode(Mode::Record)));
        assert!(c.pointer(Pointer::Down, x, y).changed);
        assert_eq!(c.mode, Mode::Record);
        assert_eq!((c.target, c.region), (Target::Region, region), "kept");
        // Mic flips and asks to be saved.
        assert!(c.mic);
        let (x, y) = centre(button(&c, Button::Mic));
        let out = c.pointer(Pointer::Down, x, y);
        assert!(out.prefs && !c.mic);
        // The quality list opens; a press outside closes it, drawing nothing.
        let (x, y) = centre(button(&c, Button::Quality));
        c.pointer(Pointer::Down, x, y);
        assert!(c.menu().is_some());
        let out = c.pointer(Pointer::Down, 1500., 900.);
        assert!(out.changed && c.menu().is_none());
        assert_eq!(c.region, region, "no region drawn");
        // Picking a quality closes the list.
        c.pointer(Pointer::Down, x, y);
        let item = c
            .menu()
            .unwrap()
            .items
            .into_iter()
            .find(|i| i.0 == Button::QualityItem(720))
            .unwrap()
            .1;
        let (ix, iy) = centre(item);
        let out = c.pointer(Pointer::Down, ix, iy);
        assert!(out.prefs && c.quality == 720 && c.menu().is_none());
        // Record is enabled exactly when Capture would be, and starts.
        assert!(c.capture_enabled());
        let (x, y) = centre(button(&c, Button::Record));
        let out = c.pointer(Pointer::Down, x, y);
        assert_eq!(out.record, Some([400, 300, 600, 500]));
        assert_eq!(out.take, None);
        // Window mode: a click on a window starts recording its area.
        let mut c = capture();
        c.mode = Mode::Record;
        c.target = Target::Window;
        let (x, y) = centre(button(&c, Button::Record));
        assert_eq!(c.pointer(Pointer::Down, x, y).record, None, "disabled");
        let out = c.pointer(Pointer::Down, 120., 500.);
        assert_eq!(out.record, Some([100, 200, 900, 800]));
        // Full screen.
        let mut c = capture();
        c.mode = Mode::Record;
        c.target = Target::Full;
        let (x, y) = centre(button(&c, Button::Record));
        assert_eq!(
            c.pointer(Pointer::Down, x, y).record,
            Some([0, 0, 1920, 1080])
        );
        // A tiny region keeps Record disabled.
        let mut c = capture();
        c.mode = Mode::Record;
        c.pointer(Pointer::Down, 300., 700.);
        c.pointer(Pointer::Up, 303., 703.);
        let (x, y) = centre(button(&c, Button::Record));
        assert_eq!(c.pointer(Pointer::Down, x, y).record, None);
        // Saved preferences: a quality the monitor lacks is ignored.
        let mut c = capture();
        c.set_prefs(Some(2160), false);
        assert_eq!((c.quality, c.mic), (1080, false));
        c.set_prefs(Some(480), true);
        assert_eq!((c.quality, c.mic), (480, true));
    }

    #[test]
    fn r2_quality_list_default_and_output_size() {
        assert_eq!(qualities(1080), vec![144, 240, 360, 480, 720, 1080]);
        assert_eq!(qualities(1440), vec![144, 240, 360, 480, 720, 1080, 1440]);
        assert_eq!(qualities(1050), vec![144, 240, 360, 480, 720, 1050]);
        assert_eq!(qualities(600), vec![144, 240, 360, 480, 600]);
        for h in [600, 768, 900, 1050, 1080, 1200, 1440, 1600, 2160, 2880] {
            let l = qualities(h);
            assert!(l.windows(2).all(|p| p[0] < p[1]), "{h}");
            assert_eq!(*l.last().unwrap(), h);
            assert!(l[..l.len() - 1].iter().all(|q| QUALITIES.contains(q)));
        }
        assert_eq!(default_quality(&qualities(1440)), 1080);
        assert_eq!(default_quality(&qualities(1080)), 1080);
        assert_eq!(default_quality(&qualities(900)), 900);
        for area in [
            [1920, 1080],
            [2560, 1440],
            [1281, 721],
            [333, 777],
            [7680, 1080],
            [9, 9],
            [3840, 2160],
        ] {
            for q in QUALITIES {
                let [w, h] = output_size(area, q);
                assert!(w % 2 == 0 && h % 2 == 0, "{area:?} {q}");
                assert!(w <= area[0].max(2) && h <= area[1].max(2), "{area:?} {q}");
                assert!(w <= MAX_VIDEO_WIDTH);
                let ratio = area[0] as f64 / area[1] as f64;
                assert!(
                    (w as f64 - h as f64 * ratio).abs() <= 2. + ratio,
                    "aspect {area:?} {q}: {w}x{h}"
                );
                let capped = area[0] as f64 * (q as f64 / area[1] as f64) > 4096.;
                if area[1] > q && !capped {
                    assert_eq!(h, q, "{area:?} {q}");
                }
            }
        }
        assert_eq!(output_size([1920, 1080], 720), [1280, 720]);
        assert_eq!(
            output_size([1920, 1080], 1440),
            [1920, 1080],
            "never enlarged"
        );
        assert_eq!(output_size([7680, 1080], 1080)[0], 4096);
    }

    #[test]
    fn r3_pill_shapes_collapse_expand_pause_stop_and_ticks() {
        for [w, h] in MONITORS {
            for s in SCALES {
                for expanded in [false, true] {
                    let p = pill(w, s, 12., 12., expanded);
                    assert!(inside(p.bounds, [0., 0., w, h]), "{w} {s}");
                    assert!(p.bounds[0] >= 12. * s && p.bounds[1] >= 12. * s);
                    // 0.5.0 (owner, AWL_CAPTURE_ATTACHED.md): top right, not top left.
                    assert!(p.bounds[0] >= w / 2. && p.bounds[3] <= h / 2., "top-right");
                    let mut parts = vec![p.dot];
                    if expanded {
                        parts.extend([p.title, p.detail]);
                    }
                    parts.extend(p.buttons.iter().map(|b| b.1));
                    for (i, r) in parts.iter().enumerate() {
                        assert!(inside(*r, p.bounds));
                        for o in &parts[i + 1..] {
                            assert!(!overlap(*r, *o), "{w} {s} {expanded}");
                        }
                    }
                }
            }
        }
        let mut c = capture();
        c.start_recording();
        assert_eq!(c.phase, Phase::Recording);
        assert!(c.pill.expanded && c.pill.wants_ticks());
        assert_eq!(c.pill.title(), "Recording started");
        assert!(c.set_clock(1., 1., 300_000));
        assert_eq!(c.pill.detail(), "0:01 · 0.3 MB");
        assert!(c.set_clock(3., 3., 2_202_010), "collapses after 3 s");
        assert!(!c.pill.expanded && !c.pill.wants_ticks());
        assert!(!c.set_clock(3.5, 3.5, 2_202_010), "nothing to redraw");
        // A click on the icon expands it (0.6.0, owner: on release, since a
        // press may become a drag).
        let (x, y) = centre(c.pill_layout().bounds);
        c.pointer(Pointer::Down, x, y);
        assert!(c.pointer(Pointer::Up, x, y).changed);
        assert!(c.pill.expanded);
        assert_eq!(c.pill.title(), "Recording");
        assert_eq!(c.pill.detail(), "0:03 · 2.1 MB");
        // Hovered, it stays; 3 s after leaving it collapses.
        assert!(!c.set_clock(20., 20., 3_000_000) || c.pill.expanded);
        assert!(c.pill.expanded, "stays while hovered");
        c.pointer(Pointer::Move, 1500., 900.);
        c.set_clock(22., 22., 3_000_000);
        assert!(c.pill.expanded);
        c.set_clock(23.1, 23.1, 3_000_000);
        assert!(!c.pill.expanded);
        // Pause and resume, then Stop.
        c.pointer(Pointer::Down, x, y);
        c.pointer(Pointer::Up, x, y);
        let pause = c.pill_layout().buttons[0].1;
        let out = c.pointer(Pointer::Down, centre(pause).0, centre(pause).1);
        assert_eq!(out.pause, Some(true));
        assert_eq!(c.pill.title(), "Paused");
        let out = c.pointer(Pointer::Down, centre(pause).0, centre(pause).1);
        assert_eq!(out.pause, Some(false));
        let stop = c.pill_layout().buttons[1].1;
        assert!(
            c.pointer(Pointer::Down, centre(stop).0, centre(stop).1)
                .stop
        );
        // A click on the body collapses it.
        let body = c.pill_layout().title;
        c.pointer(Pointer::Down, body[0] + 2., body[1] + 2.);
        c.pointer(Pointer::Up, body[0] + 2., body[1] + 2.);
        assert!(!c.pill.expanded);
        assert!(c.stop().stop, "Print Screen stops too");
        assert_eq!(clock_text(7.9), "0:07");
        assert_eq!(clock_text(3723.), "1:02:03");
        assert_eq!(pill_detail(7., 2_202_010), "0:07 · 2.1 MB");
    }

    #[test]
    fn r3_recording_review_meta_and_play() {
        let mut c = capture();
        c.show_review(Shot {
            size: [1920, 1080],
            bytes: Some(12 * 1_048_576),
            note: None,
            video: Some(42_400),
        });
        c.slide = Ease::new(1., 0.);
        assert_eq!(
            meta_text(c.shot.as_ref().unwrap()),
            "1920 × 1080 · MP4 · 0:42 · 12 MB · saved in Videos › Screen Recordings"
        );
        let r = c.review();
        let play = r.buttons.iter().find(|b| b.0 == Button::Play).unwrap().1;
        assert_eq!(play, r.image);
        let (x, y) = centre(play);
        // 0.5.0 (owner): it plays in the panel, not in an outside player.
        assert_eq!(c.pointer(Pointer::Down, x, y).play, Some(true));
    }

    #[test]
    fn r4_nv12_colours_orientation_and_averaging() {
        let mut scratch = Vec::new();
        // Solid colours: exact BT.709 limited-range values within 1.
        for rgb in [
            [0u8, 0, 0],
            [255, 255, 255],
            [128, 128, 128],
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
            [40, 90, 200],
        ] {
            let src: Vec<u8> = (0..16 * 8)
                .flat_map(|_| [rgb[2], rgb[1], rgb[0], 255])
                .collect();
            let out = nv12(&src, 16, 8, 64, 16, 8, &mut scratch);
            let [r, g, b] = rgb.map(f64::from);
            let y = 16. + 0.1826 * r + 0.6142 * g + 0.0620 * b;
            let u = 128. - 0.1006 * r - 0.3386 * g + 0.4392 * b;
            let v = 128. + 0.4392 * r - 0.3989 * g - 0.0403 * b;
            assert_eq!(out.len(), 16 * 8 * 3 / 2);
            assert!(
                out[..128].iter().all(|p| (*p as f64 - y).abs() <= 1.),
                "{rgb:?}"
            );
            for k in 0..32 {
                assert!((out[128 + 2 * k] as f64 - u).abs() <= 1., "u {rgb:?}");
                assert!((out[128 + 2 * k + 1] as f64 - v).abs() <= 1., "v {rgb:?}");
            }
        }
        // Top white, bottom black, row padding in the source: top stays on top.
        let (sw, sh, stride) = (10usize, 12usize, 48usize);
        let mut src = vec![7u8; stride * sh];
        for y in 0..sh {
            for x in 0..sw {
                let v = if y < sh / 2 { 255 } else { 0 };
                src[y * stride + x * 4..y * stride + x * 4 + 4].copy_from_slice(&[v, v, v, 255]);
            }
        }
        let out = nv12(&src, 10, 12, stride, 10, 12, &mut scratch);
        assert_eq!(out[0], 235);
        assert_eq!(out[11 * 10], 16);
        // Downscaling 4x4 blocks averages them: half white, half black -> mid grey.
        let mut src = vec![0u8; 8 * 8 * 4];
        for y in 0..8 {
            for x in 0..8 {
                let v = if (x + y) % 2 == 0 { 255 } else { 1 };
                src[(y * 8 + x) * 4..(y * 8 + x) * 4 + 4].copy_from_slice(&[v, v, v, 255]);
            }
        }
        let out = nv12(&src, 8, 8, 32, 2, 2, &mut scratch);
        let mid = luma([128, 128, 128]);
        assert!(
            out[..4].iter().all(|p| (*p as i32 - mid as i32).abs() <= 1),
            "{out:?}"
        );
    }

    // ---- 0.5.0: attached to the border (AWL_CAPTURE_ATTACHED.md A1 to A6) ----

    /// Borders as in config/awl.toml: top, right, bottom 12; left 46.8 (DIP).
    const BORDERS: [f32; 4] = [12., 12., 12., 46.8];
    fn attached(w: f32, h: f32, s: f32) -> Capture {
        let mut c = Capture::new([w, h], s, BORDERS[0], Vec::new());
        c.right = BORDERS[1];
        c.bottom = BORDERS[2];
        c.left = BORDERS[3];
        c.slide = Ease::new(1., 0.);
        c
    }
    fn spec() -> crate::BorderSpec {
        crate::BorderSpec {
            thickness: 12.,
            edge_thickness: Some([12., 12., 12., 46.8]),
            ..Default::default()
        }
    }
    /// Every phase of one monitor: (name, model).
    fn phases(w: f32, h: f32, s: f32) -> Vec<(String, Capture)> {
        let mut out = Vec::new();
        for mode in [Mode::Screenshot, Mode::Record] {
            let mut c = attached(w, h, s);
            c.mode = mode;
            out.push((format!("bar {mode:?}"), c));
        }
        for video in [None, Some(42_400)] {
            let mut c = attached(w, h, s);
            c.show_review(Shot {
                size: [1920, 1080],
                bytes: Some(1_000_000),
                note: None,
                video,
            });
            c.slide = Ease::new(1., 0.);
            out.push((format!("review video={}", video.is_some()), c));
        }
        for expanded in [false, true] {
            let mut c = attached(w, h, s);
            c.start_recording();
            c.pill.expanded = expanded;
            out.push((format!("pill expanded={expanded}"), c));
        }
        out
    }
    /// Every drawn part of a view (pixels), and whether they may not overlap.
    fn parts(v: &View) -> Vec<Area> {
        let mut p = Vec::new();
        if let Some(b) = &v.bar {
            p.extend(b.buttons.iter().map(|x| x.1));
            p.extend(b.separators.iter().copied());
        }
        if let Some(r) = &v.review {
            p.extend(r.buttons.iter().filter(|x| x.1 != r.image).map(|x| x.1));
            p.extend([r.title, r.meta, r.frame]);
            if r.send_label[2] > r.send_label[0] {
                p.push(r.send_label);
            }
            p.extend(r.separator);
            if let Some(t) = &r.transport {
                p.push(t.time);
            }
        }
        if let Some(pl) = &v.pill {
            p.push(pl.layout.dot);
            if pl.expanded {
                p.extend([pl.layout.title, pl.layout.detail]);
            }
            p.extend(pl.layout.buttons.iter().map(|x| x.1));
        }
        p
    }
    fn dip(a: Area, s: f32) -> Area {
        a.map(|v| v / s)
    }

    #[test]
    fn a2_sections_hold_their_parts_inside_the_borders() {
        let mut tiers = std::collections::BTreeSet::new();
        for [w, h] in MONITORS {
            for s in SCALES {
                let (wd, hd) = (w / s, h / s);
                for (name, c) in phases(w, h, s) {
                    let v = c.view();
                    let sec = c.section().map(|x| x as f32);
                    let ctx = format!("{w}x{h} @{s} {name}");
                    assert!(sec[1] < 0., "{ctx}: starts above the screen");
                    assert!(sec[3] > BORDERS[0], "{ctx}: ends below the top border");
                    let inner = [BORDERS[3], 0., wd - BORDERS[1], hd - BORDERS[2]];
                    // 0.6.0 (owner, AWL_RUNNER.md G1): the report's section
                    // reaches past the right screen edge (the corner); its
                    // parts stay left of the right border.
                    let reach = if v.pill.is_some() {
                        wd + 100.
                    } else {
                        inner[2]
                    };
                    assert!(
                        sec[0] >= inner[0] - 0.01
                            && sec[2] <= reach + 0.01
                            && sec[3] <= inner[3] + 0.01,
                        "{ctx}: inside the borders {sec:?}"
                    );
                    let sec = if v.pill.is_some() {
                        assert!(sec[2] > wd, "{ctx}: past the right edge");
                        [sec[0], sec[1], inner[2], sec[3]]
                    } else {
                        sec
                    };
                    let all = parts(&v);
                    for (i, p) in all.iter().enumerate() {
                        let d = dip(*p, s);
                        assert!(
                            inside(d, [sec[0], 0., sec[2], sec[3]]),
                            "{ctx}: part {i} {d:?} in {sec:?}"
                        );
                        for o in &all[i + 1..] {
                            assert!(!overlap(*p, *o), "{ctx}: overlap {i}");
                        }
                    }
                    if let Some(r) = &v.review {
                        assert!(inside(dip(r.image, s), dip(r.frame, s)), "{ctx}");
                    }
                    if let Some(b) = &v.bar {
                        tiers.insert((b.labels, b.rows));
                    }
                    if v.pill.is_some() {
                        assert!(sec[0] >= wd / 2. - 0.01, "{ctx}: right half");
                    }
                }
                // With the topdash fully open the review still ends above
                // the bottom border.
                for video in [None, Some(42_400)] {
                    let mut c = attached(w, h, s);
                    c.show_review(Shot {
                        size: [1920, 1080],
                        bytes: Some(1),
                        note: None,
                        video,
                    });
                    c.slide = Ease::new(1., 0.);
                    c.set_ride(crate::performance::depth(f64::from(hd)) as f32);
                    let r = c.review();
                    assert!(
                        r.bounds[3] / s <= hd - BORDERS[2] + 0.01,
                        "{w}x{h} @{s}: review under the open topdash {:?}",
                        r.bounds
                    );
                }
            }
        }
        println!("A2 bar tiers (labels, rows) = {tiers:?}");
        assert!(tiers.contains(&(true, 1)), "labels");
        assert!(tiers.contains(&(false, 1)), "icons");
        assert!(
            tiers.contains(&(false, 2)) || tiers.contains(&(false, 3)),
            "rows"
        );
    }

    #[test]
    fn a3_riding_moves_every_part_by_the_topdash_depth() {
        let mut fits = 0;
        let mut capped = Vec::new();
        for [w, h] in MONITORS {
            for s in SCALES {
                let hd = h / s;
                let d = crate::performance::depth(f64::from(hd)) as f32;
                for (name, c) in phases(w, h, s) {
                    if c.phase == Phase::Picking {
                        let mut r = c.clone();
                        assert!(!r.set_ride(d), "picking never rides");
                        continue;
                    }
                    let mut zero = c.clone();
                    zero.set_ride(0.);
                    assert_eq!(zero.view(), c.view(), "D = 0 is the unridden layout");
                    let mut r = c.clone();
                    assert!(r.set_ride(d));
                    let height = |m: &Capture| {
                        let sh = m.shape();
                        sh[3] - sh[1]
                    };
                    if d > c.ride_room() || (height(&r) - height(&c)).abs() > 0.01 {
                        // No room under the open topdash at full size: the
                        // preview shrinks (design) or the ride stops short.
                        capped.push(format!("{w}x{h}@{s} {name}"));
                        continue;
                    }
                    let (a, b) = (c.view(), r.view());
                    let (pa, pb) = (parts(&a), parts(&b));
                    assert_eq!(pa.len(), pb.len());
                    let mut moved: Vec<(Area, Area)> = pa.into_iter().zip(pb).collect();
                    moved.push((c.shape(), r.shape()));
                    if let (Some(x), Some(y)) = (&a.review, &b.review) {
                        moved.push((x.image, y.image));
                        moved.push((x.bounds, y.bounds));
                    }
                    for (p, q) in moved {
                        for k in 0..4 {
                            let want = if k % 2 == 1 { p[k] + d * s } else { p[k] };
                            assert!(
                                (q[k] - want).abs() <= 0.01,
                                "{w}x{h}@{s} {name}: {p:?} -> {q:?} by {d}"
                            );
                        }
                    }
                    let sec = (c.section(), r.section());
                    assert!((sec.1[3] - sec.0[3] - f64::from(d)).abs() < 0.01);
                    fits += 1;
                }
            }
        }
        println!(
            "A3 ride exact in {fits} cases; capped (no room under the open topdash): {capped:?}"
        );
        assert!(fits > 0);
        // The overlap rule: a span meeting the topdash (widened by the
        // blend) rides; one clear of it does not.
        let mut c = attached(1920., 1080., 1.);
        c.start_recording();
        let sec = c.section();
        assert!(
            !c.rides(crate::performance::span(1920.), 40.),
            "pill clear of the topdash"
        );
        assert!(c.rides((sec[0] - 50., sec[0] - 10.), 40.));
        assert!(!c.rides((sec[0] - 100., sec[0] - 50.), 40.));
    }

    #[test]
    fn a1_a4_closed_sections_leave_the_field_and_placed_sections_attach() {
        use crate::{BorderField, Edge, Section, performance};
        for (wd, hd) in [(1920., 1080.), (1280., 800.)] {
            let capture_section = Section {
                id: SECTION_ID.into(),
                edge: Edge::Top,
                from: 0.,
                to: 2.,
                depth: 0.,
                corner_radius: SECTION_RADIUS,
                label: String::new(),
            };
            let base = BorderField::new(wd, hd, spec()).unwrap();
            // [capture, performance] as main reserves them.
            let sections = {
                let mut v = vec![capture_section.clone()];
                v.push(performance::section(wd, hd));
                v
            };
            let closed = base
                .clone()
                .with_sections(sections.clone(), 40.)
                .unwrap()
                .with_section_depths(&[0., 0.])
                .unwrap();
            let mut worst = 0f64;
            let mut y = 0.;
            while y <= 120. {
                let mut x = 0.;
                while x <= wd {
                    worst = worst.max((base.sample(x, y) - closed.sample(x, y)).abs());
                    x += 2.;
                }
                y += 2.;
            }
            println!("A1 {wd}x{hd}: closed topdash and capture max difference {worst:e}");
            assert!(worst <= 1e-9, "A1 closed {wd}x{hd}: {worst}");
            // Fully open: the topdash is the plain section it was before the
            // fix (a same-shaped section the fix does not touch).
            let nominal = performance::depth(hd);
            let open = base
                .clone()
                .with_sections(sections.clone(), 40.)
                .unwrap()
                .with_section_depths(&[0., nominal])
                .unwrap();
            let mut plain = performance::section(wd, hd);
            plain.id = "plain".into();
            let reference = base
                .clone()
                .with_sections(vec![capture_section.clone(), plain], 40.)
                .unwrap()
                .with_section_depths(&[0., nominal])
                .unwrap();
            let mut worst = 0f64;
            let mut y = 0.;
            while y <= nominal + 60. {
                let mut x = 0.;
                while x <= wd {
                    worst = worst.max((open.sample(x, y) - reference.sample(x, y)).abs());
                    x += 2.;
                }
                y += 2.;
            }
            println!("A1 {wd}x{hd}: open topdash vs unchanged section {worst:e}");
            assert!(worst <= 1e-9, "A1 open {wd}x{hd}: {worst}");
            // A4: the placed capture section joins the border; riding, it
            // joins the open topdash.
            let s = 1.;
            for (name, mut c) in phases(wd as f32, hd as f32, s) {
                for ride in [false, true] {
                    let mut depths = [0., 0.];
                    if ride {
                        if c.phase == Phase::Picking {
                            continue;
                        }
                        if !c.rides(performance::span(wd), 40.) {
                            continue;
                        }
                        depths[1] = nominal;
                        c.set_ride(nominal as f32);
                    }
                    let r = c.section();
                    let field = base
                        .clone()
                        .with_sections(sections.clone(), 40.)
                        .unwrap()
                        .with_section_depths(&depths)
                        .unwrap()
                        .with_free_section(
                            0,
                            [(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.],
                            [r[2] - r[0], r[3] - r[1]],
                        )
                        .unwrap();
                    let v = c.view();
                    let mut points: Vec<(f64, f64)> = parts(&v)
                        .iter()
                        .map(|p| {
                            let (x, y) = centre(*p);
                            (f64::from(x), f64::from(y))
                        })
                        .collect();
                    if let Some(rv) = &v.review {
                        let (x, y) = centre(rv.image);
                        points.push((f64::from(x), f64::from(y)));
                    }
                    let cx = (r[0] + r[2]) / 2.;
                    let mut y = 0.;
                    while y <= r[3] - 4. {
                        points.push((cx, y));
                        y += 1.;
                    }
                    for (x, y) in points {
                        assert!(
                            field.sample(x, y) < 0.,
                            "A4 {wd}x{hd} {name} ride={ride}: gap at ({x}, {y})"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a5_input_belongs_to_the_drawn_section() {
        let mut c = attached(1920., 1080., 1.);
        assert!(
            c.owns(5., 1070.) && c.owns(960., 500.),
            "picking owns everything"
        );
        c.show_review(Shot {
            size: [1280, 720],
            bytes: Some(1),
            note: None,
            video: None,
        });
        c.slide = Ease::new(1., 0.);
        let r = c.review();
        let (x, y) = centre(r.frame);
        assert!(c.owns(x, y));
        assert!(!c.owns(5., 1070.), "the desktop is live");
        assert!(!c.owns(x, 6.), "the top border above opens the topdash");
        assert!(
            !c.pointer(Pointer::Down, 5., 1070.).close,
            "outside closes nothing"
        );
        for b in [Button::Done, Button::Close] {
            let mut d = c.clone();
            let (x, y) = centre(button(&d, b));
            assert!(d.pointer(Pointer::Down, x, y).close, "{b:?}");
        }
        assert!(c.escape().close);
        c.start_recording();
        let p = c.pill_layout().bounds;
        let (x, y) = centre(p);
        assert!(c.owns(x, y) && !c.owns(x, p[1] - 2.) && !c.owns(100., 500.));
    }

    #[test]
    fn a6_player_controls_toggle_seek_and_read() {
        let mut c = attached(1920., 1080., 1.);
        c.show_review(Shot {
            size: [1280, 720],
            bytes: Some(1),
            note: None,
            video: Some(42_400),
        });
        c.slide = Ease::new(1., 0.);
        let r = c.review();
        let t = r.transport.clone().unwrap();
        assert!(inside(t.play, r.bounds) && inside(t.seek, r.bounds) && inside(t.time, r.bounds));
        assert!(!overlap(t.play, t.seek) && !overlap(t.seek, t.time) && !overlap(t.play, t.time));
        assert!(t.play[1] >= r.frame[3], "under the preview");
        // The preview and the button both play and pause.
        let (x, y) = centre(r.image);
        assert_eq!(c.pointer(Pointer::Down, x, y).play, Some(true));
        let (x, y) = centre(t.play);
        assert_eq!(c.pointer(Pointer::Down, x, y).play, Some(false));
        // The seek bar: a press and a drag ask for the time under the
        // pointer, clamped.
        let y = centre(t.seek).1;
        let mid = (t.seek[0] + t.seek[2]) / 2.;
        let out = c.pointer(Pointer::Down, mid, y);
        assert!((out.seek.unwrap() - 21.2).abs() < 0.05, "{:?}", out.seek);
        let out = c.pointer(Pointer::Move, t.seek[0] - 500., y);
        assert_eq!(out.seek, Some(0.));
        let out = c.pointer(Pointer::Move, t.seek[2] + 500., y);
        assert_eq!(out.seek, Some(42.4));
        c.pointer(Pointer::Up, t.seek[2] + 500., y);
        assert_eq!(c.pointer(Pointer::Move, mid, y).seek, None, "released");
        // The time text and the drawn state (quarter seconds).
        assert!(c.set_playback(true, 12.3, 42.4));
        assert_eq!(play_text(&c.play.unwrap()), "0:12 / 0:42");
        assert!(!c.set_playback(true, 12.4, 42.4), "same quarter second");
        assert!(c.set_playback(true, 12.6, 42.4));
        assert!(c.set_playback(false, 12.6, 42.4), "paused");
        // A screenshot has no player.
        let mut c = attached(1920., 1080., 1.);
        c.show_review(Shot::default());
        assert!(c.review().transport.is_none() && c.play.is_none());
    }

    fn recording(w: f32, h: f32, s: f32, expanded: bool) -> Capture {
        let mut c = attached(w, h, s);
        c.mode = Mode::Record;
        c.start_recording();
        c.pill.expanded = expanded;
        c
    }

    /// AWL_RUNNER.md G1: the report's home is the top-right corner, joined
    /// to the top and the right border in the real field.
    #[test]
    fn g1_report_sits_in_the_corner_joined_to_both_borders() {
        use crate::{BorderField, Edge, Section};
        for [w, h] in MONITORS {
            for s in SCALES {
                let (wd, hd) = (w / s, h / s);
                for expanded in [false, true] {
                    let c = recording(w, h, s, expanded);
                    let ctx = format!("{w}x{h} @{s} expanded={expanded}");
                    let sec = c.section();
                    assert!(sec[1] < 0. && sec[2] > f64::from(wd), "{ctx}: {sec:?}");
                    let v = c.view();
                    let pl = v.pill.as_ref().unwrap();
                    let mut all = vec![pl.layout.bounds, pl.layout.dot];
                    all.extend(pl.layout.buttons.iter().map(|b| b.1));
                    for p in all {
                        let d = dip(p, s);
                        assert!(
                            d[0] >= 0. && d[2] <= wd - BORDERS[1] + 0.01,
                            "{ctx}: left of the right border {d:?}"
                        );
                        assert!(
                            d[1] >= BORDERS[0] - 0.01 && d[3] <= hd,
                            "{ctx}: below the top border {d:?}"
                        );
                    }
                    let field = BorderField::new(f64::from(wd), f64::from(hd), spec())
                        .unwrap()
                        .with_sections(
                            vec![Section {
                                id: SECTION_ID.into(),
                                edge: Edge::Top,
                                from: 0.,
                                to: 2.,
                                depth: 0.,
                                corner_radius: SECTION_RADIUS,
                                label: String::new(),
                            }],
                            40.,
                        )
                        .unwrap()
                        .with_section_depths(&[0.])
                        .unwrap()
                        .with_free_section(
                            0,
                            [(sec[0] + sec[2]) / 2., (sec[1] + sec[3]) / 2.],
                            [sec[2] - sec[0], sec[3] - sec[1]],
                        )
                        .unwrap();
                    let b = dip(pl.layout.bounds, s).map(f64::from);
                    let (cx, cy) = ((b[0] + b[2]) / 2., (b[1] + b[3]) / 2.);
                    let mut x = cx;
                    while x <= f64::from(wd) - 0.5 {
                        assert!(field.sample(x, cy) < 0., "{ctx}: gap to the right at {x}");
                        x += 1.;
                    }
                    let mut y = cy;
                    while y >= 0.5 {
                        assert!(field.sample(cx, y) < 0., "{ctx}: gap to the top at {y}");
                        y -= 1.;
                    }
                }
            }
        }
    }

    /// AWL_RUNNER.md G2: the report drags like other sections, clamps
    /// inside the borders and glides home when dropped near it.
    #[test]
    fn g2_report_drags_clamps_and_snaps_home() {
        for [w, h] in MONITORS {
            for s in SCALES {
                let (wd, hd) = (w / s, h / s);
                let mut c = recording(w, h, s, true);
                let home = c.pill_layout();
                // Press on the text (not Pause/Stop), move inside the area.
                let (x, y) = (home.title[0] + 2., home.title[1] + 2.);
                c.pointer(Pointer::Down, x, y);
                assert!(
                    c.pill.expanded && c.pill_pressed(),
                    "a press does not toggle"
                );
                assert!(
                    !c.pointer(Pointer::Move, x - 3. * s, y + 3. * s).changed,
                    "dead zone"
                );
                assert!(c.pill_home());
                let d = [-0.2 * w, 0.2 * h];
                assert!(c.pointer(Pointer::Move, x + d[0], y + d[1]).changed);
                let moved = c.pill_layout();
                let parts = |p: &PillLayout| {
                    let mut v = vec![p.bounds, p.dot, p.title, p.detail];
                    v.extend(p.buttons.iter().map(|b| b.1));
                    v
                };
                for (a, b) in parts(&home).iter().zip(parts(&moved).iter()) {
                    for k in 0..4 {
                        let want = a[k] + d[k % 2];
                        assert!((b[k] - want).abs() <= 0.01, "{w}x{h}@{s}: {a:?} -> {b:?}");
                    }
                }
                // Floating: the section is the report itself.
                let sec = c.section().map(|v| v as f32);
                let bd = dip(moved.bounds, s);
                for k in 0..4 {
                    assert!((sec[k] - bd[k]).abs() <= 0.01);
                }
                assert!(!c.rides((0., f64::from(wd)), 40.));
                // Every move belongs to the report while pressed, even off it.
                assert!(c.owns(1., h - 1.));
                // Clamped inside the borders.
                c.pointer(Pointer::Move, -10. * w, 10. * h);
                let b = dip(c.pill_layout().bounds, s);
                assert!((b[0] - BORDERS[3]).abs() <= 0.01, "{b:?}");
                assert!((b[3] - (hd - BORDERS[2])).abs() <= 0.01, "{b:?}");
                c.pointer(Pointer::Move, 10. * w, -10. * h);
                let b = dip(c.pill_layout().bounds, s);
                assert!(
                    (b[2] - (wd - BORDERS[1])).abs() <= 0.01 && (b[1] - BORDERS[0]).abs() <= 0.01
                );
                assert!(c.pill_home(), "the home is the top-right limit");
                // Dropped far away: it stays; dropped near home: it glides home.
                c.pointer(Pointer::Move, x + d[0], y + d[1]);
                assert!(c.pointer(Pointer::Up, x + d[0], y + d[1]).changed);
                assert!(c.pill.expanded, "a drag is not a click");
                for _ in 0..60 {
                    c.advance(1. / 60.);
                }
                assert!(!c.pill_home());
                let (mx, my) = centre(c.pill_layout().title);
                c.pointer(Pointer::Down, mx, my);
                c.pointer(Pointer::Move, mx - d[0] - 30. * s, my - d[1] + 20. * s);
                c.pointer(Pointer::Up, mx - d[0] - 30. * s, my - d[1] + 20. * s);
                assert!(c.active());
                for _ in 0..60 {
                    c.advance(1. / 60.);
                }
                assert!(c.pill_home() && !c.active(), "{w}x{h}@{s}: home within 1 s");
                // Pause still acts on press.
                let pause = c.pill_layout().buttons[0].1;
                assert_eq!(
                    c.pointer(Pointer::Down, centre(pause).0, centre(pause).1)
                        .pause,
                    Some(true)
                );
            }
        }
    }

    /// AWL_RUNNER.md G3: the move cursor exactly over the region's inside.
    #[test]
    fn g3_move_cursor_over_the_region_inside() {
        let mut c = capture();
        c.slide = Ease::new(1., 0.);
        c.pointer(Pointer::Down, 600., 500.);
        c.pointer(Pointer::Move, 1000., 800.);
        assert_eq!(c.cursor(), Cursor::Arrow, "drawing a new region");
        c.pointer(Pointer::Up, 1000., 800.);
        c.pointer(Pointer::Move, 800., 650.);
        assert_eq!(c.cursor(), Cursor::Move, "inside");
        for (x, y) in [
            (605., 505.),
            (995., 795.),
            (1005., 505.),
            (300., 650.),
            (800., 900.),
        ] {
            c.pointer(Pointer::Move, x, y);
            assert_eq!(c.cursor(), Cursor::Arrow, "corner or outside at {x},{y}");
        }
        let bar = c.bar().shape;
        let (bx, by) = centre(bar);
        c.pointer(Pointer::Move, bx, by);
        assert_eq!(c.cursor(), Cursor::Arrow, "on the bar");
        // Moving it: the move cursor even where the pointer runs ahead.
        c.pointer(Pointer::Down, 800., 650.);
        assert_eq!(c.cursor(), Cursor::Move);
        c.pointer(Pointer::Move, 1700., 1000.);
        assert_eq!(c.cursor(), Cursor::Move);
        c.pointer(Pointer::Up, 1700., 1000.);
        let r = c.region.unwrap();
        c.pointer(Pointer::Move, (r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
        assert_eq!(c.cursor(), Cursor::Move);
        c.menu_open = true;
        assert_eq!(c.cursor(), Cursor::Arrow, "quality list open");
        c.menu_open = false;
        for t in [Target::Window, Target::Full] {
            c.target = t;
            assert_eq!(c.cursor(), Cursor::Arrow, "{t:?}");
        }
        c.target = Target::Region;
        assert_eq!(c.cursor(), Cursor::Move);
    }
    /// AWL_120 D2: the inner pill sits inside the section and holds the rest.
    #[test]
    fn d2_recording_pill_has_an_inner_pill() {
        let inside = |a: Area, b: Area| {
            a[0] >= b[0] - 1e-3 && a[1] >= b[1] - 1e-3 && a[2] <= b[2] + 1e-3 && a[3] <= b[3] + 1e-3
        };
        for scale in [1., 1.25, 1.5, 2.] {
            for w in [800., 1366., 1920., 3840.] {
                for expanded in [true, false] {
                    let p = pill(w * scale, scale, 26., 26., expanded);
                    let b = p.bounds;
                    let i = p.inner;
                    let inset = PILL_INSET * scale - 1e-3;
                    assert!(i[0] - b[0] >= inset && i[1] - b[1] >= inset);
                    assert!(b[2] - i[2] >= inset && b[3] - i[3] >= inset);
                    assert!(inside(p.dot, i), "dot {w} {scale}");
                    if expanded {
                        assert!(inside(p.title, i) && inside(p.detail, i));
                    }
                    for (_, r) in &p.buttons {
                        assert!(inside(*r, i), "button {w} {scale} {r:?} {i:?}");
                    }
                }
            }
        }
    }
}
