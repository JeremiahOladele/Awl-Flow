//! Independent checks for frozen B3 shared-contour optimizations; no new oracle.
use awl_core::{
    BorderField, BorderSpec, ContourCache, Edge, FrameGeometry, Rect, Section, WindowBite,
    WindowSpec,
};

fn section(id: usize, from: f64, to: f64, depth: f64) -> Section {
    Section {
        id: format!("section-{id}"),
        label: format!("Label {id}"),
        edge: Edge::Top,
        from,
        to,
        depth,
        corner_radius: 12.,
    }
}
fn rect() -> Rect {
    Rect {
        x: 0,
        y: 0,
        width: 512,
        height: 384,
    }
}
fn make(sections: Vec<Section>, depths: &[f64], merge: f64) -> BorderField {
    BorderField::new(512., 384., BorderSpec::default())
        .unwrap()
        .with_sections(sections, merge)
        .unwrap()
        .with_section_depths(depths)
        .unwrap()
}
fn assert_same_geometry(a: &FrameGeometry, b: &FrameGeometry) {
    assert_eq!(a.strips, b.strips);
    assert_eq!(a.polygons, b.polygons);
    assert_eq!(a.labels, b.labels);
}
fn next(seed: &mut u64) -> f64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    ((*seed >> 32) as u32) as f64 / u32::MAX as f64
}

#[test]
fn seeded_three_section_overlap_chains_cache_exactly_matches_fresh_at_each_depth_index() {
    let mut seed = 0xb3ca_c4e5_u64;
    let mut comparisons = 0;
    for merge in [40., 128., 512.] {
        for reverse in [false, true] {
            let start = 30. + next(&mut seed) * 20.;
            let span = 110. + next(&mut seed) * 20.;
            let mut sections = (0..3)
                .map(|i| {
                    section(
                        i,
                        start + i as f64 * 90.,
                        start + i as f64 * 90. + span,
                        64. + next(&mut seed) * 16.,
                    )
                })
                .collect::<Vec<_>>();
            if reverse {
                sections.reverse();
            }
            let mut depths = sections.iter().map(|s| s.depth).collect::<Vec<_>>();
            let mut cache = ContourCache::default();
            let initial = make(sections.clone(), &depths, merge);
            let first = FrameGeometry::from_field_cached(rect(), 96, &initial, &mut cache).unwrap();
            let again = FrameGeometry::from_field_cached(rect(), 96, &initial, &mut cache).unwrap();
            assert_eq!(cache.rebuilt_tiles, 0);
            assert_same_geometry(&first, &again);
            for index in 0..3 {
                depths[index] = 8. + next(&mut seed) * 24.;
                let field = make(sections.clone(), &depths, merge);
                let cached =
                    FrameGeometry::from_field_cached(rect(), 96, &field, &mut cache).unwrap();
                let fresh = FrameGeometry::from_field(rect(), 96, &field).unwrap();
                assert_same_geometry(&cached, &fresh);
                comparisons += 1;
            }
            depths = sections.iter().map(|s| s.depth).collect();
            let restored = make(sections, &depths, merge);
            let back = FrameGeometry::from_field_cached(rect(), 96, &restored, &mut cache).unwrap();
            assert_same_geometry(&first, &back);
        }
    }
    println!(
        "seeded chained-section cached/fresh exact comparisons={comparisons}; seed=0xb3cac4e5; merge40/128/512, reverseorder, eachindex, restored"
    );
}

#[test]
fn uniform_sign_row_skips_produce_exact_contours_and_clips_as_disabled_skips() {
    let distant = WindowBite {
        creation_id: 999,
        piece_index: 0,
        x0: 100000.,
        y0: 100000.,
        x1: 100001.,
        y1: 100001.,
    };
    for small_taper in [false, true] {
        for sections_present in [false, true] {
            let window = WindowBite {
                creation_id: 1,
                piece_index: 0,
                x0: 80.,
                y0: -10.,
                x1: if small_taper { 120. } else { 240. },
                y1: 45.,
            };
            let build = || {
                BorderField::new(512., 384., BorderSpec::default())
                    .unwrap()
                    .with_windows(vec![window], WindowSpec::default())
                    .unwrap()
                    .with_straight_edge_guard()
                    .with_sections(
                        if sections_present {
                            vec![
                                section(0, 60., 230., 80.),
                                section(1, 190., 360., 55.),
                                section(2, 310., 460., 40.),
                            ]
                        } else {
                            vec![]
                        },
                        128.,
                    )
                    .unwrap()
            };
            let skips = build();
            let no_skips = build().without_rects(vec![distant]).unwrap();
            for y in (0..384).step_by(7) {
                for x in (0..512).step_by(11) {
                    assert_eq!(
                        skips.sample(x as f64 + 0.25, y as f64 + 0.25).to_bits(),
                        no_skips.sample(x as f64 + 0.25, y as f64 + 0.25).to_bits()
                    );
                }
            }
            let enabled = FrameGeometry::from_field(rect(), 96, &skips).unwrap();
            let disabled = FrameGeometry::from_field(rect(), 96, &no_skips).unwrap();
            assert_same_geometry(&enabled, &disabled);
        }
    }
    println!(
        "row skip enabled/disabled exact polygons and labelclips: four cases including4DIP span/2DIP taper; distant opaque disables only the skip, no local field changes"
    );
}

