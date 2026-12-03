//! Shared drawing/hit geometry for the background-app disclosure.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub header: [f32; 4],
    pub title: String,
    pub toggle: [f32; 4],
    pub bounds: [f32; 4],
    pub items: Vec<(usize, [f32; 4])>,
    pub navigation: Option<[f32; 4]>,
    pub page: usize,
    pub pages: usize,
    pub progress: f32,
    pub grid: bool,
}
impl Panel {
    pub fn fit(
        layout: &crate::home_dock::Layout,
        width: f32,
        count: usize,
        page: usize,
        progress: f32,
    ) -> Self {
        let s = layout.scale;
        let anchor = layout
            .clock
            .or_else(|| layout.status.map(|r| r[0]))
            .unwrap_or(layout.power);
        let toggle = [
            anchor[0],
            anchor[1] - 38. * s,
            anchor[2],
            anchor[1] - 10. * s,
        ];
        let bottom = toggle[1] - 8. * s;
        let available = (bottom - layout.outer[3] - 44. * s).max(0.);
        let grid = (count.max(1) as f32 * 35. + 8.) * s > available;
        let top_limit = if grid {
            32. * s
        } else {
            layout.outer[3] + 44. * s
        };
        let columns = if grid {
            ((width / s - 72.) / 40.).floor().clamp(1., 8.) as usize
        } else {
            1
        };
        let rows = (((bottom - top_limit) / s - 32.) / 35.).floor().max(1.) as usize;
        let capacity = columns * rows;
        let pages = count.max(1).div_ceil(capacity);
        let page = page.min(pages - 1);
        let used = count.saturating_sub(page * capacity).min(capacity);
        let height =
            (used.max(1).div_ceil(columns) as f32 * 35. + 8. + if pages > 1 { 24. } else { 0. })
                * s;
        let left = if grid {
            layout.outer[2] + 8. * s
        } else {
            anchor[0] - 3. * s
        };
        let panel_width = if grid { columns as f32 * 40. + 8. } else { 41. } * s;
        let bounds = [
            left,
            (bottom - height).max(top_limit),
            left + panel_width,
            bottom,
        ];
        let items = (0..used)
            .map(|i| {
                let x = left + 4. * s + (i % columns) as f32 * 40. * s;
                let y = bounds[1] + 4. * s + (i / columns) as f32 * 35. * s;
                (page * capacity + i, [x, y, x + 33. * s, y + 33. * s])
            })
            .collect();
        let navigation =
            (pages > 1).then_some([left, bottom - 24. * s, left + panel_width, bottom]);
        let header = [
            left,
            bounds[1] - 32. * s,
            (left + panel_width.max(180. * s)).min(width - 8. * s),
            bounds[1] + 3. * s,
        ];
        Self {
            header,
            title: String::new(),
            toggle,
            bounds,
            items,
            navigation,
            page,
            pages,
            progress,
            grid,
        }
    }
    pub fn hit(&self, x: f32, y: f32) -> Option<crate::home_dock::Hit> {
        use crate::home_dock::Hit;
        let inside = |r: [f32; 4]| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
        if inside(self.toggle) {
            return Some(Hit::Background);
        }
        if self.progress < 0.99 {
            return None;
        }
        for (index, r) in &self.items {
            if inside(*r) {
                return Some(Hit::BackgroundApp(*index));
            }
        }
        self.navigation
            .filter(|r| inside(*r))
            .map(|r| Hit::BackgroundPage(x > (r[0] + r[2]) / 2.))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disclosure_keeps_an_app_row_at_compact_heights() {
        use crate::home_dock::{Category, Groups};
        for height in [300., 360., 480., 600., 900., 1080.] {
            let state = Groups {
                status_enabled: true,
                background_enabled: true,
                selected: Some(Category::Home),
                ..Default::default()
            };
            let layout = state
                .layout(58.5, height, 1., &vec![Category::Home; 20])
                .unwrap();
            assert!(!layout.items.is_empty(), "No app row at {height}");
            let panel = Panel::fit(&layout, 1920., 4, 0, 0.);
            assert!(
                layout.outer[3] <= panel.toggle[1],
                "Disclosure overlaps dock at {height}"
            );
        }
    }
    #[test]
    fn pages_keep_every_process_reachable() {
        let groups = crate::home_dock::Groups {
            status_enabled: true,
            ..Default::default()
        };
        for h in [300., 360., 600., 900., 1080.] {
            for scale in [1., 1.25, 1.5, 2.] {
                let layout = groups.layout(58.5, h, scale, &[]).unwrap();
                let first = Panel::fit(&layout, 1920. * scale, 511, 0, 1.);
                let mut seen = vec![false; 511];
                for page in 0..first.pages {
                    let p = Panel::fit(&layout, 1920. * scale, 511, page, 1.);
                    for (i, r) in &p.items {
                        assert!(r[1] >= 0. && r[3] <= h * scale);
                        assert_eq!(
                            p.hit((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.),
                            Some(crate::home_dock::Hit::BackgroundApp(*i))
                        );
                        seen[*i] = true;
                    }
                }
                assert!(seen.into_iter().all(|x| x));
            }
        }
    }
}
