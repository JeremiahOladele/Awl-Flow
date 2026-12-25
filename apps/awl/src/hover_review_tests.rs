//! Owner-requested measurements and synthetic review using production geometry/rendering.
use super::*;
use awl_core::{
    home_dock::{Category as C, Groups, Hit},
    ui_motion::DockMotion,
};
#[test]
fn compact_shell_layout_keeps_scaled_input_and_motion_aligned() {
    let c = Config::load(None).unwrap();
    for dpi in [96, 120, 144, 192] {
        for height in [480, 600, 900, 1080] {
            let scale = dpi as f32 / 96.;
            let b = Rect {
                x: 0,
                y: 0,
                width: (800. * scale) as i32,
                height: (height as f32 * scale) as i32,
            };
            let state = Groups::default();
            let target = home_layout(&c, &state, b, dpi, &[C::Home]).unwrap();
            if let Some(logo) = target.logo {
                assert!((logo[2] - logo[0] - 35. * scale).abs() < 0.01);
                assert_eq!(
                    target.hit((logo[0] + logo[2]) / 2., (logo[1] + logo[3]) / 2.),
                    Some(Hit::Logo)
                );
            }
            assert!(
                (target.tabs[0].header[2] - target.tabs[0].header[0] - 28. * scale).abs() < 0.01
            );
            assert_eq!(target.clock.is_some(), c.clock_enabled && height >= 560);
            let mut motion = DockMotion::default();
            let (view, active) = motion.update(target, 1.);
            assert!(!active);
            let r = view.tabs[0].header;
            assert_eq!(
                view.hit((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.),
                Some(Hit::Home)
            );
        }
    }
}
/// AWL_160 (2.2.1): with every section the running app reserves, all closed,
/// the string of lights is whole at the thinnest, bundled and default border.
#[test]
fn c2_closed_live_sections_hide_no_lights() {
    let mut c = Config::load(None).unwrap();
    for outset in [6., 12., 26., 48.] {
        set_outset(&mut c, outset);
        for (w, h, dpi) in [(1600, 900, 96), (1920, 1080, 120), (3840, 2160, 144)] {
            let s = f64::from(dpi) / 96.;
            let (wf, hf) = (f64::from(w) / s, f64::from(h) / s);
            let b = Rect { x: 0, y: 0, width: w, height: h };
            let mut nominal = hover_detail::sections(&c, wf, hf, &hover_detail::Detail::default()).unwrap();
            system_drawer::reserve(&mut nominal, wf, hf, 0.);
            awl_core::performance::reserve(&mut nominal, wf, hf);
            awl_core::capture::reserve(&mut nominal);
            awl_core::status_window::reserve(&mut nominal, wf, hf);
            awl_core::island::reserve(&mut nominal, awl_core::island::H / 2.);
            awl_core::core_extension::reserve(&mut nominal, &[]);
            let depths = vec![0.; nominal.len()];
            let count = |sections: Vec<awl_core::Section>, depths: &[f64]| {
                let f = BorderField::new(wf, hf, c.border_spec(wf, hf).unwrap())
                    .unwrap()
                    .with_sections(sections, c.frame.merge_blend_radius)
                    .unwrap()
                    .with_section_depths(depths)
                    .unwrap();
                awl_core::festive::lights(&f.shader_snapshot(b, dpi).unwrap(), 0).len()
            };
            let whole = count(Vec::new(), &[]);
            assert!(whole > 40, "{whole}");
            assert_eq!(count(nominal, &depths), whole, "{w}x{h}@{dpi} outset {outset}");
        }
    }
}
/// AWL_160 C4: the lights and hat draw in season only; with festive off the
/// frame is byte-identical to one drawn before it was ever set. Previews of
/// the whole border, and with the top panel open (synthetic content only).
#[test]
fn c4_festive_border_exports() {
    let _apartment = Apartment::new().unwrap();
    let c = Config::load(Some(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../config/awl.toml"))).unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active(), "{:?}", renderer.gpu_failure());
    renderer.frame_underlay = true;
    renderer.border_opacity = 0.9;
    renderer.logo = Some(awl_render::DockIcon {
        pixels: awl_platform::image::decode(include_bytes!("../../../assets/awl-mark.png"), 48, 48)
            .unwrap()
            .into(),
        size: 48,
        active: false,
        running: false,
    });
    let festive = awl_core::festive::state(true, 12, 25, 7);
    // 2.2.1: "thin" is the owner's own Border outset, the slider's smallest.
    let mut c = c;
    for (name, w, h, dpi, open, outset) in [
        ("96", 1600, 900, 96, false, 12.),
        ("144", 1920, 1080, 144, false, 12.),
        ("open", 1600, 900, 96, true, 12.),
        ("thin", 1600, 900, 96, false, 6.),
        ("default", 1600, 900, 96, false, 26.),
    ] {
        set_outset(&mut c, outset);
        let b = Rect { x: 0, y: 0, width: w, height: h };
        let s = f64::from(dpi) / 96.;
        let (wf, hf) = (f64::from(w) / s, f64::from(h) / s);
        let layout = home_layout(&c, &Groups::default(), b, dpi, &[C::Home, C::Music]).unwrap();
        renderer.home_dock = Some(DockMotion::default().update(layout, 1.).0);
        let section = awl_core::performance::section(wf, hf);
        let depth = if open { section.depth } else { 0. };
        let field = BorderField::new(wf, hf, c.border_spec(wf, hf).unwrap())
            .unwrap()
            .with_sections(vec![section], c.frame.merge_blend_radius)
            .unwrap()
            .with_section_depths(&[depth])
            .unwrap();
        let frame = FrameGeometry::from_field(b, dpi, &field).unwrap();
        let snapshot = field.shader_snapshot(b, dpi).unwrap();
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../target/festive-{name}.bgra"));
        let mut export = |f| {
            renderer.festive = f;
            renderer.export_shader_frame(&frame, &snapshot, c.color().unwrap(), &out).unwrap();
            std::fs::read(&out).unwrap()
        };
        let before = export(None);
        let on = export(festive);
        assert_ne!(before, on);
        // Lights along the top, right and bottom borders.
        let px = |x: usize, y: usize| (y * w as usize + x) * 4;
        let differs = |xs: std::ops::Range<usize>, ys: std::ops::Range<usize>| {
            ys.flat_map(|y| xs.clone().map(move |x| (x, y)))
                .filter(|&(x, y)| before[px(x, y)..][..4] != on[px(x, y)..][..4])
                .count()
        };
        let (wu, hu) = (w as usize, h as usize);
        for (edge, n) in [
            ("top", differs(100..wu - 100, 0..6)),
            ("bottom", differs(100..wu - 100, hu - 6..hu)),
            ("right", differs(wu - 6..wu, 100..hu - 100)),
        ] {
            assert!(n > 100, "{name} {edge}: {n}");
        }
        assert_eq!(before, export(None), "nothing left once off");
        std::fs::write(&out, on).unwrap();
    }
}
#[test]
#[ignore = "native scene texture accounting at requested physical resolutions and DPIs"]
fn hover_scene_texture_totals() {
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let c = Config::load(None).unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active(), "{:?}", renderer.gpu_failure());
    renderer.frame_underlay = true;
    let mut rows = String::from(
        "width,height,dpi,swapchain_buffers,label_textures,total_scene_bytes,detached_both_total_bytes\n",
    );
    for (w, h) in [(1920, 1080), (3840, 2160)] {
        for dpi in [96u32, 120, 144] {
            let scale = dpi as f64 / 96.;
            let b = Rect {
                x: 0,
                y: 0,
                width: w,
                height: h,
            };
            let overlay = Overlay::new(awl_platform::Monitor {
                name: "Awl synthetic texture accounting".into(),
                bounds: b,
                work: b,
            })
            .unwrap();
            let d = hover_detail::Detail::default();
            let sections =
                hover_detail::sections(&c, w as f64 / scale, h as f64 / scale, &d).unwrap();
            let count = sections.len();
            let depths = sections
                .iter()
                .map(|s| {
                    if s.id == hover_detail::ID || s.id == power_section::ID {
                        0.
                    } else {
                        s.depth
                    }
                })
                .collect::<Vec<_>>();
            let f = BorderField::new(
                w as f64 / scale,
                h as f64 / scale,
                c.border_spec(w as f64 / scale, h as f64 / scale).unwrap(),
            )
            .unwrap()
            .with_sections(sections, c.frame.merge_blend_radius)
            .unwrap()
            .with_section_depths(&depths)
            .unwrap();
            let frame = FrameGeometry::from_field(b, dpi, &f).unwrap();
            let scene = renderer
                .attach_field(
                    overlay.hwnd,
                    &frame,
                    &f.shader_snapshot(b, dpi).unwrap(),
                    c.color().unwrap(),
                )
                .unwrap();
            let buffers = scene.pixel_buffer_bytes;
            let labels = scene.label_texture_bytes;
            assert_eq!(buffers, 2 * labels);
            renderer.release_scene(scene);
            let detached = f
                .with_free_section(
                    count - 2,
                    [500. / scale, 400. / scale],
                    [hover_detail::DEPTH, hover_detail::HEIGHT],
                )
                .unwrap()
                .with_free_section(
                    count - 1,
                    [800. / scale, 600. / scale],
                    [power_section::DEPTH, 74.],
                )
                .unwrap();
            let free_frame = detached.motion_frame(b, dpi, &frame.strips).unwrap();
            let free_scene = renderer
                .attach_field(
                    overlay.hwnd,
                    &free_frame,
                    &detached.shader_snapshot(b, dpi).unwrap(),
                    c.color().unwrap(),
                )
                .unwrap();
            let free_total = free_scene.pixel_buffer_bytes + free_scene.label_texture_bytes;
            renderer.release_scene(free_scene);
            let row = format!(
                "{w},{h},{dpi},{buffers},{labels},{},{free_total}\n",
                buffers + labels
            );
            print!("MEMORY {row}");
            rows.push_str(&row);
        }
    }
    std::fs::write(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/hover-final-memory.csv"),
        rows,
    )
    .unwrap();
}
#[test]
#[ignore = "synthetic adjacent-hover frames and app/status-aligned detail growth; no personal content"]
fn hover_owner_review_exports() {
    let _apartment = Apartment::new().unwrap();
    let c = Config::load(None).unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active(), "{:?}", renderer.gpu_failure());
    renderer.frame_underlay = true;
    renderer.dock_icons = (0..2)
        .map(|_| awl_render::DockIcon {
            pixels: vec![180u8; 32 * 32 * 4].into(),
            size: 32,
            active: false,
            running: true,
        })
        .collect();
    let b = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 600,
    };
    let cats = [C::Home, C::Music];
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/hover-final-review");
    std::fs::create_dir_all(&out).unwrap();
    let mut state = Groups::default();
    state.status_enabled = true;
    let mut motion = DockMotion::default();
    state.hovered = Some(Hit::Home);
    motion.update(state.layout(58.5, 600., 1., &cats).unwrap(), 0.5);
    state.hovered = Some(Hit::Section(C::Music));
    let mut peak = 35.0f32;
    for n in 0..13 {
        let (layout, active) = motion.update(
            state.layout(58.5, 600., 1., &cats).unwrap(),
            if n == 0 { 0. } else { 1. / 60. },
        );
        let r = layout.hover_mark.unwrap().rect;
        peak = peak.max(r[3] - r[1]);
        if [0, 2, 4, 12].contains(&n) {
            let d = hover_detail::Detail::default();
            let sections = hover_detail::sections(&c, 640., 600., &d).unwrap();
            let depths = vec![0.; sections.len()];
            let f = BorderField::new(640., 600., c.border_spec(640., 600.).unwrap())
                .unwrap()
                .with_sections(sections, c.frame.merge_blend_radius)
                .unwrap()
                .with_section_depths(&depths)
                .unwrap();
            let frame = FrameGeometry::from_field(b, 96, &f).unwrap();
            renderer.home_dock = Some(layout);
            renderer
                .export_shader_frame(
                    &frame,
                    &f.shader_snapshot(b, 96).unwrap(),
                    c.color().unwrap(),
                    &out.join(format!("stretch-{n}.bgra")),
                )
                .unwrap();
        }
        if n == 12 {
            assert!(!active);
        }
    }
    assert!(peak > 35. * 1.35);
    println!(
        "adjacent_peak_height={peak} ratio={} settle_ms=200",
        peak / 35.
    );
    for (name, hit, text) in [
        ("app", Hit::App(0), "Fixture Editor"),
        ("status", Hit::Status(0), "Fixture Wi-Fi: no internet"),
    ] {
        state.selected = Some(C::Home);
        state.hovered = Some(hit);
        let mut motion = DockMotion::default();
        let (layout, _) = motion.update(state.layout(58.5, 600., 1., &cats).unwrap(), 0.5);
        let r = layout.hover_rect().unwrap();
        let mut d = hover_detail::Detail::default();
        d.y = (r[1] + r[3]) as f64 / 2.;
        d.text = text.into();
        d.fit(
            &renderer,
            c.frame
                .border_left_thickness
                .unwrap_or(c.frame.border_thickness),
            640.,
        )
        .unwrap();
        d.observe(Some(hit), 0, 0., false);
        assert_eq!(d.ready(0.199), None);
        d.ready(0.2);
        for n in 0..12 {
            d.growth.advance(1. / 60.);
            if [2, 11].contains(&n) {
                let sections = hover_detail::sections(&c, 640., 600., &d).unwrap();
                let depths = sections
                    .iter()
                    .map(|s| {
                        if s.id == hover_detail::ID {
                            d.active_depth(s.depth)
                        } else {
                            0.
                        }
                    })
                    .collect::<Vec<_>>();
                let f = BorderField::new(640., 600., c.border_spec(640., 600.).unwrap())
                    .unwrap()
                    .with_sections(sections, c.frame.merge_blend_radius)
                    .unwrap()
                    .with_section_depths(&depths)
                    .unwrap();
                let frame = FrameGeometry::from_field(b, 96, &f).unwrap();
                renderer.home_dock = Some(layout.clone());
                renderer
                    .export_shader_frame(
                        &frame,
                        &f.shader_snapshot(b, 96).unwrap(),
                        c.color().unwrap(),
                        &out.join(format!("{name}-{n}.bgra")),
                    )
                    .unwrap();
            }
        }
    }
    println!("review_exports=8 synthetic_only=true");
}

