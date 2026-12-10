//! AWL_140: Spotify through its Web API (owner, 2026-12-08). The user
//! signs in once in the browser (Authorization Code with PKCE: no client
//! secret exists anywhere); Spotify sends the browser back to a one-shot
//! listener on 127.0.0.1. The refresh token is sealed to the Windows user
//! (DPAPI) in Awl's data folder and never logged. Search, play, queue
//! (as a list of URIs), repeat and the playback buttons each run on a
//! short thread and wake the UI thread with the answer. Playback happens
//! in the Spotify app or on a Spotify Connect device (Premium).
use awl_core::music_library::{self as core, LoopMode, Track};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

const CAP: usize = 2 * 1024 * 1024;
const TOKEN_URL: &str = "https://accounts.spotify.com/api/token";
const API: &str = "https://api.spotify.com/v1";
/// How long the browser has to come back.
const SIGN_IN_WAIT: Duration = Duration::from_secs(300);

/// What a worker thread reports.
#[derive(Debug, PartialEq)]
pub enum Reply {
    SignedIn(Result<(), String>),
    /// A search's generation and its songs.
    Found(u64, Result<Vec<Track>, String>),
    /// A play / control / repeat request failed.
    Failed(String),
    /// AWL_141: progress to show meanwhile ("Starting Spotify…").
    Note(String),
    /// AWL_141: playback started.
    Played,
    /// AWL_145: album pictures for songs found (by URI).
    Arts(Vec<(String, awl_core::dashboard::Art)>),
}

#[derive(Default)]
struct Tokens {
    client_id: String,
    refresh: Option<String>,
    access: Option<(String, Instant)>,
    path: Option<PathBuf>,
}

pub struct Spotify {
    wake: u32,
    tokens: Arc<Mutex<Tokens>>,
    tx: mpsc::Sender<Reply>,
    rx: mpsc::Receiver<Reply>,
    search_gen: u64,
    /// AWL_143: Awl Web, the player Spotify plays in first.
    web: Option<awl_platform::awl_web::Handle>,
}

pub fn token_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|p| awl_core::product::data_path(Path::new(&p), "spotify.token"))
}
/// The sealed file holds "client id\nrefresh token".
fn load(path: &Path) -> Option<(String, String)> {
    let sealed = std::fs::read(path).ok()?;
    let plain = awl_platform::http::unprotect(&sealed).ok()?;
    let text = String::from_utf8(plain).ok()?;
    let (id, refresh) = text.split_once('\n')?;
    (core::valid_client_id(id) && !refresh.is_empty()).then(|| (id.to_string(), refresh.to_string()))
}
fn save(path: &Path, client_id: &str, refresh: &str) -> Result<(), String> {
    let sealed = awl_platform::http::protect(format!("{client_id}\n{refresh}").as_bytes())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, sealed).map_err(|e| e.to_string())
}

