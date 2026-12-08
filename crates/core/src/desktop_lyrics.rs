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
    let half = BAND_H.min(h) / 2.;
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
}
/// The rows around drum position `p` for timed `lines`.
pub fn view(lines: &[(u64, String)], p: f64, w: f64, h: f64, scale: f64) -> View {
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
            // Past lines fade a little more than the coming ones.
            let fade = if d < 0. { 0.4 } else { 0.5 };
            let text = &lines[k].1;
            rows.push(Row {
                text: if text.is_empty() { "♪".into() } else { text.clone() },
                y: ((cy + RADIUS * angle.sin()) * scale) as f32,
                squash: facing as f32,
                alpha: (facing.powf(1.5) * (fade + (1. - fade) * near)) as f32,
                size: (size * scale) as f32,
                bold: near > 0.5,
            });
        }
    }
    View {
        width: (w * scale).round().max(1.) as u32,
        height: ((b[3] - b[1]) * scale).round().max(1.) as u32,
        x0: (SIDE_MARGIN * scale) as f32,
        x1: ((w - SIDE_MARGIN) * scale) as f32,
        rows,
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
}
