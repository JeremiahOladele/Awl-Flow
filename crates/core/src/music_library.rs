//! AWL_140: the Media tab's library. The player minimises and the tab
//! shows a search bar, results, Awl's own queue and a small player.
//! Spotify (owner, 2026-12-08: Web API control): the user signs in once in
//! the browser (Authorization Code with PKCE, no secret); Awl searches and
//! plays through the Spotify app or a Spotify Connect device (Premium).
//! YouTube Music (owner: search opens the browser): Enter sends the search
//! to music.youtube.com; playback is then followed through Windows.
//! Pure: state, typing, layout, presses, the view and the PKCE/URL text.
use crate::dashboard::Media;
use crate::media_tab::encode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Provider {
    #[default]
    Spotify,
    YouTubeMusic,
}
impl Provider {
    pub fn name(self) -> &'static str {
        match self {
            Provider::Spotify => "Spotify",
            Provider::YouTubeMusic => "YouTube Music",
        }
    }
}
/// A song found by a search.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    /// "spotify:track:…".
    pub uri: String,
    pub name: String,
    pub artist: String,
    pub duration_ms: u64,
    /// AWL_145: the album picture's address (Spotify's smallest).
    pub image: String,
    /// AWL_145: the album picture, once fetched.
    pub art: Option<crate::dashboard::Art>,
}
/// The Spotify account as Awl knows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Account {
    #[default]
    SignedOut,
    /// The browser is open on Spotify's sign-in page.
    SigningIn,
    SignedIn,
    Failed(String),
}
/// AWL_145: the loop button in the library: repeat this song, play the
/// queue once, play the queue looped (in that order).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoopMode {
    /// Repeat the song.
    Track,
    /// Play the queue through once.
    #[default]
    Queue,
    /// Play the queue, then again from the top.
    QueueLoop,
}
impl LoopMode {
    /// The next mode for `provider` (YouTube Music has no queue here:
    /// repeat the song ↔ play on).
    pub fn next(self, provider: Provider) -> Self {
        match (self, provider) {
            (LoopMode::Track, _) => LoopMode::Queue,
            (LoopMode::Queue, Provider::Spotify) => LoopMode::QueueLoop,
            (LoopMode::Queue, Provider::YouTubeMusic) => LoopMode::Track,
            (LoopMode::QueueLoop, _) => LoopMode::Track,
        }
    }
    /// Spotify's repeat state for this mode.
    pub fn spotify_state(self) -> &'static str {
        match self {
            LoopMode::Track => "track",
            LoopMode::Queue => "off",
            LoopMode::QueueLoop => "context",
        }
    }
    /// The queue's heading for this mode.
    pub fn heading(self) -> &'static str {
        match self {
            LoopMode::Track => "Queue · repeat song",
            LoopMode::Queue => "Queue · play once",
            LoopMode::QueueLoop => "Queue · loop",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Search,
    ClientId,
}
/// What a press in the library hits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Restore,
    /// AWL_143: show the Awl Web window (the web player).
    ShowWeb,
    Provider(Provider),
    Search,
    ClientId,
    SignIn,
    SignOut,
    /// Play this result now.
    Play(usize),
    /// Add this result to the queue.
    Add(usize),
    /// Play the queue from this row.
    QueuePlay(usize),
    Remove(usize),
    Clear,
    Previous,
    PlayPause,
    Next,
    Loop,
    /// AWL_153: the Playlists button (results ↔ playlists).
    Playlists,
    /// ♥ on result `i`, and on the song playing.
    Save(usize),
    SaveNow,
    /// The playlists view: new (named by the search text), open, pick as
    /// the ♥'s target, delete.
    NewList,
    OpenList(usize),
    PickList(usize),
    DeleteList(usize),
    /// An open playlist: back, use as the queue, and its song `k`: play,
    /// queue, take out.
    BackToLists,
    UseAsQueue,
    ListPlay(usize),
    ListAdd(usize),
    ListRemove(usize),
}
/// AWL_153: what the list area shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ListMode {
    #[default]
    Results,
    Lists,
    List(usize),
}
/// What the app must do after a press or a key.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    None,
    /// Search Spotify for this text.
    Search(String),
    /// Open music.youtube.com's search for this text in the browser.
    OpenYouTube(String),
    /// Start Spotify's sign-in with this Client ID.
    SignIn(String),
    SignOut,
    /// Play these Spotify URIs from `offset`.
    PlayTracks { uris: Vec<String>, offset: usize },
    /// Previous (-1), play/pause (0), next (1).
    Control(i8),
    Repeat(LoopMode),
    /// Ctrl+V in a field: the app reads the clipboard into `paste`.
    Paste,
    /// AWL_148: Ctrl+C or Ctrl+X in a field: put this on the clipboard.
    Copy(String),
    /// AWL_143: show the Awl Web window on `provider`'s site.
    ShowWeb(Provider),
    /// AWL_153: the playlists changed: write them.
    SavePlaylists,
    /// AWL_153: fetch these songs' album pictures (uri, address).
    FetchArt(Vec<(String, String)>),
}
/// The longest search and Client ID kept.
pub const QUERY_MAX: usize = 200;
pub const CLIENT_ID_MAX: usize = 64;
/// The longest queue kept.
pub const QUEUE_MAX: usize = 100;
/// Results asked of Spotify per search.
pub const SEARCH_LIMIT: usize = 10;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Library {
    /// The player is minimised and the library shows.
    pub open: bool,
    pub provider: Provider,
    pub query: String,
    pub client_id: String,
    pub focus: Option<Field>,
    pub results: Vec<Track>,
    /// "Searching…", "No songs found", an error.
    pub note: Option<String>,
    pub queue: Vec<Track>,
    /// The queue row Awl last started.
    pub queue_at: Option<usize>,
    pub loop_mode: LoopMode,
    pub account: Account,
    pub hover: Option<Hit>,
    /// AWL_145: the first result and the first queue row shown (scrolled).
    pub results_first: usize,
    pub queue_first: usize,
    high: Option<u16>,
    /// AWL_148: the focused field's caret and selection.
    caret: crate::text_edit::Caret,
    /// AWL_153: saved songs and playlists, what the list shows, and the
    /// first playlist row shown.
    pub playlists: crate::playlists::Playlists,
    pub list_mode: ListMode,
    pub list_first: usize,
    /// The song playing, when Awl knows its Spotify URI (for ♥).
    pub now_song: Option<Track>,
}
impl Library {
    /// Whether a field holds the keyboard (shown and focused).
    pub fn typing(&self) -> bool {
        self.open && self.focus.is_some()
    }
    fn spotify_ready(&self) -> bool {
        self.provider == Provider::Spotify && self.account == Account::SignedIn
    }
    /// Open with `provider` (the picker's provider row).
    pub fn show(&mut self, provider: Provider) {
        if provider != self.provider {
            self.results.clear();
            self.note = None;
            if provider == Provider::YouTubeMusic && self.loop_mode == LoopMode::QueueLoop {
                self.loop_mode = LoopMode::Queue;
            }
        }
        self.provider = provider;
        self.open = true;
        self.hover = None;
        self.focus = Some(if self.wants_client_id() { Field::ClientId } else { Field::Search });
    }
    /// The Spotify sign-in form shows instead of results.
    pub fn wants_client_id(&self) -> bool {
        self.provider == Provider::Spotify && self.account != Account::SignedIn
    }
    fn submit_sign_in(&mut self) -> Effect {
        let id = self.client_id.trim().to_string();
        if !valid_client_id(&id) {
            self.account = Account::Failed("Paste the 32-letter Client ID first".into());
            return Effect::None;
        }
        self.account = Account::SigningIn;
        self.focus = None;
        Effect::SignIn(id)
    }
    /// A press on `hit`.
    pub fn press(&mut self, hit: Hit) -> Effect {
        match hit {
            Hit::ShowWeb => Effect::ShowWeb(self.provider),
            Hit::Restore => {
                self.open = false;
                self.focus = None;
                self.hover = None;
                Effect::None
            }
            Hit::Provider(p) => {
                self.show(p);
                Effect::None
            }
            Hit::Search => {
                self.focus = Some(Field::Search);
                Effect::None
            }
            Hit::ClientId => {
                self.focus = Some(Field::ClientId);
                Effect::None
            }
            Hit::SignIn => self.submit_sign_in(),
            Hit::SignOut => {
                self.account = Account::SignedOut;
                self.results.clear();
                self.note = None;
                Effect::SignOut
            }
            // AWL_145: the song, then the queue (so "play queue" and
            // "loop queue" carry on into it).
            Hit::Play(i) => match self.results.get(i) {
                Some(t) if self.spotify_ready() => {
                    self.queue_at = None;
                    let mut uris = vec![t.uri.clone()];
                    uris.extend(self.queue.iter().filter(|q| q.uri != t.uri).map(|q| q.uri.clone()));
                    Effect::PlayTracks { uris, offset: 0 }
                }
                _ => Effect::None,
            },
            Hit::Add(i) => {
                if let Some(t) = self.results.get(i)
                    && self.queue.len() < QUEUE_MAX
                {
                    self.queue.push(t.clone());
                }
                Effect::None
            }
            Hit::QueuePlay(i) if i < self.queue.len() && self.spotify_ready() => {
                self.queue_at = Some(i);
                Effect::PlayTracks {
                    uris: self.queue.iter().map(|t| t.uri.clone()).collect(),
                    offset: i,
                }
            }
            Hit::QueuePlay(_) => Effect::None,
            Hit::Remove(i) => {
                if i < self.queue.len() {
                    self.queue.remove(i);
                    self.queue_at = match self.queue_at {
                        Some(a) if a == i => None,
                        Some(a) if a > i => Some(a - 1),
                        a => a,
                    };
                    self.queue_first = self.queue_first.min(self.queue.len().saturating_sub(1));
                }
                Effect::None
            }
            Hit::Clear => {
                self.queue.clear();
                self.queue_at = None;
                self.queue_first = 0;
                Effect::None
            }
            Hit::Previous => Effect::Control(-1),
            Hit::PlayPause => Effect::Control(0),
            Hit::Next => Effect::Control(1),
            Hit::Loop => {
                self.loop_mode = self.loop_mode.next(self.provider);
                Effect::Repeat(self.loop_mode)
            }
            Hit::Playlists => {
                self.list_mode = match self.list_mode {
                    ListMode::Results => ListMode::Lists,
                    _ => ListMode::Results,
                };
                self.list_first = 0;
                self.note = None;
                Effect::None
            }
            Hit::Save(i) => match self.results.get(i).cloned() {
                Some(t) if self.playlists.toggle(&t) => Effect::SavePlaylists,
                _ => Effect::None,
            },
            Hit::SaveNow => match self.now_song.clone() {
                Some(t) if self.playlists.toggle(&t) => Effect::SavePlaylists,
                _ => Effect::None,
            },
            Hit::NewList => match self.playlists.create(&self.query) {
                Ok(_) => {
                    self.note = None;
                    Effect::SavePlaylists
                }
                Err(why) => {
                    self.note = Some(why.into());
                    Effect::None
                }
            },
            Hit::OpenList(i) if i < self.playlists.lists.len() => {
                self.list_mode = ListMode::List(i);
                self.list_first = 0;
                self.note = None;
                let want: Vec<(String, String)> = self.playlists.lists[i]
                    .songs
                    .iter()
                    .filter(|t| t.art.is_none() && !t.image.is_empty())
                    .take(30)
                    .map(|t| (t.uri.clone(), t.image.clone()))
                    .collect();
                if want.is_empty() { Effect::None } else { Effect::FetchArt(want) }
            }
            Hit::PickList(i) => {
                if self.playlists.select(i) { Effect::SavePlaylists } else { Effect::None }
            }
            Hit::DeleteList(i) => {
                if self.playlists.delete(i) {
                    self.list_first = self.list_first.min(self.playlists.lists.len().saturating_sub(1));
                    Effect::SavePlaylists
                } else {
                    Effect::None
                }
            }
            Hit::BackToLists => {
                self.list_mode = ListMode::Lists;
                self.list_first = 0;
                Effect::None
            }
            Hit::UseAsQueue => match self.open_list() {
                Some(songs) if !songs.is_empty() && self.spotify_ready() => {
                    self.queue = songs.iter().take(QUEUE_MAX).cloned().collect();
                    self.queue_at = Some(0);
                    self.queue_first = 0;
                    Effect::PlayTracks { uris: self.queue.iter().map(|t| t.uri.clone()).collect(), offset: 0 }
                }
                _ => Effect::None,
            },
            Hit::ListPlay(k) => match self.open_list() {
                Some(songs) if k < songs.len() && self.spotify_ready() => {
                    let uris: Vec<String> = songs.iter().take(QUEUE_MAX).map(|t| t.uri.clone()).collect();
                    self.queue_at = None;
                    Effect::PlayTracks { offset: k.min(uris.len().saturating_sub(1)), uris }
                }
                _ => Effect::None,
            },
            Hit::ListAdd(k) => {
                if let Some(t) = self.open_list().and_then(|s| s.get(k).cloned())
                    && self.queue.len() < QUEUE_MAX
                {
                    self.queue.push(t);
                }
                Effect::None
            }
            Hit::ListRemove(k) => match self.list_mode {
                ListMode::List(i) if self.playlists.remove(i, k) => Effect::SavePlaylists,
                _ => Effect::None,
            },
            Hit::OpenList(_) => Effect::None,
        }
    }
    /// AWL_153: the open playlist's songs.
    fn open_list(&self) -> Option<&Vec<Track>> {
        match self.list_mode {
            ListMode::List(i) => self.playlists.lists.get(i).map(|l| &l.songs),
            _ => None,
        }
    }
    /// AWL_153: the song playing, when Awl knows it (queued, found or
    /// saved): its name matches and its artist overlaps.
    pub fn find_song(&self, m: &Media) -> Option<Track> {
        if m.title.is_empty() {
            return None;
        }
        let artist = |t: &Track| {
            t.artist.is_empty() || m.artist.is_empty() || m.artist.contains(&t.artist) || t.artist.contains(&m.artist)
        };
        self.queue
            .iter()
            .chain(self.results.iter())
            .chain(self.playlists.lists.iter().flat_map(|l| l.songs.iter()))
            .find(|t| t.name == m.title && artist(t))
            .cloned()
    }
    /// The focused field, its caret and its limit (AWL_148).
    fn editing(&mut self) -> Option<(&mut String, &mut crate::text_edit::Caret, usize)> {
        let id = self.focus? as u8 + 1;
        let caret = &mut self.caret;
        let (text, max) = match self.focus? {
            Field::Search => (&mut self.query, QUERY_MAX),
            Field::ClientId => (&mut self.client_id, CLIENT_ID_MAX),
        };
        caret.focus(id, text);
        Some((text, caret, max))
    }
    /// The focused field's caret and selection for drawing.
    pub fn mark(&self) -> Option<crate::text_edit::Mark> {
        let (id, text) = match self.focus? {
            Field::Search => (1, &self.query),
            Field::ClientId => (2, &self.client_id),
        };
        let mut c = self.caret;
        c.focus(id, text);
        Some(c.mark(text))
    }
    /// Text typed or pasted into the focused field (controls dropped; the
    /// Client ID keeps letters and digits only).
    pub fn paste(&mut self, text: &str) {
        let client = self.focus == Some(Field::ClientId);
        let Some((field, caret, max)) = self.editing() else {
            return;
        };
        let keep = |c: char| if client { c.is_ascii_alphanumeric() } else { true };
        caret.insert(field, if client { text.trim() } else { text }, max, keep);
    }
    /// One UTF-16 unit typed (a surrogate pair arrives as two).
    pub fn char(&mut self, unit: u16) {
        if (0xd800..=0xdbff).contains(&unit) {
            self.high = Some(unit);
            return;
        }
        let text = match self.high.take() {
            Some(h) => String::from_utf16_lossy(&[h, unit]),
            None => String::from_utf16_lossy(&[unit]),
        };
        self.paste(&text);
    }
    /// A key (virtual-key code) in the focused field.
    pub fn key(&mut self, vk: u16, ctrl: bool, shift: bool) -> Effect {
        use crate::text_edit::Key;
        let Some(focus) = self.focus else {
            return Effect::None;
        };
        // AWL_148: the caret's keys first (arrows, Home/End, Ctrl+A/C/X/V,
        // Backspace and Delete).
        if let Some((field, caret, _)) = self.editing() {
            match caret.key(field, vk, ctrl, shift) {
                Key::Handled { .. } => return Effect::None,
                Key::Copy(text) => return Effect::Copy(text),
                Key::Paste => return Effect::Paste,
                Key::Unhandled => {}
            }
        }
        match vk {
            0x08 => Effect::None,
            0x1b => {
                self.focus = None;
                Effect::None
            }
            0x0d => match focus {
                Field::ClientId => self.submit_sign_in(),
                Field::Search => {
                    let q = self.query.trim().to_string();
                    if q.is_empty() {
                        return Effect::None;
                    }
                    match self.provider {
                        Provider::YouTubeMusic => {
                            self.note = Some("Opened in your browser".into());
                            Effect::OpenYouTube(q)
                        }
                        Provider::Spotify if self.account == Account::SignedIn => {
                            self.note = Some("Searching…".into());
                            self.results.clear();
                            Effect::Search(q)
                        }
                        Provider::Spotify => Effect::None,
                    }
                }
            },
            _ => Effect::None,
        }
    }
    /// Windows moved the keyboard elsewhere.
    pub fn focus_lost(&mut self) {
        self.focus = None;
        self.high = None;
    }
    /// A Spotify search finished.
    pub fn found(&mut self, result: Result<Vec<Track>, String>) {
        match result {
            Ok(tracks) => {
                self.note = tracks.is_empty().then(|| "No songs found".into());
                self.results = tracks;
                self.results_first = 0;
            }
            Err(e) => {
                self.results.clear();
                self.note = Some(e);
            }
        }
    }
    /// AWL_145: the wheel over the results or the queue scrolls it by
    /// whole rows (`notches` > 0 is up). Whether anything moved.
    pub fn wheel(&mut self, l: &Layout, x: f64, y: f64, notches: f64) -> bool {
        let inside = |r: [f64; 4]| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
        let step = -(notches.round() as i64);
        if step == 0 {
            return false;
        }
        let (first, n, fit) = if inside(l.queue) && self.provider == Provider::Spotify {
            (&mut self.queue_first, self.queue.len(), fit(l.queue, QUEUE_ROW_H))
        } else if inside(l.list) && !self.wants_client_id() {
            match self.list_mode {
                ListMode::Results => (&mut self.results_first, self.results.len(), fit(l.list, ROW_H)),
                ListMode::Lists => (&mut self.list_first, self.playlists.lists.len() + 1, fit(l.list_rows, ROW_H)),
                ListMode::List(i) => (
                    &mut self.list_first,
                    self.playlists.lists.get(i).map_or(0, |p| p.songs.len()),
                    fit(l.list_rows, ROW_H),
                ),
            }
        } else {
            return false;
        };
        let last = n.saturating_sub(fit) as i64;
        let to = (*first as i64 + step).clamp(0, last) as usize;
        std::mem::replace(first, to) != to
    }
    /// AWL_145: an album picture arrived for `uri`.
    pub fn set_art(&mut self, uri: &str, art: &crate::dashboard::Art) {
        let lists = self.playlists.lists.iter_mut().flat_map(|l| l.songs.iter_mut());
        for t in self.results.iter_mut().chain(self.queue.iter_mut()).chain(lists) {
            if t.uri == uri {
                t.art = Some(art.clone());
            }
        }
    }
    /// Spotify's sign-in finished.
    pub fn signed_in(&mut self, result: Result<(), String>) {
        self.account = match result {
            Ok(()) => Account::SignedIn,
            Err(e) => Account::Failed(e),
        };
        if self.account == Account::SignedIn && self.open {
            self.focus = Some(Field::Search);
        }
    }
}
/// A Spotify Client ID: 32 hex digits.
pub fn valid_client_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

