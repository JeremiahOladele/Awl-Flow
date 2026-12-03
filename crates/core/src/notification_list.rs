//! Notification list layout for the drawer's Notifications tab
//! (NOTIFICATION_ACCESS.md checkpoints 2 and 3). Pure geometry in DIP, scroll
//! 0; the same layout drives hit-testing and drawing. Motion (swipe of one
//! entry, fall of all cards) is a pure function of elapsed time.
use crate::system_panel::{Group, relative_time};
use std::sync::Arc;

pub const HEADER_H: f64 = 28.;
pub const CARD_GAP: f64 = 8.;
pub const CARD_PAD: f64 = 10.;
pub const CARD_RADIUS: f64 = 14.;
pub const ICON: f64 = 28.;
pub const TOP_ROW: f64 = 32.;
pub const LINE_H: f64 = 20.;
pub const BODY_LINE_H: f64 = 17.;
pub const COLLAPSED_LINES: usize = 3;
pub const BADGE: [f64; 2] = [40., 22.];
pub const CLEAR: f64 = 44.;
pub const CLEAR_INSET: f64 = 12.;
/// Per-entry delete button (expanded cards only).
pub const DELETE: f64 = 20.;
/// Swipe of one entry: slide out, then close the gap.
pub const SLIDE_SECONDS: f64 = 0.20;
pub const COLLAPSE_SECONDS: f64 = 0.14;
pub const LEAVE_SECONDS: f64 = SLIDE_SECONDS + COLLAPSE_SECONDS;
/// Fall of every card on clear all.
pub const FALL_EACH: f64 = 0.5;
pub const FALL_FADE: f64 = 0.35;
pub const FALL_STAGGER: f64 = 0.04;
pub const FALL_STAGGER_CAP: f64 = 0.2;
pub const FALL_SECONDS: f64 = FALL_STAGGER_CAP + FALL_EACH;

/// One card's input: per shown-or-not entry, the seconds since its swipe
/// started (None = staying), and whether the card is expanded.
#[derive(Clone, Debug, PartialEq)]
pub struct GroupSpec {
    pub leave: Vec<Option<f64>>,
    pub expanded: bool,
}
impl GroupSpec {
    pub fn still(count: usize, expanded: bool) -> Self {
        Self {
            leave: vec![None; count],
            expanded,
        }
    }
}
/// Swipe state at `elapsed` seconds: (slide fraction 0..1, alpha, height factor).
pub fn leave_phase(elapsed: f64) -> (f64, f32, f64) {
    if elapsed < SLIDE_SECONDS {
        let t = (elapsed / SLIDE_SECONDS).max(0.);
        (t * t * t, (1. - t) as f32, 1.)
    } else {
        let t = ((elapsed - SLIDE_SECONDS) / COLLAPSE_SECONDS).min(1.);
        (1., 0., (1. - t).powi(3))
    }
}
/// Fall of card `index` whose top is at `top` (screen DIP) at `elapsed`
/// seconds: (downward offset, alpha). Newest first, staggered and capped.
pub fn fall(index: usize, top: f64, viewport: [f64; 4], elapsed: f64) -> (f64, f32) {
    let start = (index as f64 * FALL_STAGGER).min(FALL_STAGGER_CAP);
    let t = (elapsed - start).max(0.);
    let u = (t / FALL_EACH).min(1.);
    // Far enough that the card's top ends below the viewport.
    let distance = (1.8 * (viewport[3] - viewport[1])).max(viewport[3] - top + 1.);
    (distance * u * u, (1. - t / FALL_FADE).clamp(0., 1.) as f32)
}

/// Fall offsets for every card. Cards start newest first; a falling card
/// pushes the cards below it along, so no card ever overlaps another.
pub fn fall_drops(layout: &ListLayout, scroll: f64, elapsed: Option<f64>) -> Vec<(f64, f32)> {
    let Some(e) = elapsed else {
        return vec![(0., 1.); layout.cards.len()];
    };
    let mut drops: Vec<(f64, f32)> = Vec::with_capacity(layout.cards.len());
    for (i, c) in layout.cards.iter().enumerate() {
        let (mut dy, alpha) = fall(i, c.rect[1] - scroll, layout.viewport, e);
        if let (Some(&(above, _)), Some(prev)) = (drops.last(), i.checked_sub(1)) {
            // Never above the bottom of the card above (keep the gap).
            let floor = layout.cards[prev].rect[3]
                + above
                + CARD_GAP.min(c.rect[1] - layout.cards[prev].rect[3]);
            dy = dy.max(floor - c.rect[1]);
        }
        drops.push((dy, alpha));
    }
    drops
}

