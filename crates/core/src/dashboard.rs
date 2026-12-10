//! The top panel's Dashboard tab (AWL_120.md): weather, clock, calendar,
//! uptime, gauges and media. Pure: dates, text, weather parsing and card
//! layout. The platform fills [`Data`]; `performance::Panel` owns the tab.

/// The top panel's tabs, left to right; Dashboard opens first (owner,
/// 2026-12-07). Media sits between (AWL_135, owner 2026-12-08).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Dashboard,
    Media,
    Performance,
    /// AWL_150: installed extensions: switches, settings, delete.
    Extensions,
    /// AWL_157: Awl's command line, after Extensions.
    Terminal,
    /// AWL_152: a core extension's section, after Terminal (0..3).
    Ext(u8),
}
impl Tab {
    pub const ALL: [Tab; 5] = [Tab::Dashboard, Tab::Media, Tab::Performance, Tab::Extensions, Tab::Terminal];
    /// Left-to-right position.
    pub fn index(self) -> usize {
        match self {
            Self::Dashboard => 0,
            Self::Media => 1,
            Self::Performance => 2,
            Self::Extensions => 3,
            Self::Terminal => 4,
            Self::Ext(k) => 5 + usize::from(k),
        }
    }
}

/// Local wall-clock time and how long Windows has been up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Now {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub uptime_seconds: u64,
    /// Windows' tick count (ms): the clock media positions are sampled on.
    pub tick_ms: u64,
}

/// Weather condition groups, from WMO weather codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    Clear,
    PartlyCloudy,
    Cloudy,
    Fog,
    Drizzle,
    Rain,
    Snow,
    Storm,
}
/// WMO weather interpretation code (Open-Meteo `weather_code`) → group and text.
pub fn wmo(code: u32) -> (Sky, &'static str) {
    match code {
        0 => (Sky::Clear, "Clear"),
        1 => (Sky::Clear, "Mainly clear"),
        2 => (Sky::PartlyCloudy, "Partly cloudy"),
        3 => (Sky::Cloudy, "Overcast"),
        45 | 48 => (Sky::Fog, "Fog"),
        51 | 53 | 55 => (Sky::Drizzle, "Drizzle"),
        56 | 57 => (Sky::Drizzle, "Freezing drizzle"),
        61 | 63 | 65 => (Sky::Rain, "Rain"),
        66 | 67 => (Sky::Rain, "Freezing rain"),
        71 | 73 | 75 => (Sky::Snow, "Snow"),
        77 => (Sky::Snow, "Snow grains"),
        80..=82 => (Sky::Rain, "Rain showers"),
        85 | 86 => (Sky::Snow, "Snow showers"),
        95 => (Sky::Storm, "Thunderstorm"),
        96 | 99 => (Sky::Storm, "Thunderstorm, hail"),
        _ => (Sky::Cloudy, "—"),
    }
}

/// A place found by the geocoder.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    /// ISO country code, upper case ("" when unknown).
    pub country: String,
}
impl Place {
    /// Countries that use Fahrenheit.
    pub fn fahrenheit(&self) -> bool {
        matches!(
            self.country.as_str(),
            "US" | "LR" | "MM" | "BS" | "BZ" | "KY" | "PW"
        )
    }
}
/// One current reading.
#[derive(Clone, Debug, PartialEq)]
pub struct Weather {
    pub place: String,
    /// In the place's unit (see `fahrenheit`).
    pub temperature: f64,
    pub fahrenheit: bool,
    pub code: u32,
    pub day: bool,
}
impl Weather {
    pub fn temperature_text(&self) -> String {
        format!(
            "{}°{}",
            self.temperature.round() as i64,
            if self.fahrenheit { 'F' } else { 'C' }
        )
    }
}

/// Open-Meteo geocoding: the place-name query (percent-encoded).
pub fn geocode_url(place: &str) -> String {
    format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=en&format=json",
        encode(place.trim())
    )
}
/// Open-Meteo forecast: the current temperature, code and day/night.
pub fn forecast_url(p: &Place) -> String {
    format!(
        "https://api.open-meteo.com/v1/forecast?latitude={:.4}&longitude={:.4}&current=temperature_2m,weather_code,is_day&temperature_unit={}",
        p.latitude,
        p.longitude,
        if p.fahrenheit() {
            "fahrenheit"
        } else {
            "celsius"
        }
    )
}
fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
/// A reading this old (seconds) is fetched again when the Dashboard opens.
pub const WEATHER_STALE: u64 = 30 * 60;
/// Whether to fetch now: never fetched, or older than `WEATHER_STALE`.
pub fn stale(fetched: Option<u64>, now: u64) -> bool {
    fetched.is_none_or(|t| now.saturating_sub(t) >= WEATHER_STALE)
}

