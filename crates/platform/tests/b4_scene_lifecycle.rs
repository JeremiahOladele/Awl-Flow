use awl_core::{BorderField, BorderSpec, ContourCache, Edge, FrameGeometry, Rect, Section};
use awl_platform::{Apartment, Monitor, Overlay, Region};
use awl_render::Renderer;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

static NATIVE: Mutex<()> = Mutex::new(());
fn register_fixture() {
    static CLASS: OnceLock<()> = OnceLock::new();
    CLASS.get_or_init(|| awl_platform::register_class().unwrap());
}

fn field(x: f64, y: f64, width: f64) -> BorderField {
    BorderField::new(640., 480., BorderSpec::default())
        .unwrap()
        .with_sections(
            vec![Section {
                id: "fixture".into(),
                edge: Edge::Top,
                from: 240.,
                to: 340.,
                depth: 70.,
                corner_radius: 20.,
                label: "Fixture".into(),
            }],
            40.,
        )
        .unwrap()
        .with_free_section(0, [x, y], [width, 70.])
        .unwrap()
}

fn frame(field: &BorderField, cache: &mut ContourCache) -> FrameGeometry {
    field
        .surface_frame(
            FrameGeometry::from_field_cached(
                Rect {
                    x: 0,
                    y: 0,
                    width: 640,
                    height: 480,
                },
                96,
                field,
                cache,
            )
            .unwrap(),
            96,
        )
        .unwrap()
}