// ---------------------------------------------------------------- web text

/// The loopback address Spotify sends the browser back to. The user adds
/// exactly this as a Redirect URI in their Spotify app.
pub const REDIRECT_PORT: u16 = 43821;
pub const REDIRECT_URI: &str = "http://127.0.0.1:43821/callback";
pub const SCOPES: &str = "user-read-playback-state user-modify-playback-state user-read-currently-playing";
/// Base64url without padding (RFC 4648 §5).
pub fn base64url(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        let take = chunk.len() + 1;
        for i in 0..take {
            out.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    out
}
/// A PKCE code verifier from 48 random bytes (64 characters).
pub fn pkce_verifier(random: &[u8; 48]) -> String {
    base64url(random)
}
/// The S256 challenge from the verifier's SHA-256.
pub fn pkce_challenge(verifier_sha256: &[u8; 32]) -> String {
    base64url(verifier_sha256)
}
pub fn spotify_authorize_url(client_id: &str, challenge: &str, state: &str) -> String {
    format!(
        "https://accounts.spotify.com/authorize?response_type=code&client_id={}&scope={}&redirect_uri={}&code_challenge_method=S256&code_challenge={}&state={}",
        encode(client_id),
        encode(SCOPES),
        encode(REDIRECT_URI),
        encode(challenge),
        encode(state)
    )
}
/// An x-www-form-urlencoded body.
pub fn form(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .map(|(k, v)| format!("{}={}", encode(k), encode(v)))
        .collect::<Vec<_>>()
        .join("&")
}
pub fn spotify_search_url(query: &str) -> String {
    format!(
        "https://api.spotify.com/v1/search?type=track&limit={SEARCH_LIMIT}&q={}",
        encode(query)
    )
}
pub fn ytmusic_search_url(query: &str) -> String {
    format!("https://music.youtube.com/search?q={}", encode(query))
}
/// The `code` and `state` of the browser's return to the loopback, from
/// the request line "GET /callback?code=…&state=… HTTP/1.1"; or Spotify's
/// `error`.
pub fn callback_params(request_line: &str) -> Result<(String, String), String> {
    let target = request_line.split_whitespace().nth(1).ok_or("no request")?;
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    if path != "/callback" {
        return Err("not the callback".into());
    }
    let mut code = None;
    let mut state = None;
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let v = decode(v);
        match k {
            "code" => code = Some(v),
            "state" => state = Some(v),
            "error" => return Err(format!("Spotify said: {v}")),
            _ => {}
        }
    }
    Ok((code.ok_or("no code")?, state.ok_or("no state")?))
}
/// Percent-decoding (and '+' as space) of a query value.
pub fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                let hex = |c: u8| (c as char).to_digit(16);
                match (hex(b[i + 1]), hex(b[i + 2])) {
                    (Some(h), Some(l)) => {
                        out.push((h * 16 + l) as u8);
                        i += 3;
                        continue;
                    }
                    _ => out.push(b'%'),
                }
            }
            b'+' => out.push(b' '),
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