/// What the weather card shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum WeatherState {
    /// No place in Config.
    #[default]
    NoPlace,
    Loading(String),
    Failed(String),
    Ready(Weather),
}

/// Now playing, from Windows' media sessions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Media {
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub can_previous: bool,
    pub can_next: bool,
    /// AWL_135: album, timeline (position at `sampled_ms` on the tick
    /// clock; length 0 = unknown), seeking, shuffle/repeat when the app
    /// offers them (repeat: 0 off, 1 track, 2 list), the app's name and
    /// the album art.
    pub album: String,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub sampled_ms: u64,
    pub can_seek: bool,
    pub shuffle: Option<bool>,
    pub repeat: Option<u8>,
    pub source: String,
    /// AWL_153: the app's AppUserModelID (to find its audio sessions).
    pub app_id: String,
    pub art: Option<Art>,
    /// AWL_137: every session Windows lists (the source picker), which of
    /// them is shown, and whether the owner chose it (else Windows' pick).
    pub sources: Vec<Source>,
    pub shown: usize,
    pub pinned: bool,
}
/// One media session for the source picker.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Source {
    pub name: String,
    pub title: String,
    pub playing: bool,
}
/// Album art: `ART_PX` square premultiplied BGRA. Compared by `key` only
/// (a hash of the pixels), so views stay cheap to compare.
#[derive(Clone, Debug)]
pub struct Art {
    pub key: u64,
    pub pixels: std::sync::Arc<Vec<u8>>,
}
impl PartialEq for Art {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

/// Everything the Dashboard draws that the platform provides.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Data {
    pub now: Now,
    pub weather: WeatherState,
    pub media: Option<Media>,
}

/// Days in `month` (1..=12) of `year`.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        _ => 28,
    }
}
/// Day of the week, 0 = Sunday (Sakamoto).
pub fn weekday(year: i32, month: u32, day: u32) -> u32 {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    ((y + y / 4 - y / 100 + y / 400 + T[month as usize - 1] + day as i32).rem_euclid(7)) as u32
}
/// `(year, month)` moved by `offset` months.
pub fn shift_month(year: i32, month: u32, offset: i32) -> (i32, u32) {
    let index = year * 12 + month as i32 - 1 + offset;
    (index.div_euclid(12), (index.rem_euclid(12) + 1) as u32)
}
pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
pub const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
/// One calendar cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Day {
    pub day: u32,
    pub in_month: bool,
    pub today: bool,
}
/// Six weeks (42 cells) from the Sunday on or before the 1st.
pub fn month_grid(year: i32, month: u32, today: (i32, u32, u32)) -> [Day; 42] {
    let lead = weekday(year, month, 1);
    let (py, pm) = shift_month(year, month, -1);
    let prev = days_in_month(py, pm);
    let days = days_in_month(year, month);
    std::array::from_fn(|i| {
        let i = i as u32;
        if i < lead {
            Day {
                day: prev - lead + 1 + i,
                in_month: false,
                today: false,
            }
        } else if i - lead < days {
            let day = i - lead + 1;
            Day {
                day,
                in_month: true,
                today: today == (year, month, day),
            }
        } else {
            Day {
                day: i - lead - days + 1,
                in_month: false,
                today: false,
            }
        }
    })
}
/// Hours and minutes on a 12-hour clock, and AM/PM.
pub fn clock_parts(hour: u32, minute: u32) -> (String, String, &'static str) {
    let h = match hour % 12 {
        0 => 12,
        h => h,
    };
    (
        format!("{h:02}"),
        format!("{minute:02}"),
        if hour < 12 { "AM" } else { "PM" },
    )
}
/// "Up 3 hours, 55 minutes"; days when over a day.
pub fn uptime_text(seconds: u64) -> String {
    let (d, h, m) = (seconds / 86_400, seconds / 3_600 % 24, seconds / 60 % 60);
    let unit = |n: u64, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "s" });
    if d > 0 {
        format!("Up {}, {}", unit(d, "day"), unit(h, "hour"))
    } else if h > 0 {
        format!("Up {}, {}", unit(h, "hour"), unit(m, "minute"))
    } else {
        format!("Up {}", unit(m, "minute"))
    }
}

