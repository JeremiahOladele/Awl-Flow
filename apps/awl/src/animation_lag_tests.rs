//! Animation checkpoint 2 (ANIMATION_REPAIR.md): synchronous input preparation
//! for geometry-changing frames, plain and under a covering maximized window.
//! Synthetic HWND and fields only; exactness compared with the unmodified
//! extractor selected through `awl_core::use_reference_extractor`.
use super::*;

const BUDGET_US: u128 = 16_667;

fn case_field(
    c: &Config,
    sections: &[awl_core::Section],
    depths: &[f64],
    covered: Option<[f32; 4]>,
) -> BorderField {
    case_field_cuts(c, sections, depths, covered).0
}
fn case_field_cuts(
    c: &Config,
    sections: &[awl_core::Section],
    depths: &[f64],
    covered: Option<[f32; 4]>,
) -> (BorderField, Vec<Rect>) {
    let (w, h) = (1600., 900.);
    let mut f = BorderField::new(w, h, c.border_spec(w, h).unwrap())
        .unwrap()
        .with_sections(sections.to_vec(), c.frame.merge_blend_radius)
        .unwrap()
        .with_section_depths(depths)
        .unwrap();
    let mut excluded = Vec::new();
    if let Some(reveal) = covered {
        let b = Rect {
            x: 0,
            y: 0,
            width: 1600,
            height: 900,
        };
        let windows = shell_geometry::windows(
            c,
            vec![WindowBite {
                creation_id: 1,
                piece_index: 0,
                x0: -8.,
                y0: -8.,
                x1: w + 8.,
                y1: h + 8.,
            }],
            w,
            h,
            reveal,
        );
        let cuts = shell_geometry::opaque(c, vec![b], 96, 1600, 900, reveal);
        excluded = cuts.clone();
        f = f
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
    }
    (f, excluded)
}

