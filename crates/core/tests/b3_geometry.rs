//! Independent B3 geometry checks. Protocol frozen in docs/B3_ACCEPTANCE.md.
use awl_core::{BorderField, BorderSpec, Edge, Section, WindowBite, WindowSpec, ease_depth};
use serde_json::Value;
fn edge(s: &str) -> Edge {
    match s {
        "top" => Edge::Top,
        "right" => Edge::Right,
        "bottom" => Edge::Bottom,
        "left" => Edge::Left,
        _ => panic!("edge"),
    }
}
fn section(v: &Value) -> Section {
    Section {
        id: v["id"].as_str().unwrap().into(),
        label: v["label"].as_str().unwrap().into(),
        edge: edge(v["edge"].as_str().unwrap()),
        from: v["from"].as_f64().unwrap(),
        to: v["to"].as_f64().unwrap(),
        depth: v
            .get("current_depth")
            .unwrap_or(&v["depth"])
            .as_f64()
            .unwrap(),
        corner_radius: v["corner_radius"].as_f64().unwrap(),
    }
}
fn window(v: &Value) -> WindowBite {
    WindowBite {
        creation_id: 1,
        piece_index: 0,
        x0: v["x0"].as_f64().unwrap(),
        y0: v["y0"].as_f64().unwrap(),
        x1: v["x1"].as_f64().unwrap(),
        y1: v["y1"].as_f64().unwrap(),
    }
}
fn nominal(edge: Edge) -> Section {
    Section {
        id: "test".into(),
        label: "placeholder".into(),
        edge,
        from: 100.,
        to: 300.,
        depth: 150.,
        corner_radius: 20.,
    }
}
#[test]
fn original_script_attached_and_pushed_fields_match_all_edges_in_toml_order() {
    let data: Value = serde_json::from_str(include_str!(
        "../../../docs/evidence/b3/geometry/goldens.json"
    ))
    .unwrap();
    assert_eq!(
        data["source_sha256"],
        "907bf05a720165bb1fbaab2b9415a43778599aa91662b857337f6b0b38781a24"
    );
    let tolerance = data["tolerance"].as_f64().unwrap();
    assert_eq!(tolerance, 1e-9);
    let mut max: f64 = 0.;
    let mut count = 0;
    for c in data["cases"].as_array().unwrap() {
        let sections: Vec<_> = c["sections"]
            .as_array()
            .unwrap()
            .iter()
            .map(section)
            .collect();
        let field = BorderField::new(960., 540., BorderSpec::default())
            .unwrap()
            .with_windows(vec![window(&c["window"])], WindowSpec::default())
            .unwrap()
            .with_sections(sections, 40.)
            .unwrap();
        for p in c["samples"].as_array().unwrap() {
            let error = (field.sample(p[0].as_f64().unwrap(), p[1].as_f64().unwrap())
                - p[2].as_f64().unwrap())
            .abs();
            max = max.max(error);
            count += 1;
            assert!(error <= tolerance, "{} {:?} error={error}", c["name"], p);
        }
        for (s, target) in c["sections"]
            .as_array()
            .unwrap()
            .iter()
            .zip(c["push_targets"].as_array().unwrap())
        {
            let mut sec = section(s);
            sec.depth = s["depth"].as_f64().unwrap();
            assert!(
                (sec.push_target(960., 540., &[window(&c["window"])], 14.)
                    - target.as_f64().unwrap())
                .abs()
                    <= tolerance
            );
        }
    }
    println!(
        "B3 original-script cases=11 samples={count} max_abs_error={max:e} tolerance={tolerance:e}"
    );
}
#[test]
fn multiple_windows_choose_tightest_clearance_and_recover_for_all_edges() {
    for e in [Edge::Top, Edge::Right, Edge::Bottom, Edge::Left] {
        let s = nominal(e);
        let rect = |id, clear| match e {
            Edge::Top => WindowBite {
                creation_id: id,
                piece_index: 0,
                x0: 150.,
                x1: 250.,
                y0: clear + 14.,
                y1: 500.,
            },
            Edge::Bottom => WindowBite {
                creation_id: id,
                piece_index: 0,
                x0: 150.,
                x1: 250.,
                y0: 0.,
                y1: 540. - clear - 14.,
            },
            Edge::Right => WindowBite {
                creation_id: id,
                piece_index: 0,
                x0: 0.,
                x1: 960. - clear - 14.,
                y0: 150.,
                y1: 250.,
            },
            Edge::Left => WindowBite {
                creation_id: id,
                piece_index: 0,
                x0: clear + 14.,
                x1: 900.,
                y0: 150.,
                y1: 250.,
            },
        };
        let windows = [rect(1, 90.), rect(2, 45.)];
        assert_eq!(s.push_target(960., 540., &windows, 14.), 45.);
        assert_eq!(
            s.push_target(960., 540., &[windows[1], windows[0]], 14.),
            45.
        );
        assert_eq!(s.push_target(960., 540., &[windows[0]], 14.), 90.);
        assert_eq!(s.push_target(960., 540., &[], 14.), 150.);
        assert_eq!(s.push_target(960., 540., &[rect(3, -10.)], 14.), 0.);
    }
}
#[test]
fn margin_overlap_is_inclusive_and_nonoverlapping_windows_do_not_push() {
    let s = nominal(Edge::Top);
    let mut w = WindowBite {
        creation_id: 1,
        piece_index: 0,
        x0: 314.,
        x1: 400.,
        y0: 30.,
        y1: 200.,
    };
    assert_eq!(s.push_target(960., 540., &[w], 14.), 16.);
    w.x0 = 314.00001;
    assert_eq!(s.push_target(960., 540., &[w], 14.), 150.);
}
#[test]
fn time_scaled_easing_is_refresh_independent_before_snap_and_stops_exactly() {
    let mut results = vec![];
    for hz in [60, 120, 144] {
        let mut d = 150.;
        for _ in 0..hz / 6 {
            d = ease_depth(d, 0., 1. / hz as f64, 0.25);
        }
        results.push(d);
    }
    // 1/6 s is integral frames at every chosen refresh rate.
    for value in &results[1..] {
        assert!((value - results[0]).abs() < 1e-9);
    }
    assert!((results[0] - 150. * 0.75f64.powf(10.)).abs() < 1e-9);
    let mut depth = 150.;
    let mut frames = 0;
    while depth != 0. {
        depth = ease_depth(depth, 0., 1. / 60., 0.25);
        frames += 1;
        assert!(frames < 100);
    }
    assert_eq!(ease_depth(depth, 0., 1. / 60., 0.25), 0.);
    assert_eq!(ease_depth(100., 100.2, 1. / 60., 0.25), 100.2);
    println!(
        "default depth150->0 exact settle frames={frames} at60Hz; theoretical90pct_ms={}",
        1000. * (0.1f64.ln() / 0.75f64.ln()) / 60.
    );
}
#[test]
fn sections_restore_original_border_exactly_when_removed() {
    let original = BorderField::new(960., 540., BorderSpec::default()).unwrap();
    let cleared = BorderField::new(960., 540., BorderSpec::default())
        .unwrap()
        .with_sections(vec![nominal(Edge::Top)], 40.)
        .unwrap()
        .with_sections(vec![], 40.)
        .unwrap();
    for y in (0..540).step_by(11) {
        for x in (0..960).step_by(13) {
            assert_eq!(
                original.sample(x as f64 + 0.5, y as f64 + 0.5).to_bits(),
                cleared.sample(x as f64 + 0.5, y as f64 + 0.5).to_bits()
            );
        }
    }
}