// ---------------------------------------------------------------- layout

pub const ROW_H: f64 = 34.;
pub const QUEUE_ROW_H: f64 = 32.;
/// Rectangles (DIP) of the library, inside the Media tab's area; the
/// lyrics column holds the queue (its source pill stays).
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub chips: [[f64; 4]; 2],
    pub sign_out: [f64; 4],
    /// AWL_143: the Awl Web button.
    pub web: [f64; 4],
    pub restore: [f64; 4],
    pub search: [f64; 4],
    /// Results (or the sign-in form).
    pub list: [f64; 4],
    pub client: [f64; 4],
    pub sign_in: [f64; 4],
    pub help: [f64; 4],
    pub mini: [f64; 4],
    pub art: [f64; 4],
    pub now: [f64; 4],
    /// Previous, play/pause, next, loop.
    pub controls: [[f64; 4]; 4],
    pub queue_title: [f64; 4],
    pub clear: [f64; 4],
    pub queue: [f64; 4],
    /// AWL_153: the Playlists button, the playlists view's heading strip
    /// and its rows' area, and the small player's ♥.
    pub playlists: [f64; 4],
    pub list_head: [f64; 4],
    pub list_rows: [f64; 4],
    pub now_heart: [f64; 4],
}
pub fn layout(m: &crate::media_tab::Layout) -> Layout {
    let [l, t, _, b] = m.area;
    let x1 = m.lyrics[0] - 20.;
    let restore = [x1 - 30., t + 6., x1, t + 34.];
    let chips = [[l, t + 6., l + 78., t + 34.], [l + 82., t + 6., l + 202., t + 34.]];
    let web = [restore[0] - 34., t + 6., restore[0] - 6., t + 34.];
    let sign_out = [web[0] - 76., t + 6., web[0] - 6., t + 34.];
    let playlists = [x1 - 104., t + 42., x1, t + 76.];
    let search = [l, t + 42., playlists[0] - 8., t + 76.];
    let mini = [l, b - 50., x1, b - 2.];
    let list = [l, search[3] + 8., x1, mini[1] - 6.];
    let client = [l, list[1] + 4., x1 - 110., list[1] + 38.];
    let sign_in = [x1 - 100., list[1] + 4., x1, list[1] + 38.];
    let help = [l, client[3] + 8., x1, list[3]];
    let art = [l + 2., mini[1] + 4., l + 42., mini[1] + 44.];
    let unit = 34.;
    let controls = std::array::from_fn(|i| {
        let x = x1 - (4 - i) as f64 * (unit + 4.);
        [x, mini[1] + 7., x + unit, mini[1] + 7. + unit]
    });
    let now_heart = [controls[0][0] - 38., mini[1] + 7., controls[0][0] - 4., mini[1] + 7. + unit];
    let now = [art[2] + 10., mini[1], now_heart[0] - 6., mini[3]];
    let list_head = [l, list[1], x1, list[1] + 32.];
    let list_rows = [l, list_head[3] + 6., x1, list[3]];
    let queue_title = m.lyrics_title;
    let clear = m.desktop;
    let queue = m.lines;
    Layout {
        chips,
        sign_out,
        web,
        restore,
        search,
        list,
        client,
        sign_in,
        help,
        mini,
        art,
        now,
        controls,
        queue_title,
        clear,
        queue,
        playlists,
        list_head,
        list_rows,
        now_heart,
    }
}
fn fit(area: [f64; 4], row: f64) -> usize {
    ((area[3] - area[1]) / row).floor().max(0.) as usize
}
/// Rows of `area` for items `first..n` that fit: (item, rectangle).
fn rows(area: [f64; 4], row: f64, n: usize, first: usize) -> Vec<(usize, [f64; 4])> {
    let first = first.min(n);
    (first..n)
        .take(fit(area, row))
        .enumerate()
        .map(|(k, i)| {
            let y = area[1] + k as f64 * row;
            (i, [area[0], y, area[2], y + row])
        })
        .collect()
}
/// Result rows that show, for `n` results scrolled to `first`.
pub fn result_rows(l: &Layout, n: usize, first: usize) -> Vec<(usize, [f64; 4])> {
    rows(l.list, ROW_H, n, first)
}
/// The add ("+") button of a result row.
pub fn add_button(row: [f64; 4]) -> [f64; 4] {
    [row[2] - 32., row[1] + 2., row[2] - 2., row[3] - 2.]
}
/// AWL_153: a row's second button, left of the first (♥, ✕ or pick).
pub fn second_button(row: [f64; 4]) -> [f64; 4] {
    [row[2] - 66., row[1] + 2., row[2] - 36., row[3] - 2.]
}
/// AWL_153: the playlists view's rows: "New playlist" first, then each
/// playlist (item 0 = New, k + 1 = playlist k).
pub fn list_rows(l: &Layout, lib: &Library) -> Vec<(usize, [f64; 4])> {
    match lib.list_mode {
        ListMode::Results => Vec::new(),
        ListMode::Lists => rows(l.list_rows, ROW_H, lib.playlists.lists.len() + 1, lib.list_first),
        ListMode::List(i) => rows(
            l.list_rows,
            ROW_H,
            lib.playlists.lists.get(i).map_or(0, |p| p.songs.len()),
            lib.list_first,
        ),
    }
}
/// AWL_153: the heading strip's back and action buttons.
pub fn head_buttons(l: &Layout) -> ([f64; 4], [f64; 4]) {
    let h = l.list_head;
    ([h[0], h[1], h[0] + 30., h[3]], [h[2] - 120., h[1], h[2], h[3]])
}
/// Queue rows that show, for `n` songs scrolled to `first`.
pub fn queue_rows(l: &Layout, n: usize, first: usize) -> Vec<(usize, [f64; 4])> {
    rows(l.queue, QUEUE_ROW_H, n, first)
}
/// The remove ("×") button of a queue row.
pub fn remove_button(row: [f64; 4]) -> [f64; 4] {
    [row[2] - 28., row[1] + 2., row[2], row[3] - 2.]
}
const CONTROLS: [Hit; 4] = [Hit::Previous, Hit::PlayPause, Hit::Next, Hit::Loop];
/// What DIP `(x, y)` hits in the library.
pub fn hit(l: &Layout, lib: &Library, x: f64, y: f64) -> Option<Hit> {
    let inside = |r: [f64; 4]| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
    if inside(l.restore) {
        return Some(Hit::Restore);
    }
    if inside(l.web) {
        return Some(Hit::ShowWeb);
    }
    for (i, p) in [Provider::Spotify, Provider::YouTubeMusic].into_iter().enumerate() {
        if inside(l.chips[i]) {
            return Some(Hit::Provider(p));
        }
    }
    let spotify = lib.provider == Provider::Spotify;
    if spotify && lib.account == Account::SignedIn && inside(l.sign_out) {
        return Some(Hit::SignOut);
    }
    if inside(l.search) {
        return Some(Hit::Search);
    }
    if lib.wants_client_id() {
        if inside(l.client) {
            return Some(Hit::ClientId);
        }
        if inside(l.sign_in) && lib.account != Account::SigningIn {
            return Some(Hit::SignIn);
        }
    } else if spotify {
        if lib.account == Account::SignedIn && inside(l.playlists) {
            return Some(Hit::Playlists);
        }
        match lib.list_mode {
            ListMode::Results => {
                for (i, r) in result_rows(l, lib.results.len(), lib.results_first) {
                    if inside(add_button(r)) {
                        return Some(Hit::Add(i));
                    }
                    if inside(second_button(r)) {
                        return Some(Hit::Save(i));
                    }
                    if inside(r) {
                        return Some(Hit::Play(i));
                    }
                }
            }
            ListMode::Lists => {
                for (k, r) in list_rows(l, lib) {
                    if k == 0 {
                        if inside(r) {
                            return Some(Hit::NewList);
                        }
                        continue;
                    }
                    let i = k - 1;
                    if i > 0 && inside(add_button(r)) {
                        return Some(Hit::DeleteList(i));
                    }
                    if inside(second_button(r)) {
                        return Some(Hit::PickList(i));
                    }
                    if inside(r) {
                        return Some(Hit::OpenList(i));
                    }
                }
            }
            ListMode::List(_) => {
                let (back, action) = head_buttons(l);
                if inside(back) {
                    return Some(Hit::BackToLists);
                }
                if inside(action) {
                    return Some(Hit::UseAsQueue);
                }
                for (k, r) in list_rows(l, lib) {
                    if inside(add_button(r)) {
                        return Some(Hit::ListAdd(k));
                    }
                    if inside(second_button(r)) {
                        return Some(Hit::ListRemove(k));
                    }
                    if inside(r) {
                        return Some(Hit::ListPlay(k));
                    }
                }
            }
        }
        if lib.now_song.is_some() && inside(l.now_heart) {
            return Some(Hit::SaveNow);
        }
    }
    if spotify {
        if !lib.queue.is_empty() && inside(l.clear) {
            return Some(Hit::Clear);
        }
        for (i, r) in queue_rows(l, lib.queue.len(), lib.queue_first) {
            if inside(remove_button(r)) {
                return Some(Hit::Remove(i));
            }
            if inside(r) {
                return Some(Hit::QueuePlay(i));
            }
        }
    }
    (0..4).find(|&i| inside(l.controls[i])).map(|i| CONTROLS[i])
}

