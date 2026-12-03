//! Synthetic native rendering evidence; never hides taskbars or requests power.
use super::*;

fn field(c: &Config, b: Rect, value: [f32; 4]) -> (BorderField, Vec<Rect>) {
    let windows = shell_geometry::windows(
        c,
        vec![WindowBite {
            creation_id: 1,
            piece_index: 0,
            x0: -8.,
            y0: -8.,
            x1: b.width as f64 + 8.,
            y1: b.height as f64 + 8.,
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
                            if open {
                                let ends = [
                                    [(5, 5), (635, 5)],
                                    [(635, 5), (635, 475)],
                                    [(5, 475), (635, 475)],
                                    [(29, 5), (29, 475)],
                                ];
                                for (x, y) in ends[edge] {
                                    assert_eq!(
                                        p.region.contains(x, y),
                                        base.sample(x as f64, y as f64) < 0.,
                                        "full-span endpoint edge={edge}"
                                    );
                                }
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

#[test]
#[ignore = "native full-edge production control preview; generated icons only"]
fn full_edge_production_controls_preview() {
    use awl_core::home_dock::{Category, Groups};
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let mut c = Config::load(None).unwrap();
    c.home_dock = true;
    c.frame.border_left_thickness = Some(46.8);
    c.frame.border_top_thickness = Some(12.);
    c.frame.border_right_thickness = Some(12.);
    c.frame.border_bottom_thickness = Some(12.);
    let b = Rect {
        x: 0,
        y: 0,
        width: 1600,
        height: 900,
    };
    let overlay = Overlay::new(awl_platform::Monitor {
        name: "Awl generated full edge review".into(),
        bounds: b,
        work: b,
    })
    .unwrap();
    let base = BorderField::new(1600., 900., c.border_spec(1600., 900.).unwrap()).unwrap();
    let frame = FrameGeometry::from_field(b, 96, &base).unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.border_opacity = 1.;
    renderer.frame_underlay = true;
    renderer.theme = awl_core::theme::Theme {
        border: [0.025, 0.07, 0.06, 1.],
        hover: [0.13, 0.35, 0.30, 1.],
        text: [0.94, 0.97, 0.95, 1.],
        themed: true,
    };
    let mut state = Groups::default();
    state.selected = Some(Category::Home);
    let categories = vec![Category::Home; 12];
    let view = home_layout(&c, &state, b, 96, &categories).unwrap();
    renderer.home_dock = Some(view.clone());
    renderer.dock_icons = (0..12)
        .map(|_| awl_render::DockIcon {
            pixels: awl_platform::dock::generic(32, 0),
            size: 32,
            active: false,
            running: true,
        })
        .collect();
    let scene = renderer
        .attach_field(
            overlay.hwnd,
            &frame,
            &base.shader_snapshot(b, 96).unwrap(),
            renderer.theme.border,
        )
        .unwrap();
    let ids = scene.surface_ids();
    let out =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/full-edge-reveal-review");
    std::fs::create_dir_all(&out).unwrap();
    renderer
        .export_shader_frame(
            &frame,
            &base.shader_snapshot(b, 96).unwrap(),
            renderer.theme.border,
            &out.join("uncovered.bgra"),
        )
        .unwrap();
    for edge in 0..4 {
        let mut reveal = [0.; 4];
        reveal[edge] = 1.;
        let (f, _) = field(&c, b, reveal);
        let shader = f.shader_snapshot(b, 96).unwrap();
        renderer
            .redraw_field(&scene, &shader, renderer.theme.border)
            .unwrap();
        assert_eq!(scene.surface_ids(), ids);
        if edge == 3 {
            let exact =
                awl_platform::Region::for_frame(&FrameGeometry::from_field(b, 96, &f).unwrap())
                    .unwrap();
            let mut controls = vec![view.power];
            controls.extend(view.logo);
            if let Some(rows) = view.status {
                controls.extend(rows);
            }
            for tab in &view.tabs {
                controls.push(tab.header);
                controls.extend(tab.items.iter().copied());
            }
            for r in controls {
                let x = ((r[0] + r[2]) / 2.) as i32;
                let y = ((r[1] + r[3]) / 2.) as i32;
                assert!(exact.contains(x, y), "production control center clipped");
            }
        }
        renderer
            .export_shader_frame(
                &frame,
                &shader,
                renderer.theme.border,
                &out.join(format!("covered-edge-{edge}.bgra")),
            )
            .unwrap();
    }
    assert_eq!(renderer.scene_rebuilds, 0);
    assert_eq!(renderer.empty_content_commits, 0);
    println!(
        "full_edge_preview exports=5 generated_icons=true controls_input=true stable_surfaces=true rebuilds=0 empty_commits=0"
    );
    renderer.release_scene(scene);
}

fn detail_window_fixture(
    c: &Config,
    b: Rect,
    dpi: u32,
    reference: BorderField,
    section: &awl_core::Section,
    depth: f64,
    pose: Option<awl_core::drag::FreeSection>,
    protect: bool,
    normal: bool,
) -> (BorderField, Vec<Rect>) {
    let scale = dpi as f64 / 96.;
    let width = b.width as f64 / scale;
    let height = b.height as f64 / scale;
    let raw = if normal {
        Rect {
            x: 0,
            y: (height * 0.2 * scale) as i32,
            width: (width * 0.7 * scale) as i32,
            height: (height * 0.8 * scale) as i32,
        }
    } else {
        b
    };
    let mut ws = shell_geometry::windows(
        c,
        vec![WindowBite {
            creation_id: 1,
            piece_index: 0,
            x0: raw.x as f64 / scale - 8.,
            y0: raw.y as f64 / scale - 8.,
            x1: raw.right() as f64 / scale + 8.,
            y1: raw.bottom() as f64 / scale + 8.,
        }],
        width,
        height,
        [0., 0., 0., 1.],
    );
    let mut cuts = shell_geometry::opaque(c, vec![raw], dpi, b.width, b.height, [0., 0., 0., 1.]);
    if protect {
        shell_geometry::protect_detail(
            c,
            &awl_platform::tracking::Tracker::new(),
            &mut ws,
            &mut cuts,
            dpi,
            hover_detail::coverage(section, depth, pose),
        );
    }
    let field = reference
        .with_windows(
            ws,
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
                    x0: r.x as f64 / scale,
                    y0: r.y as f64 / scale,
                    x1: r.right() as f64 / scale,
                    y1: r.bottom() as f64 / scale,
                })
                .collect(),
        )
        .unwrap();
    (field, cuts)
}

#[test]
#[ignore = "native before/after surface rectangle and byte diagnosis; generated data"]
fn detail_surface_allocation_diagnosis() {
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let mut c = Config::load(None).unwrap();
    c.home_dock = true;
    c.frame.border_left_thickness = Some(46.8);
    let b = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 480,
    };
    let overlay = Overlay::new(awl_platform::Monitor {
        name: "Awl generated surface diagnosis".into(),
        bounds: b,
        work: b,
    })
    .unwrap();
    let mut renderer = Renderer::new().unwrap();
    renderer.frame_underlay = true;
    let mut d = hover_detail::Detail::default();
    d.y = 445.;
    d.text = "Generated detail".into();
    d.fit(&renderer, 46.8, 640.).unwrap();
    let section = hover_detail::sections(&c, 640., 480., &d)
        .unwrap()
        .into_iter()
        .find(|s| s.id == hover_detail::ID)
        .unwrap();
    let full = BorderField::new(640., 480., c.border_spec(640., 480.).unwrap())
        .unwrap()
        .with_sections(vec![section.clone()], c.frame.merge_blend_radius)
        .unwrap();
    let attached = FrameGeometry::from_field(b, 96, &full).unwrap();
    let mut rows = Vec::new();
    for protect in [false, true] {
        let mut scene = renderer
            .attach_field(
                overlay.hwnd,
                &attached,
                &full.shader_snapshot(b, 96).unwrap(),
                c.color().unwrap(),
            )
            .unwrap();
        let start = (renderer.scene_rebuilds, renderer.populated_swaps);
        for (phase, depth, pose) in [
            ("closed", 0., None),
            ("open", d.depth, None),
            (
                "detached",
                d.depth,
                Some(awl_core::drag::FreeSection {
                    center: [220., 400.],
                    size: [d.depth - 46.8, 44.],
                }),
            ),
            ("reattached", d.depth, None),
        ] {
            let mut drag = awl_core::drag::SectionDrag::new(1);
            drag.free[0] = pose;
            let reference = drag
                .apply(full.clone().with_section_depths(&[depth]).unwrap())
                .unwrap();
            let (f, _) =
                detail_window_fixture(&c, b, 96, reference, &section, depth, pose, protect, false);
            let motion = f.motion_frame(b, 96, &attached.strips).unwrap();
            renderer
                .update_scene(
                    &mut scene,
                    &motion,
                    &f.shader_snapshot(b, 96).unwrap(),
                    c.color().unwrap(),
                )
                .unwrap();
            println!(
                "SURFACE_DIAG after={protect} phase={phase} rects={:?} buffer_bytes={} label_bytes={} rebuilds={} populated_swaps={} empty={}",
                motion.strips,
                scene.pixel_buffer_bytes,
                scene.label_texture_bytes,
                renderer.scene_rebuilds - start.0,
                renderer.populated_swaps - start.1,
                renderer.empty_content_commits
            );
            rows.push((
                motion.strips,
                scene.pixel_buffer_bytes,
                scene.label_texture_bytes,
                renderer.scene_rebuilds - start.0,
                renderer.populated_swaps - start.1,
            ));
        }
        renderer.release_scene(scene);
    }
    assert_eq!(
        &rows[..4],
        &rows[4..],
        "reservation changed allocation timing/bytes"
    );
}

#[test]
#[ignore = "native detail lifecycle matrix; generated labels, exact input, covered text and idle"]
fn covered_detail_growth_preview_and_idle() {
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let mut c = Config::load(None).unwrap();
    c.home_dock = true;
    c.frame.border_left_thickness = Some(46.8);
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    let out =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/detail-reveal-final-review");
    std::fs::create_dir_all(&out).unwrap();
    let labels = [
        "Fixture application",
        "64% charged",
        "Fixture network - connected",
        "Bluetooth on",
        "Fixture clock text",
    ];
    let mut cases = 0;
    let mut steps = 0;
    let mut exports = 0;
    for dpi in [96, 120, 144] {
        let scale = dpi as f64 / 96.;
        let b = Rect {
            x: 0,
            y: 0,
            width: (640. * scale) as i32,
            height: (480. * scale) as i32,
        };
        let overlay = Overlay::new(awl_platform::Monitor {
            name: "Awl generated detail lifecycle".into(),
            bounds: b,
            work: b,
        })
        .unwrap();
        for normal in [false, true] {
            for y in [30., 240., 450.] {
                for (kind, text) in labels.iter().enumerate() {
                    let mut d = hover_detail::Detail::default();
                    d.y = y;
                    d.text = (*text).into();
                    d.fit(&renderer, 46.8, 640.).unwrap();
                    let (_, measured) = renderer
                        .fit_detail_text(text, (hover_detail::DEPTH - 46.8 - 20.) as f32)
                        .unwrap();
                    assert!(measured <= (d.depth - 46.8 - 20.) as f32 + 0.01);
                    d.growth.target(1.);
                    d.growth.advance(1.);
                    let section = hover_detail::sections(&c, 640., 480., &d)
                        .unwrap()
                        .into_iter()
                        .find(|s| s.id == hover_detail::ID)
                        .unwrap();
                    d.growth.target(0.);
                    d.growth.advance(1.);
                    d.growth.target(1.);
                    let full = BorderField::new(640., 480., c.border_spec(640., 480.).unwrap())
                        .unwrap()
                        .with_sections(vec![section.clone()], c.frame.merge_blend_radius)
                        .unwrap();
                    let frame = FrameGeometry::from_field(b, dpi, &full).unwrap();
                    assert_eq!(frame.strips.len(), 4);
                    let closed = full.clone().with_section_depths(&[0.]).unwrap();
                    let mut scene = renderer
                        .attach_field(
                            overlay.hwnd,
                            &frame,
                            &closed.shader_snapshot(b, dpi).unwrap(),
                            c.color().unwrap(),
                        )
                        .unwrap();
                    let mut ids = scene.surface_ids();
                    let start = (renderer.scene_rebuilds, renderer.populated_swaps);
                    let worker = awl_platform::ExactRegionWorker::new(overlay.hwnd);
                    let mut closed_before = None;
                    for n in 0..27 {
                        // closed, six growing steps, twelve free position-only moves,
                        // reattach, six retracting steps, then settled closed.
                        if n == 1 {
                            d.growth.target(1.);
                        }
                        if n == 20 {
                            d.growth.target(0.);
                        }
                        if n > 0 {
                            d.growth.advance(1. / 30.);
                        }
                        let depth = if n == 0 {
                            0.
                        } else {
                            d.active_depth(section.depth)
                        };
                        let pose = (n >= 7 && n < 19).then(|| awl_core::drag::FreeSection {
                            center: [220. + (n - 7) as f64, y.clamp(30., 450.)],
                            size: [(d.depth - 46.8).max(2.), 44.],
                        });
                        let mut drag = awl_core::drag::SectionDrag::new(1);
                        drag.free[0] = pose;
                        let reference = drag
                            .apply(full.clone().with_section_depths(&[depth]).unwrap())
                            .unwrap();
                        let (f, cuts) = detail_window_fixture(
                            &c,
                            b,
                            dpi,
                            reference.clone(),
                            &section,
                            depth,
                            pose,
                            true,
                            normal,
                        );
                        let motion = f.motion_frame(b, dpi, &frame.strips).unwrap();
                        let previous = (renderer.scene_rebuilds, renderer.populated_swaps);
                        renderer
                            .update_scene(
                                &mut scene,
                                &motion,
                                &f.shader_snapshot(b, dpi).unwrap(),
                                c.color().unwrap(),
                            )
                            .unwrap();
                        let transitions = u64::from(n >= 7) + u64::from(n >= 19);
                        assert_eq!(scene.content_surfaces(), if pose.is_some() { 5 } else { 4 });
                        assert_eq!(renderer.scene_rebuilds - start.0, transitions);
                        assert_eq!(renderer.populated_swaps - start.1, transitions);
                        if n == 7 || n == 19 {
                            assert_eq!(renderer.populated_swaps, previous.1 + 1);
                            assert_ne!(scene.surface_ids(), ids);
                            ids = scene.surface_ids();
                        } else {
                            assert_eq!(scene.surface_ids(), ids);
                            assert_eq!(
                                (renderer.scene_rebuilds, renderer.populated_swaps),
                                previous
                            );
                        }
                        assert_eq!(renderer.empty_content_commits, 0);
                        if n == 0 {
                            closed_before = Some((f.clone(), cuts.clone()));
                        }
                        if n == 26 {
                            assert_eq!(depth, 0.);
                            assert!(!d.growth.active());
                            let (old, old_cuts) = closed_before.as_ref().unwrap();
                            assert_eq!(&cuts, old_cuts);
                            for py in (0..b.height).step_by(7) {
                                for px in (0..b.width).step_by(7) {
                                    assert_eq!(
                                        f.sample(px as f64 / scale, py as f64 / scale),
                                        old.sample(px as f64 / scale, py as f64 / scale)
                                    );
                                }
                            }
                        }
                        if let Some(bounds) = hover_detail::coverage(&section, depth, pose) {
                            // Whole body, every physical pixel center, at every simulated step.
                            for py in (bounds[1] * scale).ceil() as i32
                                ..(bounds[3] * scale).floor() as i32
                            {
                                for px in (bounds[0] * scale).ceil() as i32
                                    ..(bounds[2] * scale).floor() as i32
                                {
                                    let (x, y) =
                                        ((px as f64 + 0.5) / scale, (py as f64 + 0.5) / scale);
                                    assert_eq!(
                                        f.sample(x, y) < 0.,
                                        reference.sample(x, y) < 0.,
                                        "detail paint coverage mismatch"
                                    );
                                }
                            }
                        }
                        worker.submit(0, n + 1, b, dpi, f.clone(), cuts.clone());
                        let deadline =
                            std::time::Instant::now() + std::time::Duration::from_secs(15);
                        loop {
                            if let Some(result) = worker.try_recv() {
                                match result {
                                    awl_platform::ExactRegionCompletion::Ready(p) => {
                                        assert!(p.is_current(&[n + 1], false));
                                        if let Some(bounds) =
                                            hover_detail::coverage(&section, depth, pose)
                                        {
                                            if n == 6 || n == 18 {
                                                // Preserve the original explicit positive-body witnesses.
                                                for y in [
                                                    bounds[1] + 10.,
                                                    (bounds[1] + bounds[3]) / 2.,
                                                    bounds[3] - 10.,
                                                ] {
                                                    let x = (bounds[0] + bounds[2]) / 2.;
                                                    assert!(reference.sample(x, y) < 0.);
                                                    assert!(
                                                        p.region.contains(
                                                            (x * scale) as i32,
                                                            (y * scale) as i32
                                                        ),
                                                        "detail body input clipped"
                                                    );
                                                }
                                            }
                                            // Extend the existing two-pixel contour-fringe check to
                                            // every body pixel, rather than only nine witnesses.
                                            for py in (bounds[1] * scale).ceil() as i32
                                                ..(bounds[3] * scale).floor() as i32
                                            {
                                                for px in (bounds[0] * scale).ceil() as i32
                                                    ..(bounds[2] * scale).floor() as i32
                                                {
                                                    // PtInRegion tests this integer point, whereas
                                                    // paint coverage above tests pixel centers.
                                                    let distance = f.sample(
                                                        px as f64 / scale,
                                                        py as f64 / scale,
                                                    );
                                                    if distance < -2. / scale {
                                                        assert!(
                                                            p.region.contains(px, py),
                                                            "body pixel missing from input"
                                                        );
                                                    }
                                                    if distance > 2. / scale {
                                                        assert!(
                                                            !p.region.contains(px, py),
                                                            "input outside body coverage"
                                                        );
                                                    }
                                                }
                                            }
                                            for fy in [0.25, 0.5, 0.75] {
                                                for fx in [0.25, 0.5, 0.75] {
                                                    let x =
                                                        bounds[0] + (bounds[2] - bounds[0]) * fx;
                                                    let y =
                                                        bounds[1] + (bounds[3] - bounds[1]) * fy;
                                                    if f.sample(x, y) < -2. / scale {
                                                        assert!(
                                                            p.region.contains(
                                                                (x * scale) as i32,
                                                                (y * scale) as i32
                                                            ),
                                                            "detail input clipped"
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                        assert!(!p.region.contains(
                                            (500. * scale) as i32,
                                            (240. * scale) as i32
                                        ));
                                        overlay.install_prepared_region(p.region).unwrap();
                                    }
                                    awl_platform::ExactRegionCompletion::Failed(f) => {
                                        panic!("{}", f.message)
                                    }
                                }
                                break;
                            }
                            assert!(std::time::Instant::now() < deadline, "exact worker timeout");
                            std::thread::sleep(std::time::Duration::from_millis(1));
                        }
                        if dpi == 120 && !normal && y == 450. && [6, 18, 26].contains(&n) {
                            let name = format!("kind-{kind}-step-{n}");
                            for (suffix, field) in [("covered", &f), ("reference", &reference)] {
                                renderer
                                    .export_shader_frame(
                                        &motion,
                                        &field.shader_snapshot(b, dpi).unwrap(),
                                        c.color().unwrap(),
                                        &out.join(format!("{name}-{suffix}.bgra")),
                                    )
                                    .unwrap();
                                exports += 1;
                            }
                        }
                        steps += 1;
                    }
                    renderer.release_scene(scene);
                    cases += 1;
                }
            }
        }
    }
    let before = (renderer.presents, renderer.commits);
    println!(
        "DETAIL_IDLE_BEGIN presents={} commits={} cases={cases} steps={steps} exports={exports} empty_commits=0",
        before.0, before.1
    );
    std::thread::sleep(std::time::Duration::from_secs(10));
    assert_eq!(before, (renderer.presents, renderer.commits));
    println!(
        "DETAIL_IDLE_END presents={} commits={} idle_delta=0/0 lifecycle=4/5/4 exact_input=true",
        renderer.presents, renderer.commits
    );
}

#[test]
#[ignore = "native expanded process usage details, generated previews and closed idle"]
fn usage_details_coverage_lifecycle_and_idle() {
    use awl_core::home_dock::{Category, Groups, Hit};
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let mut c = Config::load(None).unwrap();
    c.home_dock = true;
    c.frame.border_left_thickness = Some(46.8);
    let mut renderer = Renderer::new().unwrap();
    renderer.frame_underlay = true;
    renderer.logo = Some(awl_render::DockIcon {
        pixels: awl_platform::image::decode(include_bytes!("../../../assets/awl-mark.png"), 48, 48)
            .unwrap()
            .into(),
        size: 48,
        active: false,
        running: false,
    });
    assert!(renderer.gpu_active());
    let out =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/compact-usage-details-review");
    std::fs::create_dir_all(&out).unwrap();
    let mut cases = 0;
    for dpi in [96, 120, 144] {
        let scale = dpi as f64 / 96.;
        let b = Rect {
            x: 0,
            y: 0,
            width: (800. * scale) as i32,
            height: (600. * scale) as i32,
        };
        let overlay = Overlay::new(awl_platform::Monitor {
            name: "Awl generated usage fixture".into(),
            bounds: b,
            work: b,
        })
        .unwrap();
        renderer.home_dock = crate::home_layout(&c, &Groups::default(), b, dpi, &Category::ALL);
        for hit in [Hit::Logo, Hit::App(0), Hit::BackgroundApp(0)] {
            for normal in [false, true] {
                let mut d = hover_detail::Detail::default();
                d.y = if hit == Hit::Logo { 20. } else { 580. };
                // 0.7.0 (AWL_070.md H8): the logo's title as the app sets it.
                d.text = if hit == Hit::Logo {
                    hover_detail::logo_title()
                } else {
                    "Generated application".into()
                };
                d.observe(Some(hit), 0, 0., false);
                assert_eq!(d.ready(0.2), Some(hit));
                d.growth.advance(1.);
                d.usage_target = awl_platform::usage::current();
                assert!(!d.has_usage());
                assert!(d.enter_body(true));
                d.metrics.advance(1.);
                d.fit(&renderer, 46.8, 800.).unwrap();
                let sections = hover_detail::sections(&c, 800., 600., &d).unwrap();
                let index = sections
                    .iter()
                    .position(|s| s.id == hover_detail::ID)
                    .unwrap();
                let section = sections[index].clone();
                assert_eq!(section.label, d.text);
                assert_eq!(section.to - section.from, awl_core::usage::HEIGHT);
                assert!(section.from >= 8. && section.to <= 592.);
                let base = BorderField::new(800., 600., c.border_spec(800., 600.).unwrap())
                    .unwrap()
                    .with_sections(sections, c.frame.merge_blend_radius)
                    .unwrap();
                let startup = BorderField::new(800., 600., c.border_spec(800., 600.).unwrap())
                    .unwrap()
                    .with_sections(
                        hover_detail::sections(&c, 800., 600., &Default::default()).unwrap(),
                        c.frame.merge_blend_radius,
                    )
                    .unwrap();
                let allocation = FrameGeometry::from_field(b, dpi, &startup).unwrap();
                assert_eq!(allocation.strips.len(), 4);
                let mut depths = vec![0.; base.shader_snapshot(b, dpi).unwrap().labels.len()];
                let closed = base.clone().with_section_depths(&depths).unwrap();
                let mut scene = renderer
                    .attach_field(
                        overlay.hwnd,
                        &allocation,
                        &closed.shader_snapshot(b, dpi).unwrap(),
                        c.color().unwrap(),
                    )
                    .unwrap();
                let start = (renderer.scene_rebuilds, renderer.populated_swaps);
                let mut ids = scene.surface_ids();
                d.growth.target(0.);
                d.growth.advance(1.);
                d.growth.target(1.);
                for step in 0..19 {
                    d.growth.advance(1. / 30.);
                    if step == 12 {
                        d.growth.target(0.);
                    }
                    let depth = d.active_depth(section.depth);
                    depths[index] = depth;
                    let pose = (6..11)
                        .contains(&step)
                        .then(|| awl_core::drag::FreeSection {
                            center: [400. + step as f64, 300.],
                            size: [d.depth - 46.8, awl_core::usage::HEIGHT],
                        });
                    let mut reference = base.clone().with_section_depths(&depths).unwrap();
                    if let Some(p) = pose {
                        reference = reference
                            .with_free_section(index, p.center, p.size)
                            .unwrap();
                    }
                    let (field, cuts) = detail_window_fixture(
                        &c,
                        b,
                        dpi,
                        reference.clone(),
                        &section,
                        depth,
                        pose,
                        true,
                        normal,
                    );
                    let motion = field.motion_frame(b, dpi, &allocation.strips).unwrap();
                    renderer.detail_usage = Some(if step == 3 {
                        Default::default()
                    } else {
                        awl_core::usage::Reading {
                            cpu: Some(125),
                            ram: Some(37),
                            mib: Some(512),
                            gpu: Some(273),
                        }
                    });
                    renderer
                        .update_scene(
                            &mut scene,
                            &motion,
                            &field.shader_snapshot(b, dpi).unwrap(),
                            c.color().unwrap(),
                        )
                        .unwrap();
                    assert_eq!(scene.content_surfaces(), if pose.is_some() { 5 } else { 4 });
                    let swaps = u64::from(step >= 6) + u64::from(step >= 11);
                    assert_eq!(
                        (
                            renderer.scene_rebuilds - start.0,
                            renderer.populated_swaps - start.1
                        ),
                        (swaps, swaps)
                    );
                    if step == 6 || step == 11 {
                        assert_ne!(scene.surface_ids(), ids);
                        ids = scene.surface_ids();
                    } else {
                        assert_eq!(scene.surface_ids(), ids);
                    }
                    assert_eq!(renderer.empty_content_commits, 0);
                    if let Some(body) = hover_detail::coverage(&section, depth, pose) {
                        for y in ((body[1] * scale).ceil() as i32..(body[3] * scale).floor() as i32)
                            .step_by(3)
                        {
                            for x in ((body[0] * scale).ceil() as i32
                                ..(body[2] * scale).floor() as i32)
                                .step_by(3)
                            {
                                let (px, py) = (x as f64 / scale, y as f64 / scale);
                                assert_eq!(
                                    field.sample(px, py) < 0.,
                                    reference.sample(px, py) < 0.
                                );
                            }
                        }
                    }
                    let exact = FrameGeometry::from_field(b, dpi, &field).unwrap();
                    let input = awl_platform::Region::for_frame(&exact).unwrap();
                    if let Some(body) = hover_detail::coverage(&section, depth, pose) {
                        for y in ((body[1] * scale).ceil() as i32..(body[3] * scale).floor() as i32)
                            .step_by(3)
                        {
                            for x in ((body[0] * scale).ceil() as i32
                                ..(body[2] * scale).floor() as i32)
                                .step_by(3)
                            {
                                let distance = field.sample(x as f64 / scale, y as f64 / scale);
                                if distance < -2. / scale {
                                    assert!(input.contains(x, y));
                                }
                                if distance > 2. / scale {
                                    assert!(!input.contains(x, y));
                                }
                            }
                        }
                    }
                    overlay.apply_region_excluding(&exact, &cuts).unwrap();
                    if dpi == 120 && !normal && [3, 5, 10].contains(&step) {
                        renderer
                            .export_shader_frame(
                                &motion,
                                &field.shader_snapshot(b, dpi).unwrap(),
                                c.color().unwrap(),
                                &out.join(format!("case-{cases}-step-{step}.bgra")),
                            )
                            .unwrap();
                    }
                }
                assert_eq!(d.growth.value, 0.);
                assert!(!d.growth.active());
                renderer.release_scene(scene);
                cases += 1;
                println!("USAGE_CASE completed={cases} dpi={dpi} normal={normal}");
            }
        }
    }
    let worker = awl_platform::usage::Worker::new().unwrap();
    worker.set(vec![awl_platform::usage::current()]);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    loop {
        if let Some(values) = worker.take() {
            if values[0].cpu.is_some() {
                assert!(values[0].mib.is_some());
                break;
            }
        }
        assert!(
            std::time::Instant::now() < deadline,
            "visible sampler deadline"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    // Retargeting coalesces; it cannot force samples faster than the visible cadence.
    worker.set(vec![awl_platform::usage::current(), None]);
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert!(worker.take().is_none());
    worker.set(vec![]);
    let before = (renderer.presents, renderer.commits);
    std::thread::sleep(std::time::Duration::from_secs(10));
    assert_eq!(before, (renderer.presents, renderer.commits));
    assert!(worker.take().is_none());
    println!(
        "USAGE_DETAIL cases={cases} frames={} surfaces=4/5/4 position_rebuilds=0 empty_commits=0 closed_idle_delta=0/0",
        cases * 19
    );
}

#[test]
#[ignore = "native generated glyph byte identity inside full-open text bounds"]
fn covered_detail_text_pixels() {
    let _apartment = Apartment::new().unwrap();
    let mut c = Config::load(None).unwrap();
    c.home_dock = true;
    c.frame.border_left_thickness = Some(46.8);
    let mut renderer = Renderer::new().unwrap();
    renderer.frame_underlay = true;
    let out =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/detail-reveal-text-review");
    std::fs::create_dir_all(&out).unwrap();
    let mut comparisons = 0;
    for dpi in [96, 120, 144] {
        let scale = dpi as f64 / 96.;
        let b = Rect {
            x: 0,
            y: 0,
            width: (640. * scale) as i32,
            height: (480. * scale) as i32,
        };
        for (kind, text) in [
            "Fixture application (Unicode: \u{03A9})",
            "64% charged",
            "Fixture network - connected",
            "Bluetooth on",
            "Fixture clock text",
        ]
        .iter()
        .enumerate()
        {
            let mut d = hover_detail::Detail::default();
            d.y = 450.;
            d.text = (*text).into();
            d.fit(&renderer, 46.8, 640.).unwrap();
            d.growth.target(1.);
            d.growth.advance(1.);
            let section = hover_detail::sections(&c, 640., 480., &d)
                .unwrap()
                .into_iter()
                .find(|s| s.id == hover_detail::ID)
                .unwrap();
            let full = BorderField::new(640., 480., c.border_spec(640., 480.).unwrap())
                .unwrap()
                .with_sections(vec![section.clone()], c.frame.merge_blend_radius)
                .unwrap()
                .with_section_depths(&[d.depth])
                .unwrap();
            let frame = FrameGeometry::from_field(b, dpi, &full).unwrap();
            for detached in [false, true] {
                let pose = detached.then_some(awl_core::drag::FreeSection {
                    center: [220., 440.],
                    size: [d.depth - 46.8, 44.],
                });
                let mut drag = awl_core::drag::SectionDrag::new(1);
                drag.free[0] = pose;
                let reference = drag.apply(full.clone()).unwrap();
                let (covered, _) = detail_window_fixture(
                    &c,
                    b,
                    dpi,
                    reference.clone(),
                    &section,
                    d.depth,
                    pose,
                    true,
                    false,
                );
                let motion = covered.motion_frame(b, dpi, &frame.strips).unwrap();
                let snapshot = reference.shader_snapshot(b, dpi).unwrap();
                let bounds = snapshot.labels[0].bounds_physical;
                let mut bytes = Vec::new();
                for (suffix, field) in [("covered", &covered), ("reference", &reference)] {
                    let path = out.join(format!(
                        "dpi-{dpi}-kind-{kind}-free-{detached}-{suffix}.bgra"
                    ));
                    renderer
                        .export_shader_frame(
                            &motion,
                            &field.shader_snapshot(b, dpi).unwrap(),
                            c.color().unwrap(),
                            &path,
                        )
                        .unwrap();
                    bytes.push(std::fs::read(path).unwrap());
                }
                for y in (bounds[1].ceil() as i32).max(0)..(bounds[3].floor() as i32).min(b.height)
                {
                    let left = (bounds[0].ceil() as i32).max(0);
                    let right = (bounds[2].floor() as i32).min(b.width);
                    let start = ((y * b.width + left) * 4) as usize;
                    let end = ((y * b.width + right) * 4) as usize;
                    assert_eq!(
                        &bytes[0][start..end],
                        &bytes[1][start..end],
                        "covering window clipped glyph pixels"
                    );
                }
                comparisons += 1;
            }
        }
    }
    println!("DETAIL_TEXT comparisons={comparisons} mismatched_bytes=0 generated_only=true");
}

#[test]
#[ignore = "targeted synthetic search/controls open-close crash regression, input/lifecycle/idle"]
fn panel_open_contour_regression() {
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let mut c = Config::load(None).unwrap();
    c.home_dock = true;
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    renderer.app_search_names =
        std::sync::Arc::new(vec!["Fixture one".into(), "Fixture two".into()]);
    renderer.app_search_icons = std::sync::Arc::new(
        (0..2)
            .map(|_| awl_render::DockIcon {
                pixels: awl_platform::dock::generic(32, 0),
                size: 32,
                running: false,
                active: false,
            })
            .collect(),
    );
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/panel-crash-review");
    std::fs::create_dir_all(&out).unwrap();
    let mut cases = 0;
    for dpi in [96, 120, 144] {
        let scale = dpi as f64 / 96.;
        let b = Rect {
            x: 0,
            y: 0,
            width: (1600. * scale) as i32,
            height: (900. * scale) as i32,
        };
        let overlay = Overlay::new(awl_platform::Monitor {
            name: "Awl generated panel crash fixture".into(),
            bounds: b,
            work: b,
        })
        .unwrap();
        let sections = hover_detail::sections(&c, 1600., 900., &Default::default()).unwrap();
        let base = BorderField::new(1600., 900., c.border_spec(1600., 900.).unwrap())
            .unwrap()
            .with_sections(sections.clone(), c.frame.merge_blend_radius)
            .unwrap();
        let allocation = FrameGeometry::from_field(b, dpi, &base).unwrap();
        assert_eq!(allocation.strips.len(), 4);
        for id in [awl_core::app_search::ID, awl_core::quick_controls::ID] {
            let index = sections.iter().position(|s| s.id == id).unwrap();
            let closed = base
                .clone()
                .with_section_depths(&vec![0.; sections.len()])
                .unwrap();
            let mut scene = renderer
                .attach_field(
                    overlay.hwnd,
                    &allocation,
                    &closed.shader_snapshot(b, dpi).unwrap(),
                    c.color().unwrap(),
                )
                .unwrap();
            let ids = scene.surface_ids();
            let before = (renderer.scene_rebuilds, renderer.populated_swaps);
            for (step, p) in [
                0.000001, 0.001, 0.01, 0.05, 0.1, 0.25, 0.5, 0.75, 1., 0.5, 0.01, 0.,
            ]
            .into_iter()
            .enumerate()
            {
                let mut depths = vec![0.; sections.len()];
                depths[index] = sections[index].depth * p;
                let field = base.clone().with_section_depths(&depths).unwrap();
                let exact = FrameGeometry::from_field(b, dpi, &field)
                    .expect("targeted panel contour must close");
                let region = awl_platform::Region::for_frame(&exact).unwrap();
                for y in (0..b.height).step_by(43) {
                    for x in (0..b.width).step_by(47) {
                        let d = field.sample(x as f64 / scale, y as f64 / scale);
                        if d < -2. / scale {
                            assert!(region.contains(x, y));
                        }
                        if d > 2. / scale {
                            assert!(!region.contains(x, y));
                        }
                    }
                }
                overlay.apply_region(&exact).unwrap();
                let mut search = awl_core::app_search::State::default();
                search.show();
                search.growth.value = if id == awl_core::app_search::ID {
                    p as f32
                } else {
                    0.
                };
                renderer.app_search = search.view(1600., 900., scale as f32, &[0, 1], false);
                let mut quick = awl_core::quick_controls::Panel::default();
                quick.values = [Some(50), Some(60)];
                quick.growth.value = if id == awl_core::quick_controls::ID {
                    p as f32
                } else {
                    0.
                };
                renderer.quick_controls = quick.view(1600., 900., scale as f32);
                let motion = field.motion_frame(b, dpi, &allocation.strips).unwrap();
                renderer
                    .update_scene(
                        &mut scene,
                        &motion,
                        &field.shader_snapshot(b, dpi).unwrap(),
                        c.color().unwrap(),
                    )
                    .unwrap();
                assert_eq!(scene.content_surfaces(), 4);
                assert_eq!(scene.surface_ids(), ids);
                assert_eq!((renderer.scene_rebuilds, renderer.populated_swaps), before);
                assert_eq!(renderer.empty_content_commits, 0);
                if dpi == 96 && [5, 6, 8, 11].contains(&step) {
                    renderer
                        .export_shader_frame(
                            &motion,
                            &field.shader_snapshot(b, dpi).unwrap(),
                            c.color().unwrap(),
                            &out.join(format!(
                                "search-{}-step-{step}.bgra",
                                id == awl_core::app_search::ID
                            )),
                        )
                        .unwrap();
                }
                cases += 1;
            }
            renderer.release_scene(scene);
            println!(
                "PANEL_CYCLE dpi={dpi} search={} closed=true stable_surfaces=true",
                id == awl_core::app_search::ID
            );
        }
    }
    let before = (renderer.presents, renderer.commits);
    std::thread::sleep(std::time::Duration::from_secs(10));
    assert_eq!(before, (renderer.presents, renderer.commits));
    println!(
        "PANEL_REPAIR cases={cases} surfaces=4 rebuilds=0 empty_commits=0 closed_idle_delta=0/0"
    );
}

#[test]
#[ignore = "native timed baseline/candidate animation input comparison; synthetic panels only"]
fn animation_input_preparation_baseline_and_candidate() {
    let _a = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let mut c = Config::load(None).unwrap();
    c.home_dock = true;
    let b = Rect {
        x: 0,
        y: 0,
        width: 1600,
        height: 900,
    };
    let dpi = 96;
    let overlay = Overlay::new(awl_platform::Monitor {
        name: "Awl synthetic animation timing".into(),
        bounds: b,
        work: b,
    })
    .unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    let mut failures = Vec::new();
    for (kind, id) in [
        ("search", awl_core::app_search::ID),
        ("detail", hover_detail::ID),
        ("category", awl_core::home_dock::OVERFLOW_ID),
    ] {
        let mut detail = hover_detail::Detail::default();
        detail.shown = Some(awl_core::home_dock::Hit::App(0));
        detail.text = "Fixture application".into();
        detail.y = 450.;
        detail.growth.target(1.);
        detail.growth.advance(1.);
        detail.fit(&renderer, 46.8, 1600.).unwrap();
        let sections = hover_detail::sections(&c, 1600., 900., &detail).unwrap();
        let index = sections.iter().position(|s| s.id == id).unwrap();
        let base = BorderField::new(1600., 900., c.border_spec(1600., 900.).unwrap())
            .unwrap()
            .with_sections(sections.clone(), c.frame.merge_blend_radius)
            .unwrap();
        let closed = base
            .clone()
            .with_section_depths(&vec![0.; sections.len()])
            .unwrap();
        let allocation = FrameGeometry::from_field(b, dpi, &base).unwrap();
        let mut scene = renderer
            .attach_field(
                overlay.hwnd,
                &allocation,
                &closed.shader_snapshot(b, dpi).unwrap(),
                c.color().unwrap(),
            )
            .unwrap();
        let ids = scene.surface_ids();
        let builds = (renderer.scene_rebuilds, renderer.populated_swaps);
        let mut cache = ContourCache::default();
        FrameGeometry::input_from_field_cached(b, dpi, &closed, &mut cache).unwrap();
        let mut previous = FrameGeometry::from_field(b, dpi, &closed).unwrap();
        overlay.apply_region(&previous).unwrap();
        let (mut baseline_times, mut candidate_times) = (Vec::new(), Vec::new());
        for p in [0.15, 0.25, 0.4, 0.55, 0.7, 0.85] {
            let mut depths = vec![0.; sections.len()];
            depths[index] = sections[index].depth * p;
            let field = base.clone().with_section_depths(&depths).unwrap();
            overlay.apply_region(&previous).unwrap();
            let start = std::time::Instant::now();
            let baseline = FrameGeometry::from_field(b, dpi, &field).unwrap();
            let baseline_contour = baseline.contour_micros;
            let (bb, bi) = overlay.apply_region(&baseline).unwrap();
            let baseline_us = start.elapsed().as_micros();
            overlay.apply_region(&previous).unwrap();
            let start = std::time::Instant::now();
            let candidate =
                FrameGeometry::input_from_field_cached(b, dpi, &field, &mut cache).unwrap();
            let candidate_contour = candidate.contour_micros;
            let tiles = cache.rebuilt_tiles;
            let (cb, ci) = overlay.apply_region(&candidate).unwrap();
            let candidate_us = start.elapsed().as_micros();
            assert_eq!(candidate.polygons, baseline.polygons);
            assert_eq!(candidate.strips, baseline.strips);
            assert!(candidate.labels.is_empty());
            let complete = FrameGeometry::from_field_cached(b, dpi, &field, &mut cache).unwrap();
            assert_eq!(complete.labels, baseline.labels);
            assert_eq!(complete.polygons, baseline.polygons);
            let r1 = awl_platform::Region::for_frame(&baseline).unwrap();
            let r2 = awl_platform::Region::for_frame(&candidate).unwrap();
            for y in (0..900).step_by(5) {
                for x in (0..1600).step_by(5) {
                    assert_eq!(r1.contains(x, y), r2.contains(x, y));
                }
            }
            let motion = field.motion_frame(b, dpi, &allocation.strips).unwrap();
            renderer
                .update_scene(
                    &mut scene,
                    &motion,
                    &field.shader_snapshot(b, dpi).unwrap(),
                    c.color().unwrap(),
                )
                .unwrap();
            assert_eq!(scene.surface_ids(), ids);
            assert_eq!((renderer.scene_rebuilds, renderer.populated_swaps), builds);
            assert_eq!(renderer.empty_content_commits, 0);
            println!(
                "ANIMATION_SAMPLE kind={kind} fraction={p} baseline_us={baseline_us} candidate_us={candidate_us} baseline_contour_us={baseline_contour} candidate_contour_us={candidate_contour} baseline_region_us={} candidate_region_us={} rebuilt_tiles={tiles} present_wait_ns={}",
                bb + bi,
                cb + ci,
                renderer.last_present_wait_ns
            );
            baseline_times.push(baseline_us);
            candidate_times.push(candidate_us);
            previous = baseline;
        }
        baseline_times.sort();
        candidate_times.sort();
        let (bm, cm, bp, cp) = (
            baseline_times[3],
            candidate_times[3],
            baseline_times[5],
            candidate_times[5],
        );
        println!(
            "ANIMATION_RESULT kind={kind} baseline_median_us={bm} candidate_median_us={cm} baseline_p95_us={bp} candidate_p95_us={cp} preparation_60hz_budget_us=16667"
        );
        if cm * 2 > bm || cp * 2 > bp {
            failures.push(kind);
        }
        renderer.release_scene(scene);
    }
    let before = (renderer.presents, renderer.commits);
    std::thread::sleep(std::time::Duration::from_secs(10));
    assert_eq!(before, (renderer.presents, renderer.commits));
    println!("ANIMATION_IDLE delta=0/0");
    assert!(
        failures.is_empty(),
        "targeted performance gate not met for {failures:?}"
    );
}

#[test]
#[ignore = "native active-loop pacing on a dedicated synthetic window; no input injection"]
fn animation_single_pacer() {
    let _a = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let c = Config::load(None).unwrap();
    let b = Rect {
        x: 0,
        y: 0,
        width: 1600,
        height: 900,
    };
    let overlay = Overlay::new(awl_platform::Monitor {
        name: "Awl synthetic pacing fixture".into(),
        bounds: b,
        work: b,
    })
    .unwrap();
    let sections = hover_detail::sections(&c, 1600., 900., &Default::default()).unwrap();
    let f = BorderField::new(1600., 900., c.border_spec(1600., 900.).unwrap())
        .unwrap()
        .with_sections(sections, c.frame.merge_blend_radius)
        .unwrap();
    let frame = FrameGeometry::from_field(b, 96, &f).unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    let snapshot = f.shader_snapshot(b, 96).unwrap();
    let scene = renderer
        .attach_field(overlay.hwnd, &frame, &snapshot, c.color().unwrap())
        .unwrap();
    overlay.apply_region(&frame).unwrap();
    overlay.show();
    let mut times = Vec::new();
    let mut previous = std::time::Instant::now();
    for i in 0..30 {
        awl_platform::pace_animation_frame().unwrap();
        renderer
            .redraw_field(
                &scene,
                &snapshot,
                if i % 2 == 0 {
                    [0.03, 0.03, 0.03, 1.]
                } else {
                    [0.04, 0.04, 0.04, 1.]
                },
            )
            .unwrap();
        let now = std::time::Instant::now();
        if i >= 6 {
            times.push(now.duration_since(previous).as_micros());
        }
        previous = now;
    }
    overlay.hide();
    renderer.release_scene(scene);
    times.sort();
    let median = times[times.len() / 2];
    let p95 = times[(times.len() * 95).div_ceil(100) - 1];
    println!(
        "ANIMATION_PACING median_us={median} p95_us={p95} presents={} commits={}",
        renderer.presents, renderer.commits
    );
    assert!(
        median <= 20000 && p95 <= 33400,
        "targeted active-loop pacing gate"
    );
}

#[test]
#[ignore = "native staged name/usage detail, shared close target and covered-edge input; generated data only"]
fn staged_detail_actions_native() {
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let mut c = Config::load(None).unwrap();
    c.home_dock = true;
    c.frame.border_left_thickness = Some(46.8);
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/detail-actions-review");
    std::fs::create_dir_all(&out).unwrap();
    let mut count = 0;
    for dpi in [96, 120, 144] {
        let scale = dpi as f64 / 96.;
        let b = Rect {
            x: 0,
            y: 0,
            width: (800. * scale) as i32,
            height: (600. * scale) as i32,
        };
        let overlay = Overlay::new(awl_platform::Monitor {
            name: "Awl generated staged detail".into(),
            bounds: b,
            work: b,
        })
        .unwrap();
        let mut d = hover_detail::Detail::default();
        d.observe(Some(awl_core::home_dock::Hit::App(0)), 0, 0., false);
        d.ready(0.2);
        d.growth.advance(1.);
        d.usage_target = awl_platform::usage::current();
        d.close_window = Some(awl_platform::tracking::TrackedWindow {
            hwnd: 0,
            identity: awl_platform::tracking::Lifecycle {
                pid: 0,
                tid: 0,
                process_created: 0,
            },
            order: 0,
            bounds: b,
            visible: true,
            minimized: false,
            cloaked: false,
            tool: false,
            shell: false,
            taskbar: false,
            maximized: false,
            borderless: false,
        }); // Pure generated paint state; no action is dispatched.
        d.text = "Generated application".into();
        d.y = 520.;
        d.fit(&renderer, 46.8, 800.).unwrap();
        let allocation = BorderField::new(800., 600., c.border_spec(800., 600.).unwrap())
            .unwrap()
            .with_sections(
                hover_detail::sections(&c, 800., 600., &d).unwrap(),
                c.frame.merge_blend_radius,
            )
            .unwrap();
        let frame = FrameGeometry::from_field(b, dpi, &allocation).unwrap();
        assert_eq!(frame.strips.len(), 4);
        let mut scene = renderer
            .attach_field(
                overlay.hwnd,
                &frame,
                &allocation.shader_snapshot(b, dpi).unwrap(),
                c.color().unwrap(),
            )
            .unwrap();
        let ids = scene.surface_ids();
        let before = (renderer.scene_rebuilds, renderer.populated_swaps);
        for step in 0..8 {
            if step == 1 {
                assert!(d.enter_body(true));
            }
            if step > 0 {
                d.metrics.advance(0.03);
            }
            d.fit(&renderer, 46.8, 800.).unwrap();
            let sections = hover_detail::sections(&c, 800., 600., &d).unwrap();
            let index = sections
                .iter()
                .position(|s| s.id == hover_detail::ID)
                .unwrap();
            let section = sections[index].clone();
            if step == 0 {
                assert_eq!(section.to - section.from, 44.);
                assert!(!d.has_usage());
            }
            if step == 7 {
                assert_eq!(section.to - section.from, 94.);
                assert!(!d.metrics.active());
            }
            let mut depths = vec![0.; sections.len()];
            depths[index] = d.active_depth(section.depth);
            let reference = BorderField::new(800., 600., c.border_spec(800., 600.).unwrap())
                .unwrap()
                .with_sections(sections, c.frame.merge_blend_radius)
                .unwrap()
                .with_section_depths(&depths)
                .unwrap();
            for normal in [false, true] {
                let (field, cuts) = detail_window_fixture(
                    &c,
                    b,
                    dpi,
                    reference.clone(),
                    &section,
                    depths[index],
                    None,
                    true,
                    normal,
                );
                let motion = field.motion_frame(b, dpi, &frame.strips).unwrap();
                renderer.detail_usage = d.has_usage().then_some(awl_core::usage::Reading {
                    cpu: Some(125),
                    ram: Some(37),
                    mib: Some(512),
                    gpu: Some(273),
                });
                renderer.detail_close = true; // Generated action preview; never a real application.
                renderer
                    .update_scene(
                        &mut scene,
                        &motion,
                        &field.shader_snapshot(b, dpi).unwrap(),
                        c.color().unwrap(),
                    )
                    .unwrap();
                let input = FrameGeometry::input_from_field_cached(
                    b,
                    dpi,
                    &field,
                    &mut ContourCache::default(),
                )
                .unwrap();
                overlay.apply_region_excluding(&input, &cuts).unwrap();
                let region = awl_platform::Region::for_frame(&input).unwrap();
                let target =
                    awl_core::usage::close_rect(field.detail_text_bounds(index), 1.).unwrap();
                let center = [(target[0] + target[2]) / 2., (target[1] + target[3]) / 2.];
                assert!(field.sample(center[0], center[1]) <= 0.);
                assert!(region.contains((center[0] * scale) as i32, (center[1] * scale) as i32));
                let body = hover_detail::coverage(&section, depths[index], None).unwrap();
                for y in ((body[1] + 12.) as i32..(body[3] - 12.) as i32).step_by(4) {
                    for x in (60..(body[2] - 12.) as i32).step_by(4) {
                        assert!(field.sample(x as f64, y as f64) <= 0.);
                        assert!(
                            region.contains((x as f64 * scale) as i32, (y as f64 * scale) as i32)
                        );
                    }
                }
                assert_eq!(scene.content_surfaces(), 4);
                assert_eq!(scene.surface_ids(), ids);
                assert_eq!((renderer.scene_rebuilds, renderer.populated_swaps), before);
                assert_eq!(renderer.empty_content_commits, 0);
                if dpi == 96 && !normal && (step == 0 || step == 7) {
                    renderer
                        .export_shader_frame(
                            &motion,
                            &field.shader_snapshot(b, dpi).unwrap(),
                            c.color().unwrap(),
                            &out.join(format!("staged-{step}.bgra")),
                        )
                        .unwrap();
                }
                count += 1;
            }
        }
        renderer.release_scene(scene);
    }
    println!(
        "STAGED_DETAIL states={count} attached_surfaces=4 stable=true exact_input=true empty_commits=0"
    );
}

#[test]
#[ignore = "normal WM_CLOSE against dedicated generated fixture; set AWL_CLOSE_FIXTURE, never owner apps"]
fn detail_close_lifecycle_native() {
    let _apartment = Apartment::new().unwrap();
    let exe = std::env::var_os("AWL_CLOSE_FIXTURE").expect("Generated close fixture required");
    let mut child = std::process::Command::new(exe)
        .arg("normal")
        .spawn()
        .unwrap();
    let mut tracker = awl_platform::tracking::Tracker::new();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let window = loop {
        tracker.enumerate(false).unwrap();
        if let Some(w) = tracker
            .records
            .values()
            .filter(|w| w.identity.pid == child.id())
            .find_map(|w| tracker.current_dock_window(w))
        {
            break w;
        }
        if std::time::Instant::now() >= deadline {
            let _ = child.kill();
            panic!("Generated window deadline");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    let mut stale = window.clone();
    stale.identity.process_created = stale.identity.process_created.wrapping_add(1);
    assert!(!awl_platform::dock::request_close(&stale, &tracker));
    assert!(child.try_wait().unwrap().is_none());
    assert!(awl_platform::dock::request_close(&window, &tracker));
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(status.success());
            break;
        }
        if std::time::Instant::now() >= deadline {
            let _ = child.kill();
            panic!("Normal close deadline");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(!awl_platform::dock::request_close(&window, &tracker));
    println!("DETAIL_CLOSE stale_rejected=true normal_close=true exited=true dead_rejected=true");
}
