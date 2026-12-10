//! The top panel's Media tab (AWL_135): album art, progress, controls and
//! lyrics from LRCLIB. Pure: LRC parsing, LRCLIB addresses, position, time
//! text, layout, presses and the next tick. The platform fills
//! [`crate::dashboard::Media`]; the app fetches lyrics.
use crate::dashboard::Media;

/// The Media tab's widest span (DIP).
pub const MEDIA_WIDTH_MAX: f64 = 820.;
/// Album art is decoded to this many pixels square.
pub const ART_PX: u32 = 160;

// ---------------------------------------------------------------- lyrics

/// Lyrics for the current song.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Lyrics {
    /// Nothing asked yet (nothing playing, or the tab never shown).
    #[default]
    Unknown,
    Loading,
    NotFound,
    /// The lookup failed (network); the next song or showing tries again.
    Failed,
    Plain(Vec<String>),
    /// (start ms, line), sorted by time.
    Synced(Vec<(u64, String)>),
}

/// "[mm:ss.xx]" → milliseconds; None for metadata tags like "[ar:...]".
fn stamp(s: &str) -> Option<u64> {
    let (m, sec) = s.split_once(':')?;
    let m: u64 = m.trim().parse().ok()?;
    let sec: f64 = sec.trim().parse().ok()?;
    if !(0. ..60.).contains(&sec) {
        return None;
    }
    Some(m * 60_000 + (sec * 1000.).round() as u64)
}
/// Timed lines of an LRC text, sorted; untimed and metadata lines dropped.
pub fn parse_lrc(text: &str) -> Vec<(u64, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let mut rest = line.trim();
        let mut times = Vec::new();
        while let Some(body) = rest.strip_prefix('[') {
            let Some((tag, after)) = body.split_once(']') else {
                break;
            };
            match stamp(tag) {
                Some(t) => times.push(t),
                None => {
                    times.clear();
                    break;
                }
            }
            rest = after.trim_start();
        }
        let text: String = rest.trim().chars().take(200).collect();
        for t in times {
            out.push((t, text.clone()));
        }
    }
    out.sort_by_key(|l| l.0);
    out
}
/// The line showing at `ms` (the last one started), if any.
pub fn line_at(lines: &[(u64, String)], ms: u64) -> Option<usize> {
    lines.partition_point(|l| l.0 <= ms).checked_sub(1)
}
/// When the next line starts after `ms`.
pub fn next_change(lines: &[(u64, String)], ms: u64) -> Option<u64> {
    lines.get(lines.partition_point(|l| l.0 <= ms)).map(|l| l.0)
}
/// An LRCLIB record's fields → lyrics.
pub fn lyrics_from(synced: Option<&str>, plain: Option<&str>, instrumental: bool) -> Lyrics {
    if instrumental {
        return Lyrics::NotFound;
    }
    if let Some(s) = synced {
        let lines = parse_lrc(s);
        if lines.iter().any(|l| !l.1.is_empty()) {
            return Lyrics::Synced(lines);
        }
    }
    if let Some(p) = plain {
        let lines: Vec<String> = p
            .lines()
            .map(|l| l.trim().chars().take(200).collect())
            .collect();
        if lines.iter().any(|l: &String| !l.is_empty()) {
            return Lyrics::Plain(lines);
        }
    }
    Lyrics::NotFound
}
/// Percent-encoding for a query value (RFC 3986 unreserved kept).
pub fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}
pub const LRCLIB: &str = "https://lrclib.net/api";
/// The exact lookup: title, artist, album (if any), length in whole
/// seconds (if known). Nothing else is sent (owner, 2026-12-08).
pub fn lrclib_get_url(m: &Media) -> String {
    let mut url = format!(
        "{LRCLIB}/get?track_name={}&artist_name={}",
        encode(&m.title),
        encode(&m.artist)
    );
    if !m.album.trim().is_empty() {
        url.push_str(&format!("&album_name={}", encode(&m.album)));
    }
    if m.duration_ms > 0 {
        url.push_str(&format!("&duration={}", (m.duration_ms + 500) / 1000));
    }
    url
}
/// The fallback search: title and artist only.
pub fn lrclib_search_url(m: &Media) -> String {
    format!(
        "{LRCLIB}/search?track_name={}&artist_name={}",
        encode(&m.title),
        encode(&m.artist)
    )
}
/// What identifies a song for the lyrics cache.
pub fn song_key(m: &Media) -> String {
    format!(
        "{}\u{1f}{}\u{1f}{}\u{1f}{}",
        m.title,
        m.artist,
        m.album,
        (m.duration_ms + 500) / 1000
    )
}

// ---------------------------------------------------------------- position

/// Position now (ms): playing moves on from the sample, clamped to the
/// length; paused stays. `now_ms` is the same clock as `sampled_ms`.
pub fn position_ms(m: &Media, now_ms: u64) -> u64 {
    let p = if m.playing {
        m.position_ms + now_ms.saturating_sub(m.sampled_ms)
    } else {
        m.position_ms
    };
    if m.duration_ms > 0 {
        p.min(m.duration_ms)
    } else {
        p
    }
}
/// "4:07", or "1:02:03" past an hour.
pub fn time_text(ms: u64) -> String {
    let s = ms / 1000;
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}
/// The visualizer's frame interval while playing (AWL_136, owner: live dots).
pub const FRAME_MS: u64 = 33;
/// When the tab must next redraw (ms on the same clock): one frame on while
/// it is open, visible and playing (the dots, wave, time and lyric line all
/// move); None otherwise, so Awl rests (owner, 2026-12-08).
pub fn next_tick(m: Option<&Media>, _lyrics: &Lyrics, showing: bool, now_ms: u64) -> Option<u64> {
    let m = m.filter(|m| showing && m.playing)?;
    let pos = position_ms(m, now_ms);
    if m.duration_ms > 0 && pos >= m.duration_ms {
        return None;
    }
    Some(now_ms + FRAME_MS)
}

// ---------------------------------------------------------------- visuals

