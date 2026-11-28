//! One runtime hover detail per monitor, using the existing section field and B4 drag.
use awl_core::{
    Edge, Section,
    home_dock::Hit,
    system_status::{Battery, Radio, Snapshot, Wifi},
    ui_motion::Ease,
};
pub const ID: &str = "__awl_hover";
pub const DEPTH: f64 = 260.;
pub const HEIGHT: f64 = 44.;
pub const DWELL_SECONDS: f64 = 0.2;
pub struct Detail {
    candidate: Option<(Hit, u64)>,
    pub deadline: Option<f64>,
    pub shown: Option<Hit>,
    pub text: String,
    pub y: f64,
    pub growth: Ease,
    pub depth: f64,
    measured_text: String,
    fitted_text: String,
}
impl Default for Detail {
    fn default() -> Self {
        Self {
            candidate: None,
            deadline: None,
            shown: None,
            text: String::new(),
            y: 120.,
            growth: Ease::new(0., 0.18),
            depth: DEPTH,
            measured_text: String::new(),
            fitted_text: String::new(),
        }
    }
}
impl Detail {
    pub fn fit(
        &mut self,
        renderer: &awl_render::Renderer,
        rail: f64,
        width: f64,
    ) -> Result<(), awl_platform::NativeError> {
        if self.measured_text != self.text {
            let available = (DEPTH.min(width) - rail - 20.).max(1.);
            let (text, measured) = renderer.fit_detail_text(&self.text, available as f32)?;
            self.fitted_text = text;
            self.measured_text = self.text.clone();
            self.depth = (rail + 20. + f64::from(measured)).min(DEPTH.min(width));
        }
        Ok(())
    }
    pub fn active_depth(&self, maximum: f64) -> f64 {
        self.depth.min(maximum) * f64::from(self.growth.value)
    }
    pub fn drag_pose(
        mut pose: awl_core::drag::FreeSection,
        rail: f64,
    ) -> awl_core::drag::FreeSection {
        // The attached section includes the border rail; a detached detail
        // carries only its visible text body and its padding.
        let inset = rail.min((pose.size[0] - 2.).max(0.));
        pose.center[0] += inset / 2.;
        pose.size[0] -= inset;
        pose
    }
    pub fn observe(&mut self, hit: Option<Hit>, revision: u64, now: f64, keep: bool) -> bool {
        let key = match hit {
            Some(Hit::App(slot) | Hit::CategoryApp(_, slot)) => Some((Hit::App(slot), revision)),

            Some(Hit::BackgroundApp(i)) => Some((Hit::BackgroundApp(i), revision)),
            Some(Hit::Status(i)) => Some((Hit::Status(i), 0)),
            _ => None,
        };
        if key.is_none() && keep {
            return false;
        }
        if key == self.candidate {
            return false;
        }
        self.candidate = key;
        self.deadline = key.map(|_| now + DWELL_SECONDS);
        self.growth.target(0.);
        true
    }
    pub fn ready(&mut self, now: f64) -> Option<Hit> {
        if !self.deadline.is_some_and(|deadline| now >= deadline) {
            return None;
        }
        self.deadline = None;
        let hit = self.candidate?.0;
        self.shown = Some(hit);
        self.growth.target(1.);
        Some(hit)
    }
}
pub fn compact(text: &str) -> String {
    let clean: String = text.chars().filter(|c| !c.is_control()).collect();
    if clean.chars().count() > 27 {
        clean.chars().take(26).chain(['…']).collect()
    } else {
        clean
    }
}
pub fn status_text(index: usize, state: &Snapshot) -> String {
    match index {
        0 => {
            let label = match state.wifi {
                Wifi::Unknown => "Wi-Fi unavailable",
                Wifi::Off => "Wi-Fi off",
                Wifi::Disconnected => "Wi-Fi disconnected",
                Wifi::Local => "No internet",
                Wifi::Constrained => "Limited internet",
                Wifi::Internet => "Internet connected",
            };
            if matches!(state.wifi, Wifi::Local | Wifi::Constrained | Wifi::Internet) {
                if let Some(network) = &state.network {
                    return format!("{network} · {label}");
                }
            }
            label.into()
        }
        1 => match state.bluetooth {
            Radio::Unknown => "Bluetooth unavailable",
            Radio::Off => "Bluetooth off",
            Radio::On => "Bluetooth on",
        }
        .into(),
        _ => {
            let mode = match state.battery {
                Battery::Unknown => "Battery unavailable",
                Battery::Absent => "No battery",
                Battery::Charging => "Charging",
                Battery::PluggedIn => "Plugged in",
                Battery::Discharging => "On battery",
                Battery::Idle => "Battery idle",
            };
            state
                .charge
                .map_or_else(|| mode.into(), |p| format!("{p}% · {mode}"))
        }
    }
}
pub fn sections(
    c: &awl_config::Config,
    w: f64,
    h: f64,
    detail: &Detail,
) -> Result<Vec<Section>, Box<dyn std::error::Error>> {
    let mut sections = super::power_section::sections(c, w, h)?;
    if c.home_dock {
        if sections.len() + 5 > 32 {
            return Err("Hover detail requires one of the existing 32 section slots".into());
        }
        sections.insert(
            sections.len() - 1,
            Section {
                id: super::background::ID.into(),
                edge: Edge::Left,
                from: 12.,
                to: (h - 12.).max(13.),
                depth: 400f64.min(w),
                corner_radius: 16.,
                label: String::new(),
            },
        );
        sections.insert(
            sections.len() - 2,
            Section {
                id: super::background::TITLE_ID.into(),
                edge: Edge::Left,
                from: 12.,
                to: 44.,
                depth: 400f64.min(w),
                corner_radius: 12.,
                label: String::new(),
            },
        );
        sections.insert(sections.len() - 3, awl_core::app_search::section(w, h));
        sections.insert(
            sections.len() - 3,
            awl_core::quick_controls::Panel::section(w, h),
        );
        let y = detail.y.clamp(8. + HEIGHT / 2., h - 8. - HEIGHT / 2.);
        let index = sections.len() - 1;
        sections.insert(
            index,
            Section {
                id: ID.into(),
                edge: Edge::Left,
                from: y - HEIGHT / 2.,
                to: y + HEIGHT / 2.,
                depth: DEPTH.min(w),
                corner_radius: 12.,
                label: if detail.growth.value > 0. {
                    if detail.measured_text == detail.text {
                        detail.fitted_text.clone()
                    } else {
                        compact(&detail.text)
                    }
                } else {
                    String::new()
                },
            },
        );
    }
    Ok(sections)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn background_detail_uses_same_dwell_and_closes_on_leave() {
        let mut detail = Detail::default();
        detail.observe(Some(Hit::BackgroundApp(0)), 1, 0., false);
        assert_eq!(detail.ready(0.199), None);
        assert_eq!(detail.ready(0.2), Some(Hit::BackgroundApp(0)));
        detail.growth.advance(0.5);
        detail.observe(None, 1, 0.8, false);
        detail.growth.advance(0.5);
        assert_eq!(detail.growth.value, 0.);
    }
    #[test]
    fn dwell_retargets_cancels_and_fires_once_without_idle_animation() {
        let mut d = Detail::default();
        assert!(d.observe(Some(Hit::App(1)), 1, 0., false));
        assert!(!d.growth.active());
        assert_eq!(d.ready(0.1999), None);
        assert_eq!(d.ready(0.2), Some(Hit::App(1)));
        assert_eq!(d.ready(1.), None);
        assert!(!d.observe(None, 1, 1., true));
        assert!(d.observe(Some(Hit::App(1)), 2, 1., false));
        assert_eq!(d.ready(1.1999), None);
        assert!(d.observe(Some(Hit::Status(2)), 2, 1.5, false));
        assert_eq!(d.ready(1.6999), None);
        assert!(d.observe(None, 2, 1.7, false));
        assert_eq!(d.ready(3.), None);
        d.growth.advance(1.);
        assert!(!d.growth.active());
    }
    #[test]
    fn panel_clamps_grows_and_shared_drag_snaps_home() {
        let c = awl_config::Config::load(None).unwrap();
        let mut d = Detail::default();
        for y in [-100., 120., 1000.] {
            d.y = y;
            let sections = sections(&c, 640., 480., &d).unwrap();
            let i = sections.len() - 2;
            assert!(sections[i].from >= 8. && sections[i].to <= 472.);
            assert_eq!(sections[i].to - sections[i].from, HEIGHT);
        }
        d.y = 120.;
        d.text = "Synthetic app".into();
        d.observe(Some(Hit::App(0)), 0, 0., false);
        d.ready(0.2);
        assert!(d.growth.advance(0.09));
        assert!(d.growth.value > 0. && d.growth.value < 1.);
        d.growth.advance(0.2);
        assert_eq!(d.growth.value, 1.);
        let sections = sections(&c, 640., 480., &d).unwrap();
        let i = sections.len() - 2;
        let field = awl_core::BorderField::new(640., 480., c.border_spec(640., 480.).unwrap())
            .unwrap()
            .with_sections(sections, c.frame.merge_blend_radius)
            .unwrap();
        let (_, pose) = field.section_at(180., 120., 0.).unwrap();
        let mut drag = awl_core::drag::SectionDrag::new(i + 2);
        drag.press(i, [180., 120.], pose);
        assert!(drag.move_to([280., 220.], 6.));
        assert!(drag.apply(field.clone()).unwrap().sample(280., 220.) < 0.);
        drag.return_home(i);
        for _ in 0..90 {
            drag.advance(1. / 60.);
        }
        assert!(drag.free[i].is_none());
        d.observe(None, 0, 1., false);
        d.growth.advance(0.2);
        assert_eq!(d.growth.value, 0.);
        assert!(!d.growth.active());
    }
    #[test]
    fn status_text_never_invents_network_or_charge_and_is_bounded() {
        let mut s = Snapshot::default();
        assert_eq!(status_text(0, &s), "Wi-Fi unavailable");
        assert_eq!(status_text(2, &s), "Battery unavailable");
        s.wifi = Wifi::Local;
        s.network = Some("Fixture network".into());
        assert_eq!(status_text(0, &s), "Fixture network · No internet");
        s.battery = Battery::Charging;
        s.charge = Some(64);
        assert_eq!(status_text(2, &s), "64% · Charging");
        assert!(compact(&"X".repeat(80)).chars().count() <= 27);
    }
}

