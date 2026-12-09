//! Quick Browse (AWL_147.md): the app side. Searches go to Awl Web's hidden
//! search pages; replies (JSON) fill the model; thumbnails and the viewed
//! image are fetched on worker threads. Links open in the user's browser.
//! The log gets counts and outcomes only, never queries or addresses.
use awl_core::browse::{Bitmap, Browse, Hit, Overview, Part, Picture, WebResult};
use awl_core::dashboard::Art;
use awl_platform::awl_web::{Command, Handle};
use std::sync::{Arc, mpsc};

/// The largest viewed picture kept (pixels on its long side).
pub const FULL_PX: u32 = 1600;
/// A search with no answer by then ends with a message.
pub const TIMEOUT_SECONDS: u64 = 20;
const THUMB_CAP: usize = 2 * 1024 * 1024;
const FULL_CAP: usize = 25 * 1024 * 1024;

enum Fetched {
    Thumb(u64, usize, Art),
    Full(u64, usize, Option<(Bitmap, Vec<u8>)>),
    Timeout(u64),
}
/// One parsed reply from a search page.
#[derive(Debug, PartialEq)]
pub enum Reply {
    Web(String, Result<(Option<Overview>, Vec<WebResult>), String>),
    Images(String, Result<Vec<Picture>, String>),
}
fn text(v: &serde_json::Value, key: &str, max: usize) -> String {
    let s = v.get(key).and_then(|s| s.as_str()).unwrap_or("");
    s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect()
}
/// Overview text keeps its line breaks; each line is trimmed.
fn lines(s: &str, max: usize) -> String {
    s.lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
        .chars()
        .take(max)
        .collect()
}
/// AWL_147 Q2: a search page's reply. Only web addresses are kept; texts
/// are trimmed and capped; results and images are capped.
pub fn parse_reply(json: &str) -> Option<Reply> {
    use awl_core::browse::{MAX_IMAGES, MAX_RESULTS, OVERVIEW_CHARS, web_address};
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let q = v.get("q")?.as_str()?.trim().to_owned();
    let error = v.get("error").and_then(|e| e.as_str()).map(|e| e.chars().take(160).collect::<String>());
    match v.get("kind")?.as_str()? {
        "web" => {
            if let Some(e) = error {
                return Some(Reply::Web(q, Err(e)));
            }
            let overview = v.get("overview").filter(|o| o.is_object()).and_then(|o| {
                let text = lines(o.get("text")?.as_str()?, OVERVIEW_CHARS);
                let label = match o.get("label").and_then(|l| l.as_str()) {
                    Some(l) if !l.trim().is_empty() => l.trim().chars().take(40).collect(),
                    _ => "AI Overview".into(),
                };
                (!text.is_empty()).then_some(Overview { label, text })
            });
            let results = v
                .get("results")
                .and_then(|r| r.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|r| {
                            let url = r.get("url")?.as_str()?.to_owned();
                            let title = text(r, "title", 160);
                            (web_address(&url) && !title.is_empty()).then(|| WebResult {
                                title,
                                site: text(r, "site", 80),
                                url,
                                snippet: text(r, "snippet", 320),
                            })
                        })
                        .take(MAX_RESULTS)
                        .collect()
                })
                .unwrap_or_default();
            Some(Reply::Web(q, Ok((overview, results))))
        }
        "images" => {
            if let Some(e) = error {
                return Some(Reply::Images(q, Err(e)));
            }
            let images = v
                .get("images")
                .and_then(|r| r.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|r| {
                            let url = r.get("url")?.as_str()?.to_owned();
                            let thumb_url = r.get("thumb")?.as_str()?.to_owned();
                            let page = r.get("page").and_then(|p| p.as_str()).unwrap_or("").to_owned();
                            (web_address(&url) && thumb_url.starts_with("https://")).then(|| Picture {
                                title: text(r, "title", 160),
                                site: text(r, "site", 80),
                                url,
                                page: if web_address(&page) { page } else { String::new() },
                                thumb_url,
                                thumb: None,
                            })
                        })
                        .take(MAX_IMAGES)
                        .collect()
                })
                .unwrap_or_default();
            Some(Reply::Images(q, Ok(images)))
        }
        _ => None,
    }
}