/// Smoothed loudness 0..1: rises at once, falls over about 0.4 s.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pulse {
    pub level: f32,
    last_ms: u64,
}
/// Fall time constant (ms): 10% left after ~0.4 s.
const FALL_MS: f32 = 174.;
impl Pulse {
    /// Feed Windows' output peak (0..1, linear) at tick `now_ms`.
    pub fn update(&mut self, peak: f32, now_ms: u64) {
        // Square root: quiet music still moves the dots visibly.
        let target = peak.clamp(0., 1.).sqrt();
        let dt = now_ms.saturating_sub(self.last_ms).min(1000) as f32;
        self.last_ms = now_ms;
        self.level = if target >= self.level {
            target
        } else {
            target.max(self.level * (-dt / FALL_MS).exp())
        };
    }
}
/// Lobes of the art's scalloped ("cookie") outline and their depth.
pub const LOBES: f64 = 12.;
pub const LOBE_DEPTH: f64 = 0.07;
/// The outline's radius at angle `a` for an outer radius `r`.
pub fn cookie_radius(a: f64, r: f64) -> f64 {
    r * (1. - LOBE_DEPTH * (1. - (LOBES * a).cos()) / 2.)
}
/// Visualizer dots: count, gap from the art, largest push, dot radius.
pub const DOTS: usize = 40;
pub const DOT_GAP: f64 = 10.;
pub const DOT_PUSH: f64 = 10.;
pub const DOT_R: f64 = 2.4;
/// Dot centres for `level` (0..1) at visual time `t` (seconds of play).
pub fn dots(art: [f64; 4], level: f32, t: f64) -> Vec<[f64; 2]> {
    let (cx, cy) = ((art[0] + art[2]) / 2., (art[1] + art[3]) / 2.);
    let base = (art[2] - art[0]) / 2. + DOT_GAP;
    (0..DOTS)
        .map(|i| {
            let k = i as f64;
            let a = std::f64::consts::TAU * k / DOTS as f64 - std::f64::consts::FRAC_PI_2;
            let pattern = 0.55
                + 0.45 * (k * 0.9 + t * 2.1).sin() * (k * 0.37 - t * 1.3).sin();
            let r = base + DOT_PUSH * f64::from(level.clamp(0., 1.)) * pattern.clamp(0., 1.);
            [cx + r * a.cos(), cy + r * a.sin()]
        })
        .collect()
}
/// The played track's wave: height (DIP) and wavelength.
pub const WAVE_H: f64 = 3.;
pub const WAVE_LEN: f64 = 14.;

// ---------------------------------------------------------------- layout

/// Rectangles (DIP) inside the content area under the tab row.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub area: [f64; 4],
    /// The art plus its visualizer ring.
    pub ring: [f64; 4],
    pub art: [f64; 4],
    pub title: [f64; 4],
    pub artist: [f64; 4],
    pub album: [f64; 4],
    pub elapsed: [f64; 4],
    pub total: [f64; 4],
    /// The progress bar's hit area; the drawn track is its middle line.
    pub bar: [f64; 4],
    /// Shuffle, previous, play/pause, next, repeat.
    pub buttons: [[f64; 4]; 5],
    pub lyrics: [f64; 4],
    pub lyrics_title: [f64; 4],
    pub lines: [f64; 4],
    pub source: [f64; 4],
    /// AWL_138: "Lyrics on desktop", right of the heading.
    pub desktop: [f64; 4],
    /// AWL_140: the speaker glyph and the volume slider's hit area (its
    /// drawn track is the middle line), under the buttons.
    pub volume_icon: [f64; 4],
    pub volume: [f64; 4],
    /// AWL_140: minimise the player into the library (search and queue).
    pub minimise: [f64; 4],
    /// AWL_156: stop the playing app (left of minimise).
    pub stop: [f64; 4],
}
pub fn layout(area: [f64; 4]) -> Layout {
    let [l, t, r, b] = area;
    let (w, h) = (r - l, b - t);
    let lw = (w * 0.34).clamp(150., 300.);
    let lyrics = [r - lw, t, r, b];
    let box_side = (h - 24.).min(w * 0.28).clamp(100., 250.);
    let cy = (t + b) / 2.;
    let ring = [l, cy - box_side / 2., l + box_side, cy + box_side / 2.];
    let margin = DOT_GAP + DOT_PUSH + DOT_R + 2.;
    let art = [
        ring[0] + margin,
        ring[1] + margin,
        ring[2] - margin,
        ring[3] - margin,
    ];
    let x0 = ring[2] + 16.;
    let x1 = lyrics[0] - 20.;
    let top = t + (h - 220.).max(0.) / 2.;
    let minimise = [x1 - 30., t + 4., x1, t + 34.];
    let stop = [x1 - 64., t + 4., x1 - 34., t + 34.];
    let title = [x0, top, x1 - 68., top + 34.];
    let artist = [x0, top + 38., x1, top + 60.];
    let album = [x0, top + 62., x1, top + 82.];
    let by = top + 126.;
    let tw = 44f64.min((x1 - x0) * 0.2);
    let elapsed = [x0, by - 10., x0 + tw, by + 10.];
    let total = [x1 - tw, by - 10., x1, by + 10.];
    let bar = [elapsed[2] + 8., by - 9., total[0] - 8., by + 9.];
    let unit = ((x1 - x0 - 32.) / 5.6).min(40.);
    let play = unit * 1.6;
    let row = top + 166.;
    let cx = (x0 + x1) / 2.;
    let mut x = cx - (4. * unit + play + 32.) / 2.;
    let buttons = std::array::from_fn(|i| {
        let bw = if i == 2 { play } else { unit };
        let rect = [x, row, x + bw, row + unit];
        x += bw + 8.;
        rect
    });
    let vy = row + unit + 24.;
    let volume_icon = [x0, vy - 11., x0 + 22., vy + 11.];
    let volume = [x0 + 30., vy - 9., x1, vy + 9.];
    let lyrics_title = [lyrics[0] + 14., t + 12., r - 14., t + 38.];
    let source = [lyrics[0] + 14., b - 34., r - 14., b - 10.];
    let lines = [lyrics[0] + 14., t + 46., r - 14., source[1] - 8.];
    let desktop = [r - 14. - 32., t + 9., r - 14., t + 41.];
    Layout {
        area,
        ring,
        art,
        title,
        artist,
        album,
        elapsed,
        total,
        bar,
        buttons,
        lyrics,
        lyrics_title,
        lines,
        source,
        desktop,
        volume_icon,
        volume,
        minimise,
        stop,
    }
}

