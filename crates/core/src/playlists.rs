//! AWL_153: saved songs and playlists, kept in Awl (owner, 2026-12-10).
//! "Saved songs" is always first and can't be deleted. One playlist is
//! selected: the ♥ saves into it. Pure: the list, its limits and its file
//! text; the app reads and writes `playlists.json`.
use crate::music_library::Track;
use serde_json::{Value, json};

pub const SAVED: &str = "Saved songs";
pub const MAX_LISTS: usize = 20;
pub const MAX_SONGS: usize = 500;
pub const NAME_MAX: usize = 40;

#[derive(Clone, Debug, PartialEq)]
pub struct Playlist {
    pub name: String,
    pub songs: Vec<Track>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Playlists {
    pub lists: Vec<Playlist>,
    /// The playlist the ♥ saves into.
    pub selected: usize,
}
impl Default for Playlists {
    fn default() -> Self {
        Self { lists: vec![Playlist { name: SAVED.into(), songs: Vec::new() }], selected: 0 }
    }
}
impl Playlists {
    /// Whether the selected playlist holds `uri`.
    pub fn saved(&self, uri: &str) -> bool {
        self.lists.get(self.selected).is_some_and(|l| l.songs.iter().any(|s| s.uri == uri))
    }
    /// ♥: add the song to the selected playlist, or take it out. Returns
    /// whether anything changed.
    pub fn toggle(&mut self, song: &Track) -> bool {
        if song.uri.is_empty() {
            return false;
        }
        let Some(list) = self.lists.get_mut(self.selected) else {
            return false;
        };
        if let Some(i) = list.songs.iter().position(|s| s.uri == song.uri) {
            list.songs.remove(i);
            return true;
        }
        if list.songs.len() >= MAX_SONGS {
            return false;
        }
        list.songs.push(Track { art: None, ..song.clone() });
        true
    }
    /// A new playlist named `name` (trimmed, cut to NAME_MAX). Err says why
    /// not.
    pub fn create(&mut self, name: &str) -> Result<usize, &'static str> {
        let name: String = name.trim().chars().take(NAME_MAX).collect();
        if name.is_empty() {
            return Err("Type a name in the search box first");
        }
        if self.lists.len() >= MAX_LISTS {
            return Err("There can be 20 playlists");
        }
        if self.lists.iter().any(|l| l.name.eq_ignore_ascii_case(&name)) {
            return Err("There's a playlist with that name");
        }
        self.lists.push(Playlist { name, songs: Vec::new() });
        Ok(self.lists.len() - 1)
    }
    /// Delete playlist `i` ("Saved songs" stays).
    pub fn delete(&mut self, i: usize) -> bool {
        if i == 0 || i >= self.lists.len() {
            return false;
        }
        self.lists.remove(i);
        self.selected = match self.selected {
            s if s == i => 0,
            s if s > i => s - 1,
            s => s,
        };
        true
    }
    pub fn select(&mut self, i: usize) -> bool {
        if i < self.lists.len() && i != self.selected {
            self.selected = i;
            return true;
        }
        false
    }
    /// Take song `k` out of playlist `i`.
    pub fn remove(&mut self, i: usize, k: usize) -> bool {
        match self.lists.get_mut(i) {
            Some(l) if k < l.songs.len() => {
                l.songs.remove(k);
                true
            }
            _ => false,
        }
    }
    pub fn to_json(&self) -> String {
        let lists: Vec<Value> = self
            .lists
            .iter()
            .map(|l| {
                json!({ "name": l.name, "songs": l.songs.iter().map(|s| json!({
                    "uri": s.uri, "name": s.name, "artist": s.artist,
                    "duration_ms": s.duration_ms, "image": s.image })).collect::<Vec<_>>() })
            })
            .collect();
        serde_json::to_string_pretty(&json!({ "version": 1, "selected": self.selected, "lists": lists }))
            .unwrap_or_default()
    }
    /// Read the file's text; anything unreadable gives the default (with
    /// what could be kept).
    pub fn from_json(text: &str) -> Self {
        let Ok(v) = serde_json::from_str::<Value>(text) else {
            return Self::default();
        };
        let mut out = Self { lists: Vec::new(), selected: 0 };
        let s = |v: &Value, k: &str, max: usize| -> String {
            v.get(k).and_then(Value::as_str).unwrap_or("").chars().take(max).collect()
        };
        for l in v.get("lists").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]) {
            if out.lists.len() >= MAX_LISTS {
                break;
            }
            let name = s(l, "name", NAME_MAX);
            if name.trim().is_empty() {
                continue;
            }
            let songs = l
                .get("songs")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[])
                .iter()
                .filter_map(|t| {
                    let uri = s(t, "uri", 100);
                    uri.starts_with("spotify:track:").then(|| Track {
                        uri,
                        name: s(t, "name", 200),
                        artist: s(t, "artist", 200),
                        duration_ms: t.get("duration_ms").and_then(Value::as_u64).unwrap_or(0),
                        image: s(t, "image", 300),
                        art: None,
                    })
                })
                .take(MAX_SONGS)
                .collect();
            out.lists.push(Playlist { name, songs });
        }
        // "Saved songs" always first.
        match out.lists.iter().position(|l| l.name == SAVED) {
            Some(0) => {}
            Some(i) => {
                let l = out.lists.remove(i);
                out.lists.insert(0, l);
            }
            None => {
                out.lists.insert(0, Playlist { name: SAVED.into(), songs: Vec::new() });
                out.lists.truncate(MAX_LISTS);
            }
        }
        out.selected = v
            .get("selected")
            .and_then(Value::as_u64)
            .map(|i| i as usize)
            .filter(|i| *i < out.lists.len())
            .unwrap_or(0);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    pub fn song(n: &str) -> Track {
        Track { uri: format!("spotify:track:{n}"), name: n.into(), artist: "A".into(), duration_ms: 60_000, ..Default::default() }
    }
    /// AWL_153 P1 (model): ♥ toggles in the selected playlist; "Saved songs"
    /// can't be deleted; limits hold; the file round-trips.
    #[test]
    fn p1_playlists() {
        let mut p = Playlists::default();
        assert!(p.toggle(&song("a")) && p.saved("spotify:track:a"));
        assert!(p.toggle(&song("a")) && !p.saved("spotify:track:a"), "♥ again takes it out");
        assert!(!p.toggle(&Track::default()), "no uri, nothing saved");
        assert_eq!(p.create("  Road trip  "), Ok(1));
        assert_eq!(p.create("road TRIP"), Err("There's a playlist with that name"));
        assert_eq!(p.create("   "), Err("Type a name in the search box first"));
        let long = p.create(&"x".repeat(90)).unwrap();
        assert_eq!(p.lists[long].name.chars().count(), NAME_MAX);
        assert!(p.select(1));
        p.toggle(&song("b"));
        assert!(p.saved("spotify:track:b") && p.lists[0].songs.is_empty(), "saves into the selected one");
        assert!(!p.delete(0), "Saved songs stays");
        assert!(p.delete(1) && p.selected == 0);
        while p.lists.len() < MAX_LISTS {
            let n = p.lists.len();
            p.create(&format!("L{n}")).unwrap();
        }
        assert_eq!(p.create("one more"), Err("There can be 20 playlists"));
        for k in 0..MAX_SONGS + 5 {
            p.toggle(&song(&k.to_string()));
        }
        assert_eq!(p.lists[0].songs.len(), MAX_SONGS);
        assert!(p.remove(0, 0) && !p.remove(0, MAX_SONGS + 9));
        p.select(3);
        let back = Playlists::from_json(&p.to_json());
        assert_eq!(back, p, "round trip");
        // Damaged files keep what they can; Saved songs comes back first.
        let odd = Playlists::from_json(r#"{"lists":[{"name":"Mine","songs":[{"uri":"spotify:track:z","name":"Z"},{"uri":"http://x"}]}],"selected":9}"#);
        assert_eq!(odd.lists[0].name, SAVED);
        assert_eq!((odd.lists[1].name.as_str(), odd.lists[1].songs.len(), odd.selected), ("Mine", 1, 0));
        assert_eq!(Playlists::from_json("not json"), Playlists::default());
    }
}