#[derive(Clone, Debug, PartialEq)]
pub struct LineLayout {
    pub title: [f64; 4],
    /// Expanded only: the wrapped body block and the delete button.
    pub body: Option<[f64; 4]>,
    pub delete: Option<[f64; 4]>,
    /// Index of the entry in its group.
    pub entry: usize,
    /// Swipe: rightward offset (DIP) and opacity.
    pub slide: f64,
    pub alpha: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct CardLayout {
    pub rect: [f64; 4],
    pub icon: [f64; 4],
    pub name: [f64; 4],
    pub time: [f64; 4],
    pub badge: [f64; 4],
    pub lines: Vec<LineLayout>,
    /// Whole-card swipe (its last entry is leaving).
    pub slide: f64,
    pub alpha: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ListLayout {
    pub viewport: [f64; 4],
    pub header: [f64; 4],
    pub cards: Vec<CardLayout>,
    pub clear: Option<[f64; 4]>,
    pub content_bottom: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListHit {
    /// A card's count badge: expand or collapse that app.
    Badge(usize),
    /// An expanded card's delete button: (card, entry).
    Delete(usize, usize),
    Clear,
}
pub fn layout(viewport: [f64; 4], groups: &[GroupSpec]) -> ListLayout {
    let [l, t, r, _] = viewport;
    let width = r - l;
    let header = [l, t, r, t + HEADER_H];
    let mut y = header[3] + 4.;
    let mut cards = Vec::with_capacity(groups.len());
    for g in groups {
        let count = g.leave.len();
        let shown = if g.expanded {
            count
        } else {
            count.min(COLLAPSED_LINES)
        };
        // The card's last entry leaving: the whole card swipes.
        let card_leave = (count > 0 && g.leave.iter().all(Option::is_some)).then(|| {
            g.leave
                .iter()
                .flatten()
                .copied()
                .fold(f64::INFINITY, f64::min)
        });
        let text_left = l + CARD_PAD + ICON + 8.;
        let mut ly = y + TOP_ROW;
        let mut lines = Vec::with_capacity(shown);
        for entry in 0..shown {
            let (slide, alpha, h) = match (card_leave, g.leave[entry]) {
                (None, Some(e)) => leave_phase(e),
                _ => (0., 1., 1.),
            };
            let delete = g
                .expanded
                .then(|| [r - CARD_PAD - DELETE, ly, r - CARD_PAD, ly + DELETE * h]);
            let title_right = delete.map_or(r - CARD_PAD, |d| d[0] - 4.);
            let title = [text_left, ly, title_right, ly + LINE_H * h];
            ly += LINE_H * h;
            let body = g.expanded.then(|| {
                let b = [text_left, ly, r - CARD_PAD, ly + 2. * BODY_LINE_H * h];
                ly += (2. * BODY_LINE_H + 4.) * h;
                b
            });
            lines.push(LineLayout {
                title,
                body,
                delete,
                entry,
                slide: slide * width,
                alpha,
            });
        }
        let natural = (ly + CARD_PAD).max(y + CARD_PAD + ICON + CARD_PAD) - y;
        let (slide, alpha, h) = card_leave.map_or((0., 1., 1.), leave_phase);
        let bottom = y + natural * h;
        let badge = [
            r - CARD_PAD - BADGE[0],
            y + 9.,
            r - CARD_PAD,
            y + 9. + BADGE[1],
        ];
        cards.push(CardLayout {
            rect: [l, y, r, bottom],
            icon: [
                l + CARD_PAD,
                y + CARD_PAD,
                l + CARD_PAD + ICON,
                y + CARD_PAD + ICON,
            ],
            name: [text_left, y + 8., badge[0] - 52., y + 30.],
            time: [badge[0] - 50., y + 8., badge[0] - 6., y + 30.],
            badge,
            lines,
            slide: slide * width,
            alpha,
        });
        y = bottom + CARD_GAP * h;
    }
    let content_bottom = cards.last().map_or(header[3], |c| c.rect[3]);
    let clear = (!groups.is_empty()).then(|| {
        [
            viewport[2] - CLEAR_INSET - CLEAR,
            viewport[3] - CLEAR_INSET - CLEAR,
            viewport[2] - CLEAR_INSET,
            viewport[3] - CLEAR_INSET,
        ]
    });
    ListLayout {
        viewport,
        header,
        cards,
        clear,
        content_bottom,
    }
}
impl ListLayout {
    /// With the floating clear button, the list scrolls until its last card
    /// ends `CLEAR_INSET` above the button, even when it fits the viewport.
    pub fn max_scroll(&self) -> f64 {
        let end = match self.clear {
            Some(c) => c[1] - CLEAR_INSET,
            None => self.viewport[3],
        };
        (self.content_bottom - end).max(0.)
    }
    pub fn clamp_scroll(&self, scroll: f64) -> f64 {
        scroll.clamp(0., self.max_scroll())
    }
    /// `x`, `y` in DIP; the list (not the clear button) moves with `scroll`.
    /// Cards or lines that are leaving are not buttons.
    pub fn hit(&self, x: f64, y: f64, scroll: f64) -> Option<ListHit> {
        let inside = |r: [f64; 4], y: f64| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
        if self.clear.is_some_and(|c| inside(c, y)) {
            return Some(ListHit::Clear);
        }
        if !inside(self.viewport, y) {
            return None;
        }
        let y = y + scroll;
        for (i, c) in self.cards.iter().enumerate() {
            if c.alpha < 1. {
                continue;
            }
            if inside(c.badge, y) {
                return Some(ListHit::Badge(i));
            }
            for line in &c.lines {
                if line.alpha == 1. && line.delete.is_some_and(|d| inside(d, y)) {
                    return Some(ListHit::Delete(i, line.entry));
                }
            }
        }
        None
    }
}
/// Header text for `count` entries.
pub fn header_text(count: usize) -> String {
    if count == 1 {
        "1 notification".into()
    } else {
        format!("{count} notifications")
    }
}

/// Drawing data for the list, in pixels with scroll applied.
#[derive(Clone, Debug, PartialEq)]
pub struct ListView {
    pub clip: [f32; 4],
    pub header: [f32; 4],
    pub header_text: String,
    pub cards: Vec<CardView>,
    pub clear: Option<[f32; 4]>,
    pub clear_hover: bool,
    pub clear_alpha: f32,
}
#[derive(Clone, PartialEq)]
pub struct CardView {
    pub rect: [f32; 4],
    pub icon: [f32; 4],
    pub logo: Option<Arc<[u8]>>,
    pub name: [f32; 4],
    pub app: String,
    pub time: [f32; 4],
    pub time_text: String,
    pub badge: [f32; 4],
    pub count: usize,
    pub expanded: bool,
    pub badge_hover: bool,
    pub lines: Vec<LineView>,
    /// Swipe and fall offset (pixels) and opacity of the whole card.
    pub offset: [f32; 2],
    pub alpha: f32,
}
impl std::fmt::Debug for CardView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "CardView {{ count: {}, contents: <redacted> }}",
            self.count
        )
    }
}
#[derive(Clone, PartialEq)]
pub struct LineView {
    pub title_rect: [f32; 4],
    pub body_rect: Option<[f32; 4]>,
    pub delete: Option<[f32; 4]>,
    pub delete_hover: bool,
    pub title: String,
    pub body: String,
    /// Swipe offset (pixels) and opacity of this line.
    pub offset_x: f32,
    pub alpha: f32,
}
/// Build the drawing data. `logo` looks up an app's logo pixels; `fall` is
/// the seconds since clear all started.
#[allow(clippy::too_many_arguments)]
pub fn view(
    layout: &ListLayout,
    groups: &[Group<'_>],
    expanded: impl Fn(&str) -> bool,
    logo: impl Fn(&str) -> Option<Arc<[u8]>>,
    now: u64,
    scale: f32,
    scroll: f64,
    hover: Option<ListHit>,
    fall_elapsed: Option<f64>,
) -> ListView {
    let s = f64::from(scale);
    let px = |r: [f64; 4], dy: f64| {
        [
            (r[0] * s) as f32,
            ((r[1] - dy) * s) as f32,
            (r[2] * s) as f32,
            ((r[3] - dy) * s) as f32,
        ]
    };
    let total = groups.iter().map(|g| g.entries.len()).sum();
    let drops = fall_drops(layout, scroll, fall_elapsed);
    let cards = layout
        .cards
        .iter()
        .zip(groups)
        .enumerate()
        .map(|(i, (c, g))| {
            let (drop, fade) = drops[i];
            CardView {
                rect: px(c.rect, scroll),
                icon: px(c.icon, scroll),
                logo: logo(g.app),
                name: px(c.name, scroll),
                app: g.app.to_owned(),
                time: px(c.time, scroll),
                time_text: g
                    .entries
                    .first()
                    .map_or_else(String::new, |e| relative_time(now, e.arrived)),
                badge: px(c.badge, scroll),
                count: g.entries.len(),
                expanded: expanded(g.app),
                badge_hover: hover == Some(ListHit::Badge(i)),
                lines: c
                    .lines
                    .iter()
                    .filter_map(|line| g.entries.get(line.entry).map(|e| (line, e)))
                    .map(|(line, e)| LineView {
                        title_rect: px(line.title, scroll),
                        body_rect: line.body.map(|b| px(b, scroll)),
                        delete: line.delete.map(|d| px(d, scroll)),
                        delete_hover: hover == Some(ListHit::Delete(i, line.entry)),
                        title: e.title.clone(),
                        body: e.body.clone(),
                        offset_x: (line.slide * s) as f32,
                        alpha: line.alpha,
                    })
                    .collect(),
                offset: [(c.slide * s) as f32, (drop * s) as f32],
                alpha: c.alpha * fade,
            }
        })
        .collect();
    ListView {
        clip: px(layout.viewport, 0.),
        header: px(layout.header, scroll),
        header_text: header_text(total),
        cards,
        clear: layout.clear.map(|c| px(c, 0.)),
        clear_hover: hover == Some(ListHit::Clear),
        clear_alpha: fall_elapsed.map_or(1., |e| (1. - e / FALL_FADE).clamp(0., 1.) as f32),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system_panel::{Feed, FeedState, Notification, NotificationAccess};
    fn note(id: u32, app: &str, arrived: u64) -> Notification {
        Notification {
            id,
            app: app.into(),
            title: format!("Title {id}"),
            body: format!("Body {id}"),
            arrived,
        }
    }
    /// NOTIFICATION_ACCESS.md gate C1.
    #[test]
    fn cards_stack_fit_hit_and_scroll() {
        let viewport = [1000., 80., 1400., 500.];
        let groups = [(3, false), (5, false), (5, true), (1, false)];
        let specs: Vec<GroupSpec> = groups
            .iter()
            .map(|&(c, e)| GroupSpec::still(c, e))
            .collect();
        let l = layout(viewport, &specs);
        assert_eq!(l.cards.len(), 4);
        let mut previous = l.header[3];
        for (c, (count, expanded)) in l.cards.iter().zip(groups) {
            assert!(c.rect[1] >= previous, "no overlap");
            assert!(c.rect[0] >= viewport[0] && c.rect[2] <= viewport[2]);
            for r in [c.icon, c.name, c.time, c.badge] {
                assert!(
                    r[0] >= c.rect[0]
                        && r[2] <= c.rect[2]
                        && r[1] >= c.rect[1]
                        && r[3] <= c.rect[3]
                );
            }
            assert_eq!(c.lines.len(), if expanded { count } else { count.min(3) });
            for line in &c.lines {
                let (title, body) = (&line.title, &line.body);
                assert!(title[3] <= c.rect[3]);
                assert_eq!(body.is_some(), expanded);
                assert!(body.is_none_or(|b| b[1] >= title[3] && b[3] <= c.rect[3]));
            }
            previous = c.rect[3] + CARD_GAP;
        }
        // Badges hit exactly; nothing else in a card is a button.
        for (i, c) in l.cards.iter().enumerate() {
            let (x, y) = (
                (c.badge[0] + c.badge[2]) / 2.,
                (c.badge[1] + c.badge[3]) / 2.,
            );
            if y < viewport[3] {
                assert_eq!(l.hit(x, y, 0.), Some(ListHit::Badge(i)));
            }
            assert_eq!(
                l.hit(
                    (c.name[0] + c.name[2]) / 2.,
                    (c.name[1] + c.name[3]) / 2.,
                    0.
                ),
                None
            );
            assert_eq!(l.hit(x, c.badge[1] - 1., 0.), None);
        }
        let c = l.clear.unwrap();
        assert_eq!(l.hit(c[0] + 1., c[1] + 1., 0.), Some(ListHit::Clear));
        assert_eq!(
            l.hit(c[0] + 1., c[1] + 1., 500.),
            Some(ListHit::Clear),
            "fixed"
        );
        // Scrolled: a badge moves up with the list.
        let max = l.max_scroll();
        assert!(max > 0.);
        assert_eq!(l.clamp_scroll(-5.), 0.);
        assert_eq!(l.clamp_scroll(1e9), max);
        let b = l.cards[3].badge;
        let (x, y) = ((b[0] + b[2]) / 2., (b[1] + b[3]) / 2.);
        assert_eq!(l.hit(x, y - max, max), Some(ListHit::Badge(3)));
        // Empty list: no cards, no clear button.
        let empty = layout(viewport, &[]);
        assert!(empty.cards.is_empty() && empty.clear.is_none());
        assert_eq!(empty.max_scroll(), 0.);
        assert_eq!(header_text(1), "1 notification");
        assert_eq!(header_text(3), "3 notifications");
        assert_eq!(header_text(0), "0 notifications");
        for (age, text) in [
            (0, "now"),
            (59, "now"),
            (60, "1m"),
            (3599, "59m"),
            (3600, "1h"),
            (86399, "23h"),
            (86400, "1d"),
            (2 * 86400 + 5, "2d"),
        ] {
            assert_eq!(relative_time(1_000_000, 1_000_000 - age), text, "{age}");
        }
        assert_eq!(relative_time(5, 10), "now", "clock skew");
        // Views at every scale use the same layout.
        let mut feed = Feed::default();
        feed.set_access(NotificationAccess::Allowed);
        feed.replace(vec![note(1, "a", 10), note(2, "b", 30), note(3, "a", 20)]);
        assert_eq!(feed.state(), FeedState::Ready);
        let g = feed.groups();
        let l = layout(
            viewport,
            &[GroupSpec::still(1, false), GroupSpec::still(2, true)],
        );
        for scale in [1f32, 1.25, 1.5, 2.] {
            let v = view(
                &l,
                &g,
                |a| a == "a",
                |_| None,
                40,
                scale,
                0.,
                Some(ListHit::Badge(1)),
                None,
            );
            assert_eq!(v.header_text, "3 notifications");
            assert_eq!(v.cards[0].app, "b");
            assert_eq!(v.cards[1].lines.len(), 2);
            assert!(v.cards[1].expanded && v.cards[1].badge_hover);
            assert_eq!(v.cards[1].lines[0].title, "Title 3", "newest first");
            assert_eq!(v.cards[0].time_text, "now");
            let s = f64::from(scale);
            assert_eq!(v.cards[1].badge[0], (l.cards[1].badge[0] * s) as f32);
            assert!(!format!("{:?}", v.cards[0]).contains("Title"), "redacted");
        }
    }
}

#[cfg(test)]
mod feed_tests {
    use crate::system_panel::{
        FEED_CAP, Feed, FeedState, Notification, NotificationAccess, TEXT_CAP, notification_text,
        windows_time,
    };
    /// NOTIFICATION_ACCESS.md gates C2 and C4 (pure helpers).
    #[test]
    fn replace_keeps_order_cap_and_cuts_text() {
        let long: String = "x".repeat(300);
        let mut feed = Feed::default();
        let notes: Vec<Notification> = (0..300u32)
            .map(|i| Notification {
                id: i,
                app: "a".into(),
                title: long.clone(),
                body: long.clone(),
                arrived: u64::from(i),
            })
            .collect();
        feed.replace(notes.clone());
        assert_eq!(
            feed.state(),
            FeedState::NotEnabled,
            "ignored without access"
        );
        assert_eq!(feed.len(), 0);
        feed.set_access(NotificationAccess::Allowed);
        feed.replace(notes);
        assert_eq!((feed.state(), feed.len()), (FeedState::Ready, FEED_CAP));
        let g = feed.groups();
        assert_eq!(g[0].entries[0].arrived, 299, "newest first");
        assert_eq!(g[0].entries.last().unwrap().arrived, 300 - FEED_CAP as u64);
        assert_eq!(g[0].entries[0].title.chars().count(), TEXT_CAP);
        assert_eq!(g[0].entries[0].body.chars().count(), TEXT_CAP);
        assert!(!format!("{feed:?}").contains("xxx"), "redacted");
        feed.replace(Vec::new());
        assert_eq!(feed.state(), FeedState::Empty);
        feed.set_access(NotificationAccess::Denied);
        assert_eq!((feed.state(), feed.len()), (FeedState::Denied, 0));
        let t =
            |v: &[&str]| notification_text(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(t(&[]), (String::new(), String::new()));
        assert_eq!(t(&["Title"]), ("Title".into(), String::new()));
        assert_eq!(
            t(&[" Title ", "one", " ", "two"]),
            ("Title".into(), "one two".into())
        );
        // 2026-12-02T00:00:00Z in Windows ticks.
        assert_eq!(windows_time(134_091_072_000_000_000), 1_764_633_600);
        assert_eq!(windows_time(0), 0);
    }
}

#[cfg(test)]
mod motion_tests {
    use super::*;
    const VP: [f64; 4] = [1000., 80., 1400., 600.];
    fn specs(groups: &[(usize, bool)]) -> Vec<GroupSpec> {
        groups
            .iter()
            .map(|&(c, e)| GroupSpec::still(c, e))
            .collect()
    }
    fn overlaps(a: [f64; 4], b: [f64; 4]) -> bool {
        a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
    }
    /// NOTIFICATION_ACCESS.md gate D1: at max scroll nothing sits under the
    /// clear button, also for lists that fit the viewport.
    #[test]
    fn max_scroll_clears_the_button_for_every_expansion() {
        for scale_vp in [1., 1.25, 1.5, 2.] {
            let vp = [VP[0], VP[1], VP[2], VP[1] + (VP[3] - VP[1]) / scale_vp];
            for mask in 0..8u8 {
                let groups: Vec<(usize, bool)> =
                    (0..3).map(|i| (2 + i, mask & (1 << i) != 0)).collect();
                let l = layout(vp, &specs(&groups));
                let clear = l.clear.unwrap();
                let max = l.max_scroll();
                for c in &l.cards {
                    let r = [c.rect[0], c.rect[1] - max, c.rect[2], c.rect[3] - max];
                    assert!(!overlaps(r, clear), "mask {mask} vp {vp:?}");
                }
            }
        }
        // A list that fits but reaches under the button can still scroll.
        let l = layout(VP, &specs(&[(7, true)]));
        assert!(l.content_bottom < VP[3] && l.content_bottom > l.clear.unwrap()[1]);
        assert!(l.max_scroll() > 0.);
        assert_eq!(layout(VP, &[]).max_scroll(), 0.);
    }
    /// Gate D2: delete buttons only in expanded cards, one per entry.
    #[test]
    fn delete_buttons_only_when_expanded_and_hit_exactly() {
        let l = layout(VP, &specs(&[(2, false), (3, true)]));
        assert!(l.cards[0].lines.iter().all(|x| x.delete.is_none()));
        let c = &l.cards[1];
        assert_eq!(c.lines.iter().filter(|x| x.delete.is_some()).count(), 3);
        for line in &c.lines {
            let d = line.delete.unwrap();
            assert!(
                d[0] >= c.rect[0] && d[2] <= c.rect[2] && d[1] >= c.rect[1] && d[3] <= c.rect[3]
            );
            assert!(d[0] >= line.title[2], "title is cut before the button");
            assert!(!overlaps(d, c.badge));
            let (x, y) = ((d[0] + d[2]) / 2., (d[1] + d[3]) / 2.);
            assert_eq!(l.hit(x, y, 0.), Some(ListHit::Delete(1, line.entry)));
        }
        let b = c.badge;
        assert_eq!(
            l.hit((b[0] + b[2]) / 2., (b[1] + b[3]) / 2., 0.),
            Some(ListHit::Badge(1))
        );
    }
    /// Gate D3: swipe then collapse; the rest ends where a layout without the
    /// entry puts it; the card's last entry takes the whole card.
    #[test]
    fn swipe_slides_fades_then_closes_the_gap() {
        let still = layout(VP, &specs(&[(3, true), (1, false)]));
        let gone = layout(VP, &specs(&[(2, true), (1, false)]));
        let mut last_below = f64::INFINITY;
        let mut last_slide = -1.;
        let mut t = 0.;
        while t <= LEAVE_SECONDS + 0.02 {
            let mut g = specs(&[(3, true), (1, false)]);
            g[0].leave[1] = Some(t);
            let l = layout(VP, &g);
            let line = &l.cards[0].lines[1];
            assert!(line.slide >= last_slide && line.slide <= VP[2] - VP[0] + 1e-9);
            last_slide = line.slide;
            let below = l.cards[0].lines[2].title[1];
            assert!(below <= last_below + 1e-9, "moves up monotonically");
            last_below = below;
            if t < SLIDE_SECONDS {
                assert_eq!(
                    below, still.cards[0].lines[2].title[1],
                    "no collapse while sliding"
                );
            }
            t += 0.01;
        }
        let mut g = specs(&[(3, true), (1, false)]);
        g[0].leave[1] = Some(LEAVE_SECONDS);
        let done = layout(VP, &g);
        assert_eq!(leave_phase(LEAVE_SECONDS), (1., 0., 0.));
        assert_eq!(leave_phase(0.), (0., 1., 1.));
        assert!((done.cards[0].lines[2].title[1] - gone.cards[0].lines[1].title[1]).abs() < 1e-9);
        assert!((done.cards[1].rect[1] - gone.cards[1].rect[1]).abs() < 1e-9);
        // Last entry of a card: the whole card slides, then collapses with its gap.
        let alone = layout(VP, &specs(&[(1, false)]));
        let mut g = specs(&[(1, true), (1, false)]);
        g[0].leave[0] = Some(0.1);
        let mid = layout(VP, &g);
        assert!(mid.cards[0].slide > 0. && mid.cards[0].alpha < 1.);
        assert_eq!(mid.cards[0].lines[0].slide, 0., "lines ride with the card");
        g[0].leave[0] = Some(LEAVE_SECONDS);
        let end = layout(VP, &g);
        assert!((end.cards[1].rect[1] - alone.cards[0].rect[1]).abs() < 1e-9);
        assert_eq!(end.hit(VP[0] + 5., end.cards[0].rect[1] + 1., 0.), None);
    }
    /// Gate D4: staggered gravity fall, newest first, everything out of view.
    #[test]
    fn fall_staggers_accelerates_and_leaves_the_viewport() {
        let l = layout(VP, &specs(&[(1, false); 9]));
        let mut previous = vec![(0., 1f32); 9];
        let mut t = 0.;
        while t <= FALL_SECONDS {
            for (i, c) in l.cards.iter().enumerate() {
                let (dy, alpha) = fall(i, c.rect[1], VP, t);
                assert!(dy >= previous[i].0 && alpha <= previous[i].1);
                if i > 0 {
                    assert!(dy <= fall(i - 1, c.rect[1], VP, t).0, "newest first");
                }
                previous[i] = (dy, alpha);
            }
            t += 0.01;
        }
        for (i, c) in l.cards.iter().enumerate() {
            let (dy, alpha) = fall(i, c.rect[1], VP, FALL_SECONDS);
            assert!(c.rect[1] + dy > VP[3], "card {i} out of view");
            assert_eq!(alpha, 0.);
        }
        // Stagger is capped: card 20 starts at 0.2 s like card 5.
        assert_eq!(fall(20, 100., VP, 0.3), fall(5, 100., VP, 0.3));
        // A card scrolled above the viewport still ends below it.
        assert!(-400. + fall(0, -400., VP, FALL_SECONDS).0 > VP[3]);
    }
}

#[cfg(test)]
mod fall_push_tests {
    use super::*;
    /// Extra check for the D6 review finding: mid-fall, no two cards overlap.
    #[test]
    fn falling_cards_never_overlap() {
        let vp = [1000., 80., 1400., 600.];
        let g: Vec<GroupSpec> = [(1, false), (2, false), (2, true), (1, false)]
            .iter()
            .map(|&(c, x)| GroupSpec::still(c, x))
            .collect();
        let l = layout(vp, &g);
        let mut t = 0.;
        let mut previous = vec![0.; l.cards.len()];
        while t <= FALL_SECONDS {
            let d = fall_drops(&l, 0., Some(t));
            for i in 0..l.cards.len() {
                assert!(d[i].0 >= previous[i] - 1e-9, "monotonic");
                previous[i] = d[i].0;
                if i > 0 {
                    assert!(
                        l.cards[i - 1].rect[3] + d[i - 1].0 <= l.cards[i].rect[1] + d[i].0 + 1e-9,
                        "t {t} card {i}"
                    );
                }
            }
            t += 0.005;
        }
        assert_eq!(fall_drops(&l, 0., None), vec![(0., 1.); 4]);
    }
}