/// Card rectangles (DIP) inside the content area under the tab row.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub weather: [f64; 4],
    pub uptime: [f64; 4],
    pub clock: [f64; 4],
    pub calendar: [f64; 4],
    /// Calendar header: previous arrow, month title, next arrow.
    pub previous: [f64; 4],
    pub title: [f64; 4],
    pub next: [f64; 4],
    /// Weekday names row and the 6×7 day cells.
    pub weekdays: [[f64; 4]; 7],
    pub days: [[f64; 4]; 42],
    pub gauges: [f64; 4],
    /// CPU, memory and storage rings.
    pub rings: [[f64; 4]; 3],
    pub media: [f64; 4],
    /// Previous, play/pause, next.
    pub buttons: [[f64; 4]; 3],
}
pub const MEDIA_W: f64 = 196.;
pub const CLOCK_W: f64 = 92.;
pub const GAUGES_W: f64 = 72.;
/// `area`: [left, top, right, bottom] of the content under the tab row.
/// `split`: the y where the first row ends (the second starts a gap below).
pub fn layout(area: [f64; 4], split: f64, gap: f64) -> Layout {
    let [l, t, r, b] = area;
    let media = [r - MEDIA_W, t, r, b];
    let lr = media[0] - gap;
    let row2 = split + gap;
    let weather_r = l + (lr - l) * 0.42;
    let weather = [l, t, weather_r, split];
    let uptime = [weather_r + gap, t, lr, split];
    let clock = [l, row2, l + CLOCK_W, b];
    let gauges = [lr - GAUGES_W, row2, lr, b];
    let calendar = [clock[2] + gap, row2, gauges[0] - gap, b];
    let [cl, ct, cr, cb] = calendar;
    let header = ct + 24.;
    let previous = [cl + 8., ct + 4., cl + 32., header];
    let next = [cr - 32., ct + 4., cr - 8., header];
    let title = [previous[2], ct + 4., next[0], header];
    let cw = (cr - cl - 16.) / 7.;
    let names = header + 2.;
    let rh = (cb - names - 6.) / 7.;
    let cell = |col: usize, row: usize| {
        let x = cl + 8. + cw * col as f64;
        let y = names + rh * row as f64;
        [x, y, x + cw, y + rh]
    };
    let weekdays = std::array::from_fn(|c| cell(c, 0));
    let days = std::array::from_fn(|i| cell(i % 7, i / 7 + 1));
    let gh = (gauges[3] - gauges[1] - 16.) / 3.;
    let gx = (gauges[0] + gauges[2]) / 2.;
    let gd = (gh - 8.).min(gauges[2] - gauges[0] - 16.);
    let rings = std::array::from_fn(|i| {
        let cy = gauges[1] + 8. + gh * (i as f64 + 0.5);
        [gx - gd / 2., cy - gd / 2., gx + gd / 2., cy + gd / 2.]
    });
    let mx = (media[0] + media[2]) / 2.;
    let by = media[3] - 52.;
    let buttons = [
        [mx - 66., by, mx - 26., by + 40.],
        [mx - 22., by, mx + 22., by + 40.],
        [mx + 26., by, mx + 66., by + 40.],
    ];
    Layout {
        weather,
        uptime,
        clock,
        calendar,
        previous,
        title,
        next,
        weekdays,
        days,
        gauges,
        rings,
        media,
        buttons,
    }
}

/// What a press on the Dashboard does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    PreviousMonth,
    NextMonth,
    MediaPrevious,
    MediaPlayPause,
    MediaNext,
}
pub fn press(l: &Layout, x: f64, y: f64) -> Option<Press> {
    let inside = |r: [f64; 4]| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
    [
        (l.previous, Press::PreviousMonth),
        (l.next, Press::NextMonth),
        (l.buttons[0], Press::MediaPrevious),
        (l.buttons[1], Press::MediaPlayPause),
        (l.buttons[2], Press::MediaNext),
    ]
    .into_iter()
    .find(|(r, _)| inside(*r))
    .map(|(_, p)| p)
}