impl Spotify {
    pub fn new(wake: u32, path: Option<PathBuf>, web: Option<awl_platform::awl_web::Handle>) -> Self {
        let mut tokens = Tokens {
            path: path.clone(),
            ..Default::default()
        };
        if let Some((id, refresh)) = path.as_deref().and_then(load) {
            tokens.client_id = id;
            tokens.refresh = Some(refresh);
        }
        let (tx, rx) = mpsc::channel();
        Self {
            wake,
            tokens: Arc::new(Mutex::new(tokens)),
            tx,
            rx,
            search_gen: 0,
            web,
        }
    }
    pub fn signed_in(&self) -> bool {
        self.tokens.lock().is_ok_and(|t| t.refresh.is_some())
    }
    pub fn client_id(&self) -> String {
        self.tokens.lock().map(|t| t.client_id.clone()).unwrap_or_default()
    }
    fn spawn(&self, job: impl FnOnce(&Arc<Mutex<Tokens>>, &dyn Fn(Reply)) -> Option<Reply> + Send + 'static) {
        let (tokens, tx, wake) = (self.tokens.clone(), self.tx.clone(), self.wake);
        std::thread::spawn(move || {
            let send = |reply: Reply| {
                let _ = tx.send(reply);
                awl_platform::wake_thread(wake);
            };
            if let Some(reply) = job(&tokens, &send) {
                send(reply);
            }
        });
    }
    /// Open the browser on Spotify's sign-in page and wait for it.
    pub fn sign_in(&self, client_id: String) {
        self.spawn(move |tokens, _| {
            let result = sign_in_flow(&client_id).and_then(|(access, expires, refresh)| {
                let mut t = tokens.lock().map_err(|_| "lock".to_string())?;
                if let Some(p) = t.path.clone() {
                    save(&p, &client_id, &refresh)?;
                }
                t.client_id = client_id;
                t.refresh = Some(refresh);
                t.access = Some((access, Instant::now() + Duration::from_secs(expires.saturating_sub(60))));
                Ok(())
            });
            Some(Reply::SignedIn(result))
        });
    }
    pub fn sign_out(&self) {
        if let Ok(mut t) = self.tokens.lock() {
            t.refresh = None;
            t.access = None;
            if let Some(p) = &t.path {
                let _ = std::fs::remove_file(p);
            }
        }
    }
    pub fn search(&mut self, query: String) {
        self.search_gen += 1;
        let generation = self.search_gen;
        self.spawn(move |tokens, note| {
            let result = api(tokens, "GET", &core::spotify_search_url(&query), None)
                .and_then(|(status, body)| match status {
                    200 => parse_search(&body).ok_or_else(|| "Spotify's answer was not understood".into()),
                    s => Err(error_text(s, &body)),
                });
            let images: Vec<(String, String)> = result
                .as_ref()
                .map(|t| t.iter().filter(|t| !t.image.is_empty()).map(|t| (t.uri.clone(), t.image.clone())).collect())
                .unwrap_or_default();
            note(Reply::Found(generation, result));
            // AWL_145: then the album pictures (small, one at a time).
            let arts: Vec<(String, awl_core::dashboard::Art)> = images
                .into_iter()
                .filter_map(|(uri, url)| {
                    let bytes = awl_platform::http::get(&url, "image/*", 512 << 10).ok()?;
                    Some((uri, awl_platform::media::art_from_bytes(&bytes)?))
                })
                .collect();
            (!arts.is_empty()).then_some(Reply::Arts(arts))
        });
    }
    /// AWL_153: album pictures for songs shown from a playlist.
    pub fn fetch_arts(&self, images: Vec<(String, String)>) {
        self.spawn(move |_, _| {
            let arts: Vec<(String, awl_core::dashboard::Art)> = images
                .into_iter()
                .filter(|(_, url)| url.starts_with("https://"))
                .filter_map(|(uri, url)| {
                    let bytes = awl_platform::http::get(&url, "image/*", 512 << 10).ok()?;
                    Some((uri, awl_platform::media::art_from_bytes(&bytes)?))
                })
                .collect();
            (!arts.is_empty()).then_some(Reply::Arts(arts))
        });
    }
    /// Whether a search answer is the latest one.
    pub fn current(&self, generation: u64) -> bool {
        generation == self.search_gen
    }
    pub fn play(&self, uris: Vec<String>, offset: usize) {
        let web = self.web.clone();
        self.spawn(move |tokens, note| {
            let body = serde_json::json!({ "uris": uris, "offset": { "position": offset } }).to_string();
            Some(match play_on_a_device(tokens, &body, note, web.as_ref()) {
                Ok(()) => Reply::Played,
                Err(e) => Reply::Failed(e),
            })
        });
    }
    /// Previous (-1), play/pause (0), next (1).
    pub fn control(&self, k: i8) {
        let web = self.web.clone();
        self.spawn(move |tokens, note| {
            let result = match k {
                -1 => simple(tokens, "POST", "/me/player/previous"),
                1 => simple(tokens, "POST", "/me/player/next"),
                _ => match api(tokens, "GET", &format!("{API}/me/player"), None) {
                    Ok((200, body)) if is_playing(&body) == Some(true) => {
                        simple(tokens, "PUT", "/me/player/pause")
                    }
                    Ok((200, _)) => simple(tokens, "PUT", "/me/player/play"),
                    // Nothing active: start on a device.
                    Ok((204, _)) => play_on_a_device(tokens, "{}", note, web.as_ref()),
                    Ok((s, body)) => Err(error_text(s, &body)),
                    Err(e) => Err(e),
                },
            };
            result.err().map(Reply::Failed)
        });
    }
    pub fn repeat(&self, mode: LoopMode) {
        self.spawn(move |tokens, _| {
            simple(tokens, "PUT", &format!("/me/player/repeat?state={}", mode.spotify_state()))
                .err()
                .map(Reply::Failed)
        });
    }
    /// Answers since the last call.
    pub fn take(&mut self) -> Vec<Reply> {
        self.rx.try_iter().collect()
    }
}

