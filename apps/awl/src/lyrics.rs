//! Lyrics for the Media tab from LRCLIB (AWL_135; owner, 2026-12-08). Only
//! the song's title, artist, album and length are sent, once per song,
//! only while the Media tab is showing. Results are cached for the run.
use awl_core::dashboard::Media;
use awl_core::media_tab::{self as core, Lyrics};
use std::collections::HashMap;
use std::sync::mpsc;

/// LRCLIB records are a few KB; this bounds a bad answer.
const CAP: usize = 512 * 1024;
/// A failed lookup (network) is tried again no sooner than this.
const RETRY: std::time::Duration = std::time::Duration::from_secs(60);

fn record(v: &serde_json::Value) -> Lyrics {
    core::lyrics_from(
        v.get("syncedLyrics").and_then(|s| s.as_str()),
        v.get("plainLyrics").and_then(|s| s.as_str()),
        v.get("instrumental").and_then(|b| b.as_bool()).unwrap_or(false),
    )
}
/// The exact lookup's answer: one record (None = not a record).
pub fn parse_get(json: &[u8]) -> Option<Lyrics> {
    let v: serde_json::Value = serde_json::from_slice(json).ok()?;
    v.get("id")?;
    Some(record(&v))
}
/// The search's answer: the first record with lyrics.
pub fn parse_search(json: &[u8]) -> Option<Lyrics> {
    let v: serde_json::Value = serde_json::from_slice(json).ok()?;
    Some(
        v.as_array()?
            .iter()
            .map(record)
            .find(|l| matches!(l, Lyrics::Synced(_) | Lyrics::Plain(_)))
            .unwrap_or(Lyrics::NotFound),
    )
}
fn fetch(m: &Media) -> Lyrics {
    let get = |url: &str| awl_platform::http::get(url, "application/json", CAP);
    match get(&core::lrclib_get_url(m)) {
        Ok(body) => {
            if let Some(l) = parse_get(&body).filter(|l| *l != Lyrics::NotFound) {
                return l;
            }
        }
        // A 404 also lands here; the search decides.
        Err(_) => {}
    }
    match get(&core::lrclib_search_url(m)) {
        Ok(body) => parse_search(&body).unwrap_or(Lyrics::NotFound),
        Err(_) => Lyrics::Failed,
    }
}

pub struct LyricsCache {
    wake: u32,
    done: HashMap<String, Lyrics>,
    pending: Option<(String, mpsc::Receiver<Lyrics>)>,
    failed_at: Option<std::time::Instant>,
}
impl LyricsCache {
    pub fn new(wake: u32) -> Self {
        Self {
            wake,
            done: HashMap::new(),
            pending: None,
            failed_at: None,
        }
    }
    /// The lyrics for `media` now; starts a lookup when the tab shows a
    /// song not seen yet (or one whose last lookup failed).
    pub fn lyrics(&mut self, media: Option<&Media>, showing: bool) -> Lyrics {
        let Some(m) = media else {
            return Lyrics::Unknown;
        };
        let key = core::song_key(m);
        if let Some(l) = self.done.get(&key) {
            let retry = *l == Lyrics::Failed
                && showing
                && self.pending.is_none()
                && self.failed_at.is_none_or(|t| t.elapsed() >= RETRY);
            if !retry {
                return l.clone();
            }
        }
        if self.pending.as_ref().is_some_and(|(k, _)| *k == key) {
            return Lyrics::Loading;
        }
        if !showing || self.pending.is_some() {
            return self.done.get(&key).cloned().unwrap_or(Lyrics::Unknown);
        }
        let (tx, rx) = mpsc::channel();
        let (song, wake) = (m.clone(), self.wake);
        std::thread::spawn(move || {
            let _ = tx.send(fetch(&song));
            awl_platform::wake_thread(wake);
        });
        self.done.remove(&key);
        self.pending = Some((key, rx));
        Lyrics::Loading
    }
    /// A finished lookup, once; true when one arrived.
    pub fn take(&mut self) -> bool {
        let Some((_, rx)) = &self.pending else {
            return false;
        };
        let Ok(l) = rx.try_recv() else {
            return false;
        };
        if let Some((key, _)) = self.pending.take() {
            if self.done.len() > 200 {
                self.done.clear();
            }
            if l == Lyrics::Failed {
                self.failed_at = Some(std::time::Instant::now());
            }
            self.done.insert(key, l);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AWL_135 M2: saved LRCLIB answers (no network).
    #[test]
    fn m2_lrclib_answers() {
        let get = br#"{"id":42,"trackName":"Song","artistName":"Ana","albumName":"A","duration":200.0,"instrumental":false,"plainLyrics":"one\ntwo","syncedLyrics":"[00:01.00] one\n[00:02.50] two"}"#;
        assert_eq!(
            parse_get(get),
            Some(Lyrics::Synced(vec![(1000, "one".into()), (2500, "two".into())]))
        );
        let plain = br#"{"id":1,"instrumental":false,"plainLyrics":"la","syncedLyrics":null}"#;
        assert_eq!(parse_get(plain), Some(Lyrics::Plain(vec!["la".into()])));
        let inst = br#"{"id":1,"instrumental":true,"plainLyrics":null,"syncedLyrics":null}"#;
        assert_eq!(parse_get(inst), Some(Lyrics::NotFound));
        let missing = br#"{"code":404,"name":"TrackNotFound","message":"Failed to find specified track"}"#;
        assert_eq!(parse_get(missing), None);
        assert_eq!(parse_get(b"nope"), None);
        let search = br#"[{"id":1,"instrumental":true},{"id":2,"plainLyrics":"x","syncedLyrics":""},{"id":3,"syncedLyrics":"[00:00.10]y"}]"#;
        assert_eq!(parse_search(search), Some(Lyrics::Plain(vec!["x".into()])));
        assert_eq!(parse_search(b"[]"), Some(Lyrics::NotFound));
    }
    /// No lookup unless the tab shows a song; one lookup per song.
    #[test]
    fn m2_cache_asks_once_and_only_when_showing() {
        let mut c = LyricsCache::new(0);
        assert_eq!(c.lyrics(None, true), Lyrics::Unknown);
        let m = Media {
            title: "t".into(),
            ..Default::default()
        };
        assert_eq!(c.lyrics(Some(&m), false), Lyrics::Unknown, "hidden: no lookup");
        assert!(c.pending.is_none());
        // A finished answer is served from the cache without a new lookup.
        c.done.insert(core::song_key(&m), Lyrics::NotFound);
        assert_eq!(c.lyrics(Some(&m), true), Lyrics::NotFound);
        assert!(c.pending.is_none());
        // A recent failure is not retried every frame.
        c.done.insert(core::song_key(&m), Lyrics::Failed);
        c.failed_at = Some(std::time::Instant::now());
        assert_eq!(c.lyrics(Some(&m), true), Lyrics::Failed);
        assert!(c.pending.is_none(), "no retry within a minute");
    }
}