#[test]
#[ignore = "synthetic dock-matched status controls and reference clock; no desktop capture"]
fn clock_status_reference_exports() {
    let _apartment = Apartment::new().unwrap();
    let c = Config::load(None).unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active(), "{:?}", renderer.gpu_failure());
    renderer.frame_underlay = true;
    renderer.border_opacity = 0.9;
    renderer.logo = Some(awl_render::DockIcon {
        pixels: awl_platform::image::decode(include_bytes!("../../../assets/awl-mark.png"), 48, 48)
            .unwrap()
            .into(),
        size: 48,
        active: false,
        running: false,
    });
    renderer.dock_icons = (0..2)
        .map(|_| awl_render::DockIcon {
            pixels: vec![180u8; 32 * 32 * 4].into(),
            size: 32,
            active: false,
            running: true,
        })
        .collect();
    for height in [600, 900, 1080] {
        let b = Rect {
            x: 0,
            y: 0,
            width: 640,
            height,
        };
        let mut state = Groups::default();
        state.status_enabled = true;
        state.selected = Some(C::Home);
        let mut motion = DockMotion::default();
        let (mut layout, active) = motion.update(
            home_layout(&c, &state, b, 96, &[C::Home, C::Music]).unwrap(),
            0.5,
        );
        assert!(!active);
        layout.clock_time = Some(awl_core::system_status::Clock {
            weekday: 0,
            day: 11,
            hour: 23,
            minute: 2,
        });
        layout.status_values = awl_core::system_status::Snapshot {
            wifi: awl_core::system_status::Wifi::Internet,
            bluetooth: awl_core::system_status::Radio::On,
            battery: awl_core::system_status::Battery::Charging,
            charge: Some(64),
            network: None,
            ..Default::default()
        };
        renderer.home_dock = Some(layout);
        let sections =
            hover_detail::sections(&c, 640., height as f64, &hover_detail::Detail::default())
                .unwrap();
        let depths = vec![0.; sections.len()];
        let f = BorderField::new(
            640.,
            height as f64,
            c.border_spec(640., height as f64).unwrap(),
        )
        .unwrap()
        .with_sections(sections, c.frame.merge_blend_radius)
        .unwrap()
        .with_section_depths(&depths)
        .unwrap();
        let frame = FrameGeometry::from_field(b, 96, &f).unwrap();
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../target/clock-repair-review-{height}.bgra"));
        renderer
            .export_shader_frame(
                &frame,
                &f.shader_snapshot(b, 96).unwrap(),
                c.color().unwrap(),
                &out,
            )
            .unwrap();
    }
    println!(
        "clock_status_reference_exports=3 heights=600,900,1080 date_and_status_synthetic=true"
    );
}

