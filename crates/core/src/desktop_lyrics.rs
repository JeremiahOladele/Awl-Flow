//! Lyrics on the desktop (AWL_138): the Media tab's timed lyrics drawn on
//! the desktop, behind every window, the current line two thirds down the
//! screen. Lines sit on a turning drum: when a line ends the drum rolls and
//! the next line comes up into its place. Pure: the drum's motion, the
//! band's place, the rows and the next tick. The platform shows the pixels.
use crate::media_tab::{Lyrics, line_at, next_change, position_ms};
use crate::dashboard::Media;
use crate::ui_motion::Ease;

/// One roll from a line to the next.
pub const ROLL_SECONDS: f64 = 0.5;
/// Angle (radians) between neighbouring lines on the drum.
pub const STEP: f64 = 0.42;
/// The drum's radius (DIP): how far apart lines sit near the middle.
pub const RADIUS: f64 = 118.;
/// Lines further round the drum than this are out of sight.
pub const SIGHT: f64 = 1.3;
/// Text sizes (DIP) of the current line and of the others.
pub const MAIN_SIZE: f64 = 34.;
pub const SIDE_SIZE: f64 = 24.;
/// The band the window covers (DIP), centred on the current line.
pub const BAND_H: f64 = 2. * RADIUS + 2. * MAIN_SIZE + 24.;
/// Text is kept this far from the screen's sides (DIP).
pub const SIDE_MARGIN: f64 = 48.;

/// Where the current line sits by default: two thirds down.
pub const DEFAULT_AT: f64 = 2. / 3.;
/// How high and low the lyrics can be moved (AWL_139).
pub const AT_RANGE: (f64, f64) = (0.12, 0.92);
/// The band in monitor DIP: full width, centred `at` (a fraction of the
/// height) down, kept on the screen.
pub fn band(w: f64, h: f64, at: f64) -> [f64; 4] {
    band_styled(w, h, at, &Style::default())
}
/// AWL_154: the band for `style` (its height holds the lines it shows).
pub fn band_styled(w: f64, h: f64, at: f64, style: &Style) -> [f64; 4] {
    let half = style.band_h().min(h) / 2.;
    let at = at.clamp(AT_RANGE.0, AT_RANGE.1);
    let cy = (h * at).clamp(half, h - half);
    [0., cy - half, w, cy + half]
}
/// A drag of the lyrics by `dy` pixels on a screen `h_px` tall, from `at`.
pub fn dragged(at: f64, dy: f64, h_px: f64) -> f64 {
    (at + dy / h_px.max(1.)).clamp(AT_RANGE.0, AT_RANGE.1)
}
/// The wheel seeks this far per notch (AWL_139).
pub const WHEEL_SEEK_MS: f64 = 5_000.;
/// Where the wheel seeks to from `from_ms`: `notches` > 0 forward. Kept
/// inside the song (a second short of its end).
pub fn wheel_target(from_ms: u64, notches: f32, duration_ms: u64) -> u64 {
    let to = from_ms as f64 + f64::from(notches) * WHEEL_SEEK_MS;
    to.clamp(0., duration_ms.saturating_sub(1_000) as f64) as u64
}

/// The drum's position: line index as a float (the current line at rest).
#[derive(Clone, Copy, Debug)]
pub struct Drum {
    pub roll: Ease,
    line: Option<usize>,
}
impl Default for Drum {
    fn default() -> Self {
        Self {
            roll: Ease::spring(0., ROLL_SECONDS),
            line: None,
        }
    }
}
impl Drum {
    /// Follow the current line: the next line rolls in; any other change
    /// (a seek, a new song) jumps. Returns whether anything changed.
    pub fn follow(&mut self, current: Option<usize>) -> bool {
        if current == self.line {
            return false;
        }
        match (self.line, current) {
            (Some(old), Some(new)) if new == old + 1 => self.roll.target(new as f32),
            (_, Some(new)) => self.roll = Ease::spring(new as f32, ROLL_SECONDS),
            (_, None) => self.roll = Ease::spring(-1., ROLL_SECONDS),
        }
        self.line = current;
        true
    }
    pub fn advance(&mut self, dt: f64) -> bool {
        self.roll.advance(dt)
    }
    pub fn rolling(&self) -> bool {
        self.roll.active()
    }
    pub fn line(&self) -> Option<usize> {
        self.line
    }
}

