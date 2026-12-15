use awl_core::{background::Panel, home_dock::Layout, ui_motion::Ease};
pub const ID: &str = "__awl_background";
pub const TITLE_ID: &str = "__awl_background_title";
/// Keep the nominal field valid even while its active depth is zero.
pub fn configure(section: &mut awl_core::Section, panel: &Panel, scale: f64) {
    section.to = f64::from(panel.bounds[3]) / scale;
    let top = if panel.grid {
        panel.header[1]
    } else {
        panel.bounds[1]
    };
    let height = f64::from((panel.bounds[3] - top) * panel.progress) / scale;
    section.from = (section.to - height.max(2.)).max(0.);
    section.depth = f64::from(panel.bounds[2]) / scale;
}
pub struct Background {
    pub title: String,
    pub focus: Option<usize>,
    pub open: bool,
    pub page: usize,
    pub growth: Ease,
    pub apps: Vec<awl_platform::background::Program>,
    worker: awl_platform::dock::Icons,
    revision: u64,
    pub icons: Vec<awl_render::DockIcon>,
    /// An app being closed on its own thread (AWL_158).
    closing: Option<std::sync::mpsc::Receiver<awl_platform::background::Closed>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn background_outline_is_flat_for_full_and_partial_rows() {
        let c = awl_config::Config::load(None).unwrap();
        for (height, count) in [(900., 3), (600., 40), (600., 41)] {
            let groups = awl_core::home_dock::Groups {
                status_enabled: true,
                background_enabled: true,
                ..Default::default()
            };
            let view = groups.layout(58.5, height, 1., &[]).unwrap();
            let panel = Panel::fit(&view, 1600., count, 0, 1.);
            let mut sections = super::super::hover_detail::sections(
                &c,
                1600.,
                height as f64,
                &super::super::hover_detail::Detail::default(),
            )
            .unwrap();
            let index = sections.iter().position(|s| s.id == ID).unwrap();
            configure(&mut sections[index], &panel, 1.);
            let mut depths = vec![0.; sections.len()];
            if panel.grid {
                depths[index] = sections[index].depth;
            }
            let bare = awl_core::BorderField::new(
                1600.,
                height as f64,
                c.border_spec(1600., height as f64).unwrap(),
            )
            .unwrap();
            let field = bare
                .clone()
                .with_sections(sections, c.frame.merge_blend_radius)
                .unwrap()
                .with_section_depths(&depths)
                .unwrap();
            if panel.grid {
                let x = panel.bounds[2] as f64;
                let y = panel.bounds[1] as f64 + 2.;
                assert!(field.sample(x + 0.5, y) > 0., "outward bulge for {count}");
                assert!(field.sample(x - 0.5, y) < 0.);
            } else {
                for r in &panel.items {
                    let y = ((r.1[1] + r.1[3]) / 2.) as f64;
                    assert_eq!(field.sample(62., y), bare.sample(62., y));
                }
            }
        }
    }
    #[test]
    fn header_keeps_last_name_between_icons() {
        let mut state = Background::new().unwrap();
        state.title = "Example".into();
        let groups = awl_core::home_dock::Groups {
            status_enabled: true,
            ..Default::default()
        };
        let mut view = groups.layout(58.5, 300., 1., &[]).unwrap();
        state.place(&mut view, 1600., 0.);
        assert_eq!(view.background.as_ref().unwrap().title, "Example");
        view.hovered = None;
        state.place(&mut view, 1600., 0.);
        assert_eq!(view.background.as_ref().unwrap().title, "Example");
    }
    #[test]
    fn release_capture_notification_keeps_disclosure_open() {
        let mut state = Background::new().unwrap();
        state.open = true;
        state.growth.target(1.);
        assert!(!state.cancel_press(false));
        assert!(state.open);
        assert!(state.cancel_press(true));
        assert!(!state.open);
    }
    #[test]
    fn restored_foreground_is_baseline_not_a_dismissal() {
        let mut state = Background::new().unwrap();
        state.open = true;
        assert!(!state.observe_focus(None));
        assert!(!state.observe_focus(Some(12)));
        assert!(state.open);
        assert!(!state.observe_focus(Some(12)));
        assert!(state.observe_focus(Some(13)));
        assert!(!state.open);
    }
    #[test]
    fn closed_and_growing_panel_keeps_valid_field_at_all_dpis() {
        let config = awl_config::Config::load(None).unwrap();
        for height in [300., 600., 900., 1080.] {
            for scale in [1., 1.25, 1.5, 2.] {
                let state = awl_core::home_dock::Groups {
                    status_enabled: true,
                    background_enabled: true,
                    ..Default::default()
                };
                let layout = state.layout(58.5, height, scale as f32, &[]).unwrap();
                for count in [0, 3, 40, 511] {
                    for progress in [0., 0.001, 0.01, 0.5, 1.] {
                        let panel = Panel::fit(&layout, 1600. * scale as f32, count, 0, progress);
                        let mut sections = super::super::hover_detail::sections(
                            &config,
                            1600.,
                            height as f64,
                            &super::super::hover_detail::Detail::default(),
                        )
                        .unwrap();
                        let section = sections.iter_mut().find(|s| s.id == ID).unwrap();
                        configure(section, &panel, scale);
                        assert!(section.to - section.from >= 2.);
                        awl_core::BorderField::new(
                            1600.,
                            height as f64,
                            config.border_spec(1600., height as f64).unwrap(),
                        )
                        .unwrap()
                        .with_sections(sections, config.frame.merge_blend_radius)
                        .unwrap();
                    }
                }
            }
        }
    }
}
impl Background {
    pub fn observe_focus(&mut self, external: Option<usize>) -> bool {
        if !self.open {
            return false;
        }
        if let Some(foreground) = external {
            if self.focus.is_some_and(|old| old != foreground) {
                self.open = false;
                self.growth.target(0.);
                return true;
            }
            self.focus = Some(foreground);
        }
        false
    }
    /// A normal mouse-up releases capture too. Only cancel an unfinished press.
    pub fn cancel_press(&mut self, pressed: bool) -> bool {
        if self.open && pressed {
            self.open = false;
            self.growth.target(0.);
            true
        } else {
            false
        }
    }
    pub fn new() -> std::io::Result<Self> {
        Ok(Self {
            title: "Background apps".into(),
            focus: None,
            open: false,
            page: 0,
            growth: Ease::spring(0., 0.18),
            apps: Vec::new(),
            worker: awl_platform::dock::Icons::new()?,
            revision: 0,
            icons: Vec::new(),
            closing: None,
        })
    }
    pub fn refresh(&mut self) -> Result<(), awl_platform::NativeError> {
        self.apps = awl_platform::background::programs()?;
        self.icons = self
            .apps
            .iter()
            .map(|_| awl_render::DockIcon {
                pixels: awl_platform::dock::generic(32, 0xffffff),
                size: 32,
                active: false,
                running: true,
            })
            .collect();
        self.revision = self.worker.submit(
            self.apps
                .iter()
                .map(|app| awl_platform::dock::Request {
                    window: 0,
                    minimized: false,
                    pid: app.pid,
                    born: app.born,
                    pinned_path: Some(app.path.clone()),
                    size: 32,
                    theme: 0xffffff,
                })
                .collect(),
        );
        Ok(())
    }
    /// Close an app without holding up Awl; the thread wakes the loop when
    /// the app is gone. One at a time.
    pub fn close(&mut self, index: usize) {
        let Some(app) = self.apps.get(index).filter(|_| self.closing.is_none()).cloned() else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let wake = awl_platform::current_thread();
        std::thread::spawn(move || {
            let _ = tx.send(awl_platform::background::close_program(&app));
            awl_platform::wake_thread(wake);
        });
        self.closing = Some(rx);
    }
    /// How the close ended, once; the list is read again.
    pub fn take_closed(&mut self) -> Option<awl_platform::background::Closed> {
        let closed = self.closing.as_ref()?.try_recv().ok()?;
        self.closing = None;
        if self.open {
            let _ = self.refresh();
        }
        Some(closed)
    }
    pub fn toggle(&mut self) -> Result<(), awl_platform::NativeError> {
        if !self.open {
            self.refresh()?;
            self.page = 0;
        }
        self.open = !self.open;
        // Capture release can restore foreground asynchronously; establish the
        // first external foreground as baseline, as the power menu does.
        self.focus = None;
        self.growth.target(if self.open { 1. } else { 0. });
        Ok(())
    }
    pub fn ready(&mut self) -> bool {
        if let Some((version, icons)) = self.worker.take() {
            if version == self.revision {
                self.icons = icons
                    .into_iter()
                    .map(|i| awl_render::DockIcon {
                        pixels: i.pixels,
                        size: 32,
                        active: false,
                        running: true,
                    })
                    .collect();
                return true;
            }
        }
        false
    }
    pub fn place(&mut self, view: &mut Layout, width: f32, dt: f64) -> bool {
        self.growth.advance(dt);
        let mut panel = Panel::fit(view, width, self.apps.len(), self.page, self.growth.value);
        if let Some(awl_core::home_dock::Hit::BackgroundApp(index)) = view.hovered {
            self.title = self
                .apps
                .get(index)
                .map(|app| app.name.clone())
                .unwrap_or_default();
        }
        panel.title = if panel.grid {
            self.title.clone()
        } else {
            String::new()
        };
        self.page = panel.page;
        view.background = Some(panel);
        self.growth.active()
    }
}