#[test]
#[ignore = "synthetic background panel review; no process enumeration or actions"]
fn background_reference_exports() {
    let _apartment = Apartment::new().unwrap();
    let c = Config::load(None).unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active(), "{:?}", renderer.gpu_failure());
    renderer.frame_underlay = true;
    renderer.dock_icons = (0..2)
        .map(|_| awl_render::DockIcon {
            pixels: vec![180u8; 32 * 32 * 4].into(),
            size: 32,
            active: false,
            running: true,
        })
        .collect();
    for (height, count, label) in [(900, 3, "inline"), (600, 40, "grid"), (300, 511, "paged")] {
        let b = Rect {
            x: 0,
            y: 0,
            width: 640,
            height,
        };
        let mut state = Groups::default();
        state.status_enabled = true;
        state.background_enabled = true;
        state.selected = Some(C::Home);
        let mut motion = DockMotion::default();
        let (mut layout, active) = motion.update(
            state
                .layout(58.5, height as f32, 1., &[C::Home, C::Music])
                .unwrap(),
            0.5,
        );
        assert!(!active);
        layout.clock_time = Some(awl_core::system_status::Clock {
            weekday: 0,
            day: 11,
            hour: 23,
            minute: 2,
        });
        layout.status_values = awl_core::system_status::Snapshot {
            wifi: awl_core::system_status::Wifi::Internet,
            bluetooth: awl_core::system_status::Radio::On,
            battery: awl_core::system_status::Battery::Charging,
            charge: Some(64),
            network: None,
            ..Default::default()
        };
        let mut panel = awl_core::background::Panel::fit(&layout, 640., count, 0, 1.);
        panel.title = "Synthetic background program".into();
        assert_eq!(panel.grid, label != "inline");
        renderer.background_icons = (0..count)
            .map(|_| awl_render::DockIcon {
                pixels: awl_platform::dock::generic(32, 0xffffff),
                size: 32,
                active: false,
                running: true,
            })
            .collect();
        layout.background = Some(panel.clone());
        layout.hovered = Some(Hit::BackgroundApp(0));
        layout.hold = Some((Hit::BackgroundApp(0), 0.65));
        let (layout, _) = DockMotion::default().update(layout, 0.5);
        renderer.home_dock = Some(layout);
        let mut sections =
            hover_detail::sections(&c, 640., height as f64, &hover_detail::Detail::default())
                .unwrap();
        let mut depths = vec![0.; sections.len()];
        let index = sections
            .iter()
            .position(|s| s.id == super::background::ID)
            .unwrap();
        super::background::configure(&mut sections[index], &panel, 1.);
        depths[index] = if panel.grid {
            sections[index].depth
        } else {
            0.
        };
        let header_index = sections
            .iter()
            .position(|s| s.id == super::background::TITLE_ID)
            .unwrap();
        sections[header_index].from = panel.header[1] as f64;
        sections[header_index].to = panel.header[3] as f64;
        sections[header_index].depth = panel.header[2] as f64;
        depths[header_index] = 0.;
        let f = BorderField::new(
            640.,
            height as f64,
            c.border_spec(640., height as f64).unwrap(),
        )
        .unwrap()
        .with_sections(sections, c.frame.merge_blend_radius)
        .unwrap()
        .with_section_depths(&depths)
        .unwrap();
        let frame = FrameGeometry::from_field(b, 96, &f).unwrap();
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../target/background-review-{label}.bgra"));
        renderer
            .export_shader_frame(
                &frame,
                &f.shader_snapshot(b, 96).unwrap(),
                c.color().unwrap(),
                &out,
            )
            .unwrap();
    }
    println!("background_reference_exports=3 inline_grid_paged=true synthetic_only=true");
}