/// Drawing data (pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub weather: [f32; 4],
    pub weather_state: WeatherState,
    pub uptime: ([f32; 4], String),
    pub clock: [f32; 4],
    pub time: (String, String, &'static str),
    pub calendar: [f32; 4],
    pub previous: [f32; 4],
    pub next: [f32; 4],
    pub title: ([f32; 4], String),
    pub weekdays: [[f32; 4]; 7],
    pub days: Vec<([f32; 4], Day)>,
    pub gauges: [f32; 4],
    /// CPU, memory, storage: ring and fraction (0..1; None = unavailable).
    pub rings: [([f32; 4], Option<f32>); 3],
    pub media: [f32; 4],
    pub now_playing: Option<Media>,
    pub buttons: [[f32; 4]; 3],
    /// The pressed-hover button (0..3) for a glass highlight.
    pub hover: Option<usize>,
}
/// Build the view for month `offset` from today.
pub fn view(
    l: &Layout,
    data: &Data,
    offset: i32,
    rings: [Option<f32>; 3],
    hover: Option<usize>,
    scale: f64,
) -> View {
    let px = |r: [f64; 4]| r.map(|v| (v * scale) as f32);
    let n = data.now;
    let (year, month) = if n.month == 0 {
        (2000, 1)
    } else {
        shift_month(n.year, n.month, offset)
    };
    let grid = month_grid(year, month, (n.year, n.month, n.day));
    View {
        weather: px(l.weather),
        weather_state: data.weather.clone(),
        uptime: (px(l.uptime), uptime_text(n.uptime_seconds)),
        clock: px(l.clock),
        time: clock_parts(n.hour, n.minute),
        calendar: px(l.calendar),
        previous: px(l.previous),
        next: px(l.next),
        title: (
            px(l.title),
            format!("{} {year}", MONTHS[month as usize - 1]),
        ),
        weekdays: l.weekdays.map(px),
        days: l.days.iter().zip(grid).map(|(r, d)| (px(*r), d)).collect(),
        gauges: px(l.gauges),
        rings: [
            (px(l.rings[0]), rings[0]),
            (px(l.rings[1]), rings[1]),
            (px(l.rings[2]), rings[2]),
        ],
        media: px(l.media),
        now_playing: data.media.clone(),
        buttons: l.buttons.map(px),
        hover,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn inside(a: [f64; 4], b: [f64; 4]) -> bool {
        a[0] >= b[0] - 1e-9 && a[1] >= b[1] - 1e-9 && a[2] <= b[2] + 1e-9 && a[3] <= b[3] + 1e-9
    }
    fn overlap(a: [f64; 4], b: [f64; 4]) -> bool {
        a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
    }
    /// AWL_120 D5: calendar maths.
    #[test]
    fn d5_calendar() {
        assert_eq!(weekday(2026, 12, 1), 2, "Dec 1 2026 is a Tuesday");
        assert_eq!(weekday(2026, 10, 11), 0, "Oct 11 2026 is a Sunday");
        assert_eq!(weekday(2000, 1, 1), 6);
        assert_eq!(days_in_month(2026, 12), 31);
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(1900, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(shift_month(2026, 12, 1), (2027, 1));
        assert_eq!(shift_month(2026, 1, -1), (2025, 12));
        assert_eq!(shift_month(2026, 5, -17), (2024, 12));
        let g = month_grid(2026, 12, (2026, 12, 7));
        assert_eq!(
            g[0],
            Day {
                day: 29,
                in_month: false,
                today: false
            },
            "Nov 29"
        );
        assert_eq!(
            g[2],
            Day {
                day: 1,
                in_month: true,
                today: false
            }
        );
        assert_eq!(
            g[8],
            Day {
                day: 7,
                in_month: true,
                today: true
            }
        );
        assert_eq!(g.iter().filter(|d| d.in_month).count(), 31);
        assert_eq!(g.iter().filter(|d| d.today).count(), 1);
        assert_eq!(
            g[41],
            Day {
                day: 9,
                in_month: false,
                today: false
            },
            "Jan 9"
        );
        let other = month_grid(2027, 1, (2026, 12, 7));
        assert!(other.iter().all(|d| !d.today), "today only in its month");
    }
    /// AWL_120 D5: clock and uptime text.
    #[test]
    fn d5_clock_and_uptime_text() {
        assert_eq!(clock_parts(23, 2), ("11".into(), "02".into(), "PM"));
        assert_eq!(clock_parts(0, 0), ("12".into(), "00".into(), "AM"));
        assert_eq!(clock_parts(12, 30), ("12".into(), "30".into(), "PM"));
        assert_eq!(clock_parts(9, 5), ("09".into(), "05".into(), "AM"));
        assert_eq!(uptime_text(59), "Up 0 minutes");
        assert_eq!(uptime_text(60), "Up 1 minute");
        assert_eq!(uptime_text(3 * 3600 + 55 * 60), "Up 3 hours, 55 minutes");
        assert_eq!(uptime_text(86_400 + 3600), "Up 1 day, 1 hour");
    }
    /// AWL_120 D5: weather URLs, codes and the staleness rule.
    #[test]
    fn d5_weather_urls_codes_and_staleness() {
        let p = Place {
            name: "Lagos".into(),
            latitude: 6.45407,
            longitude: 3.39467,
            country: "NG".into(),
        };
        assert!(!p.fahrenheit());
        let url = forecast_url(&p);
        assert!(url.starts_with(
            "https://api.open-meteo.com/v1/forecast?latitude=6.4541&longitude=3.3947"
        ));
        assert!(url.ends_with("temperature_unit=celsius"));
        assert_eq!(
            geocode_url(" New York "),
            "https://geocoding-api.open-meteo.com/v1/search?name=New%20York&count=1&language=en&format=json"
        );
        assert!(geocode_url("São Paulo&x=1").contains("S%C3%A3o%20Paulo%26x%3D1"));
        let us = Place {
            name: "Austin".into(),
            latitude: 30.,
            longitude: -97.,
            country: "US".into(),
        };
        assert!(forecast_url(&us).ends_with("fahrenheit"));
        let w = Weather {
            place: "Austin".into(),
            temperature: 71.6,
            fahrenheit: true,
            code: 95,
            day: false,
        };
        assert_eq!(w.temperature_text(), "72°F");
        assert_eq!(wmo(0), (Sky::Clear, "Clear"));
        assert_eq!(wmo(95).0, Sky::Storm);
        assert_eq!(wmo(63).0, Sky::Rain);
        assert_eq!(wmo(1234).1, "—");
        assert!(stale(None, 1000));
        assert!(!stale(Some(1000), 1000 + WEATHER_STALE - 1));
        assert!(stale(Some(1000), 1000 + WEATHER_STALE));
    }
    /// AWL_120 D5: cards inside the area, no overlaps, presses map.
    #[test]
    fn d5_layout_fits_and_presses_map() {
        // The Dashboard's own (narrower) content area at 1366 and 1920 widths.
        for width in [1366f64, 1920.] {
            let (from, to) = crate::performance::span_of(width, Tab::Dashboard);
            let (l, r) = (from + 16., to - 16.);
            let area = [l, 100., r, 386.];
            let d = layout(area, 212., 10.);
            let cards = [d.weather, d.uptime, d.clock, d.calendar, d.gauges, d.media];
            for (i, a) in cards.iter().enumerate() {
                assert!(inside(*a, area), "{width} card {i}");
                assert!(
                    a[2] - a[0] >= 60. && a[3] - a[1] >= 100.,
                    "{width} card {i} size"
                );
                for b in &cards[i + 1..] {
                    assert!(!overlap(*a, *b), "{width} overlap {i}");
                }
            }
            for r in d
                .weekdays
                .iter()
                .chain(d.days.iter())
                .chain([d.previous, d.title, d.next].iter())
            {
                assert!(inside(*r, d.calendar), "{width} calendar part");
            }
            for r in d.rings {
                assert!(inside(r, d.gauges));
            }
            for b in d.buttons {
                assert!(inside(b, d.media));
            }
            let mid = |r: [f64; 4]| ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
            let (x, y) = mid(d.next);
            assert_eq!(press(&d, x, y), Some(Press::NextMonth));
            let (x, y) = mid(d.buttons[1]);
            assert_eq!(press(&d, x, y), Some(Press::MediaPlayPause));
            let (x, y) = mid(d.weather);
            assert_eq!(press(&d, x, y), None);
        }
    }
}
