//! Quick Browse (AWL_147): a quick web look-up inside Search. Awl Web reads
//! Google (results and the AI Overview) and Bing Images in hidden pages;
//! this is the model, the layout and small helpers. Sites never open here:
//! results open in the user's browser; images can be viewed, their address
//! copied and the file downloaded.
use crate::app_search::contains;
use crate::dashboard::Art;
use std::sync::Arc;

pub const MAX_RESULTS: usize = 6;
pub const MAX_IMAGES: usize = 12;
/// Characters kept from the overview text.
pub const OVERVIEW_CHARS: usize = 1600;
/// The web reply when Google shows its "unusual traffic" check.
pub const GOOGLE_CHECK: &str = "Google wants a quick check before it shows results";
pub const CHECK_LABEL: &str = "Pass Google's check";
pub const PLACEHOLDER: &str = "Search the web — Enter to search, Backspace to go back";

#[derive(Clone, Debug, PartialEq)]
pub struct Overview {
    /// "AI Overview" or "From the web" (a featured snippet).
    pub label: String,
    pub text: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct WebResult {
    pub title: String,
    pub site: String,
    pub url: String,
    pub snippet: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub title: String,
    pub site: String,
    /// The image's own address.
    pub url: String,
    /// The page it came from.
    pub page: String,
    pub thumb_url: String,
    pub thumb: Option<Art>,
}
/// A decoded picture of any size (premultiplied BGRA), compared by `key`.
#[derive(Clone, Debug)]
pub struct Bitmap {
    pub key: u64,
    pub size: [u32; 2],
    pub pixels: Arc<Vec<u8>>,
}
impl PartialEq for Bitmap {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key && self.size == other.size
    }
}
/// One half of a search: the web page or the images page.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Part {
    #[default]
    Idle,
    Pending,
    Done,
    Failed(String),
}
#[derive(Clone, Debug, Default)]
pub struct Browse {
    /// The query last searched (replies for others are ignored).
    pub asked: String,
    /// Bumped by every search; thumbnail and image fetches carry it.
    pub generation: u64,
    pub web: Part,
    pub pics: Part,
    pub overview: Option<Overview>,
    pub results: Vec<WebResult>,
    pub images: Vec<Picture>,
    /// The image shown large, if any.
    pub viewing: Option<usize>,
    pub full: Option<Bitmap>,
    /// The full image couldn't load (the thumbnail is shown).
    pub full_failed: bool,
    /// A short note in the viewer ("Copied the address").
    pub note: Option<String>,
}
impl Browse {
    /// Start a search for `query`. False (nothing changes) when it's empty.
    pub fn begin(&mut self, query: &str) -> bool {
        let q = query.trim();
        if q.is_empty() {
            return false;
        }
        let generation = self.generation + 1;
        *self = Self {
            asked: q.to_owned(),
            generation,
            web: Part::Pending,
            pics: Part::Pending,
            ..Default::default()
        };
        true
    }
    /// Is `q` the query in flight (replies echo the query they ran)?
    pub fn current(&self, q: &str) -> bool {
        !self.asked.is_empty() && self.asked == q.trim()
    }
    pub fn web_reply(&mut self, q: &str, reply: Result<(Option<Overview>, Vec<WebResult>), String>) -> bool {
        if !self.current(q) || self.web != Part::Pending {
            return false;
        }
        match reply {
            Ok((overview, results)) => {
                self.overview = overview;
                self.results = results;
                self.results.truncate(MAX_RESULTS);
                self.web = Part::Done;
            }
            Err(e) => self.web = Part::Failed(e),
        }
        true
    }
    pub fn images_reply(&mut self, q: &str, reply: Result<Vec<Picture>, String>) -> bool {
        if !self.current(q) || self.pics != Part::Pending {
            return false;
        }
        match reply {
            Ok(mut images) => {
                images.truncate(MAX_IMAGES);
                self.images = images;
                self.pics = Part::Done;
            }
            Err(e) => self.pics = Part::Failed(e),
        }
        true
    }
    /// Awl Web couldn't run the search at all.
    pub fn fail(&mut self, message: &str) {
        self.web = Part::Failed(message.into());
        self.pics = Part::Failed(message.into());
    }
    pub fn set_thumb(&mut self, generation: u64, index: usize, art: Art) -> bool {
        match self.images.get_mut(index).filter(|_| generation == self.generation) {
            Some(p) => {
                p.thumb = Some(art);
                true
            }
            None => false,
        }
    }
    /// Google asked for its check: the owner can pass it in Awl Web.
    pub fn can_check(&self) -> bool {
        matches!(&self.web, Part::Failed(e) if e == GOOGLE_CHECK)
    }
    /// The check is showing: web results are awaited again.
    pub fn retry_web(&mut self) -> bool {
        if !self.can_check() {
            return false;
        }
        self.web = Part::Pending;
        true
    }
    pub fn searching(&self) -> bool {
        self.web == Part::Pending || self.pics == Part::Pending
    }
    /// What the results area says when it has nothing to show, if anything.
    pub fn status(&self) -> Option<String> {
        if self.asked.is_empty() {
            return Some("Type what you're looking for and press Enter".into());
        }
        let nothing = self.results.is_empty() && self.images.is_empty() && self.overview.is_none();
        if !nothing {
            return None;
        }
        if self.searching() {
            return Some("Searching…".into());
        }
        match (&self.web, &self.pics) {
            (Part::Failed(e), _) | (_, Part::Failed(e)) => Some(e.clone()),
            _ => Some("Nothing found".into()),
        }
    }
    /// Show image `n` large.
    pub fn open(&mut self, n: usize) -> bool {
        if n >= self.images.len() {
            return false;
        }
        self.viewing = Some(n);
        self.full = None;
        self.full_failed = false;
        self.note = None;
        true
    }
    /// The next (`d` = 1) or previous (-1) image, wrapping.
    pub fn step(&mut self, d: i32) -> bool {
        let (Some(v), n) = (self.viewing, self.images.len()) else {
            return false;
        };
        if n == 0 {
            return false;
        }
        self.open((v as i64 + d as i64).rem_euclid(n as i64) as usize)
    }
    pub fn back(&mut self) -> bool {
        let was = self.viewing.is_some();
        self.viewing = None;
        self.full = None;
        self.full_failed = false;
        self.note = None;
        was
    }
    pub fn set_full(&mut self, generation: u64, index: usize, full: Result<Bitmap, ()>) -> bool {
        if generation != self.generation || self.viewing != Some(index) {
            return false;
        }
        match full {
            Ok(b) => self.full = Some(b),
            Err(()) => self.full_failed = true,
        }
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Result(usize),
    Image(usize),
    /// Open the whole search in the browser.
    Search,
    /// Show Google's check in Awl Web.
    Check,
    Copy,
    Download,
    Page,
    Back,
    Prev,
    Next,
}
/// The image viewer's layout and texts.
#[derive(Clone, Debug, PartialEq)]
pub struct Viewer {
    pub index: usize,
    /// Where the picture may go; `picture` is it fitted inside.
    pub area: [f32; 4],
    pub picture: [f32; 4],
    pub info: [f32; 4],
    pub buttons: Vec<(Hit, [f32; 4])>,
    pub prev: [f32; 4],
    pub next: [f32; 4],
    pub note: [f32; 4],
}
#[derive(Clone, Debug, PartialEq)]
pub struct BrowseView {
    pub overview_heading: Option<[f32; 4]>,
    pub overview_body: Option<[f32; 4]>,
    pub results_heading: [f32; 4],
    pub search_link: [f32; 4],
    pub images_heading: [f32; 4],
    pub results: Vec<(usize, [f32; 4])>,
    pub images: Vec<(usize, [f32; 4])>,
    /// The centred status text area (nothing to show yet).
    pub status_area: [f32; 4],
    /// "Pass Google's check", when Google asked for it.
    pub check: Option<[f32; 4]>,
    /// The web results' own message (Google's check, a failure).
    pub web_error: Option<String>,
    pub viewer: Option<Viewer>,
    pub hovered: Option<Hit>,
    pub pressed: Option<Hit>,
    // The model's texts and pictures, copied for drawing.
    pub status: Option<String>,
    pub overview: Option<Overview>,
    pub result_items: Vec<WebResult>,
    pub pictures: Vec<Picture>,
    pub full: Option<Bitmap>,
    pub note: Option<String>,
    pub searching: bool,
    pub scale: f32,
}
pub const GAP: f32 = 18.;
pub const HEADING: f32 = 22.;
pub const RESULT_PITCH: f32 = 58.;
pub const RESULT_HEIGHT: f32 = 54.;
pub const THUMB_MIN: f32 = 76.;
pub const THUMB_GAP: f32 = 8.;
pub const SIDE: f32 = 230.;
pub const BUTTON_HEIGHT: f32 = 36.;
pub const BUTTON_PITCH: f32 = 44.;
pub const VIEWER_BUTTONS: [(Hit, &str); 4] = [
    (Hit::Copy, "Copy address"),
    (Hit::Download, "Download"),
    (Hit::Page, "Open page"),
    (Hit::Back, "Back"),
];
/// `size` (w, h) fitted inside `r`, centred, never enlarged past 2×.
pub fn fit(r: [f32; 4], size: [u32; 2]) -> [f32; 4] {
    let (w, h) = (r[2] - r[0], r[3] - r[1]);
    if size[0] == 0 || size[1] == 0 || w <= 0. || h <= 0. {
        return r;
    }
    let k = (w / size[0] as f32).min(h / size[1] as f32).min(2.);
    let (fw, fh) = (size[0] as f32 * k, size[1] as f32 * k);
    let x = r[0] + (w - fw) / 2.;
    let y = r[1] + (h - fh) / 2.;
    [x, y, x + fw, y + fh]
}
impl BrowseView {
    /// Lay out `b` in the section's content area (DIP; output in pixels).
    pub fn layout(b: &Browse, left: f32, right: f32, top: f32, bottom: f32, scale: f32) -> Self {
        let px = |r: [f32; 4]| r.map(|v| v * scale);
        let (x0, x1, y0, y1) = (left + 14., right - 14., top + 12., bottom);
        let body_top = y0 + HEADING + 6.;
        let body_h = (y1 - body_top).max(0.);
        let width = (x1 - x0).max(0.);
        let iw = (width * 0.28).clamp(160., 420.).min(width / 2.);
        let rest = (width - iw - GAP).max(0.);
        let (ov, rx0) = if b.overview.is_some() {
            let half = (rest - GAP) / 2.;
            (Some((x0, x0 + half)), x0 + half + GAP)
        } else {
            (None, x0)
        };
        let rx1 = x0 + rest;
        let ix0 = rx1 + GAP;
        let heading = |a: f32, z: f32| [a, y0, z, y0 + HEADING];
        let shown = ((body_h + RESULT_PITCH - RESULT_HEIGHT) / RESULT_PITCH).floor().max(0.) as usize;
        let results = (0..b.results.len().min(shown).min(MAX_RESULTS))
            .map(|n| {
                let y = body_top + n as f32 * RESULT_PITCH;
                (n, px([rx0, y, rx1, y + RESULT_HEIGHT]))
            })
            .collect();
        let cols = (((iw + THUMB_GAP) / (THUMB_MIN + THUMB_GAP)).floor() as usize).max(1);
        let size = (iw - THUMB_GAP * (cols - 1) as f32) / cols as f32;
        let rows = ((body_h + THUMB_GAP) / (size + THUMB_GAP)).floor().max(0.) as usize;
        let images = (0..b.images.len().min(cols * rows))
            .map(|n| {
                let (c, r) = ((n % cols) as f32, (n / cols) as f32);
                let x = ix0 + c * (size + THUMB_GAP);
                let y = body_top + r * (size + THUMB_GAP);
                (n, px([x, y, x + size, y + size]))
            })
            .collect();
        let link_w = 84f32.min((rx1 - rx0) / 2.);
        let status = b.status();
        let check = b.can_check().then(|| {
            let w = 190f32.min(rx1 - rx0);
            if status.is_some() {
                let (cx, cy) = ((x0 + x1) / 2., (body_top + y1) / 2.);
                px([cx - w / 2., cy + 20., cx + w / 2., cy + 56.])
            } else {
                px([rx0, body_top + 36., rx0 + w, body_top + 72.])
            }
        });
        let viewer = b.viewing.filter(|n| *n < b.images.len()).map(|index| {
            let sx0 = x1 - SIDE;
            let area = [x0 + 44., y0, sx0 - GAP - 44., y1];
            let picture = match (&b.full, &b.images[index].thumb) {
                (Some(f), _) => fit(area, f.size),
                (None, Some(_)) => {
                    let side = (area[2] - area[0]).min(area[3] - area[1]);
                    let (cx, cy) = ((area[0] + area[2]) / 2., (area[1] + area[3]) / 2.);
                    [cx - side / 2., cy - side / 2., cx + side / 2., cy + side / 2.]
                }
                (None, None) => area,
            };
            let mid = (y0 + y1) / 2.;
            let info = [sx0, y0, x1, y0 + 62.];
            let buttons: Vec<(Hit, [f32; 4])> = VIEWER_BUTTONS
                .iter()
                .enumerate()
                .map(|(k, (hit, _))| {
                    let y = info[3] + 8. + k as f32 * BUTTON_PITCH;
                    (*hit, px([sx0, y, x1, y + BUTTON_HEIGHT]))
                })
                .collect();
            let last = info[3] + 8. + VIEWER_BUTTONS.len() as f32 * BUTTON_PITCH;
            Viewer {
                index,
                area: px(area),
                picture: px(picture),
                info: px(info),
                buttons,
                prev: px([x0, mid - 18., x0 + 36., mid + 18.]),
                next: px([sx0 - GAP - 36., mid - 18., sx0 - GAP, mid + 18.]),
                note: px([sx0, last, x1, (last + 24.).min(y1)]),
            }
        });
        Self {
            overview_heading: ov.map(|(a, z)| px(heading(a, z))),
            overview_body: ov.map(|(a, z)| px([a, body_top, z, y1])),
            results_heading: px(heading(rx0, rx1 - link_w)),
            search_link: px([rx1 - link_w, y0, rx1, y0 + HEADING]),
            images_heading: px(heading(ix0, x1)),
            results,
            images,
            status_area: px([x0, body_top, x1, y1]),
            check,
            web_error: match &b.web {
                Part::Failed(e) => Some(e.clone()),
                _ => None,
            },
            viewer,
            hovered: None,
            pressed: None,
            status,
            overview: b.overview.clone(),
            result_items: b.results.clone(),
            pictures: b.images.clone(),
            full: b.full.clone(),
            note: b.note.clone(),
            searching: b.searching(),
            scale,
        }
    }
    /// Every clickable target (pixels).
    pub fn targets(&self) -> Vec<(Hit, [f32; 4])> {
        if let Some(v) = &self.viewer {
            let mut t = v.buttons.clone();
            if self.pictures.len() > 1 {
                t.push((Hit::Prev, v.prev));
                t.push((Hit::Next, v.next));
            }
            return t;
        }
        let mut t: Vec<(Hit, [f32; 4])> = Vec::new();
        if let Some(c) = self.check {
            t.push((Hit::Check, c));
        }
        if !self.result_items.is_empty() || self.overview.is_some() {
            t.push((Hit::Search, self.search_link));
        }
        t.extend(self.results.iter().map(|(n, r)| (Hit::Result(*n), *r)));
        t.extend(self.images.iter().map(|(n, r)| (Hit::Image(*n), *r)));
        t
    }
    pub fn hit(&self, x: f32, y: f32) -> Option<Hit> {
        self.targets().into_iter().find(|(_, r)| contains(*r, x, y)).map(|(h, _)| h)
    }
}

/// The query part of a search address: UTF-8 percent-encoded, spaces as +.
pub fn encode_query(q: &str) -> String {
    let mut out = String::new();
    for b in q.trim().bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
pub fn google_url(q: &str) -> String {
    format!("https://www.google.com/search?q={}&hl=en", encode_query(q))
}
pub fn images_url(q: &str) -> String {
    format!("https://www.bing.com/images/search?q={}&form=HDRSC2", encode_query(q))
}
/// Only web addresses are kept from a page.
pub fn web_address(url: &str) -> bool {
    (url.starts_with("https://") || url.starts_with("http://")) && url.len() <= 2000
}
/// The kind of image in `bytes` by its first bytes: its file extension.
pub fn sniff(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        Some("png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.starts_with(b"GIF8") {
        Some("gif")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else if bytes.starts_with(b"BM") {
        Some("bmp")
    } else if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" && (&bytes[8..12] == b"avif" || &bytes[8..12] == b"avis") {
        Some("avif")
    } else {
        None
    }
}
/// A file name for a downloaded image: the address's last part, made safe,
/// with the extension the bytes show. `exists` says whether a name is taken.
pub fn download_name(url: &str, ext: &str, exists: impl Fn(&str) -> bool) -> String {
    let path = url.split(['?', '#']).next().unwrap_or("");
    let last = path.rsplit('/').next().unwrap_or("");
    let stem = last.rsplit_once('.').map_or(last, |(s, _)| s);
    let mut clean: String = stem
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .take(60)
        .collect();
    clean = clean.trim_matches('_').to_owned();
    if clean.is_empty() {
        clean = "image".into();
    }
    let first = format!("{clean}.{ext}");
    if !exists(&first) {
        return first;
    }
    (2..10_000)
        .map(|n| format!("{clean} ({n}).{ext}"))
        .find(|n| !exists(n))
        .unwrap_or(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(n: usize) -> WebResult {
        WebResult {
            title: format!("Title {n}"),
            site: "example.com".into(),
            url: format!("https://example.com/{n}"),
            snippet: "A line".into(),
        }
    }
    fn picture(n: usize) -> Picture {
        Picture {
            title: format!("Pic {n}"),
            site: "example.com".into(),
            url: format!("https://example.com/{n}.jpg"),
            page: format!("https://example.com/{n}"),
            thumb_url: format!("https://tse.example/{n}"),
            thumb: None,
        }
    }
    fn filled(overview: bool) -> Browse {
        let mut b = Browse::default();
        assert!(b.begin("cats"));
        let o = overview.then(|| Overview { label: "AI Overview".into(), text: "Cats are small.".into() });
        assert!(b.web_reply("cats", Ok((o, (0..9).map(result).collect()))));
        assert!(b.images_reply("cats", Ok((0..20).map(picture).collect())));
        b
    }
    /// AWL_147 Q1: searches start only with text; replies for another query
    /// are ignored; replies fill the results; failures show.
    #[test]
    fn q1_browse_model() {
        let mut b = Browse::default();
        assert!(b.status().unwrap().contains("press Enter"));
        assert!(!b.begin("   "), "an empty box doesn't search");
        assert!(b.begin(" rust lang "));
        assert_eq!(b.asked, "rust lang");
        assert!(b.searching());
        assert_eq!(b.status().as_deref(), Some("Searching…"));
        assert!(!b.web_reply("other", Ok((None, vec![result(0)]))), "another query");
        assert!(b.results.is_empty());
        assert!(b.web_reply("rust lang", Ok((None, (0..9).map(result).collect()))));
        assert_eq!(b.results.len(), MAX_RESULTS);
        assert!(!b.web_reply("rust lang", Ok((None, vec![]))), "only once");
        assert!(b.images_reply("rust lang", Err("Bing didn't answer".into())));
        assert!(!b.searching());
        assert_eq!(b.status(), None, "results to show");
        let g = b.generation;
        assert!(b.begin("x"));
        assert_eq!(b.generation, g + 1);
        assert!(b.results.is_empty() && b.overview.is_none());
        b.fail("Awl Web isn't available");
        assert_eq!(b.status().as_deref(), Some("Awl Web isn't available"));
        assert!(b.begin("y"));
        assert!(b.web_reply("y", Ok((None, vec![]))));
        assert!(b.images_reply("y", Ok(vec![])));
        assert_eq!(b.status().as_deref(), Some("Nothing found"));
        // Thumbnails from an older search are dropped.
        let mut b = filled(false);
        let art = Art { key: 7, pixels: Arc::new(vec![]) };
        assert!(!b.set_thumb(b.generation - 1, 0, art.clone()));
        assert!(b.set_thumb(b.generation, 0, art));
        assert!(b.images[0].thumb.is_some());
    }
    fn inside(r: [f32; 4], outer: [f32; 4]) -> bool {
        r[0] >= outer[0] - 0.01 && r[1] >= outer[1] - 0.01 && r[2] <= outer[2] + 0.01 && r[3] <= outer[3] + 0.01
    }
    fn overlap(a: [f32; 4], b: [f32; 4]) -> bool {
        a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
    }
    /// AWL_147 Q3: targets inside the content area, columns apart, hits map
    /// back, and the overview column folds away without an overview.
    #[test]
    fn q3_layout() {
        for scale in [1., 1.25, 1.5] {
            for (w, overview) in [(1760., true), (1760., false), (1100., true), (800., true)] {
                let b = filled(overview);
                let (left, right, top, bottom) = (80., 80. + w, 600., 960.);
                let v = BrowseView::layout(&b, left, right, top, bottom, scale);
                let area = [left * scale, top * scale, right * scale, bottom * scale];
                assert_eq!(v.overview_body.is_some(), overview);
                assert!(!v.results.is_empty() && !v.images.is_empty());
                for (hit, r) in v.targets() {
                    assert!(inside(r, area), "{hit:?} {r:?} in {area:?}");
                    let c = [(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.];
                    assert_eq!(v.hit(c[0], c[1]), Some(hit));
                }
                let rx0 = v.results[0].1[0];
                let ix0 = v.images[0].1[0];
                for (_, r) in &v.results {
                    assert!(r[2] < ix0, "results stay left of images");
                    for (_, i) in &v.images {
                        assert!(!overlap(*r, *i));
                    }
                    if let Some(o) = v.overview_body {
                        assert!(!overlap(*r, o));
                    }
                }
                if !overview {
                    assert!((rx0 - (left + 14.) * scale).abs() < 0.01, "results take the overview's room");
                }
                assert!(v.images.len() <= MAX_IMAGES);
                assert_eq!(v.result_items.len(), MAX_RESULTS);
            }
        }
    }
    /// AWL_147 Q4: the image viewer: open, wrap with Prev/Next, back, and
    /// its buttons hit.
    #[test]
    fn q4_viewer() {
        let mut b = filled(true);
        let n = b.images.len();
        assert!(!b.open(n));
        assert!(b.open(0));
        assert!(b.step(-1));
        assert_eq!(b.viewing, Some(n - 1));
        assert!(b.step(1));
        assert_eq!(b.viewing, Some(0));
        let bmp = Bitmap { key: 1, size: [800, 400], pixels: Arc::new(vec![]) };
        assert!(!b.set_full(b.generation, 3, Ok(bmp.clone())), "not the shown image");
        assert!(b.set_full(b.generation, 0, Ok(bmp)));
        let scale = 1.25;
        let v = BrowseView::layout(&b, 80., 1840., 600., 960., scale);
        let viewer = v.viewer.clone().unwrap();
        let p = viewer.picture;
        assert!(((p[2] - p[0]) / (p[3] - p[1]) - 2.).abs() < 0.01, "the aspect is kept");
        assert!(inside(p, viewer.area));
        let hits: Vec<Hit> = v.targets().into_iter().map(|(h, _)| h).collect();
        for h in [Hit::Copy, Hit::Download, Hit::Page, Hit::Back, Hit::Prev, Hit::Next] {
            assert!(hits.contains(&h), "{h:?}");
        }
        assert!(!hits.iter().any(|h| matches!(h, Hit::Result(_) | Hit::Image(_))));
        for (hit, r) in v.targets() {
            assert!(inside(r, [80. * scale, 600. * scale, 1840. * scale, 960. * scale]));
            assert!(!overlap(r, p), "{hit:?} stays off the picture");
            assert_eq!(v.hit((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.), Some(hit));
        }
        assert!(b.back());
        assert!(b.viewing.is_none() && b.full.is_none());
        assert!(BrowseView::layout(&b, 80., 1840., 600., 960., 1.).viewer.is_none());
    }
    /// AWL_147 Q7: Google's check: the button shows only for that failure,
    /// hits, and retrying makes the web part pending again.
    #[test]
    fn q7_google_check() {
        let mut b = Browse::default();
        assert!(b.begin("cats"));
        assert!(b.web_reply("cats", Err("offline".into())));
        assert!(!b.can_check() && !b.retry_web());
        assert!(BrowseView::layout(&b, 80., 1840., 600., 960., 1.).check.is_none());
        assert!(b.begin("cats"));
        assert!(b.web_reply("cats", Err(GOOGLE_CHECK.into())));
        for images in [false, true] {
            if images {
                assert!(b.images_reply("cats", Ok(vec![picture(0)])));
            }
            let v = BrowseView::layout(&b, 80., 1840., 600., 960., 1.25);
            let c = v.check.expect("the check button");
            assert!(inside(c, [100., 750., 2300., 1200.]));
            assert_eq!(v.hit((c[0] + c[2]) / 2., (c[1] + c[3]) / 2.), Some(Hit::Check));
            for (h, r) in v.targets() {
                assert!(h == Hit::Check || !overlap(r, c), "{h:?}");
            }
        }
        assert!(b.retry_web());
        assert!(b.searching() && !b.can_check());
        assert!(b.web_reply("cats", Ok((None, vec![result(0)]))));
        assert_eq!(b.results.len(), 1);
    }
    /// AWL_147 Q5: query encoding, download names and image sniffing.
    #[test]
    fn q5_helpers() {
        assert_eq!(encode_query(" cats & dogs "), "cats+%26+dogs");
        assert_eq!(encode_query("café?"), "caf%C3%A9%3F");
        assert!(google_url("a b").starts_with("https://www.google.com/search?q=a+b"));
        assert!(images_url("a").starts_with("https://www.bing.com/images/search?q=a"));
        assert!(web_address("https://x.com/a") && web_address("http://x.com"));
        assert!(!web_address("javascript:alert(1)") && !web_address("data:image/png;base64,"));
        let none = |_: &str| false;
        assert_eq!(download_name("https://x.com/a/b/Big Cat.JPG?w=2", "jpg", none), "Big_Cat.jpg");
        assert_eq!(download_name("https://x.com/", "png", none), "image.png");
        assert_eq!(download_name("https://x.com/../..%2Fwin.ini", "png", none), "2Fwin.png");
        let taken = |n: &str| n == "cat.png" || n == "cat (2).png";
        assert_eq!(download_name("https://x.com/cat.png", "png", taken), "cat (3).png");
        assert_eq!(sniff(&[0x89, b'P', b'N', b'G', 0, 0]), Some("png"));
        assert_eq!(sniff(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("jpg"));
        assert_eq!(sniff(b"GIF89a"), Some("gif"));
        assert_eq!(sniff(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
        assert_eq!(sniff(b"<html>"), None);
        let r = fit([0., 0., 100., 100.], [400, 100]);
        assert_eq!(r, [0., 37.5, 100., 62.5]);
    }
}