#[test]
#[ignore = "synthetic wallpaper palette and bundled mark review"]
fn wallpaper_theme_reference_exports() {
    let _apartment = Apartment::new().unwrap();
    let c = Config::load(None).unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active(), "{:?}", renderer.gpu_failure());
    renderer.frame_underlay = true;
    let mut sample = vec![170, 170, 225, 255].repeat(80);
    for color in [
        [16, 18, 5, 255],
        [30, 35, 12, 255],
        [50, 65, 20, 255],
        [80, 90, 40, 255],
        [100, 120, 60, 255],
        [200, 210, 180, 255],
        [255, 255, 255, 255],
        [180, 170, 100, 255],
        [120, 110, 90, 255],
    ] {
        sample.extend(color.repeat(12));
    }
    renderer.theme = awl_core::theme::Palette::extract(&sample).unwrap().theme();
    renderer.logo = Some(awl_render::DockIcon {
        pixels: awl_platform::image::decode(include_bytes!("../../../assets/awl-mark.png"), 48, 48)
            .unwrap()
            .into(),
        size: 48,
        active: false,
        running: false,
    });
    renderer.dock_icons = (0..2)
        .map(|_| awl_render::DockIcon {
            pixels: vec![180u8; 32 * 32 * 4].into(),
            size: 32,
            active: false,
            running: true,
        })
        .collect();
    for (height, count, label) in [(900, 3, "inline"), (600, 40, "grid"), (300, 511, "paged")] {
        let b = Rect {
            x: 0,
            y: 0,
            width: 640,
            height,
        };
        let mut state = Groups::default();
        state.status_enabled = true;
        state.background_enabled = true;
        state.selected = Some(C::Home);
        let mut motion = DockMotion::default();
        let (mut layout, active) = motion.update(
            state
                .layout(58.5, height as f32, 1., &[C::Home, C::Music])
                .unwrap(),
            0.5,
        );
        assert!(!active);
        layout.clock_time = Some(awl_core::system_status::Clock {
            weekday: 0,
            day: 11,
            hour: 23,
            minute: 2,
        });
        layout.status_values = awl_core::system_status::Snapshot {
            wifi: awl_core::system_status::Wifi::Internet,
            bluetooth: awl_core::system_status::Radio::On,
            battery: awl_core::system_status::Battery::Charging,
            charge: Some(64),
            network: None,
            ..Default::default()
        };
        let mut panel = awl_core::background::Panel::fit(&layout, 640., count, 0, 1.);
        panel.title = "Synthetic background program".into();
        assert_eq!(panel.grid, label != "inline");
        renderer.background_icons = (0..count)
            .map(|_| awl_render::DockIcon {
                pixels: awl_platform::dock::generic(32, 0xffffff),
                size: 32,
                active: false,
                running: true,
            })
            .collect();
        layout.background = Some(panel.clone());
        layout.hovered = Some(Hit::BackgroundApp(0));
        layout.hold = Some((Hit::BackgroundApp(0), 0.65));
        let (layout, _) = DockMotion::default().update(layout, 0.5);
        renderer.home_dock = Some(layout);
        let mut sections =
            hover_detail::sections(&c, 640., height as f64, &hover_detail::Detail::default())
                .unwrap();
        let mut depths = vec![0.; sections.len()];
        let index = sections
            .iter()
            .position(|s| s.id == super::background::ID)
            .unwrap();
        super::background::configure(&mut sections[index], &panel, 1.);
        depths[index] = if panel.grid {
            sections[index].depth
        } else {
            0.
        };
        let header_index = sections
            .iter()
            .position(|s| s.id == super::background::TITLE_ID)
            .unwrap();
        sections[header_index].from = panel.header[1] as f64;
        sections[header_index].to = panel.header[3] as f64;
        sections[header_index].depth = panel.header[2] as f64;
        depths[header_index] = 0.;
        let f = BorderField::new(
            640.,
            height as f64,
            c.border_spec(640., height as f64).unwrap(),
        )
        .unwrap()
        .with_sections(sections, c.frame.merge_blend_radius)
        .unwrap()
        .with_section_depths(&depths)
        .unwrap();
        let frame = FrameGeometry::from_field(b, 96, &f).unwrap();
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../target/wallpaper-theme-review-{label}.bgra"));
        renderer
            .export_shader_frame(
                &frame,
                &f.shader_snapshot(b, 96).unwrap(),
                renderer.theme.border,
                &out,
            )
            .unwrap();
        if label == "grid" {
            let old = renderer.theme;
            let new = awl_core::theme::Theme {
                border: [0.025, 0.065, 0.12, 1.],
                hover: [0.12, 0.3, 0.5, 1.],
                text: [0.94, 0.96, 0.97, 1.],
                themed: true,
            };
            renderer.theme = new;
            let snapshot = f.shader_snapshot(b, 96).unwrap();
            let directory = out.parent().unwrap();
            let settled = directory.join("theme-wipe-settled.bgra");
            renderer
                .export_shader_frame(&frame, &snapshot, new.border, &settled)
                .unwrap();
            for (index, progress) in [0., 0.25, 0.5, 0.75, 1.].into_iter().enumerate() {
                renderer.theme_wipe = Some(awl_render::ThemeWipe {
                    from: old,
                    progress,
                    bounds: b,
                    shape: None,
                });
                let path = directory.join(format!("theme-wipe-{index}.bgra"));
                renderer
                    .export_shader_frame(&frame, &snapshot, new.border, &path)
                    .unwrap();
                if index == 0 {
                    assert_eq!(
                        std::fs::read(&path).unwrap(),
                        std::fs::read(&out).unwrap(),
                        "wipe starts byte-identically at previous theme"
                    );
                }
                if index == 4 {
                    assert_eq!(
                        std::fs::read(&path).unwrap(),
                        std::fs::read(&settled).unwrap(),
                        "wipe ends byte-identically at next theme"
                    );
                }
            }
            for sides in [3, 4] {
                for (index, progress) in [0., 0.35, 0.65, 1.].into_iter().enumerate() {
                    let shape = awl_core::wallpaper_reveal::Shape {
                        sides,
                        rotation: 0.2,
                    };
                    renderer.theme_wipe = Some(awl_render::ThemeWipe {
                        from: old,
                        progress,
                        bounds: b,
                        shape: Some(shape),
                    });
                    let path = directory.join(format!("shape-reveal-{sides}-{index}.bgra"));
                    renderer
                        .export_shader_frame(&frame, &snapshot, new.border, &path)
                        .unwrap();
                    let actual = std::fs::read(&path).unwrap();
                    let previous = std::fs::read(&out).unwrap();
                    let next = std::fs::read(&settled).unwrap();
                    if index == 0 {
                        assert_eq!(actual, previous);
                    }
                    if index == 3 {
                        assert_eq!(actual, next);
                    }
                    for (x, y) in [(1, 300), (639, 300), (320, 1), (320, 599)] {
                        let alpha = shape
                            .frame(640., 600., progress)
                            .coverage(x as f32 + 0.5, y as f32 + 0.5);
                        let offset = (y * 640 + x) * 4;
                        for c in 0..3 {
                            let expected = previous[offset + c] as f32
                                + (next[offset + c] as f32 - previous[offset + c] as f32) * alpha;
                            assert!(
                                (actual[offset + c] as f32 - expected).abs() <= 2.,
                                "shared shape mismatch sides={sides} progress={progress} x={x} y={y}"
                            );
                        }
                    }
                }
            }
            renderer.theme_wipe = None;
            renderer.theme = old;
        }
    }
    println!("wallpaper_theme_reference_exports=3 bundled_logo=true synthetic_only=true");
}
#[test]
#[ignore = "synthetic right-edge controls; no live volume/brightness changes"]
fn quick_controls_review_exports() {
    let _apartment = Apartment::new().unwrap();
    let c = Config::load(None).unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active(), "{:?}", renderer.gpu_failure());
    let mut panel = awl_core::quick_controls::Panel::default();
    panel.values = [Some(75), Some(60)];
    panel.growth.target(1.);
    panel.growth.advance(1.);
    for dpi in [96, 144] {
        let scale = dpi as f32 / 96.;
        let bounds = Rect {
            x: 0,
            y: 0,
            width: (640. * scale) as i32,
            height: (600. * scale) as i32,
        };
        let section = awl_core::quick_controls::Panel::section(640., 600.);
        let field = BorderField::new(640., 600., c.border_spec(640., 600.).unwrap())
            .unwrap()
            .with_sections(vec![section], c.frame.merge_blend_radius)
            .unwrap();
        let frame = FrameGeometry::from_field(bounds, dpi, &field).unwrap();
        let snapshot = field.shader_snapshot(bounds, dpi).unwrap();
        for held in [None, Some(0), Some(1)] {
            panel.held = held;
            renderer.quick_controls = panel.view(640., 600., scale);
            let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
                "../../target/quick-controls-{dpi}-{}.bgra",
                held.map_or(2, |v| v)
            ));
            renderer
                .export_shader_frame(&frame, &snapshot, [0.03, 0.04, 0.05, 1.], &path)
                .unwrap();
        }
    }
}
/// QUICK_BROWSE_AND_SLIDER_ICONS.md gate 5: knob icons at several levels.
#[test]
#[ignore = "synthetic right-edge controls; no live volume/brightness changes"]
fn quick_controls_level_icon_exports() {
    let _apartment = Apartment::new().unwrap();
    let c = Config::load(None).unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active(), "{:?}", renderer.gpu_failure());
    let mut panel = awl_core::quick_controls::Panel::default();
    panel.growth.target(1.);
    panel.growth.advance(1.);
    let dpi = 192;
    let scale = 2.;
    let bounds = Rect {
        x: 0,
        y: 0,
        width: 1280,
        height: 1200,
    };
    let section = awl_core::quick_controls::Panel::section(640., 600.);
    let field = BorderField::new(640., 600., c.border_spec(640., 600.).unwrap())
        .unwrap()
        .with_sections(vec![section], c.frame.merge_blend_radius)
        .unwrap();
    let frame = FrameGeometry::from_field(bounds, dpi, &field).unwrap();
    let snapshot = field.shader_snapshot(bounds, dpi).unwrap();
    for level in [0u8, 20, 50, 90] {
        panel.values = [Some(level), Some(level)];
        renderer.quick_controls = panel.view(640., 600., scale);
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../target/quick-controls-level-{level}.bgra"));
        renderer
            .export_shader_frame(&frame, &snapshot, [0.03, 0.04, 0.05, 1.], &path)
            .unwrap();
    }
    println!("quick_controls_level_exports=4 synthetic_only=true");
}
/// PERFORMANCE_PANEL.md gate P4: the panel open with generated stats (no real
/// machine names), and closed (flat top border).
#[test]
#[ignore = "synthetic Performance panel; generated stats only, no sampling"]
fn performance_panel_review_exports() {
    use awl_core::performance as perf;
    let _apartment = Apartment::new().unwrap();
    let c = Config::load(None).unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active(), "{:?}", renderer.gpu_failure());
    let gib = 1024u64.pow(3);
    let stats = perf::Stats {
        cpu_name: "Generated CPU 12-core".into(),
        cpu: Some(7.),
        gpu_name: "Generated GPU 8 GB".into(),
        gpu: Some(38.),
        gpu_temp: Some(63.),
        memory: Some((75 * gib / 10, 164 * gib / 10)),
        drives: vec![perf::Drive {
            name: "C:".into(),
            used: 1226 * gib / 10,
            total: 5026 * gib / 10,
        }],
        down: Some(1740.),
        up: Some(920.),
        totals: Some((23 * gib, 77 * gib / 10)),
    };
    for (w, h, open, moment) in [
        (1600u32, 900u32, true, 9.),
        (1280, 720, true, 9.),
        (1600, 900, false, 0.),
        (1600, 900, true, 0.12),
        (1600, 900, true, 0.30),
        (1600, 900, true, 0.55),
    ] {
        let (wf, hf) = (f64::from(w), f64::from(h));
        let mut panel = perf::Panel::default();
        for i in 0..40 {
            let mut s = stats.clone();
            s.down = Some(1000. + 900. * ((i as f64) * 0.7).sin().abs());
            panel.push(s);
        }
        panel.set_power(perf::Power::Charging(80));
        if open {
            panel.set_open(true);
            // `moment` seconds into the opening (9 = settled).
            let mut t = 0.;
            while t < moment {
                panel.advance(1. / 60.);
                t += 1. / 60.;
            }
        }
        let bounds = Rect {
            x: 0,
            y: 0,
            width: w as i32,
            height: h as i32,
        };
        let section = perf::section(wf, hf);
        let depth = panel.depth(section.depth);
        let field = BorderField::new(wf, hf, c.border_spec(wf, hf).unwrap())
            .unwrap()
            .with_sections(vec![section], c.frame.merge_blend_radius)
            .unwrap()
            .with_section_depths(&[depth])
            .unwrap();
        let frame = FrameGeometry::from_field(bounds, 96, &field).unwrap();
        let snapshot = field.shader_snapshot(bounds, 96).unwrap();
        renderer.performance = panel.view(wf, hf, 1., perf::Power::Charging(80));
        assert_eq!(renderer.performance.is_some(), open);
        let name = match (open, moment) {
            (false, _) => "closed".to_string(),
            (true, m) if m > 1. => "open".to_string(),
            (true, m) => format!("opening-{}ms", (m * 1000.) as u32),
        };
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../target/performance-{w}x{h}-{name}.bgra"));
        renderer
            .export_shader_frame(&frame, &snapshot, [0.03, 0.04, 0.05, 1.], &path)
            .unwrap();
    }
    // AWL_150 Y6: the Extensions tab: the list (repo icons, synthetic
    // rows) and a settings page.
    {
        use awl_core::extensions::{self as ext, Item, Kind, Page, PanelHit, SettingRow};
        let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions");
        let manifest = |id: &str| {
            ext::parse_manifest(&std::fs::read_to_string(repo.join(id).join("extension.json")).unwrap()).unwrap()
        };
        let item = |id: &str, on: bool| {
            let m = manifest(id);
            Item {
                id: m.id.clone(),
                name: m.name.clone(),
                kind: m.kind,
                version: m.version.clone(),
                description: m.description.clone(),
                installed: true,
                enabled: on,
                busy: false,
                icon: std::fs::read(repo.join(id).join("icon.png"))
                    .ok()
                    .and_then(|b| super::extensions::decode(&b, super::extensions::ICON_PX)),
                settings: !m.settings.is_empty(),
                asks: Vec::new(),
            }
        };
        let mut items = vec![
            item("bahnschrift", false),
            item("midnight", true),
            item("neon-snake", true),
            item("soft-corners", false),
            item("space-dash", true),
        ];
        items.push(Item {
            id: "focus-timer".into(),
            name: "Focus Timer".into(),
            kind: Kind::Core,
            version: "0.1.0".into(),
            description: String::new(),
            installed: true,
            enabled: false,
            busy: false,
            icon: None,
            settings: false,
            asks: Vec::new(),
        });
        let (w, h) = (1600u32, 900u32);
        let (wf, hf) = (f64::from(w), f64::from(h));
        for name in ["extensions", "extensions-settings", "extensions-details", "extensions-lyrics-settings"] {
            let mut panel = perf::Panel::default();
            panel.tab = awl_core::dashboard::Tab::Extensions;
            panel.from_tab = panel.tab;
            panel.set_open(true);
            for _ in 0..600 {
                panel.advance(1. / 60.);
            }
            panel.extensions.items = items.clone();
            panel.extensions.confirm = Some("bahnschrift".into());
            panel.extensions.hover = Some(PanelHit::Settings("midnight".into()));
            // AWL_153 D3: Timed Wallpapers' details, its pictures from the repo.
            if name == "extensions-details" {
                let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions/timed-wallpapers");
                let m = awl_core::extensions::parse_manifest(&std::fs::read_to_string(folder.join("extension.json")).unwrap()).unwrap();
                let mut d = awl_core::extensions::Details::from_manifest(&m, None);
                for (k, f) in m.screenshots.iter().enumerate() {
                    let (pixels, w, h) = awl_platform::media::picture(&std::fs::read(folder.join(f)).unwrap(), super::extensions::SHOT_PX).unwrap();
                    d.images[k] = Some(awl_core::extensions::Sprite { pixels: std::sync::Arc::new(pixels), w, h });
                }
                panel.extensions.confirm = None;
                panel.extensions.hover = None;
                panel.extensions.items.push(Item {
                    id: m.id.clone(),
                    name: m.name.clone(),
                    kind: Kind::Core,
                    version: m.version.clone(),
                    description: m.description.clone(),
                    installed: true,
                    enabled: true,
                    busy: false,
                    icon: None,
                    settings: true,
                    asks: Vec::new(),
                });
                panel.extensions.details = Some(d);
            }
            // AWL_156 P7: Desktop Lyrics' page, scrolled to Background (a
            // stepper: its six options don't fit as pills).
            if name == "extensions-lyrics-settings" {
                let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions/desktop-lyrics");
                let m = awl_core::extensions::parse_manifest(&std::fs::read_to_string(folder.join("extension.json")).unwrap()).unwrap();
                panel.extensions.confirm = None;
                panel.extensions.hover = None;
                panel.extensions.first = 5;
                panel.extensions.page = Some(Page {
                    id: m.id.clone(),
                    granted: Vec::new(),
                    schedule: None,
                    name: m.name.clone(),
                    rows: m
                        .settings
                        .iter()
                        .map(|s| SettingRow { key: s.key.clone(), label: s.label.clone(), kind: s.kind.clone(), value: s.default.clone() })
                        .collect(),
                });
            }
            if name == "extensions-settings" {
                let m = manifest("space-dash");
                panel.extensions.confirm = None;
                panel.extensions.hover = None;
                panel.extensions.page = Some(Page {
                    id: m.id.clone(),
                    granted: Vec::new(),
                    schedule: None,
                    name: m.name.clone(),
                    rows: m
                        .settings
                        .iter()
                        .map(|s| SettingRow {
                            key: s.key.clone(),
                            label: s.label.clone(),
                            kind: s.kind.clone(),
                            value: if s.key == "pace" { serde_json::json!(1.3) } else { s.default.clone() },
                        })
                        .collect(),
                });
            }
            let bounds = Rect { x: 0, y: 0, width: w as i32, height: h as i32 };
            let section = perf::section(wf, hf);
            let depth = panel.depth(section.depth);
            let field = BorderField::new(wf, hf, c.border_spec(wf, hf).unwrap())
                .unwrap()
                .with_sections(vec![section], c.frame.merge_blend_radius)
                .unwrap()
                .with_section_depths(&[depth])
                .unwrap();
            let frame = FrameGeometry::from_field(bounds, 96, &field).unwrap();
            let snapshot = field.shader_snapshot(bounds, 96).unwrap();
            renderer.performance = panel.view(wf, hf, 1., perf::Power::Charging(80));
            assert!(renderer.performance.as_ref().unwrap().extensions.is_some());
            let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../../target/performance-{w}x{h}-{name}.bgra"));
            renderer
                .export_shader_frame(&frame, &snapshot, [0.03, 0.04, 0.05, 1.], &path)
                .unwrap();
        }
    }
    // AWL_157 T9: the Terminal tab (a fixed folder name; no user data).
    {
        use awl_core::terminal::{self as tm, Kind as K};
        let (w, h) = (1600u32, 900u32);
        let (wf, hf) = (f64::from(w), f64::from(h));
        let ctx = tm::Context {
            installed: vec![tm::ExtInfo {
                id: "desktop-lyrics".into(),
                name: "Desktop Lyrics".into(),
                enabled: true,
                settings: vec![tm::SettingInfo {
                    key: "order".into(),
                    label: "Coming lines".into(),
                    choices: vec!["Below".into(), "Above".into(), "None".into()],
                    value: "Below".into(),
                    ..Default::default()
                }],
            }],
            available: None,
        };
        for name in ["terminal-empty", "terminal-help", "terminal-options", "terminal-busy"] {
            let mut panel = perf::Panel::default();
            panel.tab = awl_core::dashboard::Tab::Terminal;
            panel.from_tab = panel.tab;
            panel.set_open(true);
            for _ in 0..600 {
                panel.advance(1. / 60.);
            }
            let t = &mut panel.terminal;
            t.folder = "Projects".into();
            t.push(K::Dim, "Awl Flow terminal. Type help, or end any command with ? to see its options.");
            let mut run = |t: &mut tm::Terminal, line: &str| {
                t.set_input(line.into());
                if let tm::Out::Run(l) = t.key(0x0D, false, false) {
                    if let tm::Interp::Print(lines) = tm::interpret(&l, &ctx) {
                        t.print(lines);
                    }
                }
            };
            match name {
                "terminal-empty" => t.set_input("awl config fro".into()),
                "terminal-help" => {
                    run(t, "help");
                    panel.terminal.help_hover = true;
                }
                "terminal-options" => {
                    run(t, "awl extension ?");
                    run(t, "awl extension config desktop-lyrics order ?");
                    t.push(K::Input, "Projects › awl extension config desktop-lyrics order above");
                    t.push(K::Ok, "Coming lines set to above");
                    t.push(K::Input, "Projects › awl volume 140");
                    t.push(K::Err, "Use a number 0–100, or +10 / -10 (not 140)");
                    t.set_input("awl media ".into());
                }
                _ => {
                    t.push(K::Input, "Projects › awl compress \"holiday photo.png\" 500kb");
                    t.push(K::Ok, "Saved C:\\Projects\\holiday photo-small.jpg (1920×1080, 498.2 KB from 4.1 MB)");
                    t.push(K::Input, "Projects › ping -n 4 127.0.0.1");
                    t.push(K::Out, "Pinging 127.0.0.1 with 32 bytes of data:");
                    t.push(K::Out, "Reply from 127.0.0.1: bytes=32 time<1ms TTL=128");
                    t.busy = Some("ping".into());
                }
            }
            let bounds = Rect { x: 0, y: 0, width: w as i32, height: h as i32 };
            let section = perf::section(wf, hf);
            let depth = panel.depth(section.depth);
            let field = BorderField::new(wf, hf, c.border_spec(wf, hf).unwrap())
                .unwrap()
                .with_sections(vec![section], c.frame.merge_blend_radius)
                .unwrap()
                .with_section_depths(&[depth])
                .unwrap();
            let frame = FrameGeometry::from_field(bounds, 96, &field).unwrap();
            let snapshot = field.shader_snapshot(bounds, 96).unwrap();
            renderer.performance = panel.view(wf, hf, 1., perf::Power::Charging(80));
            assert!(renderer.performance.as_ref().unwrap().terminal.is_some());
            let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../../target/performance-{w}x{h}-{name}.bgra"));
            renderer
                .export_shader_frame(&frame, &snapshot, [0.03, 0.04, 0.05, 1.], &path)
                .unwrap();
        }
    }
    // AWL_151 W5: Timed Wallpapers' schedule editor (the repo's pictures).
    // AWL_152 C7: an extension's top panel tab, and a left border section.
    {
        use awl_core::core_extension::{self as ce};
        use awl_core::extensions::{self as ext, Choice, Page, SchedulePage};
        let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions");
        let m = ext::parse_manifest(
            &std::fs::read_to_string(repo.join("timed-wallpapers/extension.json")).unwrap(),
        )
        .unwrap();
        let sched = m.schedule.clone().unwrap();
        let choices: Vec<Choice> = sched
            .images
            .iter()
            .map(|p| Choice {
                label: p.name.clone(),
                wallpaper: awl_core::schedule::Wallpaper::Image(p.file.clone()),
                thumb: std::fs::read(repo.join("timed-wallpapers").join(&p.file)).ok().and_then(|b| {
                    let (pixels, w, h) = awl_platform::media::picture(&b, 96)?;
                    Some(awl_core::extensions::Sprite { pixels: std::sync::Arc::new(pixels), w, h })
                }),
            })
            .collect();
        let (w, h) = (1600u32, 900u32);
        let (wf, hf) = (f64::from(w), f64::from(h));
        let pulse = ce::SectionDef { id: "tab".into(), title: "Pulse".into(), place: ce::Place::Tab };
        for name in ["extensions-schedule", "ext-tab", "ext-border"] {
            let mut panel = perf::Panel::default();
            let mut st = ce::SectionState::new("pulse", &pulse, false);
            st.set_tree(&super::system_drawer_native_tests::pulse_tree());
            panel.set_ext_tabs(vec![st]);
            panel.tab = if name == "ext-tab" { awl_core::dashboard::Tab::Ext(0) } else { awl_core::dashboard::Tab::Extensions };
            panel.from_tab = panel.tab;
            panel.set_open(name != "ext-border");
            for _ in 0..600 {
                panel.advance(1. / 60.);
            }
            panel.extensions.page = Some(Page {
                id: m.id.clone(),
                name: m.name.clone(),
                rows: Vec::new(),
                granted: Vec::new(),
                schedule: Some(SchedulePage { slots: sched.slots.clone(), choices: choices.clone(), current: Some(1) }),
            });
            let bounds = Rect { x: 0, y: 0, width: w as i32, height: h as i32 };
            let section = perf::section(wf, hf);
            let depth = panel.depth(section.depth);
            let mut sections = vec![section];
            let mut depths = vec![depth];
            renderer.ext_sections.clear();
            if name == "ext-border" {
                let def = ce::SectionDef {
                    id: "pill".into(),
                    title: "Pulse".into(),
                    place: ce::Place::Border { side: awl_core::Edge::Left, at: 0.3, length: 150., depth: 120. },
                };
                let s = ce::border_section("pulse", &def, wf, hf).unwrap();
                let mut st = ce::SectionState::new("pulse", &def, false);
                st.set_tree(&serde_json::json!([
                    { "type": "text", "text": "CPU", "style": "small" },
                    { "type": "text", "text": "23%", "style": "title" },
                    { "type": "bar", "value": 0.23 } ]));
                let thick = c.frame.border_left_thickness.unwrap_or(c.frame.border_thickness);
                renderer.ext_sections = vec![st.view(ce::border_content(&s, wf, hf, thick), 1.)];
                depths.push(s.depth);
                sections.push(s);
            }
            let field = BorderField::new(wf, hf, c.border_spec(wf, hf).unwrap())
                .unwrap()
                .with_sections(sections, c.frame.merge_blend_radius)
                .unwrap()
                .with_section_depths(&depths)
                .unwrap();
            let frame = FrameGeometry::from_field(bounds, 96, &field).unwrap();
            let snapshot = field.shader_snapshot(bounds, 96).unwrap();
            renderer.performance = panel.view(wf, hf, 1., perf::Power::Charging(80));
            let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../../target/performance-{w}x{h}-{name}.bgra"));
            renderer
                .export_shader_frame(&frame, &snapshot, [0.03, 0.04, 0.05, 1.], &path)
                .unwrap();
        }
        renderer.ext_sections.clear();
    }
    // AWL_153 P2: the library with ♥ on its rows, the Playlists view and
    // an open playlist (made-up songs; no personal data).
    {
        use awl_core::music_library::{Account, ListMode, Provider, Track};
        let song = |n: &str, a: &str| Track {
            uri: format!("spotify:track:{}", n.replace(' ', "")),
            name: n.into(),
            artist: a.into(),
            duration_ms: 200_000,
            ..Default::default()
        };
        let results = vec![
            song("Test Tone One", "Sample Band"),
            song("Test Tone Two", "Sample Band"),
            song("Quiet Loop", "Demo Artist"),
            song("Morning Pattern", "Demo Artist"),
        ];
        let (w, h) = (1600u32, 900u32);
        let (wf, hf) = (f64::from(w), f64::from(h));
        for name in ["library-hearts", "library-playlists", "library-playlist-open", "media-stop"] {
            let mut panel = perf::Panel::default();
            panel.tab = awl_core::dashboard::Tab::Media;
            panel.from_tab = panel.tab;
            panel.set_open(true);
            for _ in 0..600 {
                panel.advance(1. / 60.);
            }
            panel.data.media = Some(awl_core::dashboard::Media {
                title: "Quiet Loop".into(),
                artist: "Demo Artist".into(),
                playing: true,
                source: "Spotify".into(),
                ..Default::default()
            });
            let lib = &mut panel.library;
            lib.show(Provider::Spotify);
            lib.account = Account::SignedIn;
            lib.focus = None;
            lib.results = results.clone();
            lib.queue = vec![results[2].clone()];
            lib.playlists.toggle(&results[1]);
            lib.playlists.toggle(&results[2]);
            lib.query = "Evening".into();
            lib.playlists.create("Focus").unwrap();
            lib.playlists.create("Road trip").unwrap();
            lib.playlists.select(1);
            lib.playlists.toggle(&results[3]);
            lib.playlists.select(0);
            lib.now_song = lib.find_song(panel.data.media.as_ref().unwrap());
            match name {
                "library-playlists" => lib.list_mode = ListMode::Lists,
                "library-playlist-open" => lib.list_mode = ListMode::List(0),
                _ => lib.query = "test".into(),
            }
            // AWL_156 S1: the player with its stop button (✕ by minimise).
            if name == "media-stop" {
                panel.library.open = false;
                panel.volume = Some(60);
            }
            let bounds = Rect { x: 0, y: 0, width: w as i32, height: h as i32 };
            let section = perf::section(wf, hf);
            let depth = panel.depth(section.depth);
            let field = BorderField::new(wf, hf, c.border_spec(wf, hf).unwrap())
                .unwrap()
                .with_sections(vec![section], c.frame.merge_blend_radius)
                .unwrap()
                .with_section_depths(&[depth])
                .unwrap();
            let frame = FrameGeometry::from_field(bounds, 96, &field).unwrap();
            let snapshot = field.shader_snapshot(bounds, 96).unwrap();
            renderer.performance = panel.view(wf, hf, 1., perf::Power::Charging(80));
            let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../../target/performance-{w}x{h}-{name}.bgra"));
            renderer
                .export_shader_frame(&frame, &snapshot, [0.03, 0.04, 0.05, 1.], &path)
                .unwrap();
        }
    }
    // AWL_153 I3: the island at 0°, 90°, 180° and 270° (a song with no
    // art, and an upright notice).
    {
        use awl_core::island::{self as isl, Island, Notice};
        let (w, h) = (900u32, 500u32);
        let (wf, hf) = (f64::from(w), f64::from(h));
        for (name, turn, notice) in [
            ("island-0", 0u8, false),
            ("island-90", 1, false),
            ("island-180", 2, false),
            ("island-270", 3, false),
            ("island-90-notice", 1, true),
        ] {
            let mut i = Island::default();
            i.turn = turn;
            i.place = Some([0.5, 0.5]);
            let song = awl_core::dashboard::Media {
                title: "Generated song".into(),
                artist: "Generated".into(),
                playing: true,
                can_previous: true,
                can_next: true,
                ..Default::default()
            };
            if notice {
                i.notify(Notice { app: "Mail".into(), logo: None }, 0);
            }
            i.update(Some(&song), 0);
            while i.advance(1. / 60.) {}
            let r = i.rect(wf, hf).unwrap();
            let mut sections = Vec::new();
            isl::reserve(&mut sections, i.radius());
            let bounds = Rect { x: 0, y: 0, width: w as i32, height: h as i32 };
            let field = BorderField::new(wf, hf, c.border_spec(wf, hf).unwrap())
                .unwrap()
                .with_sections(sections, c.frame.merge_blend_radius)
                .unwrap()
                .with_section_depths(&[0.])
                .unwrap()
                .with_free_section(0, [(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.], [r[2] - r[0], r[3] - r[1]])
                .unwrap();
            let frame = FrameGeometry::from_field(bounds, 96, &field).unwrap();
            let snapshot = field.shader_snapshot(bounds, 96).unwrap();
            renderer.performance = None;
            renderer.island = i.view(wf, hf, 1.);
            let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../../target/island-{w}x{h}-{name}.bgra"));
            renderer
                .export_shader_frame(&frame, &snapshot, [0.03, 0.04, 0.05, 1.], &path)
                .unwrap();
        }
        renderer.island = None;
    }
    println!("performance_exports=8 synthetic_only=true");
}
/// Owner report 2026-12-03: values only update after closing and reopening.
/// With the panel open and still, a new sample must repaint its strip; an
/// unchanged frame must not.
#[test]
#[ignore = "native synthetic: Performance values repaint while open; dedicated test window"]
fn performance_values_repaint_while_open() {
    use awl_core::performance as perf;
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let c = Config::load(None).unwrap();
    let b = Rect {
        x: 0,
        y: 0,
        width: 1280,
        height: 720,
    };
    let overlay = awl_platform::Overlay::new(awl_platform::Monitor {
        name: "Awl synthetic performance".into(),
        bounds: b,
        work: b,
    })
    .unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active(), "{:?}", renderer.gpu_failure());
    let (w, h) = (1280., 720.);
    let mut panel = perf::Panel::default();
    panel.set_open(true);
    panel.growth.advance(1.);
    let section = perf::section(w, h);
    let field = BorderField::new(w, h, c.border_spec(w, h).unwrap())
        .unwrap()
        .with_sections(vec![section.clone()], c.frame.merge_blend_radius)
        .unwrap()
        .with_section_depths(&[panel.depth(section.depth)])
        .unwrap();
    let frame = FrameGeometry::from_field(b, 96, &field).unwrap();
    let snapshot = field.shader_snapshot(b, 96).unwrap();
    let scene = renderer
        .attach_field(overlay.hwnd, &frame, &snapshot, c.color().unwrap())
        .unwrap();
    let sample = |cpu: f32| perf::Stats {
        cpu_name: "Generated CPU".into(),
        cpu: Some(cpu),
        ..Default::default()
    };
    panel.push(sample(7.));
    while panel.advance(1. / 60.) {}
    renderer.performance = panel.view(w, h, 1., perf::Power::None);
    renderer
        .redraw_field(&scene, &snapshot, c.color().unwrap())
        .unwrap();
    let settled = renderer.label_redraws;
    renderer
        .redraw_field(&scene, &snapshot, c.color().unwrap())
        .unwrap();
    assert_eq!(
        renderer.label_redraws, settled,
        "nothing changed: no repaint"
    );
    panel.push(sample(55.));
    // The app advances the panel each frame; the value starts gliding.
    panel.advance(1. / 60.);
    renderer.performance = panel.view(w, h, 1., perf::Power::None);
    renderer
        .redraw_field(&scene, &snapshot, c.color().unwrap())
        .unwrap();
    assert!(
        renderer.label_redraws > settled,
        "a new sample must repaint the open panel"
    );
    println!("PERF_LIVE repaint=true");
}