pub struct Quick {
    pub model: Browse,
    web: Option<Handle>,
    pub wake: u32,
    tx: mpsc::Sender<Fetched>,
    rx: mpsc::Receiver<Fetched>,
    /// The viewed image's bytes, for Download: (generation, index, bytes).
    bytes: Option<(u64, usize, Vec<u8>)>,
    pub hovered: Option<Hit>,
    pub pressed: Option<Hit>,
    /// Google's check is showing in Awl Web (no timeout for the web part).
    checking: bool,
    /// The check passed: Search reopens on Quick Browse to show results.
    reopen: bool,
}
impl Default for Quick {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            model: Browse::default(),
            web: None,
            wake: 0,
            tx,
            rx,
            bytes: None,
            hovered: None,
            pressed: None,
            checking: false,
            reopen: false,
        }
    }
}
fn hash(bytes: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}
impl Quick {
    /// Google's check passed since the last call (Search reopens).
    pub fn take_reopen(&mut self) -> bool {
        std::mem::take(&mut self.reopen)
    }
    pub fn set_web(&mut self, web: Option<Handle>) {
        self.web = web;
    }
    /// Search for `query` (Enter). False when the box is empty.
    pub fn search(&mut self, query: &str) -> bool {
        if !self.model.begin(query) {
            return false;
        }
        self.bytes = None;
        self.hovered = None;
        self.pressed = None;
        self.checking = false;
        match &self.web {
            Some(web) if !matches!(web.status(), awl_platform::awl_web::Status::Failed(_)) => {
                web.send(Command::Search(self.model.asked.clone()));
                let (tx, wake, generation) = (self.tx.clone(), self.wake, self.model.generation);
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(TIMEOUT_SECONDS));
                    if tx.send(Fetched::Timeout(generation)).is_ok() {
                        awl_platform::wake_thread(wake);
                    }
                });
            }
            _ => self.model.fail("Quick Browse needs Awl Web, which isn't available"),
        }
        true
    }
    /// Replies and fetched pictures since the last call. True when the
    /// model changed.
    pub fn poll(&mut self, log: &mut impl std::io::Write) -> bool {
        let mut changed = false;
        let found = self.web.as_ref().map(|w| w.take_found()).unwrap_or_default();
        for json in found {
            match parse_reply(&json) {
                Some(Reply::Web(q, r)) => {
                    // Closing Google's check unfinished keeps the button.
                    let r = r.map_err(|e| {
                        if e == awl_platform::awl_web::CHECK_UNFINISHED {
                            awl_core::browse::GOOGLE_CHECK.to_owned()
                        } else {
                            e
                        }
                    });
                    if q == self.model.asked && self.checking {
                        self.checking = false;
                        self.reopen = r.is_ok();
                    }
                    let ok = r.as_ref().map(|(o, r)| (o.is_some(), r.len())).map_err(|_| ());
                    if self.model.web_reply(&q, r) {
                        changed = true;
                        let _ = match ok {
                            Ok((overview, n)) => writeln!(log, "quick_browse web results={n} overview={overview}"),
                            Err(_) => writeln!(log, "quick_browse web failed"),
                        };
                    }
                }
                Some(Reply::Images(q, r)) => {
                    let n = r.as_ref().map_or(0, |i| i.len());
                    if self.model.images_reply(&q, r) {
                        changed = true;
                        let _ = writeln!(log, "quick_browse images count={n} ok={}", self.model.pics == Part::Done);
                        self.fetch_thumbs();
                    }
                }
                None => {
                    let _ = writeln!(log, "quick_browse reply unreadable");
                }
            }
        }
        while let Ok(f) = self.rx.try_recv() {
            match f {
                Fetched::Thumb(g, n, art) => changed |= self.model.set_thumb(g, n, art),
                Fetched::Full(g, n, full) => {
                    let ok = full.is_some();
                    let full = full.map(|(b, bytes)| {
                        if g == self.model.generation {
                            self.bytes = Some((g, n, bytes));
                        }
                        b
                    });
                    if self.model.set_full(g, n, full.ok_or(())) {
                        changed = true;
                        let _ = writeln!(log, "quick_browse image loaded={ok}");
                    }
                }
                Fetched::Timeout(g) if g == self.model.generation => {
                    let web = if self.checking { None } else { Some(&mut self.model.web) };
                    for part in web.into_iter().chain([&mut self.model.pics]) {
                        if *part == Part::Pending {
                            *part = Part::Failed("The search took too long; try again".into());
                            changed = true;
                        }
                    }
                }
                Fetched::Timeout(_) => {}
            }
        }
        changed
    }
    fn fetch_thumbs(&self) {
        let jobs: Vec<(usize, String)> =
            self.model.images.iter().enumerate().map(|(n, p)| (n, p.thumb_url.clone())).collect();
        if jobs.is_empty() {
            return;
        }
        let (tx, wake, generation) = (self.tx.clone(), self.wake, self.model.generation);
        std::thread::spawn(move || {
            for (n, url) in jobs {
                let art = awl_platform::http::get(&url, "image/*", THUMB_CAP)
                    .ok()
                    .and_then(|b| awl_platform::media::art_cover(&b));
                if let Some(art) = art {
                    if tx.send(Fetched::Thumb(generation, n, art)).is_err() {
                        return;
                    }
                    awl_platform::wake_thread(wake);
                }
            }
        });
    }
    /// Show image `n` large and fetch it (https only; else its thumbnail
    /// stays).
    pub fn open_image(&mut self, n: usize) -> bool {
        if !self.model.open(n) {
            return false;
        }
        self.bytes = None;
        let url = self.model.images[n].url.clone();
        let (tx, wake, generation) = (self.tx.clone(), self.wake, self.model.generation);
        std::thread::spawn(move || {
            let full = awl_platform::http::get(&url, "image/*", FULL_CAP).ok().and_then(|bytes| {
                let (pixels, w, h) = awl_platform::media::picture(&bytes, FULL_PX)?;
                Some((
                    Bitmap { key: hash(&pixels), size: [w, h], pixels: Arc::new(pixels) },
                    bytes,
                ))
            });
            if tx.send(Fetched::Full(generation, n, full)).is_ok() {
                awl_platform::wake_thread(wake);
            }
        });
        true
    }
    pub fn step(&mut self, d: i32) -> bool {
        match self.model.viewing {
            Some(v) if !self.model.images.is_empty() => {
                let n = self.model.images.len() as i64;
                self.open_image((v as i64 + d as i64).rem_euclid(n) as usize)
            }
            _ => false,
        }
    }
    /// A click on `hit` (released over what was pressed).
    pub fn act(&mut self, hit: Hit, overlay: Option<&awl_platform::Overlay>, log: &mut impl std::io::Write) {
        let viewing = self.model.viewing.and_then(|n| self.model.images.get(n).cloned());
        match hit {
            Hit::Result(n) => {
                if let Some(r) = self.model.results.get(n) {
                    let ok = awl_platform::http::open_web(&r.url).is_ok();
                    let _ = writeln!(log, "quick_browse open result ok={ok}");
                }
            }
            Hit::Check => {
                if let Some(web) = self.web.as_ref().filter(|_| self.model.retry_web()) {
                    self.checking = true;
                    web.send(Command::Check);
                    let _ = writeln!(log, "quick_browse google_check shown");
                }
            }
            Hit::Search => {
                let ok = awl_platform::http::open_web(&awl_core::browse::google_url(&self.model.asked)).is_ok();
                let _ = writeln!(log, "quick_browse open search ok={ok}");
            }
            Hit::Image(n) => {
                self.open_image(n);
            }
            Hit::Prev => {
                self.step(-1);
            }
            Hit::Next => {
                self.step(1);
            }
            Hit::Back => {
                self.model.back();
                self.bytes = None;
            }
            Hit::Copy => {
                if let (Some(p), Some(o)) = (viewing, overlay) {
                    let ok = awl_platform::capture::copy_text(o.hwnd, &p.url).is_ok();
                    self.model.note = Some(if ok { "Copied the image address" } else { "Couldn't copy the address" }.into());
                }
            }
            Hit::Page => {
                if let Some(p) = viewing.filter(|p| !p.page.is_empty()) {
                    let ok = awl_platform::http::open_web(&p.page).is_ok();
                    let _ = writeln!(log, "quick_browse open page ok={ok}");
                } else {
                    self.model.note = Some("This image has no page".into());
                }
            }
            Hit::Download => {
                self.model.note = Some(self.download(log));
            }
        }
    }
    fn download(&self, log: &mut impl std::io::Write) -> String {
        let Some(n) = self.model.viewing else {
            return String::new();
        };
        let bytes = match &self.bytes {
            Some((g, i, b)) if *g == self.model.generation && *i == n => b,
            _ if self.model.full_failed => return "Couldn't get the full image to download".into(),
            _ => return "The image is still loading".into(),
        };
        let Some(ext) = awl_core::browse::sniff(bytes) else {
            return "That address isn't a picture Awl can save".into();
        };
        let Ok(folder) = awl_platform::capture::downloads_folder() else {
            return "Couldn't find the Downloads folder".into();
        };
        let name = awl_core::browse::download_name(&self.model.images[n].url, ext, |f| folder.join(f).exists());
        let ok = std::fs::write(folder.join(&name), bytes).is_ok();
        let _ = writeln!(log, "quick_browse download ok={ok} bytes={}", bytes.len());
        if ok { format!("Saved to Downloads as {name}") } else { "Couldn't save the image".into() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// AWL_147 Q2: replies parse; caps, web addresses only, trimmed text;
    /// errors pass through; bad JSON is None, never a panic.
    #[test]
    fn q2_parse_replies() {
        let results: Vec<String> = (0..9)
            .map(|n| format!(r#"{{"title":"  T{n} \n x ","url":"https://e.com/{n}","site":"e.com","snippet":"s"}}"#))
            .collect();
        let json = format!(
            r#"{{"kind":"web","q":" cats ","overview":{{"label":"AI Overview","text":" Line one \n\n  line   two "}},"results":[{{"title":"bad","url":"javascript:alert(1)"}},{}]}}"#,
            results.join(",")
        );
        let Some(Reply::Web(q, Ok((o, r)))) = parse_reply(&json) else {
            panic!("web reply");
        };
        assert_eq!(q, "cats");
        assert_eq!(o.unwrap().text, "Line one\nline two");
        assert_eq!(r.len(), awl_core::browse::MAX_RESULTS);
        assert_eq!(r[0].title, "T0 x");
        assert!(r.iter().all(|r| r.url.starts_with("https://")));
        let imgs: Vec<String> = (0..20)
            .map(|n| format!(r#"{{"title":"P{n}","url":"https://e.com/{n}.jpg","page":"data:x","thumb":"https://t.e/{n}"}}"#))
            .collect();
        let json = format!(
            r#"{{"kind":"images","q":"cats","images":[{{"url":"https://e.com/a.jpg","thumb":"http://t.e/a"}},{}]}}"#,
            imgs.join(",")
        );
        let Some(Reply::Images(_, Ok(i))) = parse_reply(&json) else {
            panic!("images reply");
        };
        assert_eq!(i.len(), awl_core::browse::MAX_IMAGES);
        assert_eq!(i[0].title, "P0", "the http thumbnail was dropped");
        assert_eq!(i[0].page, "", "a non-web page address is dropped");
        assert_eq!(
            parse_reply(r#"{"kind":"web","q":"x","error":"Google wants a quick check"}"#),
            Some(Reply::Web("x".into(), Err("Google wants a quick check".into())))
        );
        assert_eq!(parse_reply(r#"{"kind":"web","q":"x","overview":null,"results":[]}"#), Some(Reply::Web("x".into(), Ok((None, vec![])))));
        assert_eq!(parse_reply("{not json"), None);
        assert_eq!(parse_reply(r#"{"kind":"other","q":"x"}"#), None);
        assert_eq!(parse_reply(r#"{"kind":"web"}"#), None);
    }
    /// Without Awl Web a search ends at once with a message.
    #[test]
    fn q1_no_awl_web() {
        let mut q = Quick::default();
        assert!(!q.search("  "));
        assert!(q.search("cats"));
        assert!(!q.model.searching());
        assert!(q.model.status().unwrap().contains("Awl Web"));
        let mut log = Vec::new();
        assert!(!q.poll(&mut log));
    }
}