// ---------------------------------------------------------------- AWL_154 styles

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Layout {
    #[default]
    Drum,
    List,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    Left,
    #[default]
    Center,
    Right,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Back {
    #[default]
    None,
    /// A pill behind each line.
    Lines,
    /// One bar behind all the lines.
    Band,
}
/// AWL_154: how the desktop lyrics look (a `lyrics` extension's section).
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub layout: Layout,
    /// Coming lines above the current one.
    pub up: bool,
    pub only_current: bool,
    pub before: usize,
    pub after: usize,
    pub align: Align,
    /// The current line's size (DIP).
    pub size: f64,
    /// Other lines' colour and the current line's (RGB 0..1).
    pub text: [f32; 3],
    pub current: [f32; 3],
    /// Other lines' opacity (None: AWL_138's drum fades).
    pub fade: Option<f64>,
    pub back: Back,
    pub back_color: [f32; 3],
    pub back_opacity: f32,
    pub shadow: bool,
    /// AWL_156: room around the text inside a background, sides and top
    /// and bottom (DIP); None: 0.6 and 0.25 of the text size (AWL_154).
    pub padding: Option<[f64; 2]>,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            layout: Layout::Drum,
            up: false,
            only_current: false,
            before: 3,
            after: 3,
            align: Align::Center,
            size: MAIN_SIZE,
            text: [1., 1., 1.],
            current: [1., 1., 1.],
            fade: None,
            back: Back::None,
            back_color: [0., 0., 0.],
            back_opacity: 0.5,
            shadow: true,
            padding: None,
        }
    }
}
pub const COUNT_MAX: usize = 4;
/// AWL_156: the most padding (DIP).
pub const PAD_MAX: f64 = 60.;
pub const SIZE_RANGE: (f64, f64) = (20., 64.);
impl Style {
    fn scale(&self) -> f64 {
        self.size / MAIN_SIZE
    }
    /// Past and coming lines shown.
    pub fn counts(&self) -> (usize, usize) {
        if self.only_current { (0, 0) } else { (self.before, self.after) }
    }
    /// Lines in the list sit this far apart (DIP).
    pub fn spacing(&self) -> f64 {
        self.size * 1.45
    }
    /// The band's height (DIP): centred on the current line.
    pub fn band_h(&self) -> f64 {
        // AWL_156: room for padded backgrounds above and below.
        let pad = self.padding.map_or(0., |p| 2. * p[1]);
        pad + match self.layout {
            Layout::Drum => BAND_H * self.scale(),
            Layout::List => {
                let (b, a) = self.counts();
                2. * (b.max(a) as f64 * self.spacing() + self.size) + 24. * self.scale()
            }
        }
    }
    /// Parse a `lyrics` section; missing fields take their defaults.
    pub fn parse(v: &serde_json::Value) -> Result<Self, String> {
        use serde_json::Value;
        let mut s = Self::default();
        if v.is_null() {
            return Ok(s);
        }
        if !v.is_object() {
            return Err("lyrics must be an object".into());
        }
        let word = |k: &str, options: &[&str]| -> Result<Option<usize>, String> {
            match v.get(k) {
                None | Some(Value::Null) => Ok(None),
                Some(x) => x
                    .as_str()
                    .and_then(|t| options.iter().position(|o| *o == t))
                    .map(Some)
                    .ok_or_else(|| format!("lyrics.{k} must be {}", options.join(", "))),
            }
        };
        let num = |k: &str, lo: f64, hi: f64| -> Result<Option<f64>, String> {
            match v.get(k) {
                None | Some(Value::Null) => Ok(None),
                Some(x) => x
                    .as_f64()
                    .filter(|n| n.is_finite() && (lo..=hi).contains(n))
                    .map(Some)
                    .ok_or_else(|| format!("lyrics.{k} must be a number from {lo} to {hi}")),
            }
        };
        let flag = |k: &str| -> Result<Option<bool>, String> {
            match v.get(k) {
                None | Some(Value::Null) => Ok(None),
                Some(Value::Bool(b)) => Ok(Some(*b)),
                Some(_) => Err(format!("lyrics.{k} must be true or false")),
            }
        };
        let rgb = |x: Option<&Value>, k: &str| -> Result<Option<[f32; 3]>, String> {
            match x {
                None | Some(Value::Null) => Ok(None),
                Some(c) => c
                    .as_str()
                    .and_then(crate::extensions::color)
                    .map(|c| Some([c[0], c[1], c[2]]))
                    .ok_or_else(|| format!("lyrics.{k} must be #rrggbb")),
            }
        };
        if let Some(i) = word("layout", &["drum", "list"])? {
            s.layout = [Layout::Drum, Layout::List][i];
        }
        // AWL_156: "none" shows only the current line.
        let none = if let Some(i) = word("order", &["down", "up", "none"])? {
            s.up = i == 1;
            i == 2
        } else {
            false
        };
        if let Some(i) = word("align", &["left", "center", "right"])? {
            s.align = [Align::Left, Align::Center, Align::Right][i];
        }
        if let Some(b) = flag("only_current")? {
            s.only_current = b;
        }
        s.only_current |= none;
        // AWL_156: padding, a number (sides; top and bottom 0.4 of it) or
        // { x, y }, each 0–60 DIP.
        let pad_num = |x: Option<&Value>| x.and_then(Value::as_f64).filter(|n| n.is_finite() && (0. ..=PAD_MAX).contains(n));
        let bad = || format!("lyrics.padding must be 0–{PAD_MAX} or {{ x, y }}");
        match v.get("padding") {
            None | Some(Value::Null) => {}
            Some(Value::Object(o)) => {
                let (x, y) = (pad_num(o.get("x")).ok_or_else(bad)?, pad_num(o.get("y")).ok_or_else(bad)?);
                s.padding = Some([x, y]);
            }
            Some(n) => {
                let p = pad_num(Some(n)).ok_or_else(bad)?;
                s.padding = Some([p, p * 0.4]);
            }
        }
        if let Some(b) = flag("shadow")? {
            s.shadow = b;
        }
        if let Some(n) = num("before", 0., COUNT_MAX as f64)? {
            s.before = n.round() as usize;
        }
        if let Some(n) = num("after", 0., COUNT_MAX as f64)? {
            s.after = n.round() as usize;
        }
        if let Some(n) = num("size", SIZE_RANGE.0, SIZE_RANGE.1)? {
            s.size = n;
        }
        s.fade = num("fade", 0.1, 1.)?.or(s.fade);
        if let Some(n) = num("background_opacity", 0., 1.)? {
            s.back_opacity = n as f32;
        }
        match v.get("colors") {
            None | Some(Value::Null) => {}
            Some(c) if c.is_object() => {
                if let Some(t) = rgb(c.get("text"), "colors.text")? {
                    s.text = t;
                }
                if let Some(t) = rgb(c.get("current"), "colors.current")? {
                    s.current = t;
                }
            }
            Some(_) => return Err("lyrics.colors must be an object".into()),
        }
        match v.get("background") {
            None | Some(Value::Null) => {}
            Some(b) if b.is_object() => {
                if let Some(i) = match b.get("kind") {
                    None | Some(Value::Null) => None,
                    Some(k) => Some(
                        k.as_str()
                            .and_then(|t| ["none", "lines", "band"].iter().position(|o| *o == t))
                            .ok_or("lyrics.background.kind must be none, lines or band")?,
                    ),
                } {
                    s.back = [Back::None, Back::Lines, Back::Band][i];
                }
                if let Some(c) = rgb(b.get("color"), "background.color")? {
                    s.back_color = c;
                }
            }
            Some(_) => return Err("lyrics.background must be an object".into()),
        }
        Ok(s)
    }
}