/// AWL_154 Y8: desktop lyrics styles over a repo wallpaper (made-up lines).
#[test]
#[ignore = "synthetic desktop lyrics; generated lines over a repo picture"]
fn desktop_lyrics_style_exports() {
    use awl_core::desktop_lyrics::{self as dl, Align, Back, Layout, Style};
    let _apartment = Apartment::new().unwrap();
    let renderer = Renderer::new().unwrap();
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions");
    let read = |id: &str| {
        awl_core::extensions::parse_manifest(&std::fs::read_to_string(repo.join(id).join("extension.json")).unwrap())
            .unwrap()
            .lyrics
            .unwrap()
    };
    let lines: Vec<(u64, String)> = [
        "Morning comes in slow",
        "Over the quiet street",
        "Every light turns gold",
        "And the day finds its beat",
        "Hold the moment still",
        "Let the city hum",
        "Here is where we start",
        "Here is where we run",
    ]
    .iter()
    .enumerate()
    .map(|(i, t)| (i as u64 * 3_000, t.to_string()))
    .collect();
    let styles = [
        ("lyrics-default", Style::default()),
        ("lyrics-list", Style { layout: Layout::List, before: 1, after: 2, ..Style::default() }),
        ("lyrics-karaoke-bar", read("karaoke-bar")),
        (
            "lyrics-left-lines-up",
            Style {
                layout: Layout::List,
                up: true,
                align: Align::Left,
                before: 1,
                after: 2,
                back: Back::Lines,
                back_opacity: 0.55,
                size: 30.,
                text: [0.81, 0.91, 1.],
                current: [0.49, 0.78, 1.],
                fade: Some(0.6),
                shadow: false,
                ..Style::default()
            },
        ),
        ("lyrics-only-current", Style { only_current: true, size: 44., ..Style::default() }),
        // AWL_156 P7: roomy pills, a tight bar, and coming lines: none.
        ("lyrics-padded-lines", Style { layout: Layout::List, before: 1, after: 1, back: Back::Lines, back_opacity: 0.6, padding: Some([40., 16.]), ..Style::default() }),
        ("lyrics-padded-bar", Style { padding: Some([4., 2.]), ..read("karaoke-bar") }),
        ("lyrics-none-padded", Style { padding: Some([28., 11.2]), ..Style::parse(&serde_json::json!({ "order": "none", "background": { "kind": "lines", "color": "#101a3a" }, "background_opacity": 0.7 })).unwrap() }),
    ];
    let (w, h) = (1280., 720.);
    let wall = awl_platform::media::picture(&std::fs::read(repo.join("timed-wallpapers/dusk.jpg")).unwrap(), 1280).unwrap();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/lyrics-review");
    std::fs::create_dir_all(&out).unwrap();
    for (name, style) in styles {
        let v = dl::view_styled(&lines, 3., w, h, 1., &style);
        let band = dl::band_styled(w, h, dl::DEFAULT_AT, &style);
        let pixels = renderer.paint_desktop_lyrics(&v).unwrap();
        // The wallpaper (cover-scaled by nearest pixel), the band over it.
        let (ww, wh) = (wall.1 as usize, wall.2 as usize);
        let mut img = vec![0u8; 1280 * 720 * 4];
        for y in 0..720usize {
            for x in 0..1280usize {
                let (sx, sy) = (x * ww / 1280, (y * wh / 720).min(wh - 1));
                let s = (sy * ww + sx) * 4;
                img[(y * 1280 + x) * 4..(y * 1280 + x) * 4 + 4].copy_from_slice(&wall.0[s..s + 4]);
            }
        }
        let top = band[1].round() as usize;
        for y in 0..v.height as usize {
            for x in 0..(v.width as usize).min(1280) {
                let (d, s) = (((top + y).min(719) * 1280 + x) * 4, (y * v.width as usize + x) * 4);
                let a = f32::from(pixels[s + 3]) / 255.;
                for c in 0..3 {
                    img[d + c] = (f32::from(pixels[s + c]) + f32::from(img[d + c]) * (1. - a)).min(255.) as u8;
                }
            }
        }
        std::fs::write(out.join(format!("{name}.bgra")), &img).unwrap();
    }
}