#[test]
#[ignore = "native timed animation input preparation; checkpoint 2 frozen gate"]
fn animation_lag_input_preparation_gate() {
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
        name: "Awl synthetic animation lag gate".into(),
        bounds: b,
        work: b,
    })
    .unwrap();
    let renderer = Renderer::new().unwrap();
    let mut detail = hover_detail::Detail::default();
    detail.shown = Some(awl_core::home_dock::Hit::App(0));
    detail.text = "Fixture application".into();
    detail.y = 450.;
    detail.growth.target(1.);
    detail.growth.advance(1.);
    detail.fit(&renderer, 46.8, 1600.).unwrap();
    let mut failures = Vec::new();
    for (kind, id, reveal) in [
        ("search", awl_core::app_search::ID, [0., 0., 1., 0.]),
        ("detail", hover_detail::ID, [0., 0., 0., 1.]),
        (
            "category",
            awl_core::home_dock::OVERFLOW_ID,
            [0., 0., 0., 1.],
        ),
        ("drawer", awl_core::quick_controls::ID, [0., 1., 0., 0.]),
    ] {
        for covered in [None, Some(reveal)] {
            let state = |p: f64| {
                let mut sections = hover_detail::sections(&c, 1600., 900., &detail).unwrap();
                let drawer = if id == awl_core::quick_controls::ID {
                    p
                } else {
                    0.
                };
                system_drawer::reserve(&mut sections, 1600., 900., drawer);
                let index = sections.iter().position(|s| s.id == id).unwrap();
                let mut depths = vec![0.; sections.len()];
                depths[index] = if id == awl_core::quick_controls::ID {
                    awl_core::quick_controls::depth(if p > 0. { 1. } else { 0. }, p, 1600.)
                } else {
                    sections[index].depth * p
                };
                if id == awl_core::quick_controls::ID
                    && let Some(d) = sections
                        .iter()
                        .position(|s| s.id == awl_core::quick_controls::DRAWER_ID)
                {
                    depths[d] = awl_core::quick_controls::drawer_depth(p, 1600.);
                }
                case_field(&c, &sections, &depths, covered)
            };
            let mut cache = ContourCache::default();
            let closed = state(0.);
            let mut previous = FrameGeometry::from_field(b, dpi, &closed).unwrap();
            FrameGeometry::input_from_field_cached(b, dpi, &closed, &mut cache).unwrap();
            overlay.apply_region(&previous).unwrap();
            let mut times = Vec::new();
            let mut contour = Vec::new();
            let mut tiles = Vec::new();
            let mut regions = Vec::new();
            for p in [0.15, 0.25, 0.4, 0.55, 0.7, 0.85] {
                let field = state(p);
                // Exactness against the unmodified extractor (not timed).
                awl_core::use_reference_extractor(true);
                let reference = FrameGeometry::from_field(b, dpi, &field).unwrap();
                awl_core::use_reference_extractor(false);
                let full = FrameGeometry::from_field(b, dpi, &field).unwrap();
                assert_eq!(
                    full.polygons, reference.polygons,
                    "{kind} {covered:?} p={p}"
                );
                assert_eq!(full.strips, reference.strips);
                assert_eq!(full.labels, reference.labels);
                overlay.apply_region(&previous).unwrap();
                let start = std::time::Instant::now();
                let candidate =
                    FrameGeometry::input_from_field_cached(b, dpi, &field, &mut cache).unwrap();
                let (rb, ri) = overlay.apply_region(&candidate).unwrap();
                let us = start.elapsed().as_micros();
                regions.push(rb + ri);
                assert_eq!(candidate.polygons, reference.polygons);
                let r1 = awl_platform::Region::for_frame(&reference).unwrap();
                let r2 = awl_platform::Region::for_frame(&candidate).unwrap();
                for y in (0..900).step_by(5) {
                    for x in (0..1600).step_by(5) {
                        assert_eq!(r1.contains(x, y), r2.contains(x, y));
                    }
                }
                times.push(us);
                contour.push(candidate.contour_micros);
                tiles.push(cache.rebuilt_tiles);
                previous = candidate;
            }
            times.sort();
            let (median, p95) = (times[3], times[5]);
            let pass = p95 <= BUDGET_US;
            println!(
                "LAG_RESULT kind={kind} covered={} median_us={median} p95_us={p95} contour_us={contour:?} rebuilt_tiles={tiles:?} region_us={regions:?} budget_us={BUDGET_US} pass={pass}",
                covered.is_some()
            );
            if !pass {
                failures.push(format!("{kind}/covered={}", covered.is_some()));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "60 Hz preparation gate missed: {failures:?}"
    );
}

#[test]
fn live_input_acceptance_never_installs_stale_generations() {
    // Newer than the last live install and not older than a synchronous request.
    assert!(accept_live(5, 3, 4));
    assert!(!accept_live(4, 3, 4), "same generation twice");
    assert!(!accept_live(3, 3, 4), "older than last live install");
    assert!(
        !accept_live(5, 6, 0),
        "older than a synchronous/settled request"
    );
    assert!(accept_live(6, 6, 5), "the request that set the floor");
}

#[test]
#[ignore = "native: attempt-3 gate, main-thread visual prep and live exact input worker"]
fn animation_draw_first_live_input_gate() {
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
        name: "Awl synthetic draw-first gate".into(),
        bounds: b,
        work: b,
    })
    .unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    let worker = awl_platform::ExactRegionWorker::new(overlay.hwnd);
    let mut detail = hover_detail::Detail::default();
    detail.shown = Some(awl_core::home_dock::Hit::App(0));
    detail.text = "Fixture application".into();
    detail.y = 450.;
    detail.growth.target(1.);
    detail.growth.advance(1.);
    detail.fit(&renderer, 46.8, 1600.).unwrap();
    let mut generation = 0u64;
    let mut failures = Vec::new();
    for (kind, id, reveal) in [
        ("search", awl_core::app_search::ID, [0., 0., 1., 0.]),
        ("detail", hover_detail::ID, [0., 0., 0., 1.]),
        (
            "category",
            awl_core::home_dock::OVERFLOW_ID,
            [0., 0., 0., 1.],
        ),
        ("drawer", awl_core::quick_controls::ID, [0., 1., 0., 0.]),
    ] {
        for covered in [None, Some(reveal)] {
            let state = |p: f64| {
                let mut sections = hover_detail::sections(&c, 1600., 900., &detail).unwrap();
                let drawer = if id == awl_core::quick_controls::ID {
                    p
                } else {
                    0.
                };
                system_drawer::reserve(&mut sections, 1600., 900., drawer);
                let index = sections.iter().position(|s| s.id == id).unwrap();
                let mut depths = vec![0.; sections.len()];
                depths[index] = if id == awl_core::quick_controls::ID {
                    awl_core::quick_controls::depth(if p > 0. { 1. } else { 0. }, p, 1600.)
                } else {
                    sections[index].depth * p
                };
                if id == awl_core::quick_controls::ID
                    && let Some(d) = sections
                        .iter()
                        .position(|s| s.id == awl_core::quick_controls::DRAWER_ID)
                {
                    depths[d] = awl_core::quick_controls::drawer_depth(p, 1600.);
                }
                case_field_cuts(&c, &sections, &depths, covered)
            };
            let (closed, _) = state(0.);
            let allocation = FrameGeometry::from_field(b, dpi, &closed).unwrap();
            let mut scene = renderer
                .attach_field(
                    overlay.hwnd,
                    &allocation,
                    &closed.shader_snapshot(b, dpi).unwrap(),
                    c.color().unwrap(),
                )
                .unwrap();
            let mut visual = Vec::new();
            let mut job = Vec::new();
            let mut detail_rows = Vec::new();
            let steps = [0.15, 0.25, 0.4, 0.55, 0.7, 0.85, 1.];
            for (n, p) in steps.into_iter().enumerate() {
                let start = std::time::Instant::now();
                let (field, cuts) = state(p);
                let motion = field.motion_frame(b, dpi, &allocation.strips).unwrap();
                let snapshot = field.shader_snapshot(b, dpi).unwrap();
                renderer
                    .update_scene(&mut scene, &motion, &snapshot, c.color().unwrap())
                    .unwrap();
                generation += 1;
                worker.submit_live(0, generation, b, dpi, field.clone(), cuts.clone());
                let us = start.elapsed().as_micros();
                if n < 6 {
                    visual.push(us); // intermediate motion frames only
                    detail_rows.push((us, renderer.last_present_wait_ns / 1000));
                }
                // Gate 2b: the live result equals the synchronous exact region.
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
                let prepared = loop {
                    if let Some(awl_platform::ExactRegionCompletion::Ready(r)) = worker.try_recv()
                        && r.generation == generation
                    {
                        break r;
                    }
                    assert!(std::time::Instant::now() < deadline, "live job timed out");
                    std::thread::yield_now();
                };
                assert!(prepared.live);
                job.push(prepared.build_micros);
                let mut cache = ContourCache::default();
                let sync =
                    FrameGeometry::input_from_field_cached(b, dpi, &field, &mut cache).unwrap();
                awl_core::use_reference_extractor(true);
                let reference = FrameGeometry::from_field(b, dpi, &field).unwrap();
                awl_core::use_reference_extractor(false);
                assert_eq!(prepared.frame.polygons, reference.polygons, "{kind} p={p}");
                assert_eq!(prepared.frame.polygons, sync.polygons);
                let expected = awl_platform::exact_input_region(&sync, &cuts).unwrap();
                for y in (0..900).step_by(5) {
                    for x in (0..1600).step_by(5) {
                        assert_eq!(
                            prepared.region.contains(x, y),
                            expected.contains(x, y),
                            "{kind} p={p} {x},{y}"
                        );
                    }
                }
            }
            renderer.release_scene(scene);
            visual.sort();
            job.sort();
            let (median, p95) = (visual[3], visual[5]);
            let pass = p95 <= BUDGET_US;
            println!(
                "DRAW_FIRST kind={kind} covered={} visual_median_us={median} visual_p95_us={p95} live_job_median_us={} live_job_max_us={} settled_exact=true budget_us={BUDGET_US} pass={pass}",
                covered.is_some(),
                job[job.len() / 2],
                job[job.len() - 1]
            );
            println!(
                "DRAW_FIRST_STEPS kind={kind} covered={} (visual_us,present_wait_us)={detail_rows:?}",
                covered.is_some()
            );
            if !pass {
                failures.push(format!("{kind}/covered={}", covered.is_some()));
            }
        }
    }
    let idle = (renderer.presents, renderer.commits);
    std::thread::sleep(std::time::Duration::from_secs(10));
    assert_eq!(idle, (renderer.presents, renderer.commits));
    println!("DRAW_FIRST_IDLE delta=0/0");
    assert!(
        failures.is_empty(),
        "visual 60 Hz gate missed: {failures:?}"
    );
}

#[test]
fn edge_contact_change_never_discards_the_final_live_region() {
    // Owner repro: push the edge (contact change) while the panel opens; the
    // last live job's region must still install, or the panel stays clipped.
    let (mut requested, mut generation) = (vec![0u64], 10u64);
    let floor = 10u64; // last synchronous install
    let mut installed = 0u64;
    // Frames submit live jobs 11, 12; the edge contact changes after the last.
    let mut submitted = Vec::new();
    for _ in 0..2 {
        generation += 1;
        requested[0] = generation;
        submitted.push(generation);
    }
    invalidate_pending_exact(&mut requested, &mut generation);
    assert!(requested[0] > submitted[1], "settle jobs are invalidated");
    for g in submitted {
        if accept_live(g, floor, installed) {
            installed = g;
        }
    }
    assert_eq!(
        installed, 12,
        "final live region installed despite the edge change"
    );
}
