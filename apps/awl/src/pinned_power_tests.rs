use super::*;
use awl_core::{
    drag::SectionDrag,
    home_dock::{Category as C, Groups, Hit},
    ui_motion::DockMotion,
};

fn field(c: &Config, b: Rect, depth: f64, drag: &SectionDrag) -> BorderField {
    let sections = power_section::sections(c, b.width as f64, b.height as f64).unwrap();
    let mut depths = sections.iter().map(|s| s.depth).collect::<Vec<_>>();
    *depths.last_mut().unwrap() = depth;
    drag.apply(
        BorderField::new(
            b.width as f64,
            b.height as f64,
            c.border_spec(b.width as f64, b.height as f64).unwrap(),
        )
        .unwrap()
        .with_sections(sections, c.frame.merge_blend_radius)
        .unwrap()
        .with_section_depths(&depths)
        .unwrap(),
    )
    .unwrap()
}
#[test]
fn fallback_uses_b4_drag_pose_and_runtime_only_sections() {
    let c = Config::load(None).unwrap();
    let b = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 480,
    };
    let count = power_section::sections(&c, 640., 480.).unwrap().len();
    let mut drag = SectionDrag::new(count);
    let f = field(&c, b, 180., &drag);
    let (i, pose) = f.section_at(150., 420., 0.).unwrap();
    assert_eq!(i, count - 1);
    drag.press(i, [150., 420.], pose);
    assert!(drag.move_to([250., 320.], 6.));
    drag.release(20.);
    let moved = field(&c, b, 180., &drag);
    let shader = moved.shader_snapshot(b, 96).unwrap();
    let mut state = Groups::default();
    state.selected = Some(C::Home);
    state.power_open = true;
    let mut layout = state.layout(58.5, 480., 1., &vec![C::Home; 9]).unwrap();
    assert!(layout.power_fallback);
    let original = layout.power_actions;
    layout.panel_progress = 1.;
    power_section::place(&mut layout, &shader);
    assert_eq!(layout.power_actions[0][0], original[0][0] + 100.);
    assert_eq!(layout.power_actions[0][1], original[0][1] - 100.);
    drag.return_home(i);
    for _ in 0..60 {
        drag.advance(1. / 60.);
    }
    assert!(drag.free[i].is_none());
    drag.reset(i);
    assert!(field(&c, b, 0., &drag).sample(150., 420.) > 0.);
}

#[test]
#[ignore = "native synthetic inline/push/fallback power motion; never invokes real actions"]
fn power_visuals_use_shared_field_and_settle_without_rebuild_or_idle_work() {
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let c = Config::load(None).unwrap();
    let b = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 480,
    };
    let overlay = Overlay::new(awl_platform::Monitor {
        name: "Awl synthetic pinned power".into(),
        bounds: b,
        work: b,
    })
    .unwrap();
    let drag = SectionDrag::new(power_section::sections(&c, 640., 480.).unwrap().len());
    let closed = field(&c, b, 0., &drag);
    let frame = FrameGeometry::from_field(b, 96, &closed).unwrap();
    let baseline = BorderField::new(640., 480., c.border_spec(640., 480.).unwrap())
        .unwrap()
        .with_sections(
            c.sections_for(640., 480.).unwrap(),
            c.frame.merge_blend_radius,
        )
        .unwrap();
    let before_frame = FrameGeometry::from_field(b, 96, &baseline).unwrap();
    println!(
        "power_reserved_strip_bytes_before={} after={} rectangles={:?}",
        before_frame
            .strips
            .iter()
            .map(|r| r.width as u64 * r.height as u64 * 4)
            .sum::<u64>(),
        frame
            .strips
            .iter()
            .map(|r| r.width as u64 * r.height as u64 * 4)
            .sum::<u64>(),
        frame.strips
    );
    overlay.apply_region(&frame).unwrap();
    let superset = FrameGeometry::from_field(b, 96, &field(&c, b, 180., &drag)).unwrap();
    let superset_region = awl_platform::Region::for_frame(&superset).unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    let color = c.color().unwrap();
    let mut scene = renderer
        .attach_field(
            overlay.hwnd,
            &frame,
            &closed.shader_snapshot(b, 96).unwrap(),
            color,
        )
        .unwrap();
    let ids = scene.surface_ids();
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/pinned-power-fixtures");
    std::fs::create_dir_all(&out).unwrap();
    let mut updates = 0;
    for count in [2, 6, 7] {
        let cats = vec![C::Home; count];
        let mut state = Groups::default();
        state.status_enabled = true;
        state.selected = Some(C::Home);
        let mut motion = DockMotion::default();
        let layout = state.layout(58.5, 480., 1., &cats).unwrap();
        motion.update(layout.clone(), 0.);
        state.act(Hit::Power, &layout);
        for open in [true, false] {
            overlay.apply_motion_region(&superset_region, &[]).unwrap();
            state.power_open = open;
            for step in 0..36 {
                let (mut l, active) =
                    motion.update(state.layout(58.5, 480., 1., &cats).unwrap(), 1. / 60.);
                let f = field(&c, b, 180. * f64::from(l.panel_progress), &drag);
                let shader = f.shader_snapshot(b, 96).unwrap();
                power_section::place(&mut l, &shader);
                renderer.home_dock = Some(l.clone());
                renderer
                    .update_scene(&mut scene, &frame, &shader, color)
                    .unwrap();
                updates += 1;
                assert_eq!(scene.surface_ids(), ids);
                assert!(scene.content_surfaces() > 0);
                if step == 35 {
                    assert!(!active);
                    let exact = FrameGeometry::from_field(b, 96, &f).unwrap();
                    overlay.apply_region(&exact).unwrap();
                    if open {
                        for (i, r) in l.power_actions.iter().enumerate() {
                            let p = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
                            assert!(f.sample(p.0 as f64, p.1 as f64) <= 0.);
                            assert_eq!(l.hit(p.0, p.1), Some(Hit::PowerAction(i)));
                        }
                    }
                    renderer
                        .export_shader_frame(
                            &frame,
                            &shader,
                            color,
                            &out.join(format!("power-{count}-{open}.bgra")),
                        )
                        .unwrap();
                }
            }
        }
    }
    assert_eq!(renderer.scene_rebuilds, 0);
    assert_eq!(renderer.empty_content_commits, 0);
    let before = (renderer.presents, renderer.commits);
    println!(
        "POWER_IDLE_BEGIN presents={} commits={} updates={updates}",
        before.0, before.1
    );
    std::thread::sleep(std::time::Duration::from_secs(10));
    assert_eq!(before, (renderer.presents, renderer.commits));
    println!(
        "POWER_IDLE_END presents={} commits={} rebuilds=0 empty_content=0",
        renderer.presents, renderer.commits
    );
    renderer.release_scene(scene);
}