#[test]
fn every_sample_in_a_proven_uniform_row_block_keeps_its_center_sign() {
    let mut checks = 0;
    let mut proven = 0;
    for short in [false, true] {
        let w = WindowBite {
            creation_id: 1,
            piece_index: 0,
            x0: 80.,
            y0: -10.,
            x1: if short { 120. } else { 240. },
            y1: 45.,
        };
        let field = BorderField::new(512., 384., BorderSpec::default())
            .unwrap()
            .with_windows(vec![w], WindowSpec::default())
            .unwrap()
            .with_straight_edge_guard()
            .with_sections(
                vec![
                    section(0, 60., 230., 80.),
                    section(1, 190., 360., 55.),
                    section(2, 310., 460., 40.),
                ],
                128.,
            )
            .unwrap();
        // Independently apply the documented Lipschitz bound; direct field evaluations
        // verify ALL 32 locations of each qualifying block, no skipped interpolation.
        let taper = if short { 2. } else { 20. };
        let bound = 1. + 20. * (3. / taper) / 4.;
        for y in (0..384).step_by(3) {
            for start in (0..512).step_by(16) {
                let left = start as f64;
                let radius = 7.75;
                let center = field.sample(left + radius, y as f64 + 0.25);
                if center.abs() > bound * radius {
                    proven += 1;
                    for i in 0..32 {
                        let sample = field.sample(left + i as f64 * 0.5, y as f64 + 0.25);
                        assert_eq!(sample < 0., center < 0.);
                        checks += 1;
                    }
                }
            }
        }
    }
    assert!(proven > 0);
    println!("proved row-block signs: blocks={proven} direct samplechecks={checks}");
}

#[test]
fn motion_nominal_geometry_is_a_field_superset_even_outside_raw_section_rectangles() {
    let mut seed = 0x51de_cafe_u64;
    let mut checks = 0;
    let mut beyond_raw = 0;
    for edge in [Edge::Top, Edge::Right, Edge::Bottom, Edge::Left] {
        let section = Section {
            edge,
            from: 60.,
            to: 220.,
            depth: 70.,
            ..section(0, 60., 220., 70.)
        };
        let windows = vec![WindowBite {
            creation_id: 1,
            piece_index: 0,
            x0: 140.,
            y0: 70.,
            x1: 330.,
            y1: 250.,
        }];
        let opaque = WindowBite {
            creation_id: 2,
            piece_index: 0,
            x0: 270.,
            y0: 160.,
            x1: 320.,
            y1: 220.,
        };
        let build = |depth| {
            BorderField::new(512., 384., BorderSpec::default())
                .unwrap()
                .with_windows(windows.clone(), WindowSpec::default())
                .unwrap()
                .with_straight_edge_guard()
                .with_sections(vec![section.clone()], 40.)
                .unwrap()
                .with_section_depths(&[depth])
                .unwrap()
                .without_rects(vec![opaque])
                .unwrap()
        };
        let nominal = build(70.);
        for _ in 0..4 {
            let depth = next(&mut seed) * 70.;
            let current = build(depth);
            for y in (0..384).step_by(3) {
                for x in (0..512).step_by(3) {
                    let x = x as f64 + 0.25;
                    let y = y as f64 + 0.25;
                    let a = current.sample(x, y);
                    let n = nominal.sample(x, y);
                    assert!(
                        n <= a + 1e-10,
                        "nominal field is not conservative:edge={edge:?},depth={depth},xy={x},{y},current={a},nominal={n}"
                    );
                    if a < 0. {
                        assert!(n < 0.);
                        let raw = section.bounds(512., 384., 0.);
                        if (x - raw[0]).abs() > raw[2] || (y - raw[1]).abs() > raw[3] {
                            beyond_raw += 1;
                        }
                    }
                    if (270. ..=320.).contains(&x) && (160. ..=220.).contains(&y) {
                        assert!(a > 1e6 && n > 1e6);
                    }
                    checks += 1;
                }
            }
        }
    }
    assert!(beyond_raw > 0);
    println!(
        "motion nominal-field subset checks={checks}; painted samples beyond rawsectionrect={beyond_raw}; opaque clipped in both"
    );
}

#[test]
fn label_font_size_preserves_eighteen_dips_at_supported_test_dpis() {
    let field = make(vec![section(0, 60., 220., 70.)], &[70.], 40.);
    for dpi in [96, 120, 144, 192] {
        let scale = dpi as f64 / 96.;
        let physical = Rect {
            x: 0,
            y: 0,
            width: (512. * scale) as i32,
            height: (384. * scale) as i32,
        };
        let frame = FrameGeometry::from_field(physical, dpi, &field).unwrap();
        assert_eq!(frame.labels.len(), 1);
        let physical_size = frame.labels[0].font_size;
        let dip_size = f64::from(physical_size) * 96. / f64::from(dpi);
        assert_eq!(dip_size, 18., "dpi={dpi}, physical={physical_size}");
    }
}