#[test]
#[ignore = "native composition fixture, 240 scripted geometry updates and marked idle"]
fn position_only_reuses_surfaces_and_size_swap_is_populated() {
    let _guard = NATIVE.lock().unwrap();
    let _apartment = Apartment::new().unwrap();
    register_fixture();
    let bounds = Rect {
        x: 0,
        y: 0,
        width: 1600,
        height: 900,
    };
    let overlay = Overlay::new(Monitor {
        name: "B4 analytic drag fixture".into(),
        bounds,
        work: bounds,
    })
    .unwrap();
    let mut renderer = Renderer::new().unwrap();
    let base = BorderField::new(1600., 900., BorderSpec::default())
        .unwrap()
        .with_sections(
            vec![Section {
                id: "fixture".into(),
                edge: Edge::Top,
                from: 240.,
                to: 340.,
                depth: 70.,
                corner_radius: 20.,
                label: "Fixture".into(),
            }],
            40.,
        )
        .unwrap();
    let attached_frame = FrameGeometry::from_field(bounds, 96, &base).unwrap();
    let attached_region = Region::for_frame(&attached_frame).unwrap();
    let mut regions = awl_platform::motion::MotionRegion::default();
    let initial = base
        .clone()
        .with_free_section(0, [300., 50.], [100., 70.])
        .unwrap();
    let initial_frame = initial
        .motion_frame(bounds, 96, &attached_frame.strips)
        .unwrap();
    regions
        .ensure(&overlay, &attached_region, &initial_frame.strips[4..], &[])
        .unwrap();
    let mut scene = renderer
        .attach_field(
            overlay.hwnd,
            &initial_frame,
            &initial.shader_snapshot(bounds, 96).unwrap(),
            [0.1, 0.2, 0.3, 1.],
        )
        .unwrap();
    overlay.show();
    let ids = scene.surface_ids();
    let mut cpu = Vec::new();
    let mut wall = Vec::new();
    let mut preparations = 0u128;
    let mut region_time = 0u128;
    let mut submission = 0u128;
    let mut reinstalls = 0;
    for step in 0..240 {
        let started = Instant::now();
        let phase = (step % 120) as f64 / 119.;
        let position = if step < 120 { phase } else { 1. - phase };
        let field = base
            .clone()
            .with_free_section(
                0,
                [240. + 960. * position, 30. + 460. * position],
                [100., 70.],
            )
            .unwrap();
        awl_core::profile_start();
        let frame = field
            .motion_frame(bounds, 96, &attached_frame.strips)
            .unwrap();
        let snapshot = field.shader_snapshot(bounds, 96).unwrap();
        let profile = awl_core::profile_finish();
        assert_eq!(profile.calls, 0);
        assert!(frame.polygons.is_empty() && frame.labels.is_empty());
        preparations += started.elapsed().as_nanos();
        let region_started = Instant::now();
        reinstalls += usize::from(
            regions
                .ensure(&overlay, &attached_region, &frame.strips[4..], &[])
                .unwrap()
                .is_some(),
        );
        region_time += region_started.elapsed().as_nanos();
        let submitted = Instant::now();
        renderer
            .update_scene(&mut scene, &frame, &snapshot, [0.1, 0.2, 0.3, 1.])
            .unwrap();
        let elapsed = started.elapsed().as_nanos();
        submission += submitted
            .elapsed()
            .as_nanos()
            .saturating_sub(renderer.last_present_wait_ns);
        cpu.push(elapsed.saturating_sub(renderer.last_present_wait_ns) / 1000);
        wall.push(elapsed / 1000);
        assert_eq!(scene.surface_ids(), ids);
        assert!(scene.content_surfaces() > 0);
    }
    assert_eq!(renderer.scene_rebuilds, 0);
    assert_eq!(renderer.empty_content_commits, 0);
    assert!(reinstalls < 24, "region reinstalled on too many moves");
    cpu.sort_unstable();
    wall.sort_unstable();
    println!(
        "analytic_resolution=1600x900 updates=240 cpu_median_us={} cpu_p99_us={} cpu_max_us={} wall_median_us={} wall_p99_us={} region_reinstalls={reinstalls} strip_rebuilds={} empty_root_commits={} contour_extractions=0 preparation_us_total={} region_us_total={} submission_us_total={}",
        cpu[119],
        cpu[237],
        cpu[239],
        wall[119],
        wall[237],
        renderer.scene_rebuilds,
        renderer.empty_content_commits,
        preparations / 1000,
        region_time / 1000,
        submission / 1000
    );
    let changed = base
        .with_free_section(0, [800., 450.], [130., 70.])
        .unwrap();
    let changed_frame = changed
        .motion_frame(bounds, 96, &attached_frame.strips)
        .unwrap();
    let before = renderer.commits;
    renderer
        .update_scene(
            &mut scene,
            &changed_frame,
            &changed.shader_snapshot(bounds, 96).unwrap(),
            [0.1, 0.2, 0.3, 1.],
        )
        .unwrap();
    assert_eq!(renderer.commits - before, 1);
    assert_eq!(renderer.scene_rebuilds, 1);
    assert_eq!(renderer.populated_swaps, 1);
    let worker = awl_platform::ExactRegionWorker::new(overlay.hwnd);
    worker.submit(0, 1, bounds, 96, changed, vec![]);
    let deadline = Instant::now() + Duration::from_secs(10);
    let exact = loop {
        match worker.try_recv() {
            Some(awl_platform::ExactRegionCompletion::Ready(exact)) => break exact,
            Some(awl_platform::ExactRegionCompletion::Failed(err)) => panic!("{}", err.message),
            None => {
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    };
    assert!(!exact.frame.labels.is_empty());
    assert!(exact.region.contains(800, 450));
    assert!(!exact.region.contains(800, 200));
    overlay.install_prepared_region(exact.region).unwrap();
    regions.clear();
    let before = (renderer.presents, renderer.commits);
    println!("IDLE_BEGIN presents={} commits={}", before.0, before.1);
    std::thread::sleep(Duration::from_secs(10));
    let after = (renderer.presents, renderer.commits);
    println!("IDLE_END presents={} commits={}", after.0, after.1);
    assert_eq!(before, after);
    renderer.release_scene(scene);
}
#[test]
#[ignore = "native B4c eased return, exact settle and marked idle"]
fn return_home_reuses_surfaces_until_logical_attach_and_idles() {
    let _guard = NATIVE.lock().unwrap();
    let _apartment = Apartment::new().unwrap();
    register_fixture();
    let bounds = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 480,
    };
    let overlay = Overlay::new(Monitor {
        name: "B4c return fixture".into(),
        bounds,
        work: bounds,
    })
    .unwrap();
    let mut renderer = Renderer::new().unwrap();
    let base = BorderField::new(640., 480., BorderSpec::default())
        .unwrap()
        .with_sections(
            vec![Section {
                id: "return".into(),
                edge: Edge::Top,
                from: 240.,
                to: 340.,
                depth: 70.,
                corner_radius: 20.,
                label: "Return fixture".into(),
            }],
            40.,
        )
        .unwrap();
    let attached = FrameGeometry::from_field(bounds, 96, &base).unwrap();
    let static_region = Region::for_frame(&attached).unwrap();
    let mut regions = awl_platform::motion::MotionRegion::default();
    let home = awl_core::drag::FreeSection {
        center: [290., 35.],
        size: [100., 70.],
    };
    let mut drag = awl_core::drag::SectionDrag::new(1);
    drag.press(0, home.center, home);
    drag.move_to([350., 55.], 6.);
    drag.release(90.);
    let initial = drag.apply(base.clone()).unwrap();
    let metadata = initial.motion_frame(bounds, 96, &attached.strips).unwrap();
    let mut scene = renderer
        .attach_field(
            overlay.hwnd,
            &metadata,
            &initial.shader_snapshot(bounds, 96).unwrap(),
            [0.1, 0.2, 0.3, 1.],
        )
        .unwrap();
    let ids = scene.surface_ids();
    let mut updates = 0;
    while drag.is_returning() {
        assert!(drag.advance(1. / 60.));
        awl_core::profile_start();
        let field = drag.apply(base.clone()).unwrap();
        let frame = field.motion_frame(bounds, 96, &attached.strips).unwrap();
        let shader = field.shader_snapshot(bounds, 96).unwrap();
        assert_eq!(awl_core::profile_finish().calls, 0);
        regions
            .ensure(&overlay, &static_region, &frame.strips[4..], &[])
            .unwrap();
        renderer
            .update_scene(&mut scene, &frame, &shader, [0.1, 0.2, 0.3, 1.])
            .unwrap();
        if drag.is_returning() {
            assert_eq!(scene.surface_ids(), ids);
            assert_eq!(renderer.scene_rebuilds, 0);
        }
        updates += 1;
        assert!(updates < 100);
    }
    assert!(!drag.ignores_push(0));
    assert_eq!(renderer.scene_rebuilds, 1); // final five-to-four surface attach
    assert_eq!(renderer.populated_swaps, 1);
    assert_eq!(renderer.empty_content_commits, 0);
    let worker = awl_platform::ExactRegionWorker::new(overlay.hwnd);
    worker.submit(0, 1, bounds, 96, base, vec![]);
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match worker.try_recv() {
            Some(awl_platform::ExactRegionCompletion::Ready(exact)) => {
                overlay.install_prepared_region(exact.region).unwrap();
                break;
            }
            Some(awl_platform::ExactRegionCompletion::Failed(err)) => panic!("{}", err.message),
            None => {
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }
    let before = (renderer.presents, renderer.commits);
    println!(
        "B4C_IDLE_BEGIN presents={} commits={} return_updates={updates} position_rebuilds=0 attach_swaps=1 contours_during_return=0",
        before.0, before.1
    );
    std::thread::sleep(Duration::from_secs(10));
    assert!(!drag.advance(1.));
    assert_eq!(before, (renderer.presents, renderer.commits));
    println!(
        "B4C_IDLE_END presents={} commits={}",
        renderer.presents, renderer.commits
    );
    renderer.release_scene(scene);
}
#[test]
#[ignore = "native twenty consecutive device losses with moving fixture geometry"]
fn moving_scene_recovers_twenty_device_losses() {
    let _guard = NATIVE.lock().unwrap();
    let _apartment = Apartment::new().unwrap();
    register_fixture();
    let bounds = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 480,
    };
    let overlay = Overlay::new(Monitor {
        name: "B4 recovery fixture".into(),
        bounds,
        work: bounds,
    })
    .unwrap();
    let mut renderer = Renderer::new().unwrap();
    let mut cache = ContourCache::default();
    let first = field(180., 180., 100.);
    let initial = frame(&first, &mut cache);
    let mut scene = renderer
        .attach_field(
            overlay.hwnd,
            &initial,
            &first.shader_snapshot(bounds, 96).unwrap(),
            [0.1, 0.2, 0.3, 1.],
        )
        .unwrap();
    overlay.apply_region(&initial).unwrap();
    overlay.show();
    for trial in 0..20 {
        let moving = field(185. + 10. * f64::from(trial), 185. + f64::from(trial), 100.);
        let next = frame(&moving, &mut cache);
        let snapshot = moving.shader_snapshot(bounds, 96).unwrap();
        Renderer::set_injected_device_loss_trials(1);
        let error = renderer
            .update_scene(&mut scene, &next, &snapshot, [0.1, 0.2, 0.3, 1.])
            .unwrap_err();
        assert!(Renderer::is_device_loss(&error));
        renderer.release_scene(scene);
        drop(renderer);
        let mut fallback = Renderer::new_cpu().unwrap();
        let cpu_scene = fallback
            .attach(overlay.hwnd, &next, [0.1, 0.2, 0.3, 1.])
            .unwrap();
        fallback.release_scene(cpu_scene);
        drop(fallback);
        renderer = Renderer::new().unwrap();
        assert!(renderer.gpu_active());
        scene = renderer
            .attach_field(overlay.hwnd, &next, &snapshot, [0.1, 0.2, 0.3, 1.])
            .unwrap();
        assert!(scene.content_surfaces() > 0);
        println!(
            "device_loss_trial={} motion_changed=true recovered=true",
            trial + 1
        );
    }
    Renderer::set_injected_device_loss_trials(0);
    renderer.release_scene(scene);
}