/// What a press on the Media tab does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Press {
    Shuffle,
    Previous,
    PlayPause,
    Next,
    Repeat,
    /// Seek to this fraction (0..1) of the length.
    Seek(f64),
    /// AWL_137: open or close the source picker.
    SourceMenu,
    /// A press outside the open picker closes it.
    CloseMenu,
    /// Show this session (index into `Media::sources`); None = follow
    /// Windows again.
    Source(Option<usize>),
    /// AWL_138: lyrics on the desktop on/off.
    DesktopLyrics,
    /// AWL_140: set the volume to this fraction (starts a drag).
    Volume(f64),
    /// AWL_140: minimise the player into the library.
    Library,
    /// AWL_156: stop the app playing (it leaves the Media tab).
    Stop,
    /// AWL_140: the picker's Spotify / YouTube Music row: the library
    /// opens with that provider.
    Provider(crate::music_library::Provider),
    /// AWL_153: set the app's repeat mode (0 none, 1 track, 2 list).
    RepeatTo(u8),
}
/// AWL_140: the volume (0..1) under DIP `x` on the slider.
pub fn volume_fraction(l: &Layout, x: f64) -> f64 {
    ((x - l.volume[0]) / (l.volume[2] - l.volume[0]).max(1.)).clamp(0., 1.)
}
/// AWL_140: the hover index of the minimise button (after the five
/// player buttons).
pub const HOVER_MINIMISE: usize = 5;
/// AWL_156: the hover index of the stop button.
pub const HOVER_STOP: usize = 6;
/// AWL_156: the song stopped from the Media tab: its app and title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stopped {
    pub app_id: String,
    pub source: String,
    pub title: String,
}
impl Stopped {
    pub fn of(m: &Media) -> Self {
        Self { app_id: m.app_id.clone(), source: m.source.clone(), title: m.title.clone() }
    }
}
/// AWL_156: what the Media tab (and the island, the lyrics) shows: a
/// stopped song is hidden while it isn't playing; when it plays again or
/// another song or app shows, it is back and the stop is forgotten.
pub fn after_stop(m: Option<Media>, stopped: &mut Option<Stopped>) -> Option<Media> {
    let Some(s) = stopped.as_ref() else { return m };
    match m {
        Some(m) if !m.playing && Stopped::of(&m) == *s => None,
        // Nothing playing at all: the stop holds until something shows.
        None => None,
        other => {
            *stopped = None;
            other
        }
    }
}
/// AWL_139: the loop toggle shows when the app can repeat a track, or
/// when Awl can loop it itself by seeking back to the start.
pub fn loop_shown(m: &Media) -> bool {
    m.repeat.is_some() || (m.can_seek && m.duration_ms > 0)
}
/// AWL_153: the loop button's mode now. Spotify (signed in and playing):
/// the library's mode; an app with repeat: its mode; else Awl's own loop.
pub fn loop_mode(m: &Media, awl_loop: bool, library: crate::music_library::LoopMode, spotify: bool) -> crate::music_library::LoopMode {
    use crate::music_library::LoopMode as L;
    if spotify {
        return library;
    }
    match m.repeat {
        Some(1) => L::Track,
        Some(2) => L::QueueLoop,
        Some(_) => L::Queue,
        None if awl_loop => L::Track,
        None => L::Queue,
    }
}
/// AWL_153: the mode a loop press moves to: song → queue once → queue
/// looped; without the app's repeat only song ↔ off.
pub fn next_loop(now: crate::music_library::LoopMode, m: &Media, spotify: bool) -> crate::music_library::LoopMode {
    use crate::music_library::LoopMode as L;
    if spotify || m.repeat.is_some() {
        return match now {
            L::Track => L::Queue,
            L::Queue => L::QueueLoop,
            L::QueueLoop => L::Track,
        };
    }
    if now == L::Track { L::Queue } else { L::Track }
}
/// AWL_153: whether the playing app is Spotify (its own repeat is then
/// set through Spotify when signed in).
pub fn is_spotify(m: &Media) -> bool {
    m.source.to_lowercase().contains("spotify")
}
/// Whether the song loops: the app repeats this track, or (when the app
/// has no repeat) Awl's own loop is on.
pub fn looping(m: &Media, awl_loop: bool) -> bool {
    match m.repeat {
        Some(r) => r == 1,
        None => awl_loop && loop_shown(m),
    }
}
/// Awl's own loop seeks back this long before the end, so the app has not
/// moved on to the next song yet.
pub const LOOP_LEAD_MS: u64 = 700;
/// When Awl's own loop must seek back to the start (tick clock ms).
pub fn loop_due(m: &Media, awl_loop: bool, now_ms: u64) -> Option<u64> {
    if !awl_loop || m.repeat.is_some() || !m.playing || !m.can_seek || m.duration_ms <= 2 * LOOP_LEAD_MS {
        return None;
    }
    let pos = position_ms(m, now_ms);
    Some(now_ms + (m.duration_ms - LOOP_LEAD_MS).saturating_sub(pos))
}
/// The fraction of the bar under DIP `x` (dragging the timeline).
pub fn bar_fraction(l: &Layout, x: f64) -> f64 {
    ((x - l.bar[0]) / (l.bar[2] - l.bar[0]).max(1.)).clamp(0., 1.)
}
/// Height (DIP) of one source picker row.
pub const MENU_ROW: f64 = 40.;
/// Whether the source pill offers the picker. AWL_140: always (Spotify
/// and YouTube Music are always offered); before, only with more than one
/// session or a hand-picked one.
pub fn has_picker(_m: &Media) -> bool {
    true
}
/// The open picker's rows, bottom up from the pill over the lyrics:
/// "Automatic" first, then each session; as many as fit under the
/// "Lyrics" heading and the provider row.
pub fn menu_rows(l: &Layout, m: &Media) -> Vec<[f64; 4]> {
    let bottom = l.source[1] - 6.;
    let fit = ((bottom - l.lyrics_title[3] - 4.) / MENU_ROW).floor().max(2.) as usize - 1;
    let n = (m.sources.len() + 1).min(fit);
    let top = bottom - n as f64 * MENU_ROW;
    (0..n)
        .map(|i| {
            let y = top + i as f64 * MENU_ROW;
            [l.source[0], y, l.source[2], y + MENU_ROW]
        })
        .collect()
}
/// AWL_140: the provider row above the open picker's rows: Spotify on the
/// left half, YouTube Music on the right.
pub fn provider_row(l: &Layout, m: &Media) -> [[f64; 4]; 2] {
    let rows = menu_rows(l, m);
    let top = rows.first().map_or(l.source[1] - 6., |r| r[1]) - MENU_ROW;
    let mid = (l.source[0] + l.source[2]) / 2.;
    [
        [l.source[0], top, mid - 2., top + MENU_ROW],
        [mid + 2., top, l.source[2], top + MENU_ROW],
    ]
}
/// The provider under DIP `(x, y)` in the open picker.
pub fn provider_at(l: &Layout, m: &Media, x: f64, y: f64) -> Option<crate::music_library::Provider> {
    use crate::music_library::Provider;
    provider_row(l, m)
        .iter()
        .position(|r| x >= r[0] && x < r[2] && y >= r[1] && y < r[3])
        .map(|i| [Provider::Spotify, Provider::YouTubeMusic][i])
}
/// The picker row under DIP `(x, y)`.
pub fn menu_row_at(l: &Layout, m: &Media, x: f64, y: f64) -> Option<usize> {
    menu_rows(l, m)
        .iter()
        .position(|r| x >= r[0] && x < r[2] && y >= r[1] && y < r[3])
}
pub fn press(l: &Layout, m: Option<&Media>, menu_open: bool, x: f64, y: f64) -> Option<Press> {
    let inside = |r: [f64; 4]| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
    let picker = m.is_some_and(has_picker);
    if !(menu_open && picker) {
        if inside(l.minimise) {
            return Some(Press::Library);
        }
        if m.is_some() && inside(l.stop) {
            return Some(Press::Stop);
        }
        if inside(l.volume) {
            return Some(Press::Volume(volume_fraction(l, x)));
        }
    }
    let m = m?;
    if menu_open && has_picker(m) {
        if inside(l.source) {
            return Some(Press::SourceMenu);
        }
        if let Some(p) = provider_at(l, m, x, y) {
            return Some(Press::Provider(p));
        }
        return Some(match menu_row_at(l, m, x, y) {
            Some(0) => Press::Source(None),
            Some(i) => Press::Source(Some(i - 1)),
            None => Press::CloseMenu,
        });
    }
    if inside(l.source) && has_picker(m) {
        return Some(Press::SourceMenu);
    }
    if inside(l.desktop) {
        return Some(Press::DesktopLyrics);
    }
    if inside(l.bar) && m.can_seek && m.duration_ms > 0 {
        return Some(Press::Seek(((x - l.bar[0]) / (l.bar[2] - l.bar[0])).clamp(0., 1.)));
    }
    let shown = [
        m.shuffle.is_some(),
        m.can_previous,
        true,
        m.can_next,
        loop_shown(m),
    ];
    let presses = [
        Press::Shuffle,
        Press::Previous,
        Press::PlayPause,
        Press::Next,
        Press::Repeat,
    ];
    (0..5)
        .find(|&i| shown[i] && inside(l.buttons[i]))
        .map(|i| presses[i])
}

