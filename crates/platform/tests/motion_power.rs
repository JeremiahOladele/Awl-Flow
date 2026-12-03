use awl_core::{
    BorderField, BorderSpec, FrameGeometry, Rect,
    home_dock::State,
    ui_motion::{DockMotion, Ease},
};
use awl_platform::{Apartment, Monitor, Overlay};
use awl_render::Renderer;
#[test]
#[ignore = "native finite motion and red power paint; never calls power or hides taskbars"]
fn eased_pills_and_opening_reuse_surfaces_then_idle() {
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let bounds = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 480,
    };
    let field = BorderField::new(
        640.,
        480.,
        BorderSpec {
            thickness: 39.,
            edge_thickness: Some([12., 12., 12., 58.5]),
            ..Default::default()
        },
    )
    .unwrap();
    let frame = FrameGeometry::from_field(bounds, 96, &field).unwrap();
    let shader = field.shader_snapshot(bounds, 96).unwrap();
    let overlay = Overlay::new(Monitor {
        name: "Awl finite UI motion fixture".into(),
        bounds,
        work: bounds,
    })
    .unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    let mut state = State::default();
    let mut motion = DockMotion::default();
    renderer.home_dock = Some(
        motion
            .update(state.layout(58.5, 480., 1., 6).unwrap(), 0.)
            .0,
    );
    renderer.reveal = 0.;
    let mut scene = renderer
        .attach_field(
            overlay.hwnd,
            &frame,
            &shader,
            [8. / 255., 8. / 255., 8. / 255., 1.],
        )
        .unwrap();
    let ids = scene.surface_ids();
    let mut opening = Ease::new(0., 0.24);
    opening.target(1.);
    let present_before = renderer.presents;
    for _ in 0..16 {
        opening.advance(1. / 60.);
        renderer.reveal_scene(&scene, opening.value).unwrap();
        assert_eq!(scene.surface_ids(), ids);
    }
    assert!(!opening.active());
    assert_eq!(
        renderer.presents, present_before,
        "visual-offset opening must not rasterize"
    );
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/motion-power-fixtures");
    std::fs::create_dir_all(&out).unwrap();
    // Synthetic placeholder icon pixels only; no live windows or personal captures.
    renderer.dock_icons = (0..6)
        .map(|_| awl_render::DockIcon {
            pixels: vec![150u8; 32 * 32 * 4].into(),
            size: 32,
            active: false,
            running: true,
        })
        .collect();
    renderer.invalidate_dock();
    state.expanded = true;
    let start = motion
        .update(state.layout(58.5, 480., 1., 6).unwrap(), 0.)
        .0;
    let mut previous = start.outer[3];
    for step in 0..14 {
        let (view, active) = motion.update(state.layout(58.5, 480., 1., 6).unwrap(), 1. / 60.);
        assert!(view.outer[3] >= previous);
        assert_eq!(view.section[3], view.outer[3] - 8.);
        previous = view.outer[3];
        renderer.home_dock = Some(view);
        renderer
            .update_scene(
                &mut scene,
                &frame,
                &shader,
                [8. / 255., 8. / 255., 8. / 255., 1.],
            )
            .unwrap();
        assert_eq!(scene.surface_ids(), ids);
        if [0, 2, 13].contains(&step) {
            let path = out.join(format!("expand-{step}.bgra"));
            renderer
                .export_shader_frame(
                    &frame,
                    &shader,
                    [8. / 255., 8. / 255., 8. / 255., 1.],
                    &path,
                )
                .unwrap();
        }
        if step == 13 {
            assert!(!active);
        }
    }
    let end = std::fs::read(out.join("expand-13.bgra")).unwrap();
    let mut red = 0;
    for y in 437..466 {
        for x in 16..43 {
            let i = (y * 640 + x) * 4;
            let p = &end[i..i + 4];
            if p[2] > 180 && p[0] < 100 && p[1] < 100 {
                red += 1;
            }
        }
    }
    assert!(red > 5, "bottom-left red power glyph missing");
    state.expanded = false;
    for _ in 0..14 {
        let (view, _) = motion.update(state.layout(58.5, 480., 1., 6).unwrap(), 1. / 60.);
        renderer.home_dock = Some(view);
        renderer
            .update_scene(
                &mut scene,
                &frame,
                &shader,
                [8. / 255., 8. / 255., 8. / 255., 1.],
            )
            .unwrap();
    }
    assert_eq!(renderer.scene_rebuilds, 0);
    assert_eq!(renderer.empty_content_commits, 0);
    let before = (renderer.presents, renderer.commits);
    println!(
        "UI_IDLE_BEGIN presents={} commits={} strip_rebuilds=0 opening_extra_presents=0",
        before.0, before.1
    );
    std::thread::sleep(std::time::Duration::from_secs(10));
    assert_eq!(before, (renderer.presents, renderer.commits));
    println!(
        "UI_IDLE_END presents={} commits={}",
        renderer.presents, renderer.commits
    );
    renderer.release_scene(scene);
}
