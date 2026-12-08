//! Shared section layout, filtered global activation slots, and animated hit testing.
pub const CLOCK_MIN_HEIGHT: f32 = 560.;
pub const OVERFLOW_ID: &str = "__awl_dock_overflow";
pub const OVERFLOW_DEPTH: f32 = 356.;
// Logical DIP spacing for the bottom control stack.
const SYSTEM_SECTION_GAP: f32 = 14.;
const CLOCK_HEIGHT: f32 = 112.;
/// DIP spacing shared by fitted geometry and animation. No motion-side thresholds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DockSpacing {
    pub top: f32,
    pub start: f32,
    pub gap: f32,
    pub content: f32,
    pub navigation: f32,
    pub navigation_top_extra: f32,
    pub navigation_bottom_inset: f32,
    pub item_top: f32,
}
impl DockSpacing {
    fn for_layout(status: bool, height: f32, pinned: bool) -> Self {
        let dense = status && height < 360.;
        Self {
            top: if dense {
                0.
            } else if status && height < 440. {
                24.
            } else if height < 196. && pinned {
                48.
            } else {
                64.
            },
            start: if dense { 0. } else { 4. },
            gap: if dense { 3. } else { 8. },
            content: if dense { 4. } else { 10. },
            navigation: if dense { 16. } else { 20. },
            navigation_top_extra: if dense { 0. } else { 2. },
            navigation_bottom_inset: 2.,
            item_top: 4.,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Category {
    #[default]
    Home,
    Media,
    Music,
    Games,
    Social,
    Pinned,
    Favorites,
    /// Recently opened apps (AWL_110.md), when turned on in Config.
    Recent,
}
impl Category {
    pub const ALL: [Self; 8] = [
        Self::Home,
        Self::Media,
        Self::Music,
        Self::Games,
        Self::Social,
        Self::Favorites,
        Self::Pinned,
        Self::Recent,
    ];
    pub fn index(self) -> usize {
        self as usize
    }
    /// Favorites, Pinned and Recent: their own lists, not shown in Home.
    pub fn quick_access(self) -> bool {
        matches!(self, Self::Pinned | Self::Favorites | Self::Recent)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Logo,
    Home,
    Section(Category),
    Power,
    PowerAction(usize),
    Background,
    BackgroundApp(usize),
    BackgroundPage(bool),
    Status(usize),
    App(usize),
    CategoryApp(Category, usize),
    Previous,
    Next,
    Page(Category, bool),
}
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub expanded: bool,
    pub first: usize,
}
#[derive(Clone, Debug, Default)]
pub struct Groups {
    pub viewport_width: Option<f32>,
    pub background_enabled: bool,
    pub clock_disabled: bool,
    pub status_enabled: bool,
    pub selected: Option<Category>,
    pub first: [usize; 8],
    pub hovered: Option<Hit>,
    pub power_open: bool,
    pub power_hold: bool,
    pub power_detached: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    pub panel: Option<[f32; 4]>,
    pub category: Category,
    pub header: [f32; 4],
    pub bounds: [f32; 4],
    pub items: Vec<[f32; 4]>,
    pub slots: Vec<usize>,
    pub item_hover: Vec<f32>,
    pub item_scale: Vec<f32>,
    pub first: usize,
    pub total: usize,
    pub navigation: Option<[f32; 4]>,
    pub selection: f32,
    pub hover: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub logo: Option<[f32; 4]>,
    pub logo_offset: [f32; 2],
    pub background: Option<crate::background::Panel>,
    pub spacing: DockSpacing,
    pub clock: Option<[f32; 4]>,
    pub clock_time: Option<crate::system_status::Clock>,
    /// Previous time while its lines roll to `clock_time`.
    pub clock_from: Option<crate::system_status::Clock>,
    /// Eased roll progress 0..=1 (1 = settled).
    pub clock_roll: f32,
    pub status: Option<[[f32; 4]; 3]>,
    pub status_values: crate::system_status::Snapshot,
    /// Setting shown in each sidebar status slot (Wi-Fi, Bluetooth, Battery by default).
    pub status_slots: [crate::system_panel::Setting; 3],
    pub hold: Option<(Hit, f32)>,
    // Single-Home aliases retained for existing fixture/export consumers.
    pub selection: f32,
    pub outer: [f32; 4],
    pub power: [f32; 4],
    pub home: [f32; 4],
    pub section: [f32; 4],
    pub items: Vec<[f32; 4]>,
    pub first: usize,
    pub total: usize,
    pub navigation: Option<[f32; 4]>,
    pub scale: f32,
    pub tabs: Vec<Tab>,
    pub power_hover: f32,
    pub categories: Vec<Category>,
    pub hovered: Option<Hit>,
    pub hover_mark: Option<HoverMark>,
    pub power_open: bool,
    pub power_fallback: bool,
    pub power_progress: f32,
    pub panel_progress: f32,
    pub dock_shift: f32,
    pub power_actions: [[f32; 4]; 3],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoverMark {
    pub rect: [f32; 4],
    pub opacity: f32,
}
fn inside(r: [f32; 4], x: f32, y: f32) -> bool {
    x >= r[0] && x < r[2] && y >= r[1] && y < r[3]
}
/// Shared circular highlight geometry, centred in its layout cell.
pub fn circle_rect(r: [f32; 4]) -> [f32; 4] {
    let d = (r[2] - r[0]).min(r[3] - r[1]).max(0.);
    let x = (r[0] + r[2]) / 2.;
    let y = (r[1] + r[3]) / 2.;
    [x - d / 2., y - d / 2., x + d / 2., y + d / 2.]
}
impl State {
    pub fn layout(&self, width: f32, height: f32, scale: f32, total: usize) -> Option<Layout> {
        let mut groups = Groups::default();
        groups.selected = self.expanded.then_some(Category::Home);
        groups.first[0] = self.first;
        groups.layout(width, height, scale, &vec![Category::Home; total])
    }
    pub fn act(&mut self, hit: Hit, layout: &Layout) -> bool {
        match hit {
            Hit::Home => {
                self.expanded = !self.expanded;
                self.first = 0;
                true
            }
            Hit::Previous => {
                let old = layout.first;
                self.first = old.saturating_sub(layout.items.len().max(1));
                self.first != old
            }
            Hit::Next => {
                let old = layout.first;
                self.first = (old + layout.items.len().max(1))
                    .min(layout.total.saturating_sub(layout.items.len()));
                self.first != old
            }
            _ => false,
        }
    }
}
impl Groups {
    /// Collapse only the selected quick-access category after successful activation.
    /// After an app opened from Favorites/Pinned, that category closes and the
    /// Home category opens (owner, 2026-12-02), where the now-foreground app is
    /// shown highlighted. Failed launches leave the category open.
    pub fn app_selected(&mut self, hit: Hit, accepted: bool) -> bool {
        if accepted
            && let Hit::CategoryApp(c, _) = hit
            && c.quick_access()
            && self.selected == Some(c)
        {
            self.selected = Some(Category::Home);
            return true;
        }
        false
    }
    pub fn sync(&mut self, categories: &[Category]) {
        if self
            .selected
            .is_some_and(|c| c != Category::Home && !categories.contains(&c))
        {
            self.selected = None;
        }
    }
    pub fn act(&mut self, hit: Hit, layout: &Layout) -> bool {
        if hit == Hit::Power {
            self.power_open = !self.power_open;
            return true;
        }
        let category = match hit {
            Hit::Home => Some(Category::Home),
            Hit::Section(c) => Some(c),
            _ => None,
        };
        if let Some(c) = category {
            if !layout.tabs.iter().any(|t| t.category == c) {
                return false;
            }
            self.selected = if self.selected == Some(c) {
                None
            } else {
                Some(c)
            };
            self.first[c.index()] = 0;
            return true;
        }
        let page = match hit {
            Hit::Previous => Some((Category::Home, false)),
            Hit::Next => Some((Category::Home, true)),
            Hit::Page(c, next) => Some((c, next)),
            _ => None,
        };
        if let Some((c, next)) = page {
            let Some(tab) = layout.tabs.iter().find(|t| t.category == c) else {
                return false;
            };
            if self.selected != Some(c) {
                return false;
            }
            let old = tab.first;
            self.first[c.index()] = if next {
                (old + tab.items.len().max(1)).min(tab.total.saturating_sub(tab.items.len()))
            } else {
                old.saturating_sub(tab.items.len().max(1))
            };
            return self.first[c.index()] != old;
        }
        false
    }
    pub fn layout(
        &self,
        width: f32,
        height: f32,
        scale: f32,
        categories: &[Category],
    ) -> Option<Layout> {
        if width < 28. || height < 180. || !scale.is_finite() || scale <= 0. {
            return None;
        }
        let dock_width = (width - 4.).min(41.);
        let left = (width - dock_width) / 2.;
        let right = left + dock_width;
        let header = dock_width - 6.;
        let pitch = header + 5.;
        let spacing = DockSpacing::for_layout(
            self.status_enabled,
            height,
            categories.contains(&Category::Pinned),
        );
        let clock_enabled =
            self.status_enabled && !self.clock_disabled && height >= CLOCK_MIN_HEIGHT;
        let gap = spacing.gap;
        let start_padding = spacing.start;
        let content_padding = spacing.content;
        let navigation_height = spacing.navigation;
        let content_overhead = content_padding + navigation_height;
        let mut visible: Vec<_> = Category::ALL
            .into_iter()
            .filter(|c| *c == Category::Home || categories.contains(c))
            .collect();
        let top = spacing.top;
        let collapsed = |n: usize| top + start_padding + header * n as f32 + gap * n as f32;
        // Preserve usable paging space on compact monitors.
        let system_gap = if height < 360. {
            8.
        } else {
            SYSTEM_SECTION_GAP
        };
        let clearance = if self.status_enabled {
            43. + system_gap
                + 3. * header
                + 7.
                + if clock_enabled {
                    CLOCK_HEIGHT + system_gap
                } else {
                    0.
                }
        } else {
            56.
        };
        let clearance = clearance + if self.background_enabled { 38. } else { 0. };
        // Do not sacrifice a category merely to force an inline app row.
        // When even the collapsed headers cannot fit, keep the primary tabs.
        if collapsed(visible.len()) + clearance > height {
            visible
                .retain(|c| matches!(c, Category::Home | Category::Favorites | Category::Pinned));
        }
        // Recent (AWL_110.md) is a tab only while there's room: in the
        // tight fallback above it's dropped and its apps join Home.
        let recent_tab = visible.contains(&Category::Recent);
        let in_home = |c: Category| !c.quick_access() || (c == Category::Recent && !recent_tab);
        let selected_total = self.selected.map_or(0, |selected| {
            categories
                .iter()
                .filter(|c| {
                    if selected == Category::Home {
                        in_home(**c)
                    } else {
                        **c == selected
                    }
                })
                .count()
        });
        let available = (height - collapsed(visible.len()) - clearance).max(0.);
        let without_arrows = ((available - content_padding) / pitch).floor().max(0.) as usize;
        let capacity = if selected_total <= without_arrows {
            without_arrows
        } else {
            ((available - content_overhead) / pitch).floor().max(0.) as usize
        };
        let rect = |r: [f32; 4]| r.map(|v| v * scale);
        let mut y = top + start_padding;
        let mut tabs = Vec::new();
        for c in visible {
            let all: Vec<_> = categories
                .iter()
                .enumerate()
                .filter(|(_, category)| {
                    if c == Category::Home {
                        in_home(**category)
                    } else {
                        **category == c
                    }
                })
                .map(|(slot, _)| slot)
                .collect();
            let selected = self.selected == Some(c);
            let sideways = selected && !all.is_empty() && capacity == 0;
            let side_depth = OVERFLOW_DEPTH
                .min(self.viewport_width.unwrap_or(640.) - 8.)
                .max(right + header + 16.);
            let columns = ((side_depth - right - 16.) / pitch).floor().max(1.) as usize;
            let side_bottom = height
                - if self.power_open || self.power_hold {
                    82.
                } else {
                    8.
                };
            let side_available = (side_bottom - 8.).max(pitch + content_overhead);
            let side_without_arrows =
                ((side_available - content_padding) / pitch).floor().max(1.) as usize;
            let side_rows = if all.len() <= columns * side_without_arrows {
                side_without_arrows
            } else {
                ((side_available - content_overhead) / pitch)
                    .floor()
                    .max(1.) as usize
            };
            let side_capacity = columns * side_rows;
            let count = if selected {
                all.len()
                    .min(if sideways { side_capacity } else { capacity })
            } else {
                0
            };
            let first = if selected {
                self.first[c.index()].min(all.len().saturating_sub(count))
            } else {
                0
            };
            let overflow = selected && all.len() > count;
            let bottom = y
                + header
                + if sideways {
                    0.
                } else {
                    count as f32 * pitch
                        + if count > 0 { content_padding } else { 0. }
                        + if overflow { navigation_height } else { 0. }
                };
            let hit = if c == Category::Home {
                Hit::Home
            } else {
                Hit::Section(c)
            };
            let slots = all
                .iter()
                .skip(first)
                .take(count)
                .copied()
                .collect::<Vec<_>>();
            let panel = sideways.then(|| {
                let rows = count.div_ceil(columns);
                let h = rows as f32 * pitch
                    + content_padding
                    + if overflow { navigation_height } else { 0. };
                let top = (y + header / 2. - h / 2.).clamp(8., (side_bottom - h).max(8.));
                rect([right + 4., top, side_depth, top + h])
            });
            tabs.push(Tab {
                panel,
                item_scale: vec![1.; count],
                category: c,
                header: rect([left + 3., y, right - 3., y + header]),
                bounds: rect([left + 3., y, right - 3., bottom]),
                items: (0..count)
                    .map(|row| {
                        if let Some(p) = panel {
                            let x = (right + 8. + (row % columns) as f32 * pitch) * scale;
                            let top =
                                p[1] + (spacing.item_top + (row / columns) as f32 * pitch) * scale;
                            [x, top, x + header * scale, top + pitch * scale]
                        } else {
                            rect([
                                left + 3.,
                                y + header + spacing.item_top + row as f32 * pitch,
                                right - 3.,
                                y + header + spacing.item_top + (row + 1) as f32 * pitch,
                            ])
                        }
                    })
                    .collect(),
                item_hover: slots
                    .iter()
                    .map(|slot| {
                        if self.hovered
                            == Some(if c == Category::Home {
                                Hit::App(*slot)
                            } else {
                                Hit::CategoryApp(c, *slot)
                            })
                        {
                            1.
                        } else {
                            0.
                        }
                    })
                    .collect(),
                slots,
                first,
                total: all.len(),
                navigation: overflow.then(|| {
                    if let Some(p) = panel {
                        [
                            (right + 8.) * scale,
                            p[3] - (spacing.navigation + spacing.navigation_top_extra) * scale,
                            p[2] - 8. * scale,
                            p[3] - spacing.navigation_bottom_inset * scale,
                        ]
                    } else {
                        rect([
                            left + 3.,
                            bottom - spacing.navigation - spacing.navigation_top_extra,
                            right - 3.,
                            bottom - spacing.navigation_bottom_inset,
                        ])
                    }
                }),
                selection: if selected { 1. } else { 0. },
                hover: if self.hovered == Some(hit) { 1. } else { 0. },
            });
            y = bottom + gap;
        }
        let mut layout = Layout {
            logo: (self.status_enabled && spacing.top >= 56.)
                .then(|| rect([left + 3., 12., right - 3., 47.])),
            logo_offset: [0.; 2],
            background: None,
            spacing,
            clock: clock_enabled.then(|| {
                rect([
                    left + 3.,
                    height - 43. - system_gap - 3. * header - system_gap - CLOCK_HEIGHT,
                    right - 3.,
                    height - 43. - system_gap - 3. * header - system_gap,
                ])
            }),
            clock_time: None,
            clock_from: None,
            clock_roll: 1.,
            status: self.status_enabled.then(|| {
                std::array::from_fn(|i| {
                    let y = height - 43. - system_gap - 3. * header + i as f32 * header;
                    rect([left + 3., y, right - 3., y + header])
                })
            }),
            status_values: Default::default(),
            status_slots: crate::system_panel::Slots::default().0,
            hold: None,
            selection: 0.,
            outer: rect([left, top, right, y]),
            power: rect([left + 3., height - 43., right - 3., height - 15.]),
            home: [0.; 4],
            section: [0.; 4],
            items: Vec::new(),
            first: 0,
            total: 0,
            navigation: None,
            scale,
            tabs,
            power_hover: if self.hovered == Some(Hit::Power) {
                1.
            } else {
                0.
            },
            categories: categories.to_vec(),
            hovered: self.hovered,
            hover_mark: None,
            power_open: self.power_open || self.power_hold,
            power_fallback: false,
            power_progress: 0.,
            panel_progress: 0.,
            dock_shift: 0.,
            power_actions: [[0.; 4]; 3],
        };
        // Keep the dock above the actual status stack after its inline-power
        // shift, with the same 8-DIP gap used below the closed dock.
        let inline_ceiling = layout
            .clock
            .map(|r| r[1])
            .or_else(|| layout.status.map(|rows| rows[0][1] - 3. * scale))
            .map_or(layout.power[1] - 116. * scale, |top| top - 124. * scale);
        let required = (layout.outer[3] - inline_ceiling).max(0.);
        // The shift may not carry the dock into the logo (8 DIP clear); with
        // an eighth tab (AWL_110.md) it could, so the power menu detaches.
        let room = match layout.logo {
            Some(logo) => layout.outer[1] - logo[3] - 8. * scale,
            None => (top - 8.) * scale,
        };
        layout.power_fallback = self.power_detached || required > room.min((top - 8.) * scale);
        layout.dock_shift = if layout.power_open && !layout.power_fallback {
            -required
        } else {
            0.
        };
        if layout.power_open && !layout.power_fallback {
            if let Some(clock) = &mut layout.clock {
                clock[1] -= 116. * scale;
                clock[3] -= 116. * scale;
            }
            if let Some(status) = &mut layout.status {
                for r in status {
                    r[1] -= 116. * scale;
                    r[3] -= 116. * scale;
                }
            }
        }
        for (i, r) in layout.power_actions.iter_mut().enumerate() {
            *r = if !layout.power_open {
                layout.power
            } else if layout.power_fallback {
                let x = (68. + i as f32 * 36.) * scale;
                let y = (height - 54.) * scale;
                [x, y, x + 28. * scale, y + 28. * scale]
            } else {
                let mut r = layout.power;
                let dy = 36. * scale * (i + 1) as f32;
                r[1] -= dy;
                r[3] -= dy;
                r
            };
        }
        layout.power_progress = if layout.power_open { 1. } else { 0. };
        layout.panel_progress = if layout.power_open && layout.power_fallback {
            1.
        } else {
            0.
        };
        let shift = layout.dock_shift;
        layout.outer[1] += shift;
        layout.outer[3] += shift;
        for tab in &mut layout.tabs {
            for r in [&mut tab.bounds, &mut tab.header] {
                r[1] += shift;
                r[3] += shift;
            }
            if tab.panel.is_none() {
                for r in tab.items.iter_mut().chain(tab.navigation.iter_mut()) {
                    r[1] += shift;
                    r[3] += shift;
                }
            }
        }
        layout.sync_aliases();
        Some(layout)
    }
}
impl Layout {
    pub fn hover_rect(&self) -> Option<[f32; 4]> {
        self.rect_for(self.hovered?)
    }
    pub fn rect_for(&self, hit: Hit) -> Option<[f32; 4]> {
        if hit == Hit::Logo {
            return self.logo;
        }
        if let Hit::BackgroundApp(index) = hit {
            return self
                .background
                .as_ref()?
                .items
                .iter()
                .find(|(i, _)| *i == index)
                .map(|(_, r)| *r);
        }
        if hit == Hit::Background {
            return self.background.as_ref().map(|p| p.toggle);
        }
        if let Hit::Status(i) = hit {
            return self.status.as_ref()?.get(i).copied();
        }
        if let Hit::PowerAction(i) = hit {
            return self.power_actions.get(i).copied();
        }
        if hit == Hit::Power {
            return Some(self.power);
        }
        for t in &self.tabs {
            if hit
                == if t.category == Category::Home {
                    Hit::Home
                } else {
                    Hit::Section(t.category)
                }
            {
                return Some(t.header);
            }
            let app = match hit {
                Hit::App(slot) if t.category == Category::Home => Some(slot),
                Hit::CategoryApp(c, slot) if t.category == c => Some(slot),
                _ => None,
            };
            if let Some(slot) = app {
                if let Some(row) = t.slots.iter().position(|s| *s == slot) {
                    if t.item_scale.get(row).copied().unwrap_or(1.) > 0. {
                        return Some(t.items[row]);
                    }
                }
            }
            let next = match hit {
                Hit::Previous if t.category == Category::Home => Some(false),
                Hit::Next if t.category == Category::Home => Some(true),
                Hit::Page(c, next) if c == t.category => Some(next),
                _ => None,
            };
            if let (Some(next), Some(mut r)) = (next, t.navigation) {
                let mid = (r[0] + r[2]) / 2.;
                if next {
                    r[0] = mid;
                } else {
                    r[2] = mid;
                }
                return Some(r);
            }
        }
        None
    }
    pub fn sync_aliases(&mut self) {
        if let Some(home) = self.tabs.iter().find(|t| t.category == Category::Home) {
            self.selection = home.selection;
            self.home = home.header;
            self.section = home.bounds;
            self.items = home.items.clone();
            self.first = home.first;
            self.total = home.total;
            self.navigation = home.navigation;
        }
    }
    pub fn hit(&self, x: f32, y: f32) -> Option<Hit> {
        if self.logo.is_some_and(|r| inside(r, x, y)) {
            return Some(Hit::Logo);
        }
        if let Some(hit) = self.background.as_ref().and_then(|p| p.hit(x, y)) {
            return Some(hit);
        }
        if let Some(status) = self.status {
            for (i, r) in status.into_iter().enumerate() {
                if inside(r, x, y) {
                    return Some(Hit::Status(i));
                }
            }
        }
        if inside(self.power, x, y) {
            return Some(Hit::Power);
        }
        if self.power_progress > 0.99 {
            for (i, r) in self.power_actions.iter().enumerate() {
                if inside(*r, x, y) {
                    return Some(Hit::PowerAction(i));
                }
            }
        }
        for tab in self.tabs.iter().rev() {
            if !inside(tab.bounds, x, y) && !tab.panel.is_some_and(|p| inside(p, x, y)) {
                continue;
            }
            if inside(tab.header, x, y) {
                return Some(if tab.category == Category::Home {
                    Hit::Home
                } else {
                    Hit::Section(tab.category)
                });
            }
            for (row, (r, slot)) in tab.items.iter().zip(&tab.slots).enumerate() {
                if tab.item_scale.get(row).copied().unwrap_or(1.) > 0.
                    && inside(*r, x, y)
                    && y < tab.panel.unwrap_or(tab.bounds)[3] - 2. * self.scale
                {
                    return Some(if tab.category == Category::Home {
                        Hit::App(*slot)
                    } else {
                        Hit::CategoryApp(tab.category, *slot)
                    });
                }
            }
            if let Some(nav) = tab
                .navigation
                .filter(|r| inside(*r, x, y) && y < tab.panel.unwrap_or(tab.bounds)[3] - self.scale)
            {
                let next = x >= (nav[0] + nav[2]) / 2.;
                return Some(if tab.category == Category::Home {
                    if next { Hit::Next } else { Hit::Previous }
                } else {
                    Hit::Page(tab.category, next)
                });
            }
        }
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn favorites_between_home_and_pin_with_global_slots_and_empty_state() {
        let mut g = Groups::default();
        let cats = [
            Category::Home,
            Category::Pinned,
            Category::Favorites,
            Category::Favorites,
        ];
        let empty = g.layout(58.5, 900., 1., &[]).unwrap();
        assert_eq!(
            empty.tabs.iter().map(|t| t.category).collect::<Vec<_>>(),
            [Category::Home]
        );
        g.selected = Some(Category::Favorites);
        let l = g.layout(58.5, 900., 1., &cats).unwrap();
        assert_eq!(
            l.tabs.iter().map(|t| t.category).collect::<Vec<_>>(),
            [Category::Home, Category::Favorites, Category::Pinned]
        );
        let t = &l.tabs[1];
        assert_eq!(t.slots, vec![2, 3]);
        for (r, slot) in t.items.iter().zip(&t.slots) {
            assert_eq!(
                l.hit((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.),
                Some(Hit::CategoryApp(Category::Favorites, *slot))
            );
        }
        g.selected = Some(Category::Home);
        let l = g.layout(58.5, 900., 1., &cats).unwrap();
        assert_eq!(l.tabs[0].slots, vec![0]);
        g.selected = Some(Category::Favorites);
        g.sync(&[]);
        assert_eq!(g.selected, None);
    }
    #[test]
    fn wider_rail_keeps_dock_scale_and_growing_home_section() {
        let s = State {
            expanded: true,
            first: 0,
        };
        let old = s.layout(39., 900., 1., 5).unwrap();
        let wide = s.layout(58.5, 900., 1., 5).unwrap();
        assert_eq!(wide.outer[2] - wide.outer[0], 41.);
        assert_eq!(wide.home[2] - wide.home[0], 35.);
        assert!(old.outer[2] - old.outer[0] <= 41.);
        assert_eq!((wide.outer[0] + wide.outer[2]) / 2., 58.5 / 2.);
        assert!(wide.section[3] > wide.home[3]);
        assert!(wide.outer[3] < wide.power[1]);
        assert_eq!(wide.hit(29.25, 116.), Some(Hit::App(0)));
        assert_eq!(wide.hit(29.25, 870.), Some(Hit::Power));
    }
    #[test]
    fn home_grows_and_shrinks_with_app_count() {
        let mut s = State::default();
        let a = s.layout(39., 900., 1., 5).unwrap();
        assert!(a.items.is_empty());
        assert_eq!(a.outer, [2., 64., 37., 105.]);
        assert_eq!(a.hit(19., 80.), Some(Hit::Home));
        assert_eq!(a.hit(19., 20.), None);
        assert!(s.act(Hit::Home, &a));
        let b = s.layout(39., 900., 1., 5).unwrap();
        assert_eq!(b.items.len(), 5);
        assert_eq!(b.outer[3], 285.);
        assert_eq!(b.hit(19., 116.), Some(Hit::App(0)));
        assert!(s.layout(39., 900., 1., 2).unwrap().outer[3] < b.outer[3]);
        s.act(Hit::Home, &b);
        assert!(s.layout(39., 900., 1., 5).unwrap().items.is_empty());
    }
    #[test]
    fn overflow_reaches_every_window_and_clamps_after_close() {
        let mut s = State {
            expanded: true,
            first: 0,
        };
        let mut seen = vec![false; 128];
        loop {
            let l = s.layout(39., 300., 1.25, 128).unwrap();
            assert!(l.outer[3] <= 300. * 1.25);
            for i in 0..l.items.len() {
                seen[l.first + i] = true;
            }
            if !s.act(Hit::Next, &l) {
                break;
            }
        }
        assert!(seen.into_iter().all(|v| v));
        let small = s.layout(39., 300., 1.25, 1).unwrap();
        assert_eq!(small.first, 0);
        assert!(s.layout(39., 900., 1., 0).unwrap().items.is_empty());
    }
}

#[cfg(test)]
mod selection_tests {
    use super::*;
    #[test]
    fn quick_access_collapses_only_after_accepted_selection() {
        for c in Category::ALL {
            let mut g = Groups::default();
            g.selected = Some(c);
            g.first[c.index()] = 3;
            assert!(!g.app_selected(Hit::CategoryApp(c, 7), false));
            assert_eq!(g.selected, Some(c));
            let expected = c.quick_access();
            assert_eq!(g.app_selected(Hit::CategoryApp(c, 7), true), expected);
            let after = if expected {
                Some(Category::Home)
            } else {
                Some(c)
            };
            assert_eq!(g.selected, after);
            assert_eq!(g.first[c.index()], 3);
        }
        let mut g = Groups::default();
        g.selected = Some(Category::Pinned);
        assert!(!g.app_selected(Hit::App(0), true));
        assert!(!g.app_selected(Hit::CategoryApp(Category::Favorites, 0), true));
        assert_eq!(g.selected, Some(Category::Pinned));
    }
}