/// A request with no body that only needs to succeed.
fn simple(tokens: &Arc<Mutex<Tokens>>, method: &str, path: &str) -> Result<(), String> {
    match api(tokens, method, &format!("{API}{path}"), None)? {
        (200..=204, _) => Ok(()),
        (s, body) => Err(error_text(s, &body)),
    }
}
/// A device on this PC (or the active one), if Spotify lists one.
fn find_device(tokens: &Arc<Mutex<Tokens>>) -> Result<Option<String>, String> {
    let (status, devices) = api(tokens, "GET", &format!("{API}/me/player/devices"), None)?;
    Ok((status == 200).then(|| pick_local(&devices)).flatten())
}
/// AWL_142: the profile folder of Awl's player window.
fn player_profile() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|p| awl_core::product::data_path(Path::new(&p), "player"))
}
/// No player on this PC: start Awl's player window (Spotify's Web Player
/// in Edge, own profile; AWL_142), else the Spotify app if installed, else
/// the Web Player in the browser; wait for it to appear as a device.
/// Asks once a second, only during this request. Returns the device and
/// whether it is Awl's window.
/// How a player was started (what to tuck away once it plays).
#[derive(Clone, Copy, PartialEq)]
enum Started {
    Already,
    /// Awl Web; shown to log in.
    AwlWeb { shown: bool },
    EdgeWindow,
}
/// AWL_144: load the Web Player at start (signed in, Awl Web not failed).
pub fn preload_wanted(signed_in: bool, status: &awl_platform::awl_web::Status) -> bool {
    signed_in && !matches!(status, awl_platform::awl_web::Status::Failed(_))
}
/// AWL_144: Spotify's Web Player, loaded hidden; it idles until a song.
pub fn preload(web: &awl_platform::awl_web::Handle) {
    web.send(awl_platform::awl_web::Command::Open(awl_platform::web_player::PLAYER_URL.into()));
}
/// AWL_143: Spotify's Web Player in Awl Web. Shown only when no device
/// appears within a few seconds (the first time: to log in). AWL_144: a
/// page preloaded at start has had time to load, so it shows after 2 s.
fn start_in_awl_web(
    tokens: &Arc<Mutex<Tokens>>,
    note: &dyn Fn(Reply),
    web: &awl_platform::awl_web::Handle,
) -> Option<Result<(String, Started), String>> {
    use awl_platform::awl_web::Command;
    let player = awl_platform::awl_web::site(awl_platform::web_player::PLAYER_URL);
    let preloaded = web.status() == awl_platform::awl_web::Status::Ready && web.site() == player;
    let show_after = Duration::from_secs(if preloaded { 2 } else { 8 });
    web.send(Command::Open(awl_platform::web_player::PLAYER_URL.into()));
    if web.wait_ready(Duration::from_secs(20)).is_err() {
        return None;
    }
    note(Reply::Note("Starting Spotify in Awl Web…".into()));
    let start = Instant::now();
    let mut shown = false;
    while start.elapsed() < Duration::from_secs(180) {
        std::thread::sleep(Duration::from_secs(1));
        match find_device(tokens) {
            Ok(Some(id)) => return Some(Ok((id, Started::AwlWeb { shown }))),
            Ok(None) => {}
            Err(e) => return Some(Err(e)),
        }
        if !shown && start.elapsed() >= show_after {
            web.send(Command::Show);
            shown = true;
            note(Reply::Note(
                "Log in to Spotify in the Awl Web window; it hides once the song plays".into(),
            ));
        }
    }
    Some(Err("Spotify did not start in Awl Web; log in there, then press play again".into()))
}
fn start_a_player(
    tokens: &Arc<Mutex<Tokens>>,
    note: &dyn Fn(Reply),
    web: Option<&awl_platform::awl_web::Handle>,
) -> Result<(String, Started), String> {
    use awl_platform::web_player;
    if let Some(result) = web.and_then(|w| start_in_awl_web(tokens, note, w)) {
        return result;
    }
    let ours = player_profile().filter(|_| web_player::edge_path().is_some());
    let (wait, what) = if let Some(profile) = &ours {
        web_player::open(profile)?;
        note(Reply::Note(
            "Starting Awl's Spotify player… The first time, log in to Spotify in its window".into(),
        ));
        (Duration::from_secs(120), "Spotify in Awl's player window")
    } else if awl_platform::http::open_spotify_app() {
        note(Reply::Note("Starting Spotify…".into()));
        (Duration::from_secs(25), "the Spotify app")
    } else {
        awl_platform::http::open_url(web_player::PLAYER_URL)?;
        note(Reply::Note("Opening Spotify's Web Player in your browser…".into()));
        (Duration::from_secs(60), "the Web Player")
    };
    let until = Instant::now() + wait;
    while Instant::now() < until {
        std::thread::sleep(Duration::from_secs(1));
        if let Some(id) = find_device(tokens)? {
            return Ok((id, if ours.is_some() { Started::EdgeWindow } else { Started::Already }));
        }
    }
    Err(format!("Spotify did not show up; log in to {what}, then press play again"))
}
/// Play `body` on the active device, or (none active) on the best one,
/// starting a player when there is none.
fn play_on_a_device(
    tokens: &Arc<Mutex<Tokens>>,
    body: &str,
    note: &dyn Fn(Reply),
    web: Option<&awl_platform::awl_web::Handle>,
) -> Result<(), String> {
    match api(tokens, "PUT", &format!("{API}/me/player/play"), Some(body))? {
        (200..=204, _) => return Ok(()),
        (404, _) => {}
        (s, b) => return Err(error_text(s, &b)),
    }
    let (id, started) = match find_device(tokens)? {
        Some(id) => (id, Started::Already),
        None => start_a_player(tokens, note, web)?,
    };
    let url = format!("{API}/me/player/play?device_id={}", awl_core::media_tab::encode(&id));
    // A player that just started can refuse for a moment: try a few times.
    let mut last = (0, Vec::new());
    for attempt in 0..4 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_millis(1500));
        }
        match api(tokens, "PUT", &url, Some(body))? {
            (200..=204, _) => {
                // The player plays out of sight.
                match started {
                    Started::AwlWeb { shown: true } => {
                        if let Some(w) = web {
                            w.send(awl_platform::awl_web::Command::Hide);
                        }
                    }
                    Started::EdgeWindow => {
                        std::thread::sleep(Duration::from_millis(800));
                        awl_platform::web_player::minimise();
                    }
                    _ => {}
                }
                return Ok(());
            }
            (s @ (404 | 502 | 503), b) => last = (s, b),
            (s, b) => return Err(error_text(s, &b)),
        }
    }
    Err(error_text(last.0, &last.1))
}
/// An API call with a fresh access token (refreshed once on a 401).
fn api(
    tokens: &Arc<Mutex<Tokens>>,
    method: &str,
    url: &str,
    body: Option<&str>,
) -> Result<(u32, Vec<u8>), String> {
    for attempt in 0..2 {
        let token = access(tokens, attempt > 0)?;
        let mut headers = format!("Authorization: Bearer {token}\r\nAccept: application/json\r\n");
        match body {
            Some(_) => headers.push_str("Content-Type: application/json\r\n"),
            None if method != "GET" => headers.push_str("Content-Length: 0\r\n"),
            None => {}
        }
        let (status, out) =
            awl_platform::http::request(method, url, &headers, body.map(str::as_bytes), CAP)?;
        if status == 401 && attempt == 0 {
            continue;
        }
        return Ok((status, out));
    }
    Err("Spotify refused the sign-in; sign in again".into())
}
/// The access token, refreshed when old (or `force`).
fn access(tokens: &Arc<Mutex<Tokens>>, force: bool) -> Result<String, String> {
    let (client_id, refresh, path) = {
        let t = tokens.lock().map_err(|_| "lock".to_string())?;
        if let Some((a, until)) = &t.access
            && !force
            && Instant::now() < *until
        {
            return Ok(a.clone());
        }
        let refresh = t.refresh.clone().ok_or("Sign in to Spotify first")?;
        (t.client_id.clone(), refresh, t.path.clone())
    };
    let body = core::form(&[
        ("grant_type", "refresh_token"),
        ("refresh_token", &refresh),
        ("client_id", &client_id),
    ]);
    let (status, out) = awl_platform::http::request(
        "POST",
        TOKEN_URL,
        "Content-Type: application/x-www-form-urlencoded\r\n",
        Some(body.as_bytes()),
        CAP,
    )?;
    if status != 200 {
        return Err(error_text(status, &out));
    }
    let (token, expires, rotated) = parse_token(&out).ok_or("Spotify's token was not understood")?;
    let mut t = tokens.lock().map_err(|_| "lock".to_string())?;
    if let Some(new) = rotated {
        if let Some(p) = &path {
            save(p, &client_id, &new)?;
        }
        t.refresh = Some(new);
    }
    t.access = Some((token.clone(), Instant::now() + Duration::from_secs(expires.saturating_sub(60))));
    Ok(token)
}
/// The whole sign-in: listener, browser, the code, the token exchange.
fn sign_in_flow(client_id: &str) -> Result<(String, u64, String), String> {
    use awl_platform::http::{random, sha256};
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind(("127.0.0.1", core::REDIRECT_PORT))
        .map_err(|_| format!("Port {} is in use; close what uses it and retry", core::REDIRECT_PORT))?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let seed: [u8; 48] = random(48).try_into().map_err(|_| "random")?;
    let verifier = core::pkce_verifier(&seed);
    let challenge = core::pkce_challenge(&sha256(verifier.as_bytes()));
    let state = core::base64url(&random(16));
    awl_platform::http::open_url(&core::spotify_authorize_url(client_id, &challenge, &state))?;
    let deadline = Instant::now() + SIGN_IN_WAIT;
    let reply = |stream: &mut std::net::TcpStream, status: &str, text: &str| {
        let page = format!(
            "<!doctype html><meta charset=utf-8><title>Awl Flow</title><body style=\"font-family:Segoe UI,sans-serif;padding:3em\"><h2>{text}</h2></body>"
        );
        let _ = write!(
            stream,
            "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{page}",
            page.len()
        );
    };
    loop {
        // Only during a sign-in, on this short thread: wait for the browser.
        let mut stream = match listener.accept() {
            Ok((s, _)) => s,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline {
                    return Err("Sign-in timed out; press Sign in again".into());
                }
                std::thread::sleep(Duration::from_millis(250));
                continue;
            }
            Err(e) => return Err(e.to_string()),
        };
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let mut buf = vec![0u8; 8192];
        let mut got = 0;
        while got < buf.len() {
            match stream.read(&mut buf[got..]) {
                Ok(0) => break,
                Ok(n) => {
                    got += n;
                    if buf[..got].windows(2).any(|w| w == b"\r\n") {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
        let text = String::from_utf8_lossy(&buf[..got]);
        let first = text.lines().next().unwrap_or("");
        match core::callback_params(first) {
            Ok((code, back)) if back == state => {
                reply(&mut stream, "200 OK", "Signed in to Spotify. You can close this tab.");
                return exchange(client_id, &code, &verifier);
            }
            Ok(_) => {
                reply(&mut stream, "400 Bad Request", "This sign-in did not come from Awl.");
                return Err("The sign-in did not match; press Sign in again".into());
            }
            Err(e) if e == "not the callback" || e == "no request" => {
                reply(&mut stream, "404 Not Found", "Not found.");
            }
            Err(e) => {
                reply(&mut stream, "400 Bad Request", "Spotify sign-in was not completed.");
                return Err(e);
            }
        }
    }
}
fn exchange(client_id: &str, code: &str, verifier: &str) -> Result<(String, u64, String), String> {
    let body = core::form(&[
        ("grant_type", "authorization_code"),
        ("code", code),
        ("redirect_uri", core::REDIRECT_URI),
        ("client_id", client_id),
        ("code_verifier", verifier),
    ]);
    let (status, out) = awl_platform::http::request(
        "POST",
        TOKEN_URL,
        "Content-Type: application/x-www-form-urlencoded\r\n",
        Some(body.as_bytes()),
        CAP,
    )?;
    if status != 200 {
        return Err(error_text(status, &out));
    }
    match parse_token(&out) {
        Some((access, expires, Some(refresh))) => Ok((access, expires, refresh)),
        _ => Err("Spotify's token was not understood".into()),
    }
}

// ---------------------------------------------------------------- answers

/// (access token, seconds valid, a new refresh token if sent).
pub fn parse_token(body: &[u8]) -> Option<(String, u64, Option<String>)> {
    let v: serde_json::Value = serde_json::from_slice(body).ok()?;
    Some((
        v["access_token"].as_str()?.to_string(),
        v["expires_in"].as_u64().unwrap_or(3600),
        v["refresh_token"].as_str().map(str::to_string),
    ))
}
pub fn parse_search(body: &[u8]) -> Option<Vec<Track>> {
    let v: serde_json::Value = serde_json::from_slice(body).ok()?;
    Some(
        v["tracks"]["items"]
            .as_array()?
            .iter()
            .filter_map(|t| {
                Some(Track {
                    uri: t["uri"].as_str()?.to_string(),
                    name: t["name"].as_str()?.chars().take(200).collect(),
                    artist: t["artists"]
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x["name"].as_str())
                                .collect::<Vec<_>>()
                                .join(", ")
                        })
                        .unwrap_or_default(),
                    duration_ms: t["duration_ms"].as_u64().unwrap_or(0),
                    // AWL_145: the smallest album picture (Spotify lists
                    // them largest first); https only.
                    image: t["album"]["images"]
                        .as_array()
                        .and_then(|a| a.last())
                        .and_then(|i| i["url"].as_str())
                        .filter(|u| u.starts_with("https://") && u.len() < 300)
                        .unwrap_or_default()
                        .to_string(),
                    art: None,
                })
            })
            .collect(),
    )
}
/// The device to start on: the active one, else this PC, else the first
/// that is not restricted.
// AWL_142: playback now uses `pick_local`; kept for S2's device order.
#[allow(dead_code)]
pub fn pick_device(body: &[u8]) -> Option<String> {
    let v: serde_json::Value = serde_json::from_slice(body).ok()?;
    let devices: Vec<&serde_json::Value> = v["devices"]
        .as_array()?
        .iter()
        .filter(|d| !d["is_restricted"].as_bool().unwrap_or(false) && d["id"].is_string())
        .collect();
    let id = |d: &&serde_json::Value| d["id"].as_str().map(str::to_string);
    devices
        .iter()
        .find(|d| d["is_active"].as_bool() == Some(true))
        .or_else(|| devices.iter().find(|d| d["type"].as_str() == Some("Computer")))
        .or_else(|| devices.first())
        .and_then(id)
}
/// AWL_142: a device to play on without asking: the active one, else one
/// on a computer (this PC's app or Awl's player window), never a phone or
/// speaker that is idle.
pub fn pick_local(body: &[u8]) -> Option<String> {
    let v: serde_json::Value = serde_json::from_slice(body).ok()?;
    let ok = |d: &&serde_json::Value| !d["is_restricted"].as_bool().unwrap_or(false) && d["id"].is_string();
    let devices: Vec<&serde_json::Value> = v["devices"].as_array()?.iter().filter(ok).collect();
    devices
        .iter()
        .find(|d| d["is_active"].as_bool() == Some(true))
        .or_else(|| devices.iter().find(|d| d["type"].as_str() == Some("Computer")))
        .and_then(|d| d["id"].as_str().map(str::to_string))
}
pub fn is_playing(body: &[u8]) -> Option<bool> {
    let v: serde_json::Value = serde_json::from_slice(body).ok()?;
    v["is_playing"].as_bool()
}
/// A short message for the library's note (never the request itself).
pub fn error_text(status: u32, body: &[u8]) -> String {
    let reason = serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|v| {
            v["error"]["reason"]
                .as_str()
                .or(v["error_description"].as_str())
                .or(v["error"]["message"].as_str())
                .map(str::to_string)
        })
        .unwrap_or_default();
    match (status, reason.as_str()) {
        (403, _) => "Spotify Premium is needed to play from Awl".into(),
        (404, _) | (_, "NO_ACTIVE_DEVICE") => "Open Spotify on this PC or another device first".into(),
        (429, _) => "Spotify is busy; try again in a moment".into(),
        (400, r) if r.contains("redirect") => {
            format!("Add {} to your Spotify app's Redirect URIs", core::REDIRECT_URI)
        }
        (400, "invalid_client") | (400, "Invalid client") => "Spotify did not accept the Client ID".into(),
        (_, "") => format!("Spotify answered {status}"),
        (_, r) => format!("Spotify: {}", r.chars().take(80).collect::<String>()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AWL_140 S2: Spotify's answers (saved shapes, no network).
    #[test]
    fn s2_answers() {
        let token = br#"{"access_token":"A1","token_type":"Bearer","scope":"x","expires_in":3600,"refresh_token":"R1"}"#;
        assert_eq!(parse_token(token), Some(("A1".into(), 3600, Some("R1".into()))));
        let refreshed = br#"{"access_token":"A2","token_type":"Bearer","expires_in":3600}"#;
        assert_eq!(parse_token(refreshed), Some(("A2".into(), 3600, None)));
        assert_eq!(parse_token(b"{}"), None);
        let search = br#"{"tracks":{"items":[
            {"uri":"spotify:track:1","name":"One","duration_ms":200000,"artists":[{"name":"Ana"},{"name":"Bo"}]},
            {"uri":"spotify:track:2","name":"Two","artists":[],"album":{"images":[
                {"url":"https://i.example/640"},{"url":"https://i.example/64"}]}},
            {"uri":"spotify:track:3","name":"Three","album":{"images":[{"url":"http://i.example/64"}]}},
            {"name":"no uri"}
        ]}}"#;
        let t = parse_search(search).unwrap();
        assert_eq!(t.len(), 3);
        assert_eq!(t[0].artist, "Ana, Bo");
        // AWL_145: the smallest album picture, https only.
        assert_eq!(t[0].image, "");
        assert_eq!(t[1].image, "https://i.example/64");
        assert_eq!(t[2].image, "", "not https");
        assert_eq!(t[0].duration_ms, 200_000);
        assert_eq!(t[1].artist, "");
        assert_eq!(parse_search(br#"{"tracks":{"items":[]}}"#), Some(Vec::new()));
        assert_eq!(parse_search(b"nope"), None);
        let devices = br#"{"devices":[
            {"id":"phone","is_active":false,"is_restricted":false,"type":"Smartphone"},
            {"id":"pc","is_active":false,"is_restricted":false,"type":"Computer"},
            {"id":"tv","is_active":false,"is_restricted":true,"type":"TV"}
        ]}"#;
        assert_eq!(pick_device(devices), Some("pc".into()));
        let active = br#"{"devices":[{"id":"pc","is_active":false,"type":"Computer"},{"id":"phone","is_active":true,"type":"Smartphone"}]}"#;
        assert_eq!(pick_device(active), Some("phone".into()));
        assert_eq!(pick_device(br#"{"devices":[]}"#), None);
        // AWL_142: without asking, an idle phone is never chosen.
        assert_eq!(pick_local(devices), Some("pc".into()));
        assert_eq!(pick_local(active), Some("phone".into()), "the active one");
        let phone = br#"{"devices":[{"id":"phone","is_active":false,"type":"Smartphone"}]}"#;
        assert_eq!(pick_local(phone), None);
        assert_eq!(pick_device(phone), Some("phone".into()));
        assert_eq!(is_playing(br#"{"is_playing":true,"device":{}}"#), Some(true));
        assert_eq!(
            error_text(403, br#"{"error":{"status":403,"message":"Player command failed: Premium required","reason":"PREMIUM_REQUIRED"}}"#),
            "Spotify Premium is needed to play from Awl"
        );
        assert_eq!(
            error_text(404, br#"{"error":{"status":404,"message":"Player command failed: No active device found","reason":"NO_ACTIVE_DEVICE"}}"#),
            "Open Spotify on this PC or another device first"
        );
        assert_eq!(
            error_text(400, br#"{"error":"invalid_grant","error_description":"Invalid redirect URI"}"#),
            format!("Add {} to your Spotify app's Redirect URIs", core::REDIRECT_URI)
        );
        assert_eq!(error_text(500, b""), "Spotify answered 500");
    }
    /// AWL_144 R2: the Web Player is preloaded only when signed in and Awl
    /// Web has not failed.
    #[test]
    fn r2_preload_wanted() {
        use awl_platform::awl_web::Status;
        assert!(preload_wanted(true, &Status::Idle));
        assert!(preload_wanted(true, &Status::Ready));
        assert!(!preload_wanted(false, &Status::Idle));
        assert!(!preload_wanted(true, &Status::Failed("x".into())));
    }
    /// AWL_140 S3: the sealed token file round-trips and a damaged one
    /// reads as signed out; signing out removes it.
    #[test]
    fn s3_token_file() {
        let dir = std::env::temp_dir().join(format!("awl-s3-{}", std::process::id()));
        let path = dir.join("spotify.token");
        let id = "0123456789abcdef0123456789abcdef";
        save(&path, id, "R1").unwrap();
        let raw = std::fs::read(&path).unwrap();
        assert!(!raw.windows(2).any(|w| w == b"R1"), "sealed, not plain");
        assert_eq!(load(&path), Some((id.into(), "R1".into())));
        let s = Spotify::new(0, Some(path.clone()), None);
        assert!(s.signed_in());
        assert_eq!(s.client_id(), id);
        s.sign_out();
        assert!(!s.signed_in() && !path.exists());
        std::fs::write(&path, b"garbage").unwrap();
        assert!(!Spotify::new(0, Some(path.clone()), None).signed_in());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
