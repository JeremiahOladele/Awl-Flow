//! Wallpaper picker carousel inside the widened app-search section
//! (WALLPAPER_PICKER.md). Pixel coordinates, like `app_search::View`.
use crate::ui_motion::Ease;

pub const CARD_W: f32 = 224.;
pub const CARD_H: f32 = 126.;
pub const PITCH: f32 = 268.;
/// The middle card is this much bigger (fraction of its size).
pub const GROW: f32 = 0.3;
/// The middle card is pushed up by this many DIP.
pub const LIFT: f32 = 26.;
pub const DRAG_SLOP: f32 = 6.;
/// DIP kept free under the cards: the middle card's name, its monitor label
/// and the search field (AWL_133.md; was 76 with the hint line).
pub const BOTTOM: f32 = 116.;
/// DIP kept free in the panel: top pad plus `BOTTOM`.
pub const RESERVED: f32 = TOP_PAD + BOTTOM;
/// Longest name filter, in characters (AWL_133.md).
pub const FILTER_LIMIT: usize = 64;
/// The section's drawn top edge sits below its rectangle (border blend), so
/// the lifted middle card keeps this much room at the top.
pub const TOP_PAD: f32 = 30.;
/// Uniform card scale (at most 1) so the lifted middle card, its title and
/// the hint fit the panel height.
pub fn fit(panel: [f32; 4], scale: f32) -> f32 {
    let h = (panel[3] - panel[1]) / scale;
    ((h - RESERVED) / (CARD_H * (1. + GROW) + LIFT)).clamp(0.3, 1.)
}
pub const SETTLE_SECONDS: f64 = 0.22;
pub const LINK_LIMIT: usize = 512;
/// Thumbnail size (16:9), decoded cover-cropped.
pub const THUMB_W: u32 = 320;
pub const THUMB_H: u32 = 180;
/// Longest custom wallpaper name, in characters.
pub const NAME_LIMIT: usize = 80;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    pub index: usize,
    pub rect: [f32; 4],
    /// 1 at the middle, falling to 0 one card away.
    pub emphasis: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activate {
    Add,
    /// Apply wallpaper entry `n` (an index into the library, not a card).
    Apply(usize),
    /// Remove wallpaper entry `n` from the list (WALLPAPER_DELETE.md).
    Delete(usize),
    /// Edit the name of wallpaper entry `n`.
    Rename(usize),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddTarget {
    ChooseFile,
    Link,
    AddLink,
    Close,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AddLayout {
    pub sheet: [f32; 4],
    pub title: [f32; 4],
    pub choose_file: [f32; 4],
    pub link: [f32; 4],
    pub add_link: [f32; 4],
    pub close: [f32; 4],
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddSheet {
    pub link: String,
    pub error: Option<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct AddView {
    pub layout: AddLayout,
    pub link: String,
    pub error: Option<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PickerView {
    /// Painted back to front: the middle card last.
    pub cards: Vec<Card>,
    /// Index of the "+" card (always the last).
    pub plus: usize,
    /// A second "+" card sits first (the row is wider than the panel).
    pub leading: bool,
    pub selected: usize,
    pub adding: Option<AddView>,
    /// The middle card's name while it is being edited.
    pub renaming: Option<String>,
    /// The final panel the cards are laid out in (pixels).
    pub panel: [f32; 4],
    /// Library entries shown as cards, in order (AWL_133.md name filter).
    pub shown: Vec<usize>,
    /// The name filter typed after `>wallpaper`.
    pub filter: String,
    /// AWL_148: the caret and selection of the field being typed in (the
    /// name, the link, or the filter; the app fills it).
    pub mark: Option<crate::text_edit::Mark>,
    /// The library entry applied on this monitor, if any.
    pub applied: Option<usize>,
    /// This monitor's name ("Main", "Display 2"), shown under the applied card.
    pub monitor: String,
    /// The search field along the bottom and its clear button (pixels).
    pub field: [f32; 4],
    pub clear: [f32; 4],
}

impl PickerView {
    /// The library entry shown by card `index`, or None for a "+" card.
    pub fn entry(&self, index: usize) -> Option<usize> {
        entry(index, self.plus + 1, self.leading).and_then(|slot| self.shown.get(slot).copied())
    }
}
/// Library entries whose shown name matches `filter`: case-insensitive,
/// every whitespace-separated term must occur. Empty filter: all, in order.
pub fn matches(titles: &[String], filter: &str) -> Vec<usize> {
    let terms: Vec<String> = filter.split_whitespace().map(str::to_lowercase).collect();
    titles
        .iter()
        .enumerate()
        .filter(|(_, t)| {
            let lower = t.to_lowercase();
            terms.iter().all(|q| lower.contains(q.as_str()))
        })
        .map(|(i, _)| i)
        .collect()
}
/// "Main" for the primary monitor, else "Display N" (N = index + 1).
pub fn monitor_label(index: usize, primary: bool) -> String {
    if primary {
        "Main".into()
    } else {
        format!("Display {}", index + 1)
    }
}
/// The search field along the bottom of the picker panel (pixels).
pub fn field_rect(panel: [f32; 4], scale: f32) -> [f32; 4] {
    let s = scale;
    let width = (panel[2] - panel[0] - 28. * s).min(720. * s).max(80. * s);
    let l = (panel[0] + panel[2] - width) / 2.;
    [l, panel[3] - 56. * s, l + width, panel[3] - 14. * s]
}
/// The clear (X) button at the right end of the field.
pub fn clear_rect(field: [f32; 4], scale: f32) -> [f32; 4] {
    let y = (field[1] + field[3]) / 2.;
    [
        field[2] - 40. * scale,
        y - 18. * scale,
        field[2] - 4. * scale,
        y + 18. * scale,
    ]
}
/// The monitor label line under the middle card's name.
pub fn monitor_rect(card: [f32; 4], scale: f32) -> [f32; 4] {
    let t = title_rect(card, scale);
    [t[0], t[3], t[2], t[3] + 18. * scale]
}

fn entry(index: usize, count: usize, leading: bool) -> Option<usize> {
    if index + 1 >= count || (leading && index == 0) {
        None
    } else {
        Some(index - leading as usize)
    }
}
/// The middle card's name line, under the card (click it to rename).
pub fn title_rect(card: [f32; 4], scale: f32) -> [f32; 4] {
    [
        card[0] - 60. * scale,
        card[3] + 8. * scale,
        card[2] + 60. * scale,
        card[3] + 30. * scale,
    ]
}
/// Whether the row of `entries` wallpapers plus one "+" card is wider than
/// `panel`, so a second "+" card goes first.
pub fn needs_both(entries: usize, panel: [f32; 4], scale: f32) -> bool {
    (entries + 1) as f32 * PITCH * scale * fit(panel, scale) > panel[2] - panel[0]
}

fn contains(r: [f32; 4], x: f32, y: f32) -> bool {
    x >= r[0] && x < r[2] && y >= r[1] && y < r[3]
}

struct Drag {
    x: f32,
    from: f32,
    moved: bool,
}

pub struct Picker {
    pub selected: usize,
    position: Ease,
    drag: Option<Drag>,
    wheel_remainder: i32,
    pitch_fit: f32,
    pub adding: Option<AddSheet>,
    /// A "+" card also sits first; card indices are shifted by one.
    leading: bool,
    /// Name being edited for the selected wallpaper.
    pub renaming: Option<String>,
    /// Name filter (AWL_133.md); empty shows every wallpaper.
    pub filter: String,
}
impl Default for Picker {
    fn default() -> Self {
        Self {
            selected: 0,
            position: Ease::new(0., SETTLE_SECONDS),
            drag: None,
            wheel_remainder: 0,
            pitch_fit: 1.,
            adding: None,
            leading: false,
            renaming: None,
            filter: String::new(),
        }
    }
}
impl Picker {
    pub fn position(&self) -> f32 {
        self.position.value
    }
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    pub fn active(&self) -> bool {
        self.position.active()
    }
    /// Select card `index` of `count` (clamped); the row eases to it.
    pub fn select(&mut self, index: usize, count: usize) {
        self.selected = index.min(count.saturating_sub(1));
        self.position.target(self.selected as f32);
    }
    /// Jump straight to a card, without easing.
    pub fn snap(&mut self, index: usize, count: usize) {
        self.selected = index.min(count.saturating_sub(1));
        self.position = Ease::new(self.selected as f32, SETTLE_SECONDS);
    }
    pub fn leading(&self) -> bool {
        self.leading
    }
    /// The library entry for card `index` of `count`, None for a "+" card.
    pub fn entry(&self, index: usize, count: usize) -> Option<usize> {
        entry(index, count, self.leading)
    }
    /// The card that shows library entry `entry`.
    pub fn card(&self, entry: usize) -> usize {
        entry + self.leading as usize
    }
    /// Entry `entry` was removed; `remaining` entries are left. Select the
    /// wallpaper that was on its right, else the one on its left, else the
    /// "+" card (WALLPAPER_DELETE.md).
    pub fn removed(&mut self, entry: usize, remaining: usize) {
        let cards = remaining + 1 + self.leading as usize;
        let card = if remaining == 0 {
            self.leading as usize
        } else {
            self.card(entry.min(remaining - 1))
        };
        self.select(card, cards);
    }
    /// Add or remove the leading "+" card. The selection and the row shift
    /// with it, so the same wallpaper stays in the middle.
    pub fn set_leading(&mut self, on: bool) {
        if on == self.leading {
            return;
        }
        self.leading = on;
        let shift = |v: f32| if on { v + 1. } else { (v - 1.).max(0.) };
        let active = self.position.active();
        let value = shift(self.position.value);
        self.selected = if on {
            self.selected + 1
        } else {
            self.selected.saturating_sub(1)
        };
        self.position = Ease::new(value, SETTLE_SECONDS);
        if active || value != self.selected as f32 {
            self.position.target(self.selected as f32);
        }
        if let Some(drag) = &mut self.drag {
            drag.from = shift(drag.from);
        }
    }
    pub fn activate(&self, count: usize) -> Activate {
        match self.entry(self.selected, count) {
            Some(entry) => Activate::Apply(entry),
            None => Activate::Add,
        }
    }
    /// The wallpaper the row has come to rest on: not dragging, not easing,
    /// and the middle card is a wallpaper (not a "+").
    pub fn settled(&self, count: usize) -> Option<usize> {
        (self.drag.is_none()
            && !self.position.active()
            && self.position.value == self.selected as f32)
            .then(|| self.entry(self.selected, count))
            .flatten()
    }
    pub fn advance(&mut self, dt: f64) -> bool {
        if self.drag.is_some() {
            return false;
        }
        self.position.advance(dt)
    }
    /// Left/right arrows move by one; Enter activates the middle card.
    pub fn key(&mut self, vk: u16, count: usize) -> Option<Activate> {
        match vk {
            0x25 => self.select(self.selected.saturating_sub(1), count),
            0x27 => self.select(self.selected + 1, count),
            0x24 => self.select(0, count),
            0x23 => self.select(count, count),
            0x0d => return Some(self.activate(count)),
            0x71 => return self.entry(self.selected, count).map(Activate::Rename),
            0x2e => return self.entry(self.selected, count).map(Activate::Delete),
            _ => {}
        }
        None
    }
    /// One card per wheel notch; down/away moves right.
    pub fn wheel(&mut self, delta: i16, count: usize) {
        self.wheel_remainder += delta as i32;
        let steps = self.wheel_remainder / 120;
        self.wheel_remainder %= 120;
        if steps != 0 {
            let next = (self.selected as i64 - steps as i64).clamp(0, count as i64 - 1);
            self.select(next as usize, count);
        }
    }
    /// Remember the layout factor so a drag follows the visible card pitch.
    pub fn set_fit(&mut self, fit: f32) {
        self.pitch_fit = fit;
    }
    pub fn press(&mut self, x: f32) {
        self.drag = Some(Drag {
            x,
            from: self.position.value,
            moved: false,
        });
    }
    pub fn drag_to(&mut self, x: f32, count: usize, scale: f32) {
        let Some(drag) = &mut self.drag else {
            return;
        };
        let dx = x - drag.x;
        if dx.abs() > DRAG_SLOP * scale {
            drag.moved = true;
        }
        if drag.moved {
            let value = (drag.from - dx / (PITCH * scale * self.pitch_fit))
                .clamp(0., count.max(1) as f32 - 1.);
            self.position = Ease::new(value, SETTLE_SECONDS);
        }
    }
    pub fn cancel(&mut self, count: usize) {
        if self.drag.take().is_some() {
            self.select(self.selected, count);
        }
    }
    /// End a press. A drag snaps to the nearest card. A click on a side
    /// card selects it; on the middle card it activates.
    pub fn release(
        &mut self,
        x: f32,
        y: f32,
        panel: [f32; 4],
        count: usize,
        scale: f32,
    ) -> Option<Activate> {
        let drag = self.drag.take()?;
        if drag.moved {
            let nearest = self.position.value.round().max(0.) as usize;
            self.select(nearest, count);
            return None;
        }
        let cards = self.cards(panel, count, scale);
        if let Some(mid) = cards
            .last()
            .filter(|c| c.index == self.selected && c.emphasis > 0.5)
            && contains(title_rect(mid.rect, scale), x, y)
            && let Some(entry) = self.entry(self.selected, count)
        {
            return Some(Activate::Rename(entry));
        }
        let hit = cards.into_iter().rev().find(|c| contains(c.rect, x, y))?;
        if hit.index == self.selected {
            Some(self.activate(count))
        } else {
            self.select(hit.index, count);
            None
        }
    }
    /// Cards that touch the panel, back to front (middle card last).
    pub fn cards(&self, panel: [f32; 4], count: usize, scale: f32) -> Vec<Card> {
        let k = fit(panel, scale);
        let s = scale * k;
        let cx = (panel[0] + panel[2]) / 2.;
        // Centre the row in the area above the title and hint lines.
        let middle = (panel[1] + TOP_PAD * scale + panel[3] - BOTTOM * scale) / 2.;
        let cy = middle + LIFT * s / 2.;
        let position = self.position.value;
        let mut cards: Vec<Card> = (0..count)
            .filter_map(|index| {
                let offset = index as f32 - position;
                let emphasis = (1. - offset.abs()).max(0.);
                let grow = 1. + GROW * emphasis;
                let (w, h) = (CARD_W * grow * s, CARD_H * grow * s);
                let x = cx + offset * PITCH * s;
                let y = cy - LIFT * emphasis * s;
                let rect = [x - w / 2., y - h / 2., x + w / 2., y + h / 2.];
                (rect[2] > panel[0] && rect[0] < panel[2]).then_some(Card {
                    index,
                    rect,
                    emphasis,
                })
            })
            .collect();
        cards.sort_by(|a, b| a.emphasis.total_cmp(&b.emphasis));
        cards
    }
    pub fn view(&self, panel: [f32; 4], count: usize, scale: f32) -> PickerView {
        let shown: Vec<usize> = (0..count.saturating_sub(1 + self.leading as usize)).collect();
        self.view_filtered(panel, &shown, None, "", scale)
    }
    /// The view with only `shown` library entries as cards (AWL_133.md).
    pub fn view_filtered(
        &self,
        panel: [f32; 4],
        shown: &[usize],
        applied: Option<usize>,
        monitor: &str,
        scale: f32,
    ) -> PickerView {
        let count = shown.len() + 1 + self.leading as usize;
        let field = field_rect(panel, scale);
        PickerView {
            shown: shown.to_vec(),
            filter: self.filter.clone(),
            mark: None,
            applied,
            monitor: monitor.to_owned(),
            field,
            clear: clear_rect(field, scale),
            cards: self.cards(panel, count, scale),
            plus: count.saturating_sub(1),
            leading: self.leading,
            renaming: self.renaming.clone(),
            selected: self.selected,
            panel,
            adding: self.adding.as_ref().map(|a| AddView {
                layout: add_layout(panel, scale),
                link: a.link.clone(),
                error: a.error.clone(),
            }),
        }
    }
}

/// Height of the add sheet in DIP: a title row, then a file button and a
/// link field side by side, so it fits the one-third panel.
pub const ADD_H: f32 = 136.;
/// The add sheet, centred in the visible part of the panel.
pub fn add_layout(panel: [f32; 4], scale: f32) -> AddLayout {
    let s = scale;
    let width = (panel[2] - panel[0] - 48. * s).min(760. * s).max(120. * s);
    let height = ADD_H * s;
    let l = (panel[0] + panel[2] - width) / 2.;
    let t = (panel[1] + TOP_PAD * s + panel[3] - 6. * s - height) / 2.;
    let r = l + width;
    let pad = 20. * s;
    let mid = (l + r) / 2.;
    AddLayout {
        sheet: [l, t, r, t + height],
        title: [l + pad, t + 12. * s, r - 52. * s, t + 40. * s],
        close: [r - 44. * s, t + 10. * s, r - 12. * s, t + 42. * s],
        choose_file: [l + pad, t + 70. * s, mid - 10. * s, t + 106. * s],
        link: [mid + 10. * s, t + 70. * s, r - pad - 84. * s, t + 106. * s],
        add_link: [r - pad - 76. * s, t + 70. * s, r - pad, t + 106. * s],
    }
}
pub fn add_hit(layout: &AddLayout, x: f32, y: f32) -> Option<AddTarget> {
    [
        (layout.close, AddTarget::Close),
        (layout.choose_file, AddTarget::ChooseFile),
        (layout.add_link, AddTarget::AddLink),
        (layout.link, AddTarget::Link),
    ]
    .into_iter()
    .find(|(r, _)| contains(*r, x, y))
    .map(|(_, t)| t)
}

fn digits(s: &str) -> Option<u64> {
    (!s.is_empty() && s.len() <= 20 && s.bytes().all(|b| b.is_ascii_digit()))
        .then(|| s.parse().ok())
        .flatten()
        .filter(|v| *v > 0)
}
/// A Workshop item id from a bare id, a steamcommunity.com file-details URL
/// or a `steam://url/CommunityFilePage/<id>` link.
pub fn parse_workshop(text: &str) -> Option<u64> {
    let text = text.trim();
    if text.len() > LINK_LIMIT {
        return None;
    }
    if let Some(id) = digits(text) {
        return Some(id);
    }
    let lower = text.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("steam://url/communityfilepage/") {
        return digits(rest.trim_end_matches('/'));
    }
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .unwrap_or(&lower);
    let (host, path) = rest.split_once('/')?;
    if host != "steamcommunity.com" && host != "www.steamcommunity.com" {
        return None;
    }
    let (page, query) = path.split_once('?')?;
    if !matches!(
        page.trim_end_matches('/'),
        "sharedfiles/filedetails" | "workshop/filedetails"
    ) {
        return None;
    }
    query
        .split(['&', '#'])
        .find_map(|pair| pair.strip_prefix("id="))
        .and_then(digits)
}

#[cfg(test)]
mod tests {
    use super::*;
    const SCALES: [f32; 4] = [1., 1.25, 1.5, 2.];
    fn panel(scale: f32) -> [f32; 4] {
        [0., 160. * scale, 1920. * scale, 600. * scale]
    }
    fn middle(p: &Picker, panel: [f32; 4], count: usize, s: f32) -> Card {
        *p.cards(panel, count, s).last().unwrap()
    }
    #[test]
    fn empty_library_is_one_centred_plus_card() {
        for s in SCALES {
            let p = Picker::default();
            let cards = p.cards(panel(s), 1, s);
            assert_eq!(cards.len(), 1);
            let c = cards[0];
            assert_eq!(c.emphasis, 1.);
            assert!(((c.rect[0] + c.rect[2]) / 2. - 960. * s).abs() < 1e-3);
            assert!((c.rect[2] - c.rect[0] - CARD_W * (1. + GROW) * s).abs() < 1e-3);
            assert_eq!(p.activate(1), Activate::Add);
            let mut p = p;
            let (x, y) = ((c.rect[0] + c.rect[2]) / 2., (c.rect[1] + c.rect[3]) / 2.);
            p.press(x);
            assert_eq!(p.release(x, y, panel(s), 1, s), Some(Activate::Add));
            assert_eq!(p.key(0x0d, 1), Some(Activate::Add));
        }
    }
    /// WALLPAPER_DELETE.md gate W2.
    #[test]
    fn delete_key_reports_the_entry_and_selection_goes_right_then_left_then_plus() {
        for leading in [false, true] {
            let mut p = Picker::default();
            p.set_leading(leading);
            let l = leading as usize;
            let cards = |n: usize| n + 1 + l;
            // Middle of four: the right neighbour takes its place.
            p.snap(l + 1, cards(4));
            assert_eq!(p.key(0x2e, cards(4)), Some(Activate::Delete(1)));
            p.removed(1, 3);
            assert_eq!(p.selected, l + 1);
            assert_eq!(p.entry(p.selected, cards(3)), Some(1));
            // The last one: the left neighbour.
            p.snap(l + 2, cards(3));
            assert_eq!(p.key(0x2e, cards(3)), Some(Activate::Delete(2)));
            p.removed(2, 2);
            assert_eq!(p.entry(p.selected, cards(2)), Some(1));
            // The first one: the right neighbour (now entry 0).
            p.snap(l, cards(2));
            p.removed(0, 1);
            assert_eq!(p.entry(p.selected, cards(1)), Some(0));
            // The only one: the "+" card, which ignores Delete.
            p.removed(0, 0);
            assert_eq!(p.entry(p.selected, cards(0)), None);
            assert_eq!(p.key(0x2e, cards(0)), None);
            if leading {
                p.snap(0, cards(3));
                assert_eq!(p.key(0x2e, cards(3)), None, "leading +");
            }
        }
    }
    #[test]
    fn middle_card_is_centred_biggest_highest_and_neighbours_symmetric() {
        for s in SCALES {
            let mut p = Picker::default();
            p.snap(3, 8);
            let cards = p.cards(panel(s), 8, s);
            let mid = *cards.last().unwrap();
            assert_eq!(mid.index, 3);
            assert!(((mid.rect[0] + mid.rect[2]) / 2. - 960. * s).abs() < 1e-3);
            for c in &cards[..cards.len() - 1] {
                assert!(c.rect[2] - c.rect[0] < mid.rect[2] - mid.rect[0]);
                assert!(c.rect[1] > mid.rect[1], "middle card is pushed up");
                assert!(
                    c.rect[2] <= mid.rect[0] || c.rect[0] >= mid.rect[2],
                    "no overlap"
                );
            }
            let find = |i: usize| *cards.iter().find(|c| c.index == i).unwrap();
            let (a, b) = (find(2), find(4));
            assert!((960. * s - a.rect[2] - (b.rect[0] - 960. * s)).abs() < 1e-2);
            assert_eq!(a.rect[1], b.rect[1]);
            assert_eq!(a.rect[2] - a.rect[0], b.rect[2] - b.rect[0]);
        }
    }
    #[test]
    fn easing_grows_cards_continuously() {
        let s = 1.;
        let mut p = Picker::default();
        p.snap(0, 5);
        p.select(1, 5);
        let mut last = p.cards(panel(s), 5, s);
        let mut steps = 0;
        while p.advance(1. / 60.) {
            let now = p.cards(panel(s), 5, s);
            for c in &now {
                if let Some(o) = last.iter().find(|o| o.index == c.index) {
                    assert!((c.emphasis - o.emphasis).abs() < 0.25, "no jumps");
                }
            }
            last = now;
            steps += 1;
        }
        assert!(steps > 3);
        assert_eq!(middle(&p, panel(s), 5, s).index, 1);
        assert_eq!(middle(&p, panel(s), 5, s).emphasis, 1.);
    }
    #[test]
    fn keys_and_wheel_step_and_clamp() {
        let mut p = Picker::default();
        p.key(0x25, 4);
        assert_eq!(p.selected, 0);
        for _ in 0..6 {
            p.key(0x27, 4);
        }
        assert_eq!(p.selected, 3);
        assert_eq!(p.key(0x0d, 4), Some(Activate::Add));
        p.key(0x25, 4);
        assert_eq!(p.key(0x0d, 4), Some(Activate::Apply(2)));
        p.wheel(-120, 4);
        assert_eq!(p.selected, 3);
        p.wheel(60, 4);
        assert_eq!(p.selected, 3);
        p.wheel(60, 4);
        assert_eq!(p.selected, 2);
        p.wheel(i16::MAX, 4);
        assert_eq!(p.selected, 0);
        p.key(0x23, 4);
        assert_eq!(p.selected, 3);
        p.key(0x24, 4);
        assert_eq!(p.selected, 0);
    }
    #[test]
    fn drag_follows_pointer_and_snaps_click_selects_then_activates() {
        for s in SCALES {
            let pn = panel(s);
            let mut p = Picker::default();
            p.snap(2, 6);
            p.press(500. * s);
            let mut prev = p.position();
            for step in 1..=20 {
                p.drag_to(500. * s - step as f32 * 20. * s, 6, s);
                assert!(p.position() >= prev, "drag left moves the row right");
                prev = p.position();
            }
            assert!(p.dragging() && !p.advance(1.));
            assert!((p.position() - (2. + 400. / PITCH)).abs() < 1e-3);
            assert_eq!(p.release(0., 0., pn, 6, s), None);
            assert_eq!(p.selected, 3);
            while p.advance(1. / 60.) {}
            assert_eq!(p.position(), 3.);
            // Click on a side card selects it; a click on the middle activates.
            let side = *p.cards(pn, 6, s).iter().find(|c| c.index == 4).unwrap();
            let (x, y) = (
                (side.rect[0] + side.rect[2]) / 2.,
                (side.rect[1] + side.rect[3]) / 2.,
            );
            p.press(x);
            p.drag_to(x + 2. * s, 6, s);
            assert_eq!(p.release(x, y, pn, 6, s), None);
            assert_eq!(p.selected, 4);
            while p.advance(1. / 60.) {}
            let mid = middle(&p, pn, 6, s);
            let (x, y) = (
                (mid.rect[0] + mid.rect[2]) / 2.,
                (mid.rect[1] + mid.rect[3]) / 2.,
            );
            p.press(x);
            assert_eq!(p.release(x, y, pn, 6, s), Some(Activate::Apply(4)));
            // Dragging past either end clamps.
            p.press(0.);
            p.drag_to(-100000., 6, s);
            assert_eq!(p.position(), 5.);
            p.release(0., 0., pn, 6, s);
            assert_eq!(p.selected, 5);
            assert_eq!(p.activate(6), Activate::Add);
        }
    }
    #[test]
    fn cards_fit_the_one_third_panel_at_every_height() {
        use crate::app_search::{PICKER_MIN, picker_height, picker_panel};
        for h in [720., 1080.] {
            assert_eq!(picker_height(1920., h), h / 3.);
        }
        // Frozen gate said h/3 at 2160 too, but its own cap (the search
        // maximum, 440) and the field's 512 DIP depth limit forbid 720.
        // Reported to the owner in WALLPAPER_PICKER.md; this checks the cap.
        assert_eq!(
            picker_height(1920., 2160.),
            crate::app_search::dimensions(1920., 2160.)[1]
        );
        for h in [300., 480.] {
            assert_eq!(picker_height(1920., h), PICKER_MIN);
        }
        for h in [300., 480., 600., 720., 900., 1080., 1440., 2160.] {
            assert!(picker_height(1920., h) <= crate::app_search::dimensions(1920., h)[1]);
            for s in SCALES {
                let pn = picker_panel(1920., h, s, 1.);
                let mut p = Picker::default();
                p.snap(2, 5);
                let cards = p.cards(pn, 5, s);
                let mid = cards.last().unwrap();
                assert!(mid.rect[1] >= pn[1] + 26. * s, "lifted card inside {h} {s}");
                let add = add_layout(pn, s);
                assert!(
                    add.sheet[1] >= pn[1] + 26. * s && add.sheet[3] <= pn[3],
                    "sheet {h} {s}"
                );
                assert!(
                    mid.rect[3] + 30. * s <= pn[3] - 34. * s,
                    "title above hint {h} {s}"
                );
                assert!(
                    cards
                        .iter()
                        .all(|c| c.rect[3] <= mid.rect[3] + 1e-3 + LIFT * s)
                );
                assert!(fit(pn, s) <= 1.);
            }
        }
        assert_eq!(fit([0., 0., 800., 440.], 1.), 1.);
    }
    /// AWL_133.md gate S2.
    #[test]
    fn s2_filter_matches_and_maps_cards_to_entries() {
        let titles: Vec<String> = ["Beach", "waveA", "WaveB", "forest wave"]
            .iter()
            .map(|t| t.to_string())
            .collect();
        assert_eq!(matches(&titles, ""), vec![0, 1, 2, 3]);
        assert_eq!(matches(&titles, "  "), vec![0, 1, 2, 3]);
        assert_eq!(matches(&titles, "WAVE"), vec![1, 2, 3]);
        assert_eq!(matches(&titles, "wave b"), vec![2]);
        assert_eq!(matches(&titles, "forest WAVE"), vec![3]);
        assert!(matches(&titles, "zzz").is_empty());
        for leading in [false, true] {
            let mut p = Picker::default();
            p.set_leading(leading);
            let l = leading as usize;
            let shown = matches(&titles, "wave");
            let v = p.view_filtered(panel(1.), &shown, Some(2), "Main", 1.);
            assert_eq!(v.plus + 1, shown.len() + 1 + l, "matches + 1 (+ leading)");
            assert_eq!(v.entry(l), Some(1));
            assert_eq!(v.entry(l + 1), Some(2));
            assert_eq!(v.entry(l + 2), Some(3));
            assert_eq!(v.entry(l + 3), None);
            if leading {
                assert_eq!(v.entry(0), None);
            }
            assert_eq!((v.applied, v.monitor.as_str()), (Some(2), "Main"));
            // The unfiltered view is unchanged.
            let all = p.view(panel(1.), 5 + l, 1.);
            assert_eq!(all.entry(l + 3), Some(3));
        }
        assert_eq!(monitor_label(0, true), "Main");
        assert_eq!(monitor_label(1, false), "Display 2");
    }
    /// AWL_133.md gate S4.
    #[test]
    fn s4_field_and_clear_sit_inside_under_the_monitor_label() {
        use crate::app_search::picker_panel;
        for h in [300., 480., 600., 720., 900., 1080., 1440., 2160.] {
            for w in [640., 1280., 1920., 3840.] {
                for s in SCALES {
                    let pn = picker_panel(w, h, s, 1.);
                    let mut p = Picker::default();
                    p.snap(2, 5);
                    let v = p.view_filtered(pn, &[0, 1, 2, 3], Some(2), "Main", s);
                    let inside = |r: [f32; 4]| {
                        r[0] >= pn[0] && r[2] <= pn[2] && r[1] >= pn[1] && r[3] <= pn[3]
                    };
                    assert!(inside(v.field) && inside(v.clear), "{w}x{h} {s}");
                    assert!(v.clear[0] > v.field[0] + 34. * s && v.clear[2] <= v.field[2]);
                    let mid = v.cards.last().unwrap();
                    let label = monitor_rect(mid.rect, s);
                    assert!(
                        label[3] <= v.field[1] + 1e-3,
                        "label above field {w}x{h} {s}"
                    );
                }
            }
        }
    }
    #[test]
    fn add_sheet_targets_fit_inside_the_sheet() {
        for s in SCALES {
            for pn in [panel(s), [0., 60. * s, 640. * s, 300. * s]] {
                let l = add_layout(pn, s);
                for (r, t) in [
                    (l.choose_file, AddTarget::ChooseFile),
                    (l.link, AddTarget::Link),
                    (l.add_link, AddTarget::AddLink),
                    (l.close, AddTarget::Close),
                ] {
                    assert!(r[0] >= l.sheet[0] && r[2] <= l.sheet[2]);
                    assert!(r[1] >= l.sheet[1] && r[3] <= l.sheet[3]);
                    assert_eq!(add_hit(&l, (r[0] + r[2]) / 2., (r[1] + r[3]) / 2.), Some(t));
                }
                assert!(l.sheet[0] >= pn[0] && l.sheet[2] <= pn[2]);
                assert_eq!(add_hit(&l, l.sheet[0] - 1., l.sheet[1] - 1.), None);
            }
        }
    }
    #[test]
    fn both_side_add_appears_when_the_row_is_wider_than_the_panel() {
        for s in SCALES {
            let pn = panel(s);
            assert!(!needs_both(0, pn, s));
            assert!(!needs_both(3, pn, s));
            assert!(needs_both(40, pn, s));
            let k = fit(pn, s);
            let fits = ((pn[2] - pn[0]) / (PITCH * s * k)) as usize;
            assert!(!needs_both(fits - 1, pn, s) && needs_both(fits, pn, s));
            // 6 wallpapers, both "+" cards: [+, 0..6, +].
            let mut p = Picker::default();
            p.snap(2, 7);
            p.set_leading(true);
            let count = 8;
            assert!(p.leading());
            assert_eq!(p.selected, 3, "same wallpaper stays selected");
            assert_eq!(p.position(), 3.);
            assert!(!p.active());
            assert_eq!(p.entry(0, count), None);
            assert_eq!(p.entry(7, count), None);
            for e in 0..6 {
                assert_eq!(p.entry(p.card(e), count), Some(e));
            }
            assert_eq!(p.activate(count), Activate::Apply(2));
            p.key(0x24, count);
            assert_eq!(p.activate(count), Activate::Add);
            p.key(0x23, count);
            assert_eq!(p.activate(count), Activate::Add);
            let v = p.view(pn, count, s);
            assert!(v.leading && v.entry(0).is_none() && v.entry(7).is_none());
            assert_eq!(v.entry(1), Some(0));
            // Off again: the selection shifts back.
            p.snap(4, count);
            p.set_leading(false);
            assert_eq!(p.selected, 3);
            assert_eq!(p.activate(7), Activate::Apply(3));
            // Mid-ease toggling keeps easing onto the same wallpaper.
            p.select(1, 7);
            p.advance(0.05);
            p.set_leading(true);
            assert!(p.active());
            while p.advance(1. / 60.) {}
            assert_eq!(p.settled(8), Some(1));
        }
    }
    #[test]
    fn settled_reports_only_where_the_row_comes_to_rest() {
        let s = 1.;
        let pn = panel(s);
        let count = 6; // 5 wallpapers and "+"
        let mut p = Picker::default();
        assert_eq!(p.settled(count), Some(0));
        p.select(1, count);
        assert_eq!(p.settled(count), None, "easing");
        while p.advance(1. / 60.) {
            assert_eq!(p.settled(count), None);
        }
        assert_eq!(p.settled(count), Some(1));
        // Three quick arrows: nothing until the row stops, then the last.
        let mut seen = vec![];
        for _ in 0..3 {
            p.key(0x27, count);
            p.advance(0.03);
            seen.extend(p.settled(count));
        }
        while p.advance(1. / 60.) {
            seen.extend(p.settled(count));
        }
        assert!(seen.is_empty());
        assert_eq!(p.settled(count), Some(4));
        // The "+" card never settles as a wallpaper.
        p.key(0x27, count);
        while p.advance(1. / 60.) {}
        assert_eq!(p.settled(count), None);
        // Dragging: nothing while held, the nearest card after release.
        p.snap(1, count);
        p.press(500.);
        p.drag_to(500. - PITCH * fit(pn, s) * 1.2, count, s);
        assert_eq!(p.settled(count), None);
        p.release(0., 0., pn, count, s);
        assert_eq!(p.settled(count), None);
        while p.advance(1. / 60.) {}
        assert_eq!(p.settled(count), Some(2));
    }
    #[test]
    fn clicking_the_middle_name_or_f2_renames_wallpapers_only() {
        for s in SCALES {
            let pn = panel(s);
            let mut p = Picker::default();
            p.snap(2, 5);
            let mid = middle(&p, pn, 5, s);
            let t = title_rect(mid.rect, s);
            let (x, y) = ((t[0] + t[2]) / 2., (t[1] + t[3]) / 2.);
            p.press(x);
            assert_eq!(p.release(x, y, pn, 5, s), Some(Activate::Rename(2)));
            assert_eq!(p.key(0x71, 5), Some(Activate::Rename(2)));
            // With a leading "+", the entry (not the card) is reported.
            p.set_leading(true);
            assert_eq!(p.key(0x71, 6), Some(Activate::Rename(2)));
            p.set_leading(false);
            // On a "+" card the name line does nothing.
            p.snap(4, 5);
            let mid = middle(&p, pn, 5, s);
            let t = title_rect(mid.rect, s);
            let (x, y) = ((t[0] + t[2]) / 2., (t[1] + t[3]) / 2.);
            p.press(x);
            assert_eq!(p.release(x, y, pn, 5, s), None);
            assert_eq!(p.selected, 4);
            assert_eq!(p.key(0x71, 5), None);
        }
    }
    #[test]
    fn workshop_links_parse_ids_only_from_steam() {
        let id = Some(2_345_678_901);
        for good in [
            "2345678901",
            " 2345678901 ",
            "https://steamcommunity.com/sharedfiles/filedetails/?id=2345678901",
            "https://steamcommunity.com/sharedfiles/filedetails/?id=2345678901&searchtext=x",
            "https://steamcommunity.com/sharedfiles/filedetails?l=en&id=2345678901",
            "http://www.steamcommunity.com/workshop/filedetails/?id=2345678901#top",
            "steamcommunity.com/sharedfiles/filedetails/?id=2345678901",
            "steam://url/CommunityFilePage/2345678901",
        ] {
            assert_eq!(parse_workshop(good), id, "{good}");
        }
        for bad in [
            "",
            "0",
            "abc",
            "12a",
            "https://example.com/sharedfiles/filedetails/?id=2345678901",
            "https://steamcommunity.com.evil.test/sharedfiles/filedetails/?id=1",
            "https://steamcommunity.com/profiles/?id=2345678901",
            "https://steamcommunity.com/sharedfiles/filedetails/?id=",
            "https://steamcommunity.com/sharedfiles/filedetails/?id=12x",
            "steam://url/CommunityFilePage/abc",
            "123456789012345678901234",
        ] {
            assert_eq!(parse_workshop(bad), None, "{bad}");
        }
        assert_eq!(parse_workshop(&"1".repeat(LINK_LIMIT + 1)), None);
    }
}
