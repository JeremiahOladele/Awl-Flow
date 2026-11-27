use awl_core::{
    BorderField, BorderSpec, FrameGeometry, Rect,
    home_dock::{Category as C, Groups, Hit},
    ui_motion::DockMotion,
};
use awl_platform::{Apartment, Monitor, Overlay};
use awl_render::{DockIcon, Renderer};

#[test]
#[ignore = "native synthetic category switching, surface reuse and idle; no real app capture"]
fn category_switches_hover_and_empty_sections_keep_surfaces_then_idle() {
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let b = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 600,
    };
    let field = BorderField::new(
        640.,
        600.,
        BorderSpec {
            thickness: 39.,
            edge_thickness: Some([12., 12., 12., 58.5]),
            ..Default::default()
        },
    )
    .unwrap();
    let frame = FrameGeometry::from_field(b, 96, &field).unwrap();
    let shader = field.shader_snapshot(b, 96).unwrap();
    let overlay = Overlay::new(Monitor {
        name: "Awl synthetic categories".into(),
        bounds: b,
        work: b,
    })
    .unwrap();
    overlay.apply_region(&frame).unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    renderer.dock_icons = (0..6)
        .map(|i| {
            let mut pixels = vec![0u8; 32 * 32 * 4];
            for p in pixels.chunks_exact_mut(4) {
                p.copy_from_slice(&[80 + i * 20, 140, 180, 255]);
            }
            DockIcon {
                pixels: pixels.into(),
                size: 32,
                active: i == 0,
                running: true,
            }
        })
        .collect();
    renderer.invalidate_dock();
    let mut state = Groups::default();
    state.status_enabled = true;
    let mut motion = DockMotion::default();
    let categories = [C::Media, C::Music, C::Games, C::Social, C::Music, C::Pinned];
    renderer.home_dock = Some(
        motion
            .update(state.layout(58.5, 600., 1., &categories).unwrap(), 0.)
            .0,
    );
    let color = [8. / 255., 8. / 255., 8. / 255., 1.];
    let mut scene = renderer
        .attach_field(overlay.hwnd, &frame, &shader, color)
        .unwrap();
    let ids = scene.surface_ids();
    let out =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/category-fixtures");
    std::fs::create_dir_all(&out).unwrap();
    let mut updates = 0;
    for (n, c) in [C::Home, C::Music, C::Social, C::Games, C::Media, C::Pinned]
        .into_iter()
        .enumerate()
    {
        let current = renderer.home_dock.as_ref().unwrap().clone();
        assert!(state.act(
            if c == C::Home {
                Hit::Home
            } else {
                Hit::Section(c)
            },
            &current
        ));
        state.hovered = Some(if c == C::Home {
            Hit::Home
        } else {
            Hit::Section(c)
        });
        for step in 0..36 {
            let (mut view, active) =
                motion.update(state.layout(58.5, 600., 1., &categories).unwrap(), 1. / 60.);
            view.status_values = awl_core::system_status::Snapshot {
                wifi: awl_core::system_status::Wifi::Internet,
                bluetooth: awl_core::system_status::Radio::On,
                battery: awl_core::system_status::Battery::Charging,
                charge: Some(64),
                ..Default::default()
            };
            view.hold = (step < 35).then_some((Hit::Status(n % 3), step as f32 / 35.));
            renderer.home_dock = Some(view);
            renderer
                .update_scene(&mut scene, &frame, &shader, color)
                .unwrap();
            updates += 1;
            assert_eq!(scene.surface_ids(), ids);
            assert!(scene.content_surfaces() > 0);
            if step == 2 || step == 13 || step == 35 {
                renderer
                    .export_shader_frame(
                        &frame,
                        &shader,
                        color,
                        &out.join(format!("switch-{n}-{step}.bgra")),
                    )
                    .unwrap();
            }
            if step == 35 {
                assert!(!active);
            }
        }
    }
    // The categories disappear when their last running app closes.
    state.sync(&[C::Home]);
    state.hovered = None;
    for _ in 0..14 {
        let (view, _) = motion.update(state.layout(58.5, 600., 1., &[C::Home]).unwrap(), 1. / 60.);
        renderer.home_dock = Some(view);
        renderer
            .update_scene(&mut scene, &frame, &shader, color)
            .unwrap();
        updates += 1;
    }
    assert_eq!(renderer.home_dock.as_ref().unwrap().tabs.len(), 1);
    assert_eq!(renderer.scene_rebuilds, 0);
    assert_eq!(renderer.empty_content_commits, 0);
    let before = (renderer.presents, renderer.commits);
    println!(
        "CATEGORY_IDLE_BEGIN presents={} commits={} updates={updates} rebuilds=0 empty_content=0",
        before.0, before.1
    );
    std::thread::sleep(std::time::Duration::from_secs(10));
    assert_eq!(before, (renderer.presents, renderer.commits));
    println!(
        "CATEGORY_IDLE_END presents={} commits={}",
        renderer.presents, renderer.commits
    );
    renderer.release_scene(scene);
}