#[cfg(test)]
mod native_tests {
    use super::*;
    use awl_core::{BorderField, FrameGeometry, Rect, drag::SectionDrag};
    fn field(c: &awl_config::Config, d: &Detail, drag: &SectionDrag) -> BorderField {
        let sections = sections(c, 640., 480., d).unwrap();
        let depths: Vec<_> = sections
            .iter()
            .map(|s| {
                if s.id == ID {
                    d.active_depth(s.depth)
                } else if s.id == crate::power_section::ID {
                    0.
                } else {
                    s.depth
                }
            })
            .collect();
        drag.apply(
            BorderField::new(640., 480., c.border_spec(640., 480.).unwrap())
                .unwrap()
                .with_sections(sections, c.frame.merge_blend_radius)
                .unwrap()
                .with_section_depths(&depths)
                .unwrap(),
        )
        .unwrap()
    }
    #[test]
    #[ignore = "native synthetic hover growth/drag/text and marked idle; no app names or SSIDs"]
    fn native_detail_growth_drag_and_idle() {
        let _apartment = awl_platform::Apartment::new().unwrap();
        awl_platform::register_class().unwrap();
        let c = awl_config::Config::load(None).unwrap();
        let b = Rect {
            x: 0,
            y: 0,
            width: 640,
            height: 480,
        };
        let overlay = awl_platform::Overlay::new(awl_platform::Monitor {
            name: "Awl synthetic hover detail".into(),
            bounds: b,
            work: b,
        })
        .unwrap();
        let mut d = Detail::default();
        d.y = 180.;
        d.text = "Fixture network · No internet".into();
        let count = sections(&c, 640., 480., &d).unwrap().len();
        let i = count - 2;
        let mut drag = SectionDrag::new(count);
        let initial = field(&c, &d, &drag);
        let frame = FrameGeometry::from_field(b, 96, &initial).unwrap();
        let old = BorderField::new(640., 480., c.border_spec(640., 480.).unwrap())
            .unwrap()
            .with_sections(
                crate::power_section::sections(&c, 640., 480.).unwrap(),
                c.frame.merge_blend_radius,
            )
            .unwrap();
        let old_frame = FrameGeometry::from_field(b, 96, &old).unwrap();
        let bytes = |f: &FrameGeometry| {
            f.strips
                .iter()
                .map(|r| r.width as u64 * r.height as u64 * 4)
                .sum::<u64>()
        };
        println!(
            "hover_plane_bytes_before={} after={} rectangles={:?}",
            bytes(&old_frame),
            bytes(&frame),
            frame.strips
        );
        let mut renderer = awl_render::Renderer::new().unwrap();
        assert!(renderer.gpu_active());
        renderer.frame_underlay = true;
        d.fit(
            &renderer,
            c.frame
                .border_left_thickness
                .unwrap_or(c.frame.border_thickness),
            640.,
        )
        .unwrap();
        let (_, narrow) = renderer.fit_detail_text("iii", 180.).unwrap();
        let (_, wide) = renderer.fit_detail_text("WWW", 180.).unwrap();
        assert!(
            wide > narrow,
            "fit must use glyph widths, not character count"
        );
        let (truncated, fitted) = renderer.fit_detail_text(&"W".repeat(80), 180.).unwrap();
        assert!(fitted <= 180. && truncated.ends_with('\u{2026}'));
        let color = [8. / 255., 8. / 255., 8. / 255., 1.];
        let mut scene = renderer
            .attach_field(
                overlay.hwnd,
                &frame,
                &initial.shader_snapshot(b, 96).unwrap(),
                color,
            )
            .unwrap();
        let ids = scene.surface_ids();
        d.observe(Some(Hit::Status(0)), 0, 0., false);
        assert_eq!(d.ready(0.199), None);
        d.ready(0.2);
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/hover-detail-review");
        std::fs::create_dir_all(&out).unwrap();
        for n in 0..12 {
            d.growth.advance(1. / 60.);
            let f = field(&c, &d, &drag);
            let snapshot = f.shader_snapshot(b, 96).unwrap();
            renderer
                .update_scene(&mut scene, &frame, &snapshot, color)
                .unwrap();
            assert_eq!(scene.surface_ids(), ids);
            if n == 2 || n == 11 {
                renderer
                    .export_shader_frame(
                        &frame,
                        &snapshot,
                        color,
                        &out.join(format!("grow-{n}.bgra")),
                    )
                    .unwrap();
            }
        }
        assert!(!d.growth.active());
        assert_eq!(renderer.scene_rebuilds, 0);
        assert_eq!(renderer.empty_content_commits, 0);
        let f = field(&c, &d, &drag);
        let (hit, pose) = f.section_at(180., 180., 0.).unwrap();
        assert_eq!(hit, i);
        let pose = Detail::drag_pose(
            pose,
            c.frame
                .border_left_thickness
                .unwrap_or(c.frame.border_thickness),
        );
        drag.press(i, [180., 180.], pose);
        assert!(drag.move_to([260., 240.], 6.));
        drag.release(20.);
        let moved = field(&c, &d, &drag);
        assert!(moved.sample(260., 240.) < 0.);
        let moved_frame = moved.motion_frame(b, 96, &frame.strips).unwrap();
        renderer
            .update_scene(
                &mut scene,
                &moved_frame,
                &moved.shader_snapshot(b, 96).unwrap(),
                color,
            )
            .unwrap();
        renderer
            .export_shader_frame(
                &moved_frame,
                &moved.shader_snapshot(b, 96).unwrap(),
                color,
                &out.join("detached.bgra"),
            )
            .unwrap();
        let free_ids = scene.surface_ids();
        for step in 0..24 {
            let mut moved_drag = SectionDrag::new(count);
            moved_drag.free[i] = Some(awl_core::drag::FreeSection {
                center: [210. + step as f64, 230.],
                size: pose.size,
            });
            let f = field(&c, &d, &moved_drag);
            let motion = f.motion_frame(b, 96, &frame.strips).unwrap();
            renderer
                .update_scene(
                    &mut scene,
                    &motion,
                    &f.shader_snapshot(b, 96).unwrap(),
                    color,
                )
                .unwrap();
            assert_eq!(scene.surface_ids(), free_ids);
        }
        drag.return_home(i);
        for _ in 0..90 {
            drag.advance(1. / 60.);
        }
        assert!(drag.free[i].is_none());
        d.observe(None, 0, 1., false);
        for _ in 0..12 {
            d.growth.advance(1. / 60.);
            let f = field(&c, &d, &drag);
            renderer
                .update_scene(
                    &mut scene,
                    &frame,
                    &f.shader_snapshot(b, 96).unwrap(),
                    color,
                )
                .unwrap();
        }
        assert!(!d.growth.active());
        assert_eq!(d.growth.value, 0.);
        assert_eq!(renderer.empty_content_commits, 0);
        let before = (renderer.presents, renderer.commits);
        println!(
            "HOVER_IDLE_BEGIN presents={} commits={} attached_rebuilds=0 empty_commits=0",
            before.0, before.1
        );
        std::thread::sleep(std::time::Duration::from_secs(10));
        assert_eq!(before, (renderer.presents, renderer.commits));
        println!(
            "HOVER_IDLE_END presents={} commits={} drag_surface_ids_stable=true",
            renderer.presents, renderer.commits
        );
    }
}