#[test]
fn attached_sections_have_continuous_joins_and_no_remote_border_thickening() {
    for edge in [Edge::Top, Edge::Right, Edge::Bottom, Edge::Left] {
        let original = BorderField::new(960., 540., BorderSpec::default()).unwrap();
        let joined = BorderField::new(960., 540., BorderSpec::default())
            .unwrap()
            .with_sections(vec![nominal(edge)], 40.)
            .unwrap();
        for y in (0..540).step_by(17) {
            for x in (0..960).step_by(19) {
                let x = x as f64 + 0.25;
                let y = y as f64 + 0.25;
                let epsilon = 0.0001;
                let v = joined.sample(x, y);
                assert!((v - joined.sample(x + epsilon, y)).abs() <= epsilon + 1e-8);
                assert!((v - joined.sample(x, y + epsilon)).abs() <= epsilon + 1e-8);
            }
        }
        let point = match edge {
            Edge::Top => (500., 525.),
            Edge::Bottom => (500., 15.),
            Edge::Right => (15., 450.),
            Edge::Left => (945., 450.),
        };
        assert_eq!(
            original.sample(point.0, point.1).to_bits(),
            joined.sample(point.0, point.1).to_bits()
        );
    }
}
#[test]
fn section_depth_changes_invalidate_contour_cache_and_removal_clears_it() {
    use awl_core::{ContourCache, FrameGeometry, Rect};
    let outer = Rect {
        x: 0,
        y: 0,
        width: 480,
        height: 270,
    };
    let mut cache = ContourCache::default();
    let s = Section {
        from: 120.,
        to: 260.,
        depth: 70.,
        ..nominal(Edge::Top)
    };
    let make = |sections| {
        BorderField::new(480., 270., BorderSpec::default())
            .unwrap()
            .with_sections(sections, 40.)
            .unwrap()
    };
    let original = make(vec![s.clone()]);
    let first = FrameGeometry::from_field_cached(outer, 96, &original, &mut cache).unwrap();
    let again = FrameGeometry::from_field_cached(outer, 96, &original, &mut cache).unwrap();
    assert_eq!(cache.rebuilt_tiles, 0);
    assert_eq!(first.polygons, again.polygons);
    let pushed = make(vec![Section { depth: 35., ..s }]);
    let cached = FrameGeometry::from_field_cached(outer, 96, &pushed, &mut cache).unwrap();
    let fresh = FrameGeometry::from_field(outer, 96, &pushed).unwrap();
    assert_eq!(cached.polygons, fresh.polygons);
    assert_ne!(first.polygons, cached.polygons);
    let absent = make(vec![]);
    let cached = FrameGeometry::from_field_cached(outer, 96, &absent, &mut cache).unwrap();
    let fresh = FrameGeometry::from_field(outer, 96, &absent).unwrap();
    assert_eq!(cached.polygons, fresh.polygons);
}