/// One drawn line (pixels, relative to the band's top-left).
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub text: String,
    /// Centre of the line.
    pub y: f32,
    /// Vertical squash from the drum's turn (1 = facing).
    pub squash: f32,
    pub alpha: f32,
    pub size: f32,
    pub bold: bool,
    /// AWL_154: its colour (RGB).
    pub color: [f32; 3],
}
/// What the desktop window draws.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    /// The band's size in pixels.
    pub width: u32,
    pub height: u32,
    /// Text is kept inside x0..x1 (pixels).
    pub x0: f32,
    pub x1: f32,
    pub rows: Vec<Row>,
    /// AWL_154: alignment, background (kind, RGBA) and shadow.
    pub align: Align,
    pub back: Back,
    pub back_color: [f32; 4],
    pub shadow: bool,
    /// AWL_156: background padding in pixels (sides, top and bottom).
    pub pad: Option<[f32; 2]>,
}
impl View {
    /// AWL_154: the background rectangles (pixels) for rows whose text is
    /// `widths` wide (measured by the renderer, one per row).
    pub fn backgrounds(&self, widths: &[f32]) -> Vec<[f32; 4]> {
        let rect = |r: &Row, w: f32| {
            let pad = self.pad.map_or(r.size * 0.6, |p| p[0]);
            let w = (w + 2. * pad).min(self.x1 - self.x0 + 2. * pad);
            let (l, rr) = match self.align {
                Align::Left => (self.x0 - pad, self.x0 - pad + w),
                Align::Center => ((self.x0 + self.x1) / 2. - w / 2., (self.x0 + self.x1) / 2. + w / 2.),
                Align::Right => (self.x1 + pad - w, self.x1 + pad),
            };
            let half = match self.pad {
                None => r.size * 0.75,
                Some(p) => r.size * 0.5 + p[1],
            } * r.squash.max(0.05);
            [l, r.y - half, rr, r.y + half]
        };
        let each: Vec<[f32; 4]> = self.rows.iter().zip(widths).map(|(r, w)| rect(r, *w)).collect();
        match self.back {
            Back::None => Vec::new(),
            Back::Lines => each,
            Back::Band if each.is_empty() => Vec::new(),
            Back::Band => vec![each.iter().fold(each[0], |a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])],
        }
    }
}
/// The rows around drum position `p` for timed `lines`.
pub fn view(lines: &[(u64, String)], p: f64, w: f64, h: f64, scale: f64) -> View {
    view_styled(lines, p, w, h, scale, &Style::default())
}
/// AWL_154: the rows at position `p` in `style`.
pub fn view_styled(lines: &[(u64, String)], p: f64, w: f64, h: f64, scale: f64, style: &Style) -> View {
    let b = band_styled(w, h, DEFAULT_AT, style);
    let cy = (b[3] - b[1]) / 2.;
    // A band taller than the screen is cut to it; the lines shrink to fit.
    let fit = ((b[3] - b[1]) / style.band_h()).min(1.);
    let k_size = style.scale() * fit;
    let spacing = style.spacing() * fit;
    let (before, after) = style.counts();
    let dir = if style.up { -1. } else { 1. };
    let mut rows = Vec::new();
    if p >= 0. && !lines.is_empty() {
        let reach = match style.layout {
            Layout::Drum => SIGHT / STEP,
            Layout::List => COUNT_MAX as f64 + 1.,
        };
        let first = (p - reach).floor().max(0.) as usize;
        let last = (p + reach).ceil() as usize;
        for k in first..=last.min(lines.len() - 1) {
            let d = k as f64 - p;
            // Lines past the counts fade out as they roll away; the drum's
            // own sight already ends at 3, so 3 or more changes nothing.
            let count = if d < 0. { before } else { after };
            let edge = match style.layout {
                Layout::Drum if count >= 3 => 1.,
                _ => (count as f64 + 1. - d.abs()).clamp(0., 1.),
            };
            if edge <= 0. {
                continue;
            }
            let near = (1. - d.abs()).clamp(0., 1.);
            let size = (SIDE_SIZE + (MAIN_SIZE - SIDE_SIZE) * near) * k_size;
            let (y, squash, shade) = match style.layout {
                Layout::Drum => {
                    let angle = d * STEP;
                    if angle.abs() >= SIGHT {
                        continue;
                    }
                    let facing = angle.cos();
                    (cy + dir * RADIUS * k_size * angle.sin(), facing, facing.powf(1.5))
                }
                Layout::List => (cy + dir * d * spacing, 1., 1.),
            };
            // Past lines fade a little more than the coming ones.
            let fade = style.fade.unwrap_or(match style.layout {
                Layout::Drum if d < 0. => 0.4,
                Layout::Drum => 0.5,
                Layout::List => 0.45,
            });
            let mix = near as f32;
            let color = [0, 1, 2].map(|i| style.text[i] + (style.current[i] - style.text[i]) * mix);
            let text = &lines[k].1;
            rows.push(Row {
                text: if text.is_empty() { "♪".into() } else { text.clone() },
                y: (y * scale) as f32,
                squash: squash as f32,
                alpha: (shade * (fade + (1. - fade) * near) * edge) as f32,
                size: (size * scale) as f32,
                bold: near > 0.5,
                color,
            });
        }
    }
    let c = style.back_color;
    View {
        width: (w * scale).round().max(1.) as u32,
        height: ((b[3] - b[1]) * scale).round().max(1.) as u32,
        x0: (SIDE_MARGIN * scale) as f32,
        x1: ((w - SIDE_MARGIN) * scale) as f32,
        rows,
        align: style.align,
        back: style.back,
        back_color: [c[0], c[1], c[2], style.back_opacity],
        shadow: style.shadow,
        pad: style.padding.map(|p| p.map(|v| (v * scale * fit) as f32)),
    }
}
/// Whether there is anything to show: on, a song, timed lyrics.
pub fn showing<'a>(on: bool, media: Option<&Media>, lyrics: &'a Lyrics) -> Option<&'a [(u64, String)]> {
    match (on, media, lyrics) {
        (true, Some(_), Lyrics::Synced(lines)) => Some(lines),
        _ => None,
    }
}
/// The current line for the song now.
pub fn current(media: &Media, lines: &[(u64, String)], now_ms: u64) -> Option<usize> {
    line_at(lines, position_ms(media, now_ms))
}
/// When the desktop lyrics next need work (tick clock, ms): a frame while
/// the drum rolls, else the next line's start while playing, else never.
pub fn next_tick(
    media: Option<&Media>,
    lines: Option<&[(u64, String)]>,
    rolling: bool,
    now_ms: u64,
) -> Option<u64> {
    let lines = lines?;
    if rolling {
        return Some(now_ms + 16);
    }
    let m = media.filter(|m| m.playing)?;
    let pos = position_ms(m, now_ms);
    let next = next_change(lines, pos)?;
    Some(now_ms + (next - pos).max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines() -> Vec<(u64, String)> {
        (0..10).map(|i| (i * 2_000, format!("line {i}"))).collect()
    }
    /// L1: the band sits two thirds down; the current line is its middle.
    #[test]
    fn l1_band_and_current_row() {
        let (w, h) = (1920., 1080.);
        let b = band(w, h, DEFAULT_AT);
        assert!(((b[1] + b[3]) / 2. - 720.).abs() < 1e-9);
        assert!(b[1] >= 0. && b[3] <= h);
        let v = view(&lines(), 3., w, h, 1.5);
        let main = v.rows.iter().find(|r| r.text == "line 3").unwrap();
        assert!((main.y - v.height as f32 / 2.).abs() < 1., "current line in the middle");
        assert!(main.bold && (main.size - (MAIN_SIZE * 1.5) as f32).abs() < 1e-3);
        assert!((main.squash - 1.).abs() < 1e-6 && (main.alpha - 1.).abs() < 1e-6);
        for r in &v.rows {
            assert!(r.y >= 0. && r.y <= v.height as f32, "inside the band");
            if r.text != "line 3" {
                assert!(r.size < main.size && r.alpha < 1. && !r.bold);
            }
        }
        // Earlier lines above, later ones below.
        let y = |t: &str| v.rows.iter().find(|r| r.text == t).unwrap().y;
        assert!(y("line 2") < y("line 3") && y("line 3") < y("line 4"));
        assert!(v.rows.len() >= 5);
        // A short screen still holds the band.
        let b = band(1024., 360., DEFAULT_AT);
        assert!(b[1] >= 0. && b[3] <= 360.);
    }
    /// AWL_139 L5: moving the lyrics up and down stays on screen; the wheel
    /// seeks 5 s a notch inside the song.
    #[test]
    fn l5_move_and_wheel() {
        let (w, h) = (1920., 1080.);
        let at = dragged(DEFAULT_AT, -540., 1080.);
        assert!((at - (DEFAULT_AT - 0.5)).abs() < 1e-9);
        let b = band(w, h, at);
        assert!(((b[1] + b[3]) / 2. - h * at).abs() < 1e-9, "follows the drag");
        assert_eq!(dragged(DEFAULT_AT, -5_000., 1080.), AT_RANGE.0);
        assert_eq!(dragged(DEFAULT_AT, 5_000., 1080.), AT_RANGE.1);
        for at in [0., 0.12, 0.5, 0.92, 1.] {
            let b = band(w, h, at);
            assert!(b[1] >= 0. && b[3] <= h);
        }
        assert_eq!(wheel_target(60_000, 1., 200_000), 65_000);
        assert_eq!(wheel_target(60_000, -2., 200_000), 50_000);
        assert_eq!(wheel_target(2_000, -1., 200_000), 0);
        assert_eq!(wheel_target(198_000, 3., 200_000), 199_000);
    }
    /// L2: the drum rolls one line forward and jumps on anything else.
    #[test]
    fn l2_drum_rolls() {
        let mut d = Drum::default();
        assert!(d.follow(Some(3)));
        assert!(!d.rolling(), "first line: no roll");
        assert_eq!(d.roll.value, 3.);
        assert!(!d.follow(Some(3)));
        d.follow(Some(4));
        assert!(d.rolling());
        d.advance(ROLL_SECONDS * 0.4);
        let mid = d.roll.value;
        assert!(mid > 3. && mid < 4.5, "mid-roll {mid}");
        // Mid-roll the old line has moved up, the new one towards the middle.
        let v = view(&lines(), f64::from(mid), 1920., 1080., 1.);
        let r3 = v.rows.iter().find(|r| r.text == "line 3").unwrap();
        assert!(r3.y < v.height as f32 / 2.);
        while d.advance(1. / 60.) {}
        assert_eq!(d.roll.value, 4.);
        d.follow(Some(8));
        assert!(!d.rolling() && d.roll.value == 8., "a seek jumps");
        d.follow(None);
        assert!(view(&lines(), f64::from(d.roll.value), 1920., 1080., 1.).rows.is_empty());
    }
    /// L3: ticks: a frame while rolling, the next line while playing, else none.
    #[test]
    fn l3_ticks() {
        let m = Media {
            title: "t".into(),
            playing: true,
            position_ms: 2_500,
            sampled_ms: 1_000,
            duration_ms: 30_000,
            ..Default::default()
        };
        let l = lines();
        assert_eq!(next_tick(Some(&m), Some(&l), true, 1_000), Some(1_016));
        assert_eq!(next_tick(Some(&m), Some(&l), false, 1_000), Some(2_500), "line 2 at 4 s");
        let paused = Media {
            playing: false,
            ..m.clone()
        };
        assert_eq!(next_tick(Some(&paused), Some(&l), false, 1_000), None);
        assert_eq!(next_tick(Some(&m), None, false, 1_000), None);
        assert_eq!(current(&m, &l, 1_000), Some(1));
        assert!(showing(true, Some(&m), &Lyrics::Synced(l.clone())).is_some());
        assert!(showing(false, Some(&m), &Lyrics::Synced(l.clone())).is_none());
        assert!(showing(true, Some(&m), &Lyrics::Plain(vec!["a".into()])).is_none());
        assert!(showing(true, None, &Lyrics::Synced(l)).is_none());
    }
    /// AWL_138's drum, kept here as written, for Y2.
    fn drum_1_8(lines: &[(u64, String)], p: f64, w: f64, h: f64, scale: f64) -> Vec<(String, f32, f32, f32, f32, bool)> {
        let b = band(w, h, DEFAULT_AT);
        let cy = (b[3] - b[1]) / 2.;
        let mut rows = Vec::new();
        if p >= 0. {
            let first = (p - SIGHT / STEP).floor().max(0.) as usize;
            let last = (p + SIGHT / STEP).ceil() as usize;
            for k in first..=last.min(lines.len().saturating_sub(1)) {
                let d = k as f64 - p;
                let angle = d * STEP;
                if angle.abs() >= SIGHT || lines.is_empty() {
                    continue;
                }
                let facing = angle.cos();
                let near = (1. - d.abs()).clamp(0., 1.);
                let size = SIDE_SIZE + (MAIN_SIZE - SIDE_SIZE) * near;
                let fade = if d < 0. { 0.4 } else { 0.5 };
                rows.push((
                    lines[k].1.clone(),
                    ((cy + RADIUS * angle.sin()) * scale) as f32,
                    facing as f32,
                    (facing.powf(1.5) * (fade + (1. - fade) * near)) as f32,
                    (size * scale) as f32,
                    near > 0.5,
                ));
            }
        }
        rows
    }
    /// AWL_154 Y1: a lyrics section parses; bad values are refused;
    /// missing fields take their defaults.
    #[test]
    fn y1_style_parse() {
        let v = serde_json::json!({
            "layout": "list", "order": "up", "only_current": true, "before": 1, "after": 4,
            "align": "right", "size": 48, "colors": { "text": "#ff0000", "current": "#00ff00" },
            "fade": 0.3, "background": { "kind": "band", "color": "#0000ff" },
            "background_opacity": 0.8, "shadow": false });
        let s = Style::parse(&v).unwrap();
        assert_eq!((s.layout, s.up, s.only_current, s.before, s.after, s.align), (Layout::List, true, true, 1, 4, Align::Right));
        assert_eq!((s.size, s.fade, s.back, s.back_opacity, s.shadow), (48., Some(0.3), Back::Band, 0.8, false));
        assert_eq!((s.text, s.current, s.back_color), ([1., 0., 0.], [0., 1., 0.], [0., 0., 1.]));
        assert_eq!(Style::parse(&serde_json::json!({})).unwrap(), Style::default());
        assert_eq!(Style::parse(&serde_json::Value::Null).unwrap(), Style::default());
        for bad in [
            serde_json::json!({ "layout": "wheel" }),
            serde_json::json!({ "order": "sideways" }),
            serde_json::json!({ "align": "middle" }),
            serde_json::json!({ "background": { "kind": "glow" } }),
            serde_json::json!({ "before": 5 }),
            serde_json::json!({ "after": -1 }),
            serde_json::json!({ "size": 80 }),
            serde_json::json!({ "fade": 0 }),
            serde_json::json!({ "background_opacity": 1.5 }),
            serde_json::json!({ "colors": { "text": "red" } }),
            serde_json::json!({ "shadow": "yes" }),
            serde_json::json!(3),
        ] {
            assert!(Style::parse(&bad).is_err(), "{bad}");
        }
    }
    /// AWL_154 Y2: the default style draws AWL_138's drum exactly.
    #[test]
    fn y2_default_is_the_drum() {
        let l = lines();
        for p in [-1., 0., 0.5, 3., 3.25, 9.] {
            let v = view(&l, p, 1920., 1080., 1.25);
            let rows: Vec<_> = v.rows.iter().map(|r| (r.text.clone(), r.y, r.squash, r.alpha, r.size, r.bold)).collect();
            assert_eq!(rows, drum_1_8(&l, p, 1920., 1080., 1.25), "at {p}");
            assert!(v.rows.iter().all(|r| r.color == [1., 1., 1.]) && v.back == Back::None && v.shadow);
            assert_eq!(v.align, Align::Center);
        }
        assert_eq!(band(1920., 1080., 0.5), band_styled(1920., 1080., 0.5, &Style::default()));
    }
    /// AWL_154 Y3: the lines shown, in both layouts; order up.
    #[test]
    fn y3_lines_shown() {
        let l = lines();
        let texts = |s: &Style, p: f64| -> Vec<String> {
            let v = view_styled(&l, p, 1920., 1080., 1., s);
            let mut r: Vec<_> = v.rows.iter().map(|r| (r.y, r.text.clone())).collect();
            r.sort_by(|a, b| a.0.total_cmp(&b.0));
            r.into_iter().map(|x| x.1).collect()
        };
        for layout in [Layout::Drum, Layout::List] {
            let s = Style { layout, before: 1, after: 2, ..Style::default() };
            assert_eq!(texts(&s, 5.), ["line 4", "line 5", "line 6", "line 7"], "{layout:?}");
            let s = Style { layout, before: 0, after: 1, ..Style::default() };
            assert_eq!(texts(&s, 5.), ["line 5", "line 6"]);
            let s = Style { layout, only_current: true, ..Style::default() };
            assert_eq!(texts(&s, 5.), ["line 5"]);
            // Kept inside the song.
            let s = Style { layout, before: 2, after: 2, ..Style::default() };
            assert_eq!(texts(&s, 0.), ["line 0", "line 1", "line 2"]);
            assert_eq!(texts(&s, 9.), ["line 7", "line 8", "line 9"]);
            // Order up: coming lines above.
            let s = Style { layout, up: true, before: 1, after: 2, ..Style::default() };
            assert_eq!(texts(&s, 5.), ["line 7", "line 6", "line 5", "line 4"]);
        }
        // The list shows 4 ahead if asked (the drum's sight stops at 3).
        let s = Style { layout: Layout::List, before: 0, after: 4, ..Style::default() };
        assert_eq!(texts(&s, 2.).len(), 5);
    }
    /// AWL_154 Y4: alignment; the band grows with lines and size and holds
    /// every row on screen.
    #[test]
    fn y4_align_and_band() {
        let l = lines();
        for align in [Align::Left, Align::Center, Align::Right] {
            let v = view_styled(&l, 4., 1920., 1080., 1.5, &Style { align, ..Style::default() });
            assert_eq!(v.align, align);
            assert!(v.x0 >= (SIDE_MARGIN * 1.5) as f32 - 1e-3 && v.x1 <= ((1920. - SIDE_MARGIN) * 1.5) as f32 + 1e-3);
            let backs = v.backgrounds(&vec![200.; v.rows.len()]);
            assert!(backs.is_empty());
        }
        let small = Style { layout: Layout::List, before: 1, after: 1, size: 24., ..Style::default() };
        let big = Style { layout: Layout::List, before: 4, after: 4, size: 64., ..Style::default() };
        assert!(small.band_h() < big.band_h());
        assert!(Style { size: 64., ..Style::default() }.band_h() > Style::default().band_h());
        for s in [small, big, Style { size: 64., ..Style::default() }] {
            for (w, h) in [(1920., 1080.), (1280., 720.), (1024., 600.)] {
                for at in [AT_RANGE.0, DEFAULT_AT, AT_RANGE.1] {
                    let b = band_styled(w, h, at, &s);
                    assert!(b[1] >= 0. && b[3] <= h + 1e-9);
                }
                let v = view_styled(&l, 4., w, h, 1., &s);
                for r in &v.rows {
                    assert!(r.y - r.size / 2. >= -1. && r.y + r.size / 2. <= v.height as f32 + 1., "{r:?} in {}", v.height);
                }
            }
        }
    }
    /// AWL_154 Y5: the list rolls with the drum's motion; a seek jumps.
    #[test]
    fn y5_list_motion() {
        let s = Style { layout: Layout::List, ..Style::default() };
        let mut d = Drum::default();
        d.follow(Some(3));
        d.follow(Some(4));
        d.advance(ROLL_SECONDS * 0.4);
        let mid = f64::from(d.roll.value);
        assert!(mid > 3. && mid < 4.5);
        let v = view_styled(&lines(), mid, 1920., 1080., 1., &s);
        let y = |t: &str| v.rows.iter().find(|r| r.text == t).unwrap().y;
        let anchor = v.height as f32 / 2.;
        assert!(y("line 3") < anchor && y("line 4") > y("line 3"), "between lines, the old one above");
        d.follow(Some(8));
        assert!(!d.rolling(), "a seek jumps");
    }
    /// AWL_154 Y6: colours, fade and backgrounds reach the view.
    #[test]
    fn y6_colours_and_background() {
        let base = Style {
            layout: Layout::List,
            text: [0.2, 0.2, 0.2],
            current: [1., 0., 0.],
            fade: Some(0.3),
            back_color: [0., 0., 1.],
            back_opacity: 0.7,
            ..Style::default()
        };
        let v = view_styled(&lines(), 5., 1920., 1080., 1., &base);
        let cur = v.rows.iter().find(|r| r.text == "line 5").unwrap();
        let other = v.rows.iter().find(|r| r.text == "line 6").unwrap();
        assert_eq!((cur.color, cur.alpha), ([1., 0., 0.], 1.));
        assert_eq!(other.color, [0.2, 0.2, 0.2]);
        assert!((other.alpha - 0.3).abs() < 1e-6);
        assert_eq!(v.back_color, [0., 0., 1., 0.7]);
        let widths = vec![300.; v.rows.len()];
        assert!(v.backgrounds(&widths).is_empty(), "none");
        let lines_v = view_styled(&lines(), 5., 1920., 1080., 1., &Style { back: Back::Lines, ..base.clone() });
        let each = lines_v.backgrounds(&widths);
        assert_eq!(each.len(), lines_v.rows.len(), "one per row");
        let band_v = view_styled(&lines(), 5., 1920., 1080., 1., &Style { back: Back::Band, ..base });
        let one = band_v.backgrounds(&widths);
        assert_eq!(one.len(), 1, "one for all");
        assert!(each.iter().all(|r| r[1] >= one[0][1] && r[3] <= one[0][3]));
        let shadowless = view_styled(&lines(), 5., 1920., 1080., 1., &Style { shadow: false, ..Style::default() });
        assert!(!shadowless.shadow);
    }
    /// AWL_156 P1: padding and "coming lines: none" parse.
    #[test]
    fn awl156_p1_parse() {
        use serde_json::json;
        assert_eq!(Style::parse(&json!({ "padding": 20 })).unwrap().padding, Some([20., 8.]));
        assert_eq!(Style::parse(&json!({ "padding": { "x": 30, "y": 0 } })).unwrap().padding, Some([30., 0.]));
        assert_eq!(Style::parse(&json!({})).unwrap().padding, None);
        for bad in [json!(-1), json!(61), json!("20"), json!({ "x": 10 }), json!({ "x": 10, "y": 99 }), json!([1, 2])] {
            assert!(Style::parse(&json!({ "padding": bad })).is_err(), "{bad}");
        }
        let none = Style::parse(&json!({ "order": "none" })).unwrap();
        assert!(none.only_current && !none.up);
        assert!(!Style::parse(&json!({ "order": "up" })).unwrap().only_current);
        assert!(Style::parse(&json!({ "order": "sideways" })).is_err());
    }
    /// AWL_156 P2/P3: no padding is AWL_154 exactly; padding grows pills,
    /// the bar and the band, and every background stays inside the band.
    #[test]
    fn awl156_p3_padding() {
        for layout in [Layout::Drum, Layout::List] {
            for back in [Back::Lines, Back::Band] {
                let base = Style { layout, back, ..Style::default() };
                let plain = view_styled(&lines(), 5., 1920., 1080., 1.5, &base);
                assert_eq!(plain.pad, None);
                let widths = vec![300.; plain.rows.len()];
                // P2: the default pill is AWL_154's (0.6 and 0.75 of the size).
                if back == Back::Lines {
                    let r = &plain.rows[0];
                    let b = plain.backgrounds(&widths)[0];
                    assert!(((b[2] - b[0]) - (300. + 1.2 * r.size)).abs() < 1e-3);
                    assert!(((b[3] - b[1]) - 1.5 * r.size * r.squash.max(0.05)).abs() < 1e-3);
                }
                let padded = Style { padding: Some([24., 10.]), ..base.clone() };
                assert!((padded.band_h() - base.band_h() - 20.).abs() < 1e-9, "the band grows by 2y");
                let v = view_styled(&lines(), 5., 1920., 1080., 1.5, &padded);
                assert_eq!(v.pad, Some([36., 15.]));
                let bgs = v.backgrounds(&widths);
                assert!(!bgs.is_empty());
                if back == Back::Lines {
                    for (r, b) in v.rows.iter().zip(&bgs) {
                        assert!(((b[2] - b[0]) - (300. + 72.)).abs() < 1e-3, "2x wider");
                        let sq = r.squash.max(0.05);
                        assert!(((b[3] - b[1]) - (r.size + 30.) * sq).abs() < 1e-3, "2y taller");
                    }
                } else {
                    let each = view_styled(&lines(), 5., 1920., 1080., 1.5, &Style { back: Back::Lines, ..padded.clone() }).backgrounds(&widths);
                    assert!(each.iter().all(|r| r[0] >= bgs[0][0] && r[1] >= bgs[0][1] && r[2] <= bgs[0][2] && r[3] <= bgs[0][3]), "the bar holds every pill");
                }
                for b in &bgs {
                    assert!(b[1] >= -1e-3 && b[3] <= v.height as f32 + 1e-3, "{layout:?} {back:?}: inside the band");
                }
            }
        }
    }
    /// AWL_156 P4: "none" shows only the current line in both layouts.
    #[test]
    fn awl156_p4_none() {
        for layout in [Layout::Drum, Layout::List] {
            let none = Style::parse(&serde_json::json!({ "order": "none", "layout": if layout == Layout::Drum { "drum" } else { "list" } })).unwrap();
            let only = Style { layout, only_current: true, ..Style::default() };
            let a = view_styled(&lines(), 5., 1920., 1080., 1., &none);
            assert_eq!(a.rows.len(), 1);
            assert_eq!(a, view_styled(&lines(), 5., 1920., 1080., 1., &only));
        }
    }
}