/// Drawing data (pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub layout: [[f32; 4]; 13],
    pub media: Option<Media>,
    pub elapsed: String,
    pub total: String,
    /// Progress 0..1 (0 when the length is unknown).
    pub progress: f32,
    /// (text, emphasis 0..1) for each lyric row shown, top to bottom.
    pub lines: Vec<(String, f32)>,
    /// A status line in place of lyrics ("No lyrics found").
    pub lyrics_note: Option<&'static str>,
    pub hover: Option<usize>,
    /// AWL_136: the art's outline (pixels, closed), the visualizer dots
    /// and their radius, and the played wave (height px, phase rad,
    /// wavelength px).
    pub shape: Vec<[f32; 2]>,
    pub dots: Vec<[f32; 2]>,
    pub dot_r: f32,
    pub wave: (f32, f32, f32),
    /// AWL_137: the pill's drop-down arrow, and the open picker's rows.
    pub chevron: bool,
    pub menu: Vec<MenuRow>,
    /// AWL_140: the open picker's provider halves (pixels), and which
    /// one is hovered (0 Spotify, 1 YouTube Music).
    pub providers: Option<[[f32; 4]; 2]>,
    pub provider_hover: Option<usize>,
    /// AWL_138: the desktop-lyrics button and whether they are on.
    pub desktop: [f32; 4],
    pub desktop_on: bool,
    /// AWL_139: the loop toggle is lit.
    pub looping: bool,
    /// AWL_153: the loop button's mode (its icon).
    pub loop_mode: crate::music_library::LoopMode,
    /// AWL_140: the speaker glyph, the slider (hit area) and the level
    /// (None until Windows answered); the minimise button.
    pub volume_icon: [f32; 4],
    pub volume_rect: [f32; 4],
    pub volume: Option<f32>,
    pub minimise: [f32; 4],
    /// AWL_156: the stop button (drawn while there is media).
    pub stop: [f32; 4],
    /// AWL_140: Some while the player is minimised into the library (the
    /// source pill and picker still draw from this view).
    pub library: Option<crate::music_library::View>,
}
/// One drawn row of the source picker (pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct MenuRow {
    pub rect: [f32; 4],
    pub name: String,
    /// The session's song, "Playing"/"Paused", or what Automatic does.
    pub detail: String,
    pub selected: bool,
    pub playing: bool,
    pub hover: bool,
}
/// Index names into `View::layout`.
pub mod part {
    pub const ART: usize = 0;
    pub const TITLE: usize = 1;
    pub const ARTIST: usize = 2;
    pub const ALBUM: usize = 3;
    pub const ELAPSED: usize = 4;
    pub const TOTAL: usize = 5;
    pub const BAR: usize = 6;
    pub const LYRICS: usize = 7;
    pub const LYRICS_TITLE: usize = 8;
    pub const LINES: usize = 9;
    pub const SOURCE: usize = 10;
    pub const AREA: usize = 11;
    /// Buttons are in `View::buttons`.
    pub const _RESERVED: usize = 12;
}
/// Rows of lyrics that fit `height` DIP at `row` DIP each.
pub const LYRIC_ROW: f64 = 22.;
#[allow(clippy::too_many_arguments)]
pub fn view(
    l: &Layout,
    media: Option<&Media>,
    lyrics: &Lyrics,
    now_ms: u64,
    hover: Option<usize>,
    level: f32,
    menu: Option<Option<usize>>,
    scale: f64,
) -> (View, [[f32; 4]; 5]) {
    let px = |r: [f64; 4]| r.map(|v| (v * scale) as f32);
    let pt = |p: [f64; 2]| [(p[0] * scale) as f32, (p[1] * scale) as f32];
    let pos = media.map_or(0, |m| position_ms(m, now_ms));
    let duration = media.map_or(0, |m| m.duration_ms);
    // Visual time follows the song, so everything rests while paused.
    let t = pos as f64 / 1000.;
    let playing = media.is_some_and(|m| m.playing);
    let level = if playing { level } else { 0. };
    let (cx, cy) = ((l.art[0] + l.art[2]) / 2., (l.art[1] + l.art[3]) / 2.);
    let outer = (l.art[2] - l.art[0]) / 2.;
    let shape = (0..144)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / 144.;
            let r = cookie_radius(a, outer);
            pt([cx + r * a.cos(), cy + r * a.sin()])
        })
        .collect();
    let progress = if duration > 0 {
        (pos as f64 / duration as f64).clamp(0., 1.)
    } else {
        0.
    };
    let rows = (((l.lines[3] - l.lines[1]) / LYRIC_ROW).floor() as usize).max(1);
    let (lines, note) = match (media, lyrics) {
        (None, _) => (Vec::new(), None),
        (_, Lyrics::Synced(all)) => {
            let current = line_at(all, pos);
            // The current line sits on the second row.
            let first = current.map_or(0, |c| c.saturating_sub(1));
            let lines = all
                .iter()
                .enumerate()
                .skip(first)
                .take(rows)
                .map(|(i, (_, text))| {
                    let emphasis = if Some(i) == current { 1. } else { 0. };
                    (if text.is_empty() { "♪".into() } else { text.clone() }, emphasis)
                })
                .collect();
            (lines, None)
        }
        (_, Lyrics::Plain(all)) => (
            all.iter().take(rows).map(|t| (t.clone(), 0.5)).collect(),
            None,
        ),
        (_, Lyrics::NotFound) => (Vec::new(), Some("No lyrics found")),
        (_, Lyrics::Failed) => (Vec::new(), Some("Lyrics unavailable")),
        (_, Lyrics::Loading | Lyrics::Unknown) => (Vec::new(), Some("Looking for lyrics…")),
    };
    let chevron = media.is_some_and(has_picker);
    let providers = match (media, menu) {
        (Some(m), Some(_)) if chevron => Some(provider_row(l, m).map(px)),
        _ => None,
    };
    let menu = match (media, menu) {
        (Some(m), Some(hover)) if chevron => menu_rows(l, m)
            .into_iter()
            .enumerate()
            .map(|(i, r)| {
                let (name, detail, selected, playing) = if i == 0 {
                    let current = m.sources.get(m.shown).map_or("", |s| s.name.as_str());
                    (
                        "Automatic".to_string(),
                        if m.pinned || current.is_empty() {
                            "Follow what Windows shows".to_string()
                        } else {
                            format!("Following {current}")
                        },
                        !m.pinned,
                        false,
                    )
                } else {
                    let s = &m.sources[i - 1];
                    let state = if s.playing { "Playing" } else { "Paused" };
                    (
                        if s.name.is_empty() { "Unknown app".into() } else { s.name.clone() },
                        if s.title.is_empty() {
                            state.to_string()
                        } else {
                            format!("{state} · {}", s.title)
                        },
                        m.pinned && m.shown == i - 1,
                        s.playing,
                    )
                };
                MenuRow {
                    rect: px(r),
                    name,
                    detail,
                    selected,
                    playing,
                    hover: hover == Some(i),
                }
            })
            .collect(),
        _ => Vec::new(),
    };
    let view = View {
        providers,
        provider_hover: None,
        desktop: px(l.desktop),
        volume_icon: px(l.volume_icon),
        volume_rect: px(l.volume),
        volume: None,
        minimise: px(l.minimise),
        stop: px(l.stop),
        library: None,
        desktop_on: false,
        looping: false,
        loop_mode: crate::music_library::LoopMode::Queue,
        chevron,
        menu,
        layout: [
            px(l.art),
            px(l.title),
            px(l.artist),
            px(l.album),
            px(l.elapsed),
            px(l.total),
            px(l.bar),
            px(l.lyrics),
            px(l.lyrics_title),
            px(l.lines),
            px(l.source),
            px(l.area),
            [0.; 4],
        ],
        media: media.cloned(),
        elapsed: time_text(pos),
        total: if duration > 0 {
            time_text(duration)
        } else {
            "—".into()
        },
        progress: progress as f32,
        lines,
        lyrics_note: note,
        hover,
        shape,
        dots: dots(l.art, level, t).into_iter().map(pt).collect(),
        dot_r: (DOT_R * scale) as f32,
        wave: (
            // Grows in over the first few % so a fresh song starts flat.
            (WAVE_H * scale * (progress * 25.).min(1.)) as f32,
            (t * 5.) as f32,
            (WAVE_LEN * scale) as f32,
        ),
    };
    (view, l.buttons.map(px))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AWL_156 S2: a stopped song hides until it plays again or another
    /// song or app shows.
    #[test]
    fn awl156_s2_after_stop() {
        let mut paused = song();
        paused.playing = false;
        let mut stopped = Some(Stopped::of(&paused));
        assert_eq!(after_stop(Some(paused.clone()), &mut stopped), None);
        assert_eq!(after_stop(None, &mut stopped), None);
        assert!(stopped.is_some(), "still stopped");
        let playing = song();
        assert_eq!(after_stop(Some(playing.clone()), &mut stopped), Some(playing.clone()));
        assert!(stopped.is_none(), "playing again ends the stop");
        assert_eq!(after_stop(Some(paused.clone()), &mut stopped), Some(paused.clone()), "then a pause shows");
        let mut other = paused.clone();
        other.title = "Another".into();
        let mut stopped = Some(Stopped::of(&paused));
        assert_eq!(after_stop(Some(other.clone()), &mut stopped), Some(other));
        assert!(stopped.is_none());
        let mut app = paused.clone();
        app.source = "Other app".into();
        app.app_id = "other".into();
        let mut stopped = Some(Stopped::of(&paused));
        assert!(after_stop(Some(app), &mut stopped).is_some());
        let mut none = None;
        assert_eq!(after_stop(Some(paused.clone()), &mut none), Some(paused), "nothing stopped");
    }
    fn song() -> Media {
        Media {
            title: "Song & Dance".into(),
            artist: "Ana Ñ".into(),
            album: "Live/1".into(),
            playing: true,
            position_ms: 10_000,
            duration_ms: 200_400,
            sampled_ms: 5_000,
            can_seek: true,
            can_previous: true,
            can_next: true,
            shuffle: Some(false),
            repeat: Some(0),
            ..Default::default()
        }
    }

    /// M1: LRC parsing and line lookups.
    #[test]
    fn m1_lrc() {
        let lrc = "[ar:Someone]\n[00:05.00]first\n[01:02.50] hi\n[00:30.00][01:30.25]twice\nno stamp\n[00:40.00]";
        let lines = parse_lrc(lrc);
        assert_eq!(
            lines,
            vec![
                (5_000, "first".into()),
                (30_000, "twice".into()),
                (40_000, String::new()),
                (62_500, "hi".into()),
                (90_250, "twice".into()),
            ]
        );
        assert_eq!(line_at(&lines, 4_999), None);
        assert_eq!(line_at(&lines, 5_000), Some(0));
        assert_eq!(line_at(&lines, 62_499), Some(2));
        assert_eq!(line_at(&lines, 62_500), Some(3));
        assert_eq!(line_at(&lines, 1_000_000), Some(4));
        assert_eq!(next_change(&lines, 0), Some(5_000));
        assert_eq!(next_change(&lines, 5_000), Some(30_000));
        assert_eq!(next_change(&lines, 90_250), None);
    }
    /// M2: LRCLIB addresses and record → lyrics.
    #[test]
    fn m2_lrclib() {
        let m = song();
        assert_eq!(
            lrclib_get_url(&m),
            "https://lrclib.net/api/get?track_name=Song%20%26%20Dance&artist_name=Ana%20%C3%91&album_name=Live%2F1&duration=200"
        );
        let bare = Media {
            album: String::new(),
            duration_ms: 0,
            ..song()
        };
        assert_eq!(
            lrclib_get_url(&bare),
            "https://lrclib.net/api/get?track_name=Song%20%26%20Dance&artist_name=Ana%20%C3%91"
        );
        assert_eq!(
            lrclib_search_url(&m),
            "https://lrclib.net/api/search?track_name=Song%20%26%20Dance&artist_name=Ana%20%C3%91"
        );
        assert!(matches!(
            lyrics_from(Some("[00:01.00]a"), Some("a"), false),
            Lyrics::Synced(_)
        ));
        assert_eq!(
            lyrics_from(None, Some("a\n\nb"), false),
            Lyrics::Plain(vec!["a".into(), String::new(), "b".into()])
        );
        assert_eq!(lyrics_from(Some("[00:01.00]a"), None, true), Lyrics::NotFound);
        assert_eq!(lyrics_from(Some(""), Some("  "), false), Lyrics::NotFound);
        assert_eq!(lyrics_from(None, None, false), Lyrics::NotFound);
    }
    /// M3: position and time text.
    #[test]
    fn m3_position() {
        let m = song();
        assert_eq!(position_ms(&m, 5_000), 10_000);
        assert_eq!(position_ms(&m, 7_500), 12_500);
        assert_eq!(position_ms(&m, 10_000_000), 200_400, "clamped");
        let paused = Media {
            playing: false,
            ..song()
        };
        assert_eq!(position_ms(&paused, 99_000), 10_000);
        assert_eq!(time_text(247_900), "4:07");
        assert_eq!(time_text(3_723_000), "1:02:03");
        assert_eq!(time_text(0), "0:00");
    }
    /// AWL_136 V5 (replaces AWL_135 M6, owner: live dots): a frame on
    /// only while open, visible and playing.
    #[test]
    fn v5_ticks() {
        let m = song();
        let none = Lyrics::NotFound;
        assert_eq!(next_tick(Some(&m), &none, false, 5_000), None, "not showing");
        assert_eq!(next_tick(None, &none, true, 5_000), None, "nothing playing");
        let paused = Media {
            playing: false,
            ..song()
        };
        assert_eq!(next_tick(Some(&paused), &none, true, 5_000), None);
        assert_eq!(next_tick(Some(&m), &none, true, 5_300), Some(5_333));
        assert_eq!(next_tick(Some(&m), &none, true, 10_000_000), None, "ended");
    }
    /// V2: the cookie outline.
    #[test]
    fn v2_cookie() {
        let r = 80.;
        let n = 3600;
        let radii: Vec<f64> = (0..n)
            .map(|i| cookie_radius(std::f64::consts::TAU * i as f64 / n as f64, r))
            .collect();
        let max = radii.iter().copied().fold(0., f64::max);
        let min = radii.iter().copied().fold(f64::MAX, f64::min);
        assert!(max <= r + 1e-9, "inside the art square");
        assert!(min >= 0.85 * max);
        let peaks = (0..n)
            .filter(|&i| radii[i] > radii[(i + n - 1) % n] && radii[i] >= radii[(i + 1) % n])
            .count();
        assert_eq!(peaks, 12, "twelve lobes");
    }
    /// V3: dots, pulse smoothing.
    #[test]
    fn v3_visualizer() {
        let l = layout([0., 0., 788., 286.]);
        let (cx, cy) = ((l.art[0] + l.art[2]) / 2., (l.art[1] + l.art[3]) / 2.);
        let outer = (l.art[2] - l.art[0]) / 2.;
        let dist = |p: [f64; 2]| ((p[0] - cx).powi(2) + (p[1] - cy).powi(2)).sqrt();
        for t in [0., 1.3, 7.7] {
            let quiet = dots(l.art, 0., t);
            assert_eq!(quiet.len(), DOTS);
            for p in &quiet {
                assert!((dist(*p) - (outer + DOT_GAP)).abs() < 1e-9, "base radius");
            }
            for p in dots(l.art, 1., t) {
                let d = dist(p);
                assert!(d >= outer + DOT_GAP - 1e-9 && d <= outer + DOT_GAP + DOT_PUSH + 1e-9);
                assert!(p[0] - DOT_R >= l.ring[0] && p[0] + DOT_R <= l.ring[2]);
                assert!(p[1] - DOT_R >= l.ring[1] && p[1] + DOT_R <= l.ring[3]);
            }
        }
        assert!(l.ring[2] <= l.title[0], "left of the text column");
        // Paused: the view's dots rest at the base radius whatever the level.
        let paused = Media {
            playing: false,
            ..song()
        };
        let (v, _) = view(&l, Some(&paused), &Lyrics::NotFound, 0, None, 1., None, 1.);
        for p in &v.dots {
            let d = dist([f64::from(p[0]), f64::from(p[1])]);
            assert!((d - (outer + DOT_GAP)).abs() < 1e-3);
        }
        let mut pulse = Pulse::default();
        pulse.update(0.64, 1000);
        assert!((pulse.level - 0.8).abs() < 1e-6, "rises at once");
        pulse.update(0., 1400);
        assert!(pulse.level < 0.1 * 0.8 + 1e-3 && pulse.level > 0., "falls over ~0.4 s");
    }
    /// V4: the played wave.
    #[test]
    fn v4_wave() {
        let l = layout([0., 0., 788., 286.]);
        let start = Media {
            position_ms: 0,
            ..song()
        };
        let (v, _) = view(&l, Some(&start), &Lyrics::NotFound, start.sampled_ms, None, 0., None, 1.);
        assert_eq!(v.wave.0, 0., "flat at the start");
        let (v, _) = view(&l, Some(&song()), &Lyrics::NotFound, 5_000, None, 0., None, 2.);
        assert!(v.wave.0 > 0. && v.wave.0 <= 4. * 2.);
        let paused = Media {
            playing: false,
            ..song()
        };
        let a = view(&l, Some(&paused), &Lyrics::NotFound, 5_000, None, 0., None, 1.).0.wave.1;
        let b = view(&l, Some(&paused), &Lyrics::NotFound, 9_000, None, 0., None, 1.).0.wave.1;
        assert_eq!(a, b, "still while paused");
        let c = view(&l, Some(&song()), &Lyrics::NotFound, 9_000, None, 0., None, 1.).0.wave.1;
        assert_ne!(a, c, "moves while playing");
    }
    fn inside(a: [f64; 4], b: [f64; 4]) -> bool {
        a[0] >= b[0] - 1e-9 && a[1] >= b[1] - 1e-9 && a[2] <= b[2] + 1e-9 && a[3] <= b[3] + 1e-9
    }
    fn overlap(a: [f64; 4], b: [f64; 4]) -> bool {
        a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
    }
    /// M5: parts inside the area, no overlaps; presses map.
    #[test]
    fn m5_layout_and_presses() {
        use crate::dashboard::Tab;
        for width in [1366f64, 1920.] {
            let (from, to) = crate::performance::span_of(width, Tab::Media);
            assert!(to - from <= MEDIA_WIDTH_MAX + 1e-9);
            let area = [from + 16., 100., to - 16., 386.];
            let l = layout(area);
            let mut parts = vec![
                l.ring, l.title, l.artist, l.album, l.elapsed, l.bar, l.total, l.lyrics,
            ];
            assert!(inside(l.art, l.ring));
            parts.extend(l.buttons);
            for (i, a) in parts.iter().enumerate() {
                assert!(inside(*a, area), "{width} part {i}");
                assert!(a[2] > a[0] && a[3] > a[1], "{width} part {i} empty");
                for b in &parts[i + 1..] {
                    assert!(!overlap(*a, *b), "{width} overlap {i}");
                }
            }
            for r in [l.lyrics_title, l.lines, l.source] {
                assert!(inside(r, l.lyrics));
            }
            assert!(l.lines[3] <= l.source[1] && l.lyrics_title[3] <= l.lines[1]);
            let m = song();
            let mid = |r: [f64; 4]| ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
            let expect = [
                Press::Shuffle,
                Press::Previous,
                Press::PlayPause,
                Press::Next,
                Press::Repeat,
            ];
            for (b, p) in l.buttons.iter().zip(expect) {
                let (x, y) = mid(*b);
                assert_eq!(press(&l, Some(&m), false, x, y), Some(p));
            }
            let y = mid(l.bar).1;
            assert_eq!(press(&l, Some(&m), false, l.bar[0], y), Some(Press::Seek(0.)));
            let Some(Press::Seek(f)) = press(&l, Some(&m), false, mid(l.bar).0, y) else {
                panic!("seek");
            };
            assert!((f - 0.5).abs() < 1e-9);
            assert_eq!(press(&l, Some(&m), false, l.bar[2] - 1e-6, y).map(|p| matches!(p, Press::Seek(f) if f <= 1.)), Some(true));
            let no_seek = Media {
                can_seek: false,
                shuffle: None,
                ..song()
            };
            assert_eq!(press(&l, Some(&no_seek), false, mid(l.bar).0, y), None);
            let (x, y) = mid(l.buttons[0]);
            assert_eq!(press(&l, Some(&no_seek), false, x, y), None, "no shuffle: no button");
            assert_eq!(press(&l, None, false, x, y), None);
            for scale in [1., 1.5, 2.] {
                let (v, buttons) = view(&l, Some(&m), &Lyrics::NotFound, 5_000, None, 0., None, scale);
                assert_eq!(v.layout[part::ART][0], (l.art[0] * scale) as f32);
                assert_eq!(buttons[2][2], (l.buttons[2][2] * scale) as f32);
                assert_eq!(v.lyrics_note, Some("No lyrics found"));
                assert_eq!(v.elapsed, "0:10");
                assert_eq!(v.total, "3:20");
            }
        }
    }
    /// AWL_137 P1: the source picker: shown only with a choice to make,
    /// rows stack up from the pill inside the lyrics column, presses map.
    #[test]
    fn p1_source_picker() {
        use crate::dashboard::Source;
        let l = layout([0., 0., 820., 286.]);
        let src = |name: &str, playing| Source {
            name: name.into(),
            title: format!("{name} song"),
            playing,
        };
        let one = Media {
            sources: vec![src("Spotify", true)],
            ..song()
        };
        // AWL_140: one app still has the picker (Spotify, YouTube Music).
        assert!(has_picker(&one));
        let mid = |r: [f64; 4]| ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
        let (x, y) = mid(l.source);
        assert_eq!(press(&l, Some(&one), false, x, y), Some(Press::SourceMenu));
        let three = Media {
            sources: vec![src("Opera GX", true), src("WhatsApp", false), src("Films", false)],
            shown: 0,
            ..song()
        };
        assert!(has_picker(&three));
        assert!(has_picker(&Media { pinned: true, ..one.clone() }), "back to Automatic");
        assert_eq!(press(&l, Some(&three), false, x, y), Some(Press::SourceMenu));
        assert_eq!(press(&l, Some(&three), true, x, y), Some(Press::SourceMenu), "toggles");
        let rows = menu_rows(&l, &three);
        assert_eq!(rows.len(), 4);
        for (i, r) in rows.iter().enumerate() {
            assert!(inside(*r, l.lyrics), "row {i} in the lyrics column");
            assert!(r[3] <= l.source[1] && r[1] >= l.lyrics_title[3]);
            let (x, y) = mid(*r);
            let want = if i == 0 { Press::Source(None) } else { Press::Source(Some(i - 1)) };
            assert_eq!(press(&l, Some(&three), true, x, y), Some(want));
        }
        let (bx, by) = mid(l.buttons[2]);
        assert_eq!(press(&l, Some(&three), true, bx, by), Some(Press::CloseMenu), "outside closes");
        // Rows that do not fit are left out.
        let many = Media {
            sources: (0..20).map(|i| src(&format!("App {i}"), false)).collect(),
            ..song()
        };
        let rows = menu_rows(&l, &many);
        assert!(rows.len() < 21 && rows[0][1] >= l.lyrics_title[3]);
        // The view: Automatic first and ticked until a session is chosen.
        let (v, _) = view(&l, Some(&three), &Lyrics::NotFound, 0, None, 0., Some(Some(2)), 1.);
        assert!(v.chevron);
        assert_eq!(v.menu.len(), 4);
        assert_eq!(v.menu[0].name, "Automatic");
        assert_eq!(v.menu[0].detail, "Following Opera GX");
        assert!(v.menu[0].selected && !v.menu[1].selected);
        assert_eq!(v.menu[2].detail, "Paused · WhatsApp song");
        assert!(v.menu[2].hover && v.menu[1].playing);
        let pinned = Media {
            pinned: true,
            shown: 1,
            ..three.clone()
        };
        let (v, _) = view(&l, Some(&pinned), &Lyrics::NotFound, 0, None, 0., Some(None), 1.);
        assert!(!v.menu[0].selected && v.menu[2].selected);
        let (v, _) = view(&l, Some(&three), &Lyrics::NotFound, 0, None, 0., None, 1.);
        assert!(v.menu.is_empty(), "closed");
    }
    /// AWL_139 T1: the loop toggle: shown with app repeat or seeking; lit
    /// for track repeat or Awl's own loop; Awl's loop seeks back just
    /// before the end.
    #[test]
    fn t1_loop() {
        let m = song();
        assert!(loop_shown(&m) && !looping(&m, false));
        assert!(looping(&Media { repeat: Some(1), ..song() }, false));
        assert!(!looping(&Media { repeat: Some(2), ..song() }, true), "the app's own state wins");
        let bare = Media {
            repeat: None,
            ..song()
        };
        assert!(loop_shown(&bare) && looping(&bare, true) && !looping(&bare, false));
        let fixed = Media {
            repeat: None,
            can_seek: false,
            ..song()
        };
        assert!(!loop_shown(&fixed) && !looping(&fixed, true));
        let l = layout([0., 0., 820., 286.]);
        let (x, y) = ((l.buttons[4][0] + l.buttons[4][2]) / 2., (l.buttons[4][1] + l.buttons[4][3]) / 2.);
        assert_eq!(press(&l, Some(&bare), false, x, y), Some(Press::Repeat));
        assert_eq!(press(&l, Some(&fixed), false, x, y), None);
        // Song at 10 s of 200.4 s, sampled at 5 s: due at the end less the lead.
        assert_eq!(loop_due(&bare, true, 5_000), Some(5_000 + 200_400 - LOOP_LEAD_MS - 10_000));
        assert_eq!(loop_due(&bare, false, 5_000), None);
        assert_eq!(loop_due(&m, true, 5_000), None, "the app repeats itself");
        assert_eq!(loop_due(&Media { playing: false, ..bare.clone() }, true, 5_000), None);
        assert_eq!(bar_fraction(&l, l.bar[0] - 50.), 0.);
        assert_eq!(bar_fraction(&l, l.bar[2] + 50.), 1.);
        assert!((bar_fraction(&l, (l.bar[0] + l.bar[2]) / 2.) - 0.5).abs() < 1e-9);
    }
    /// AWL_138 L4: the desktop-lyrics button sits right of the heading and
    /// presses (with music only).
    #[test]
    fn l4_desktop_button() {
        let l = layout([0., 0., 820., 286.]);
        assert!(inside(l.desktop, l.lyrics));
        assert!(l.desktop[3] <= l.lines[1] + 1e-9, "above the lines");
        let (x, y) = ((l.desktop[0] + l.desktop[2]) / 2., (l.desktop[1] + l.desktop[3]) / 2.);
        assert_eq!(press(&l, Some(&song()), false, x, y), Some(Press::DesktopLyrics));
        assert_eq!(press(&l, None, false, x, y), None);
    }
    /// AWL_140 V1: the volume slider sits under the buttons inside the
    /// area at every width; presses give the fraction; the minimise
    /// button presses with or without music and clears the title.
    #[test]
    fn v1_volume_and_minimise() {
        for w in [560., 700., 820.] {
            let l = layout([0., 0., w, 286.]);
            assert!(inside(l.volume, l.area) && inside(l.volume_icon, l.area), "w={w}");
            assert!(l.volume[1] >= l.buttons[2][3], "under the buttons");
            assert!(l.volume[2] <= l.lyrics[0] && l.volume_icon[2] <= l.volume[0]);
            assert!(inside(l.minimise, l.area) && l.minimise[2] <= l.lyrics[0]);
            assert!(l.title[2] <= l.minimise[0], "the title stops before it");
            let y = (l.volume[1] + l.volume[3]) / 2.;
            assert_eq!(press(&l, None, false, l.volume[0], y), Some(Press::Volume(0.)));
            assert_eq!(press(&l, Some(&song()), false, l.volume[2] - 0.001, y).map(|p| match p {
                Press::Volume(f) => (f * 100.).round(),
                _ => -1.,
            }), Some(100.));
            let (x, y) = ((l.minimise[0] + l.minimise[2]) / 2., (l.minimise[1] + l.minimise[3]) / 2.);
            assert_eq!(press(&l, None, false, x, y), Some(Press::Library));
            assert_eq!(volume_fraction(&l, -5.), 0.);
            // AWL_156 S1: stop, left of minimise, with media only.
            assert!(inside(l.stop, l.area) && l.stop[2] <= l.minimise[0] && l.title[2] <= l.stop[0], "w={w}");
            let (x, y) = ((l.stop[0] + l.stop[2]) / 2., (l.stop[1] + l.stop[3]) / 2.);
            assert_eq!(press(&l, Some(&song()), false, x, y), Some(Press::Stop));
            assert_ne!(press(&l, None, false, x, y), Some(Press::Stop));
        }
        // An open picker takes presses first.
        let l = layout([0., 0., 820., 286.]);
        let mut m = song();
        m.sources = vec![Default::default(), Default::default()];
        let y = (l.volume[1] + l.volume[3]) / 2.;
        assert_eq!(press(&l, Some(&m), true, l.volume[0] + 5., y), Some(Press::CloseMenu));
    }
    /// Synced lyrics: the current line is emphasised on the second row.
    #[test]
    fn m5_lyric_rows() {
        let l = layout([0., 0., 820., 286.]);
        let all: Vec<(u64, String)> = (0..20).map(|i| (i * 1000, format!("l{i}"))).collect();
        let m = Media {
            position_ms: 5_200,
            sampled_ms: 0,
            playing: false,
            ..song()
        };
        let (v, _) = view(&l, Some(&m), &Lyrics::Synced(all), 0, None, 0., None, 1.);
        assert_eq!(v.lines[0], ("l4".into(), 0.));
        assert_eq!(v.lines[1], ("l5".into(), 1.));
        assert!(v.lines.len() >= 3);
    }
    /// AWL_153 L1: the loop button cycles song → queue once → queue
    /// looped (Spotify, or an app with repeat); without the app's repeat,
    /// song ↔ off with Awl's own loop. The mode follows each source.
    #[test]
    fn awl153_l1_loop_modes() {
        use crate::music_library::LoopMode as L;
        let app = Media { repeat: Some(0), ..song() };
        let mut mode = loop_mode(&app, false, L::Track, false);
        assert_eq!(mode, L::Queue, "the app's own state");
        let mut seen = vec![mode];
        for _ in 0..3 {
            mode = next_loop(mode, &app, false);
            seen.push(mode);
        }
        assert_eq!(seen, vec![L::Queue, L::QueueLoop, L::Track, L::Queue]);
        assert_eq!(loop_mode(&Media { repeat: Some(1), ..song() }, false, L::Queue, false), L::Track);
        assert_eq!(loop_mode(&Media { repeat: Some(2), ..song() }, false, L::Queue, false), L::QueueLoop);
        // Spotify signed in: the library's mode, cycling all three.
        let sp = Media { source: "Spotify".into(), repeat: None, ..song() };
        assert!(is_spotify(&sp) && !is_spotify(&app));
        assert_eq!(loop_mode(&sp, false, L::QueueLoop, true), L::QueueLoop);
        assert_eq!(next_loop(L::QueueLoop, &sp, true), L::Track);
        // No repeat in the app: song ↔ off only.
        let bare = Media { repeat: None, ..song() };
        assert_eq!(loop_mode(&bare, true, L::QueueLoop, false), L::Track);
        assert_eq!(next_loop(L::Track, &bare, false), L::Queue);
        assert_eq!(next_loop(L::Queue, &bare, false), L::Track, "the queue modes are skipped");
    }
}
