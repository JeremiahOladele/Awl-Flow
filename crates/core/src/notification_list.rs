//! Notification list layout for the drawer's Notifications tab
//! (NOTIFICATION_ACCESS.md checkpoint 2). Pure geometry in DIP, scroll 0;
//! the same layout drives hit-testing and drawing.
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

#[derive(Clone, Debug, PartialEq)]
pub struct CardLayout {
    pub rect: [f64; 4],
    pub icon: [f64; 4],
    pub name: [f64; 4],
    pub time: [f64; 4],
    pub badge: [f64; 4],
    /// One per shown entry: the title line, and (expanded only) the body block.
    pub lines: Vec<([f64; 4], Option<[f64; 4]>)>,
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
    Clear,
}
/// `groups` gives each card's entry count and whether it is expanded.
pub fn layout(viewport: [f64; 4], groups: &[(usize, bool)]) -> ListLayout {
    let [l, t, r, _] = viewport;
    let header = [l, t, r, t + HEADER_H];
    let mut y = header[3] + 4.;
    let mut cards = Vec::with_capacity(groups.len());
    for &(count, expanded) in groups {
        let shown = if expanded {
            count
        } else {
            count.min(COLLAPSED_LINES)
        };
        let text_left = l + CARD_PAD + ICON + 8.;
        let mut ly = y + TOP_ROW;
        let mut lines = Vec::with_capacity(shown);
        for _ in 0..shown {
            let title = [text_left, ly, r - CARD_PAD, ly + LINE_H];
            ly += LINE_H;
            let body = expanded.then(|| {
                let b = [text_left, ly, r - CARD_PAD, ly + 2. * BODY_LINE_H];
                ly += 2. * BODY_LINE_H + 4.;
                b
            });
            lines.push((title, body));
        }
        let bottom = (ly + CARD_PAD).max(y + CARD_PAD + ICON + CARD_PAD);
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
        });
        y = bottom + CARD_GAP;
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
    /// Overflow plus room for the floating clear button, so the last card
    /// can scroll clear of it.
    pub fn max_scroll(&self) -> f64 {
        if self.content_bottom <= self.viewport[3] {
            return 0.;
        }
        (self.content_bottom + 2. * CLEAR_INSET + CLEAR - self.viewport[3]).max(0.)
    }
    pub fn clamp_scroll(&self, scroll: f64) -> f64 {
        scroll.clamp(0., self.max_scroll())
    }
    /// `x`, `y` in DIP; the list (not the clear button) moves with `scroll`.
    pub fn hit(&self, x: f64, y: f64, scroll: f64) -> Option<ListHit> {
        let inside = |r: [f64; 4], y: f64| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
        if self.clear.is_some_and(|c| inside(c, y)) {
            return Some(ListHit::Clear);
        }
        if !inside(self.viewport, y) {
            return None;
        }
        self.cards
            .iter()
            .position(|c| inside(c.badge, y + scroll))
            .map(ListHit::Badge)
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
    pub title: String,
    pub body: String,
}
/// Build the drawing data. `logo` looks up an app's logo pixels.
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
    let cards = layout
        .cards
        .iter()
        .zip(groups)
        .enumerate()
        .map(|(i, (c, g))| CardView {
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
                .zip(&g.entries)
                .map(|((title, body), e)| LineView {
                    title_rect: px(*title, scroll),
                    body_rect: body.map(|b| px(b, scroll)),
                    title: e.title.clone(),
                    body: e.body.clone(),
                })
                .collect(),
        })
        .collect();
    ListView {
        clip: px(layout.viewport, 0.),
        header: px(layout.header, scroll),
        header_text: header_text(total),
        cards,
        clear: layout.clear.map(|c| px(c, 0.)),
        clear_hover: hover == Some(ListHit::Clear),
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
        let l = layout(viewport, &groups);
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
            for (title, body) in &c.lines {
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
        let l = layout(viewport, &[(1, false), (2, true)]);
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