// ---------------------------------------------------------------- view

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub rect: [f32; 4],
    /// The add or remove button.
    pub button: [f32; 4],
    pub name: String,
    pub detail: String,
    pub current: bool,
    pub hover: bool,
    pub button_hover: bool,
    /// AWL_145: the album picture (results), when fetched.
    pub art: Option<crate::dashboard::Art>,
    /// AWL_153: what the button is, and a second button left of it.
    pub kind: Button,
    pub second: Option<([f32; 4], Button, bool)>,
}
/// AWL_153: a row button's look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Add,
    Remove,
    /// ♥, filled when saved.
    Heart(bool),
    /// The ♥'s target playlist (filled when it is).
    Pick(bool),
    Delete,
    /// No button (the "New playlist" row).
    None,
}
/// AWL_153: the playlists view's heading: title, back, action.
#[derive(Clone, Debug, PartialEq)]
pub struct ListHead {
    pub rect: [f32; 4],
    pub title: String,
    pub back: Option<[f32; 4]>,
    pub action: Option<([f32; 4], &'static str)>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct SignIn {
    pub client: [f32; 4],
    pub client_text: String,
    pub button: [f32; 4],
    pub busy: bool,
    pub help: [f32; 4],
    pub lines: Vec<String>,
}
/// Drawing data (pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub provider: Provider,
    pub chips: [[f32; 4]; 2],
    pub restore: [f32; 4],
    pub web: [f32; 4],
    pub sign_out: Option<[f32; 4]>,
    pub search: [f32; 4],
    pub query: String,
    pub placeholder: &'static str,
    pub focus: Option<Field>,
    /// AWL_148: the focused field's caret and selection.
    pub mark: Option<crate::text_edit::Mark>,
    pub sign_in: Option<SignIn>,
    pub rows: Vec<Row>,
    pub list: [f32; 4],
    pub note: Option<String>,
    pub queue_title: [f32; 4],
    pub queue_heading: &'static str,
    pub clear: Option<[f32; 4]>,
    pub queue: Vec<Row>,
    /// Songs in the queue below the rows shown (and, AWL_145, above).
    pub more: usize,
    pub above: usize,
    pub queue_note: Option<&'static str>,
    pub mini: [f32; 4],
    pub art: [f32; 4],
    pub now: [f32; 4],
    pub title: String,
    pub artist: String,
    pub media: Option<Media>,
    pub controls: [[f32; 4]; 4],
    pub playing: bool,
    pub loop_mode: LoopMode,
    pub hover: Option<Hit>,
    /// AWL_153: the Playlists button (lit while the playlists show), the
    /// playlists view's heading, and the small player's ♥ (saved, hover).
    pub playlists: Option<([f32; 4], bool)>,
    pub list_head: Option<ListHead>,
    pub now_heart: Option<([f32; 4], bool, bool)>,
}
pub fn time_short(ms: u64) -> String {
    crate::media_tab::time_text(ms)
}
pub fn view(l: &Layout, lib: &Library, media: Option<&Media>, scale: f64) -> View {
    let px = |r: [f64; 4]| r.map(|v| (v * scale) as f32);
    let spotify = lib.provider == Provider::Spotify;
    let sign_in = lib.wants_client_id().then(|| {
        let mut lines = vec![
            "Spotify Premium is needed to play from Awl.".to_string(),
            "1. At developer.spotify.com, create an app (Web API).".to_string(),
            format!("2. Add the Redirect URI {REDIRECT_URI}"),
            "3. Paste its Client ID here and press Sign in.".to_string(),
        ];
        match &lib.account {
            Account::SigningIn => lines.insert(0, "Finish signing in in your browser…".into()),
            Account::Failed(e) => lines.insert(0, e.clone()),
            _ => {}
        }
        SignIn {
            client: px(l.client),
            client_text: lib.client_id.clone(),
            button: px(l.sign_in),
            busy: lib.account == Account::SigningIn,
            help: px(l.help),
            lines,
        }
    });
    let rows = if spotify && sign_in.is_none() {
        result_rows(l, lib.results.len(), lib.results_first)
            .into_iter()
            .map(|(i, r)| {
                let t = &lib.results[i];
                Row {
                    rect: px(r),
                    button: px(add_button(r)),
                    name: t.name.clone(),
                    detail: if t.duration_ms > 0 {
                        format!("{} · {}", t.artist, time_short(t.duration_ms))
                    } else {
                        t.artist.clone()
                    },
                    current: false,
                    hover: lib.hover == Some(Hit::Play(i)),
                    button_hover: lib.hover == Some(Hit::Add(i)),
                    art: t.art.clone(),
                    kind: Button::Add,
                    second: Some((px(second_button(r)), Button::Heart(lib.playlists.saved(&t.uri)), lib.hover == Some(Hit::Save(i)))),
                }
            })
            .collect()
    } else {
        Vec::new()
    };
    // AWL_153: the playlists view replaces the results.
    let showing_lists = spotify && sign_in.is_none() && lib.list_mode != ListMode::Results;
    let rows = if showing_lists { playlist_rows(l, lib, &px) } else { rows };
    let list_head = showing_lists.then(|| {
        let (back, action) = head_buttons(l);
        match lib.list_mode {
            ListMode::List(i) => ListHead {
                rect: px(l.list_head),
                title: lib.playlists.lists.get(i).map(|p| format!("{} · {} songs", p.name, p.songs.len())).unwrap_or_default(),
                back: Some(px(back)),
                action: Some((px(action), "Use as queue")),
            },
            _ => ListHead {
                rect: px(l.list_head),
                title: format!("Playlists · ♥ saves to {}", lib.playlists.lists.get(lib.playlists.selected).map_or("", |p| p.name.as_str())),
                back: None,
                action: None,
            },
        }
    });
    let note = match (&lib.note, lib.provider) {
        (Some(n), _) => Some(n.clone()),
        (None, Provider::YouTubeMusic) => Some(
            "Press Enter to search YouTube Music in your browser. Play there; these controls follow it."
                .into(),
        ),
        (None, Provider::Spotify) if showing_lists && matches!(lib.list_mode, ListMode::List(i) if lib.playlists.lists.get(i).is_some_and(|p| p.songs.is_empty())) => {
            Some("No songs here yet. Press ♥ on a song to save it to the selected playlist.".into())
        }
        (None, Provider::Spotify) if sign_in.is_none() && lib.results.is_empty() && !showing_lists => {
            Some("Search Spotify, then press a song to play it, + to queue it or ♥ to save it.".into())
        }
        _ => None,
    };
    let queue_rects = if spotify { queue_rows(l, lib.queue.len(), lib.queue_first) } else { Vec::new() };
    let queue: Vec<Row> = queue_rects
        .iter()
        .map(|&(i, ref r)| {
            let t = &lib.queue[i];
            Row {
                rect: px(*r),
                button: px(remove_button(*r)),
                name: t.name.clone(),
                detail: t.artist.clone(),
                current: lib.queue_at == Some(i),
                hover: lib.hover == Some(Hit::QueuePlay(i)),
                button_hover: lib.hover == Some(Hit::Remove(i)),
                art: None,
                kind: Button::Remove,
                second: None,
            }
        })
        .collect();
    let queue_note = match lib.provider {
        Provider::YouTubeMusic => Some("YouTube Music keeps its own queue in the browser."),
        Provider::Spotify if lib.queue.is_empty() => Some("Press + on a song to queue it."),
        _ => None,
    };
    View {
        provider: lib.provider,
        chips: l.chips.map(px),
        restore: px(l.restore),
        web: px(l.web),
        sign_out: (spotify && lib.account == Account::SignedIn).then(|| px(l.sign_out)),
        search: px(l.search),
        query: lib.query.clone(),
        placeholder: match lib.provider {
            Provider::Spotify => "Search Spotify",
            Provider::YouTubeMusic => "Search YouTube Music",
        },
        focus: lib.focus,
        mark: lib.mark(),
        sign_in,
        rows,
        list: px(l.list),
        note,
        queue_title: px(l.queue_title),
        queue_heading: if spotify { lib.loop_mode.heading() } else { "Queue" },
        clear: (spotify && !lib.queue.is_empty()).then(|| px(l.clear)),
        more: lib.queue.len().saturating_sub(lib.queue_first + queue.len()),
        above: lib.queue_first.min(lib.queue.len()),
        queue,
        queue_note,
        mini: px(l.mini),
        art: px(l.art),
        now: px(l.now),
        title: media.map_or_else(|| "Nothing playing".into(), |m| m.title.clone()),
        artist: media.map_or_else(String::new, |m| m.artist.clone()),
        media: media.cloned(),
        controls: l.controls.map(px),
        playing: media.is_some_and(|m| m.playing),
        loop_mode: lib.loop_mode,
        hover: lib.hover,
        playlists: (spotify && lib.account == Account::SignedIn).then(|| (px(l.playlists), lib.list_mode != ListMode::Results)),
        list_head,
        now_heart: lib
            .now_song
            .as_ref()
            .filter(|_| spotify)
            .map(|t| (px(l.now_heart), lib.playlists.saved(&t.uri), lib.hover == Some(Hit::SaveNow))),
    }
}
/// AWL_153: the playlists view's rows.
fn playlist_rows(l: &Layout, lib: &Library, px: &dyn Fn([f64; 4]) -> [f32; 4]) -> Vec<Row> {
    let row = |r: [f64; 4], name: String, detail: String, hover: Hit, kind: Button, first: Hit, second: Option<(Button, Hit)>| Row {
        rect: px(r),
        button: px(add_button(r)),
        name,
        detail,
        current: false,
        hover: lib.hover == Some(hover),
        button_hover: lib.hover == Some(first),
        art: None,
        kind,
        second: second.map(|(b, h)| (px(second_button(r)), b, lib.hover == Some(h))),
    };
    match lib.list_mode {
        ListMode::Results => Vec::new(),
        ListMode::Lists => list_rows(l, lib)
            .into_iter()
            .map(|(k, r)| {
                if k == 0 {
                    let name = lib.query.trim();
                    return row(
                        r,
                        "New playlist".into(),
                        if name.is_empty() { "Type its name in the search box, then press here".into() } else { format!("Named \"{name}\"") },
                        Hit::NewList,
                        Button::None,
                        Hit::NewList,
                        None,
                    );
                }
                let i = k - 1;
                let p = &lib.playlists.lists[i];
                let detail = match p.songs.len() {
                    1 => "1 song".to_string(),
                    n => format!("{n} songs"),
                };
                row(
                    r,
                    p.name.clone(),
                    detail,
                    Hit::OpenList(i),
                    if i == 0 { Button::None } else { Button::Delete },
                    Hit::DeleteList(i),
                    Some((Button::Pick(lib.playlists.selected == i), Hit::PickList(i))),
                )
            })
            .collect(),
        ListMode::List(i) => list_rows(l, lib)
            .into_iter()
            .map(|(k, r)| {
                let t = &lib.playlists.lists[i].songs[k];
                let mut x = row(
                    r,
                    t.name.clone(),
                    if t.duration_ms > 0 { format!("{} · {}", t.artist, time_short(t.duration_ms)) } else { t.artist.clone() },
                    Hit::ListPlay(k),
                    Button::Add,
                    Hit::ListAdd(k),
                    Some((Button::Remove, Hit::ListRemove(k))),
                );
                x.art = t.art.clone();
                x
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area() -> crate::media_tab::Layout {
        crate::media_tab::layout([0., 0., 820., 286.])
    }
    fn track(n: &str) -> Track {
        Track {
            uri: format!("spotify:track:{n}"),
            name: n.into(),
            artist: "A".into(),
            duration_ms: 61_000,
            ..Default::default()
        }
    }
    fn signed_in() -> Library {
        let mut lib = Library {
            account: Account::SignedIn,
            ..Default::default()
        };
        lib.show(Provider::Spotify);
        lib
    }
    fn type_text(lib: &mut Library, s: &str) {
        for u in s.encode_utf16() {
            lib.char(u);
        }
    }

    /// L1: PKCE and the web text: base64url (RFC 4648 vectors), the
    /// RFC 7636 example challenge, the authorize address, the callback.
    #[test]
    fn l1_web_text() {
        assert_eq!(base64url(b""), "");
        assert_eq!(base64url(b"f"), "Zg");
        assert_eq!(base64url(b"fo"), "Zm8");
        assert_eq!(base64url(b"foo"), "Zm9v");
        assert_eq!(base64url(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64url(&[0xfb, 0xff]), "-_8");
        assert_eq!(pkce_verifier(&[7; 48]).len(), 64);
        // RFC 7636 appendix B: SHA-256 of the verifier
        // "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk".
        let sha: [u8; 32] = [
            0x13, 0xd3, 0x1e, 0x96, 0x1a, 0x1a, 0xd8, 0xec, 0x2f, 0x16, 0xb1, 0x0c, 0x4c, 0x98,
            0x2e, 0x08, 0x76, 0xa8, 0x78, 0xad, 0x6d, 0xf1, 0x44, 0x56, 0x6e, 0xe1, 0x89, 0x4a,
            0xcb, 0x70, 0xf9, 0xc3,
        ];
        assert_eq!(pkce_challenge(&sha), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        let id = "0123456789abcdef0123456789abcdef";
        assert!(valid_client_id(id) && !valid_client_id("abc") && !valid_client_id(&format!("{}g", &id[1..])));
        let url = spotify_authorize_url(id, "ch", "st");
        assert!(url.starts_with("https://accounts.spotify.com/authorize?response_type=code&client_id=0123"));
        assert!(url.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A43821%2Fcallback"));
        assert!(url.contains("code_challenge_method=S256&code_challenge=ch&state=st"));
        assert!(url.contains("scope=user-read-playback-state%20user-modify-playback-state"));
        assert_eq!(
            callback_params("GET /callback?code=AQ%2Bx_y&state=s1 HTTP/1.1"),
            Ok(("AQ+x_y".into(), "s1".into()))
        );
        assert!(callback_params("GET /callback?error=access_denied&state=s HTTP/1.1")
            .unwrap_err()
            .contains("access_denied"));
        assert!(callback_params("GET /favicon.ico HTTP/1.1").is_err());
        assert_eq!(decode("a+b%20c%"), "a b c%");
        assert_eq!(decode("%zz%C3%91%"), "%zzÑ%");
        assert_eq!(form(&[("grant_type", "authorization_code"), ("code", "a b")]), "grant_type=authorization_code&code=a%20b");
        assert_eq!(spotify_search_url("Ñ & co"), "https://api.spotify.com/v1/search?type=track&limit=10&q=%C3%91%20%26%20co");
        assert_eq!(ytmusic_search_url("lo-fi"), "https://music.youtube.com/search?q=lo-fi");
    }
    /// L2: typing: characters, surrogates, backspace, ctrl+backspace,
    /// paste, Esc; Enter searches Spotify (signed in) or opens YouTube
    /// Music; the Client ID keeps letters and digits and signs in.
    #[test]
    fn l2_typing() {
        let mut lib = signed_in();
        assert_eq!(lib.focus, Some(Field::Search));
        assert!(lib.typing());
        type_text(&mut lib, "hi 🎵");
        assert_eq!(lib.query, "hi 🎵");
        lib.key(0x08, false, false);
        assert_eq!(lib.query, "hi ");
        assert_eq!(lib.key(0x56, true, false), Effect::Paste);
        lib.paste("you\n");
        assert_eq!(lib.query, "hi you");
        assert_eq!(lib.key(0x0d, false, false), Effect::Search("hi you".into()));
        assert_eq!(lib.note.as_deref(), Some("Searching…"));
        lib.found(Ok(vec![track("a"), track("b")]));
        assert_eq!(lib.results.len(), 2);
        assert!(lib.note.is_none());
        lib.found(Ok(Vec::new()));
        assert_eq!(lib.note.as_deref(), Some("No songs found"));
        // AWL_148: Ctrl+Backspace deletes a word, as in Windows; Ctrl+A
        // then Backspace empties the field.
        lib.key(0x08, true, false);
        assert_eq!(lib.query, "hi ");
        lib.key(0x41, true, false);
        lib.key(0x08, false, false);
        assert!(lib.query.is_empty());
        assert_eq!(lib.key(0x0d, false, false), Effect::None, "nothing to search");
        lib.paste(&"x".repeat(500));
        assert_eq!(lib.query.chars().count(), QUERY_MAX);
        lib.key(0x1b, false, false);
        assert!(!lib.typing());
        assert_eq!(lib.key(0x0d, false, false), Effect::None, "no field");
        // YouTube Music: Enter opens the browser.
        lib.show(Provider::YouTubeMusic);
        lib.query = "lofi".into();
        assert_eq!(lib.key(0x0d, false, false), Effect::OpenYouTube("lofi".into()));
        // Signed out: the Client ID form.
        let mut out = Library::default();
        out.show(Provider::Spotify);
        assert_eq!(out.focus, Some(Field::ClientId));
        out.paste("  0123456789abcdef-0123456789ABCDEF\n");
        assert_eq!(out.client_id, "0123456789abcdef0123456789ABCDEF");
        assert_eq!(out.key(0x0d, false, false), Effect::SignIn("0123456789abcdef0123456789ABCDEF".into()));
        assert_eq!(out.account, Account::SigningIn);
        out.signed_in(Err("Sign-in timed out".into()));
        assert_eq!(out.account, Account::Failed("Sign-in timed out".into()));
        out.client_id = "short".into();
        assert_eq!(out.press(Hit::SignIn), Effect::None);
        assert!(matches!(out.account, Account::Failed(_)));
        out.focus_lost();
        assert!(!out.typing());
    }
    /// L3: results play or queue; the queue plays from a row, removes and
    /// clears; AWL_145: the loop button cycles song → queue once → queue
    /// looped (YouTube Music: song ↔ play on); controls.
    #[test]
    fn l3_queue_and_loop() {
        let mut lib = signed_in();
        lib.found(Ok(vec![track("a"), track("b"), track("c")]));
        assert_eq!(
            lib.press(Hit::Play(1)),
            Effect::PlayTracks {
                uris: vec!["spotify:track:b".into()],
                offset: 0
            }
        );
        for i in [0, 2, 1] {
            assert_eq!(lib.press(Hit::Add(i)), Effect::None);
        }
        assert_eq!(lib.queue.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["a", "c", "b"]);
        assert_eq!(
            lib.press(Hit::QueuePlay(1)),
            Effect::PlayTracks {
                uris: vec!["spotify:track:a".into(), "spotify:track:c".into(), "spotify:track:b".into()],
                offset: 1
            }
        );
        assert_eq!(lib.queue_at, Some(1));
        lib.press(Hit::Remove(0));
        assert_eq!(lib.queue_at, Some(0), "the playing row moves up");
        lib.press(Hit::Remove(0));
        assert_eq!(lib.queue_at, None);
        lib.press(Hit::Remove(9));
        assert_eq!(lib.queue.len(), 1);
        lib.press(Hit::Clear);
        assert!(lib.queue.is_empty());
        for _ in 0..QUEUE_MAX + 5 {
            lib.press(Hit::Add(0));
        }
        assert_eq!(lib.queue.len(), QUEUE_MAX);
        assert_eq!(lib.loop_mode, LoopMode::Queue, "plays the queue once by default");
        assert_eq!(lib.press(Hit::Loop), Effect::Repeat(LoopMode::QueueLoop));
        assert_eq!(lib.press(Hit::Loop), Effect::Repeat(LoopMode::Track));
        assert_eq!(lib.press(Hit::Loop), Effect::Repeat(LoopMode::Queue));
        assert_eq!(
            [LoopMode::Track, LoopMode::Queue, LoopMode::QueueLoop].map(LoopMode::spotify_state),
            ["track", "off", "context"]
        );
        lib.loop_mode = LoopMode::QueueLoop;
        lib.show(Provider::YouTubeMusic);
        assert_eq!(lib.loop_mode, LoopMode::Queue, "no queue loop in YouTube Music");
        assert_eq!(lib.press(Hit::Loop), Effect::Repeat(LoopMode::Track));
        assert_eq!(lib.press(Hit::Loop), Effect::Repeat(LoopMode::Queue));
        assert_eq!(lib.press(Hit::PlayPause), Effect::Control(0));
        assert_eq!(lib.press(Hit::Previous), Effect::Control(-1));
        assert_eq!(lib.press(Hit::Next), Effect::Control(1));
        // Signed out: results and queue rows do not play.
        let mut out = Library {
            results: vec![track("a")],
            queue: vec![track("a")],
            ..Default::default()
        };
        assert_eq!(out.press(Hit::Play(0)), Effect::None);
        assert_eq!(out.press(Hit::QueuePlay(0)), Effect::None);
        assert_eq!(lib.press(Hit::Restore), Effect::None);
        assert!(!lib.open && !lib.typing());
        assert_eq!(out.press(Hit::SignOut), Effect::SignOut);
    }
    /// L4: the layout sits inside the tab: chips, search, list and mini
    /// player in the player's column; the queue in the lyrics column above
    /// the source pill; nothing overlaps; hits find each part.
    #[test]
    fn l4_layout_and_hits() {
        for w in [560., 700., 820.] {
            let m = crate::media_tab::layout([0., 0., w, 286.]);
            let l = layout(&m);
            let inside = |a: [f64; 4], b: [f64; 4]| {
                a[0] >= b[0] - 1e-9 && a[1] >= b[1] - 1e-9 && a[2] <= b[2] + 1e-9 && a[3] <= b[3] + 1e-9
            };
            let apart = |a: [f64; 4], b: [f64; 4]| a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1];
            let column = [m.area[0], m.area[1], m.lyrics[0], m.area[3]];
            for r in [l.chips[0], l.chips[1], l.restore, l.web, l.sign_out, l.search, l.list, l.mini] {
                assert!(inside(r, column), "w={w} {r:?}");
            }
            assert!(apart(l.chips[1], l.sign_out) && apart(l.sign_out, l.web) && apart(l.web, l.restore));
            assert!(l.search[3] <= l.list[1] && l.list[3] <= l.mini[1]);
            assert!(inside(l.queue, m.lyrics) && l.queue[3] <= m.source[1]);
            assert!(inside(l.client, l.list) && inside(l.sign_in, l.list) && apart(l.client, l.sign_in));
            for c in l.controls {
                assert!(inside(c, l.mini) && c[0] >= l.now[2]);
            }
            assert!(result_rows(&l, SEARCH_LIMIT, 0).len() >= 3, "w={w}: at least three results show");
            assert!(queue_rows(&l, QUEUE_MAX, 0).len() >= 4);
        }
        let m = area();
        let l = layout(&m);
        let mid = |r: [f64; 4]| ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
        let mut lib = signed_in();
        lib.found(Ok(vec![track("a"), track("b")]));
        lib.queue = vec![track("q")];
        let at = |lib: &Library, r: [f64; 4]| {
            let (x, y) = mid(r);
            hit(&l, lib, x, y)
        };
        assert_eq!(at(&lib, l.restore), Some(Hit::Restore));
        assert_eq!(at(&lib, l.web), Some(Hit::ShowWeb));
        assert_eq!(lib.clone().press(Hit::ShowWeb), Effect::ShowWeb(Provider::Spotify));
        assert_eq!(at(&lib, l.chips[1]), Some(Hit::Provider(Provider::YouTubeMusic)));
        assert_eq!(at(&lib, l.sign_out), Some(Hit::SignOut));
        assert_eq!(at(&lib, l.search), Some(Hit::Search));
        let rows: Vec<[f64; 4]> = result_rows(&l, 2, 0).into_iter().map(|r| r.1).collect();
        assert_eq!(at(&lib, rows[1]), Some(Hit::Play(1)));
        assert_eq!(at(&lib, add_button(rows[0])), Some(Hit::Add(0)));
        let q: Vec<[f64; 4]> = queue_rows(&l, 1, 0).into_iter().map(|r| r.1).collect();
        assert_eq!(at(&lib, q[0]), Some(Hit::QueuePlay(0)));
        assert_eq!(at(&lib, remove_button(q[0])), Some(Hit::Remove(0)));
        assert_eq!(at(&lib, l.clear), Some(Hit::Clear));
        assert_eq!(at(&lib, l.controls[1]), Some(Hit::PlayPause));
        assert_eq!(at(&lib, l.controls[3]), Some(Hit::Loop));
        assert_eq!(at(&lib, m.source), None, "the source pill stays the player's");
        // Signed out: the form, no results; YouTube Music: no queue.
        let mut out = Library::default();
        out.show(Provider::Spotify);
        out.results = vec![track("a")];
        assert_eq!(at(&out, l.client), Some(Hit::ClientId));
        assert_eq!(at(&out, l.sign_in), Some(Hit::SignIn));
        assert_eq!(at(&out, l.sign_out), None);
        out.account = Account::SigningIn;
        assert_eq!(at(&out, l.sign_in), None, "one sign-in at a time");
        lib.show(Provider::YouTubeMusic);
        assert_eq!(at(&lib, q[0]), None);
        // The view.
        let mut lib = signed_in();
        lib.found(Ok(vec![track("a")]));
        lib.hover = Some(Hit::Add(0));
        let v = view(&l, &lib, None, 1.5);
        assert_eq!(v.rows.len(), 1);
        assert!(v.rows[0].button_hover && !v.rows[0].hover);
        assert_eq!(v.rows[0].detail, "A · 1:01");
        assert!(v.sign_in.is_none() && v.sign_out.is_some());
        assert_eq!(v.title, "Nothing playing");
        assert_eq!(v.queue_note, Some("Press + on a song to queue it."));
        assert!((v.search[2] - (l.search[2] * 1.5) as f32).abs() < 1e-3);
        let out = Library::default();
        let v = view(&l, &out, None, 1.);
        assert!(v.sign_in.as_ref().is_some_and(|s| s.lines.iter().any(|x| x.contains(REDIRECT_URI))));
    }
    /// AWL_145 Q1: a result plays, then the queue (without itself again);
    /// the wheel scrolls the queue and the results by rows, clamped; hits
    /// and rows follow the scroll; album pictures land on matching songs.
    #[test]
    fn q1_scroll_queue_and_art() {
        let m = area();
        let l = layout(&m);
        let mut lib = signed_in();
        lib.found(Ok((0..SEARCH_LIMIT).map(|i| track(&format!("r{i}"))).collect()));
        lib.queue = (0..30).map(|i| track(&format!("q{i}"))).collect();
        lib.queue[1] = track("r0");
        match lib.press(Hit::Play(0)) {
            Effect::PlayTracks { uris, offset } => {
                assert_eq!(offset, 0);
                assert_eq!(uris.len(), 30, "the song, then the queue without it");
                assert_eq!(uris[0], "spotify:track:r0");
                assert_eq!(uris[1], "spotify:track:q0");
            }
            e => panic!("{e:?}"),
        }
        let fit = queue_rows(&l, 30, 0).len();
        assert!(fit >= 4 && fit < 30);
        let (qx, qy) = ((l.queue[0] + l.queue[2]) / 2., l.queue[1] + 5.);
        assert!(!lib.wheel(&l, qx, qy, 1.), "already at the top");
        assert!(lib.wheel(&l, qx, qy, -3.));
        assert_eq!(lib.queue_first, 3);
        assert_eq!(hit(&l, &lib, qx, qy), Some(Hit::QueuePlay(3)), "hits follow the scroll");
        let v = view(&l, &lib, None, 1.);
        assert_eq!(v.queue[0].name, "q3");
        assert_eq!((v.above, v.more), (3, 30 - 3 - fit));
        assert!(lib.wheel(&l, qx, qy, -100.));
        assert_eq!(lib.queue_first, 30 - fit, "stops at the last row");
        lib.press(Hit::Clear);
        assert_eq!(lib.queue_first, 0);
        let shown = result_rows(&l, SEARCH_LIMIT, 0).len();
        let (rx, ry) = ((l.list[0] + l.list[2]) / 2. - 40., l.list[1] + 5.);
        assert_eq!(lib.wheel(&l, rx, ry, -1.), shown < SEARCH_LIMIT);
        assert!(!lib.wheel(&l, l.mini[0] + 1., l.mini[1] + 1., -1.), "elsewhere: nothing");
        let art = crate::dashboard::Art { key: 7, pixels: std::sync::Arc::new(vec![0; 4]) };
        lib.queue = vec![track("r1")];
        lib.set_art("spotify:track:r1", &art);
        assert_eq!(lib.results[1].art.as_ref().map(|a| a.key), Some(7));
        assert_eq!(lib.queue[0].art.as_ref().map(|a| a.key), Some(7));
        lib.results_first = 0;
        assert!(view(&l, &lib, None, 1.).rows[1].art.is_some());
    }
    /// AWL_153 P1 (library): ♥ on a result saves it; the Playlists view
    /// opens, creates (named by the search text), picks and deletes; an
    /// open playlist plays, queues and becomes the queue from its top; the
    /// small player's ♥ follows the song playing.
    #[test]
    fn awl153_p1_library_playlists() {
        let l = layout(&area());
        let mut lib = Library { account: Account::SignedIn, ..Default::default() };
        lib.results = vec![track("a"), track("b")];
        let mid = |r: [f64; 4]| ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
        let rows = result_rows(&l, 2, 0);
        let (x, y) = mid(second_button(rows[1].1));
        assert_eq!(hit(&l, &lib, x, y), Some(Hit::Save(1)));
        assert_eq!(lib.press(Hit::Save(1)), Effect::SavePlaylists);
        assert!(lib.playlists.saved("spotify:track:b"));
        let v = view(&l, &lib, None, 1.);
        assert_eq!(v.rows[1].second.map(|s| s.1), Some(Button::Heart(true)));
        assert_eq!(v.rows[0].second.map(|s| s.1), Some(Button::Heart(false)));
        // The Playlists button: the view swaps.
        let (x, y) = mid(l.playlists);
        assert_eq!(hit(&l, &lib, x, y), Some(Hit::Playlists));
        lib.press(Hit::Playlists);
        assert_eq!(lib.list_mode, ListMode::Lists);
        let rows = list_rows(&l, &lib);
        assert_eq!(rows.len(), 2, "New playlist, then Saved songs");
        let (x, y) = mid(rows[0].1);
        assert_eq!(hit(&l, &lib, x, y), Some(Hit::NewList));
        assert_eq!(lib.press(Hit::NewList), Effect::None, "no name yet");
        assert!(lib.note.is_some());
        lib.query = "Gym".into();
        assert_eq!(lib.press(Hit::NewList), Effect::SavePlaylists);
        let rows = list_rows(&l, &lib);
        let (x, y) = mid(second_button(rows[2].1));
        assert_eq!(hit(&l, &lib, x, y), Some(Hit::PickList(1)));
        let (x, y) = mid(add_button(rows[1].1));
        assert_ne!(hit(&l, &lib, x, y), Some(Hit::DeleteList(0)), "Saved songs has no delete");
        lib.press(Hit::PickList(1));
        lib.press(Hit::Playlists);
        lib.press(Hit::Save(0));
        lib.press(Hit::Playlists);
        assert_eq!(lib.playlists.lists[1].songs.len(), 1, "♥ saves to the picked playlist");
        // Open "Saved songs" and use it as the queue.
        lib.playlists.lists[0].songs.push(track("c"));
        assert_eq!(lib.press(Hit::OpenList(0)), Effect::None);
        assert_eq!(lib.list_mode, ListMode::List(0));
        let (back, action) = head_buttons(&l);
        assert_eq!(hit(&l, &lib, mid(back).0, mid(back).1), Some(Hit::BackToLists));
        assert_eq!(hit(&l, &lib, mid(action).0, mid(action).1), Some(Hit::UseAsQueue));
        assert_eq!(
            lib.press(Hit::UseAsQueue),
            Effect::PlayTracks { uris: vec!["spotify:track:b".into(), "spotify:track:c".into()], offset: 0 }
        );
        assert_eq!((lib.queue.len(), lib.queue_at), (2, Some(0)));
        assert_eq!(lib.press(Hit::ListPlay(1)), Effect::PlayTracks { uris: vec!["spotify:track:b".into(), "spotify:track:c".into()], offset: 1 });
        lib.press(Hit::ListAdd(0));
        assert_eq!(lib.queue.len(), 3);
        assert_eq!(lib.press(Hit::ListRemove(0)), Effect::SavePlaylists);
        assert_eq!(lib.playlists.lists[0].songs.len(), 1);
        let v = view(&l, &lib, None, 1.);
        assert!(v.list_head.as_ref().is_some_and(|h| h.action.is_some() && h.title.starts_with("Saved songs")));
        // A playlist with pictures to fetch asks for them.
        lib.playlists.lists[1].songs[0].image = "https://i.example/1".into();
        assert_eq!(lib.press(Hit::OpenList(1)), Effect::FetchArt(vec![("spotify:track:a".into(), "https://i.example/1".into())]));
        // ♥ on the small player: only for a song Awl knows.
        let m = Media { title: "c".into(), artist: "A".into(), ..Default::default() };
        lib.now_song = lib.find_song(&m);
        assert!(lib.now_song.is_some());
        let (x, y) = mid(l.now_heart);
        assert_eq!(hit(&l, &lib, x, y), Some(Hit::SaveNow));
        assert!(lib.find_song(&Media { title: "zzz".into(), ..Default::default() }).is_none());
        // Signed out: no Playlists button.
        let out = Library::default();
        assert!(view(&l, &out, None, 1.).playlists.is_none());
    }
}
