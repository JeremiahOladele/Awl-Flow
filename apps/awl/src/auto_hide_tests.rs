//! Synthetic native rendering evidence; never hides taskbars or requests power.
use super::*;

fn field(c: &Config, b: Rect, value: [f32; 4]) -> (BorderField, Vec<Rect>) {
    let windows = shell_geometry::windows(
        c,
        vec![WindowBite {
            creation_id: 1,
            piece_index: 0,
            x0: 0.,
            y0: 0.,
            x1: b.width as f64,
            y1: b.height as f64,
        }],
        b.width as f64,
        b.height as f64,
        value,
    );
    let cuts = shell_geometry::opaque(c, vec![b], 96, b.width, b.height, value);
    let f = BorderField::new(
        b.width as f64,
        b.height as f64,
        c.border_spec(b.width as f64, b.height as f64).unwrap(),
    )
    .unwrap()
    .with_windows(
        windows,
        WindowSpec {
            margin: c.frame.window_margin,
            smoothing: c.frame.window_smoothing,
            corner_radius: c.frame.window_corner_radius,
        },
    )
    .unwrap()
    .with_straight_edge_guard()
    .without_rects(
        cuts.iter()
            .map(|r| WindowBite {
                creation_id: 1,
                piece_index: 0,
                x0: r.x as f64,
                y0: r.y as f64,
                x1: r.right() as f64,
                y1: r.bottom() as f64,
            })
            .collect(),
    )
    .unwrap();
    (f, cuts)
}

#[test]
#[ignore = "native covered-edge motion / exact region / idle; synthetic content only"]
fn covered_edges_ease_on_fixed_surfaces_and_settle_exactly() {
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
        name: "Awl synthetic edge reveal".into(),
        bounds: b,
        work: b,
    })
    .unwrap();
    let base = BorderField::new(640., 480., c.border_spec(640., 480.).unwrap()).unwrap();
    let frame = FrameGeometry::from_field(b, 96, &base).unwrap();
    let region = awl_platform::Region::for_frame(&frame).unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    let mut state = awl_core::home_dock::State::default();
    state.expanded = true;
    renderer.home_dock = state.layout(58.5, 480., 1., 3);
    let (hidden, _) = field(&c, b, [0.; 4]);
    let shader = hidden.shader_snapshot(b, 96).unwrap();
    let mut scene = renderer
        .attach_field(overlay.hwnd, &frame, &shader, c.color().unwrap())
        .unwrap();
    let ids = scene.surface_ids();
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/autohide-fixtures");
    std::fs::create_dir_all(&out).unwrap();
    renderer
        .export_shader_frame(
            &frame,
            &shader,
            c.color().unwrap(),
            &out.join("hidden.bgra"),
        )
        .unwrap();
    let worker = awl_platform::ExactRegionWorker::new(overlay.hwnd);
    let mut generation = 0;
    let mut updates = 0;
    for edge in 0..4 {
        let mut reveal = awl_core::auto_hide::Reveal::default();
        for open in [true, false] {
            overlay.apply_motion_region(&region, &[]).unwrap();
            for _ in 0..14 {
                let mut contact = [false; 4];
                contact[edge] = open;
                reveal.update(contact, false, 1. / 60.);
                let (f, _) = field(&c, b, reveal.values());
                let shader = f.shader_snapshot(b, 96).unwrap();
                renderer
                    .update_scene(&mut scene, &frame, &shader, c.color().unwrap())
                    .unwrap();
                updates += 1;
                assert_eq!(scene.surface_ids(), ids);
                assert!(scene.content_surfaces() > 0);
            }
            assert!(!reveal.active());
            let (f, cuts) = field(&c, b, reveal.values());
            let shader = f.shader_snapshot(b, 96).unwrap();
            renderer
                .export_shader_frame(
                    &frame,
                    &shader,
                    c.color().unwrap(),
                    &out.join(format!("edge-{edge}-{open}.bgra")),
                )
                .unwrap();
            generation += 1;
            worker.submit(0, generation, b, 96, f, cuts);
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
            loop {
                if let Some(completion) = worker.try_recv() {
                    match completion {
                        awl_platform::ExactRegionCompletion::Ready(p) => {
                            assert!(p.is_current(&[generation], false));
                            let s = [(320, 5), (635, 240), (320, 475), (29, 82)];
                            for (i, (x, y)) in s.into_iter().enumerate() {
                                assert_eq!(
                                    p.region.contains(x, y),
                                    open && edge == i,
                                    "edge={edge} open={open} sample={i}"
                                );
                            }
                            assert!(!p.region.contains(320, 240));
                            overlay.install_prepared_region(p.region).unwrap();
                        }
                        awl_platform::ExactRegionCompletion::Failed(f) => panic!("{}", f.message),
                    }
                    break;
                }
                assert!(std::time::Instant::now() < deadline, "exact worker timeout");
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        }
    }
    assert_eq!(renderer.scene_rebuilds, 0);
    assert_eq!(renderer.empty_content_commits, 0);
    let before = (renderer.presents, renderer.commits);
    println!(
        "EDGE_IDLE_BEGIN presents={} commits={} updates={updates} rebuilds=0 empty_content=0",
        before.0, before.1
    );
    std::thread::sleep(std::time::Duration::from_secs(10));
    assert_eq!(before, (renderer.presents, renderer.commits));
    println!(
        "EDGE_IDLE_END presents={} commits={}",
        renderer.presents, renderer.commits
    );
    renderer.release_scene(scene);
}
