//! The Dashboard's weather (AWL_120 D5): Open-Meteo, no account or key.
//! Only the typed place name (to find its coordinates) and the coordinates
//! leave this PC. One fetch per request on a worker thread; it wakes the
//! overlay thread once with the result. Logs hold outcomes only.
use awl_core::dashboard::{self, Place, Weather, WeatherState};
use std::sync::mpsc;

/// The first geocoding result, or None (no match or bad JSON).
pub fn parse_place(json: &[u8]) -> Option<Place> {
    let v: serde_json::Value = serde_json::from_slice(json).ok()?;
    let r = v.get("results")?.as_array()?.first()?;
    let latitude = r.get("latitude")?.as_f64()?;
    let longitude = r.get("longitude")?.as_f64()?;
    if !latitude.is_finite() || !longitude.is_finite() {
        return None;
    }
    let name = r.get("name")?.as_str()?.chars().take(64).collect();
    let country = r
        .get("country_code")
        .and_then(|c| c.as_str())
        .unwrap_or("")
        .to_ascii_uppercase();
    Some(Place {
        name,
        latitude,
        longitude,
        country,
    })
}
/// The current reading from a forecast response.
pub fn parse_weather(json: &[u8], place: &Place) -> Option<Weather> {
    let v: serde_json::Value = serde_json::from_slice(json).ok()?;
    let c = v.get("current")?;
    let temperature = c.get("temperature_2m")?.as_f64()?;
    if !temperature.is_finite() {
        return None;
    }
    Some(Weather {
        place: place.name.clone(),
        temperature,
        fahrenheit: place.fahrenheit(),
        code: c.get("weather_code")?.as_u64()? as u32,
        day: c.get("is_day").and_then(|d| d.as_u64()).unwrap_or(1) != 0,
    })
}
const CAP: usize = 64 * 1024;
fn fetch(place: &str) -> WeatherState {
    let get = |url: &str| awl_platform::http::get(url, "application/json", CAP);
    let Ok(found) = get(&dashboard::geocode_url(place)) else {
        return WeatherState::Failed("Weather unavailable".into());
    };
    let Some(p) = parse_place(&found) else {
        return WeatherState::Failed(format!("Couldn't find {place}"));
    };
    match get(&dashboard::forecast_url(&p))
        .ok()
        .and_then(|b| parse_weather(&b, &p))
    {
        Some(w) => WeatherState::Ready(w),
        None => WeatherState::Failed("Weather unavailable".into()),
    }
}

/// Seconds since the Unix epoch (the staleness clock).
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The weather state shared by every monitor's Dashboard.
pub struct Weathers {
    wake: u32,
    place: Option<String>,
    pub state: WeatherState,
    fetched: Option<u64>,
    rx: Option<mpsc::Receiver<WeatherState>>,
}
impl Weathers {
    pub fn new(wake: u32, place: Option<String>) -> Self {
        let state = match &place {
            Some(_) => WeatherState::Loading(String::new()),
            None => WeatherState::NoPlace,
        };
        Self {
            wake,
            place,
            state,
            fetched: None,
            rx: None,
        }
    }
    /// A new place from Config ("" clears): the next open fetches it.
    pub fn set_place(&mut self, place: &str) {
        let place = place.trim();
        self.place = (!place.is_empty()).then(|| place.to_string());
        self.fetched = None;
        self.rx = None;
        self.state = if self.place.is_some() {
            WeatherState::Loading(String::new())
        } else {
            WeatherState::NoPlace
        };
    }
    /// The Dashboard is showing: fetch if there is a place, nothing is in
    /// flight and the reading is stale. True when a fetch started.
    pub fn wanted(&mut self) -> bool {
        let Some(place) = self.place.clone() else {
            return false;
        };
        if self.rx.is_some() || !dashboard::stale(self.fetched, now()) {
            return false;
        }
        self.fetched = Some(now());
        if !matches!(self.state, WeatherState::Ready(_)) {
            self.state = WeatherState::Loading(place.clone());
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let wake = self.wake;
        std::thread::spawn(move || {
            let _ = tx.send(fetch(&place));
            awl_platform::wake_thread(wake);
        });
        true
    }
    /// A finished fetch, once. A failure keeps an older reading.
    pub fn take(&mut self) -> Option<&'static str> {
        let result = self.rx.as_ref()?.try_recv().ok()?;
        self.rx = None;
        let outcome = match &result {
            WeatherState::Ready(_) => "ready",
            _ => "failed",
        };
        match (&self.state, result) {
            (WeatherState::Ready(_), WeatherState::Failed(_)) => {
                // Try again sooner than the full interval.
                self.fetched = self
                    .fetched
                    .map(|t| t.saturating_sub(dashboard::WEATHER_STALE - 120));
            }
            (_, r) => self.state = r,
        }
        Some(outcome)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// AWL_120 D5: weather parsing (sample responses, no network).
    #[test]
    fn d5_weather_parsing() {
        let geo = br#"{"results":[{"id":1,"name":"Lagos","latitude":6.45407,"longitude":3.39467,"country_code":"ng","country":"Nigeria"}],"generationtime_ms":0.5}"#;
        let p = parse_place(geo).unwrap();
        assert_eq!(p.name, "Lagos");
        assert_eq!(p.country, "NG");
        assert!(
            parse_place(br#"{"generationtime_ms":0.5}"#).is_none(),
            "no match"
        );
        assert!(parse_place(br#"{"results":[]}"#).is_none());
        assert!(parse_place(b"not json").is_none());
        let fc = br#"{"latitude":6.5,"current":{"time":"2026-12-07T14:00","interval":900,"temperature_2m":30.4,"weather_code":0,"is_day":1}}"#;
        let w = parse_weather(fc, &p).unwrap();
        assert_eq!(w.temperature_text(), "30°C");
        assert_eq!(w.place, "Lagos");
        assert!(w.day && w.code == 0);
        assert!(parse_weather(br#"{"current":{}}"#, &p).is_none());
        assert!(parse_weather(b"{}", &p).is_none());
    }
    /// AWL_120 D5/D6: no place, no fetch; a new place resets the state.
    #[test]
    fn d5_no_place_never_fetches() {
        let mut w = Weathers::new(0, None);
        assert_eq!(w.state, WeatherState::NoPlace);
        assert!(!w.wanted());
        w.set_place("  ");
        assert_eq!(w.state, WeatherState::NoPlace);
        assert!(!w.wanted());
    }
}
