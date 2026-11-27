//! Independent oracle values originate from the original HTML script executed in Node.
use awl_core::{BorderField, BorderSpec, Gap};
use serde_json::Value;

fn spec(v: &Value) -> BorderSpec {
    BorderSpec {
        edge_thickness: None,
        thickness: v["thickness"].as_f64().unwrap(),
        inner_corner_radius: v["inner_corner_radius"].as_f64().unwrap(),
        end_fillet: v["end_fillet"].as_f64().unwrap(),
        border_box_corner_radius: v["border_box_corner_radius"].as_f64().unwrap(),
        gaps: v["gaps"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| Gap {
                center_pct: g["center_pct"].as_f64().unwrap(),
                width_pct: g["width_pct"].as_f64().unwrap(),
            })
            .collect(),
        legacy_bar: None,
    }
}
fn base() -> BorderSpec {
    BorderSpec {
        edge_thickness: None,
        thickness: 26.0,
        inner_corner_radius: 28.0,
        end_fillet: 20.0,
        border_box_corner_radius: 14.0,
        gaps: vec![],
        legacy_bar: None,
    }
}

#[test]
fn pinned_script_numeric_goldens_match_production_field() {
    let oracle: Value = serde_json::from_str(include_str!(
        "../../../docs/evidence/b1/geometry/goldens.json"
    ))
    .unwrap();
    assert_eq!(
        oracle["source_sha256"],
        "907bf05a720165bb1fbaab2b9415a43778599aa91662b857337f6b0b38781a24"
    );
    let tolerance = oracle["tolerance"].as_f64().unwrap();
    let mut max_error = 0.0_f64;
    let mut count = 0;
    for case in oracle["cases"].as_array().unwrap() {
        let f = BorderField::new(960.0, 540.0, spec(&case["config"])).unwrap();
        assert_eq!(f.fillet_cap(), case["fillet_cap"].as_f64().unwrap());
        let intervals: Vec<(f64, f64)> = case["intervals"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| (v[0].as_f64().unwrap(), v[1].as_f64().unwrap()))
            .collect();
        assert_eq!(f.intervals(), intervals.as_slice(), "{}", case["name"]);
        for p in case["samples"].as_array().unwrap() {
            let (x, y, expected) = (
                p[0].as_f64().unwrap(),
                p[1].as_f64().unwrap(),
                p[2].as_f64().unwrap(),
            );
            let got = f.sample(x, y);
            let error = (got - expected).abs();
            max_error = max_error.max(error);
            count += 1;
            assert!(
                error <= tolerance,
                "case={} point=({x},{y}) expected={expected} actual={got} error={error}",
                case["name"]
            );
        }
    }
    println!(
        "oracle samples={count}, max absolute error={max_error:.16} DIP, tolerance={tolerance}"
    );
}

#[test]
fn straight_border_depth_and_fillet_never_thicken_straight_segments() {
    for thickness in [8.0, 26.0, 60.0] {
        for fillet in [0.0, 2.0, 20.0, 100.0] {
            let mut s = base();
            s.thickness = thickness;
            s.end_fillet = fillet;
            let f = BorderField::new(960.0, 540.0, s).unwrap();
            for (x, y) in [
                (480.0, thickness),
                (960.0 - thickness, 270.0),
                (480.0, 540.0 - thickness),
                (thickness, 270.0),
            ] {
                assert!(
                    f.sample(x, y).abs() < 0.01,
                    "t={thickness}, fillet={fillet}, point={x},{y}"
                );
            }
            assert_eq!(f.fillet_cap(), fillet.min((thickness - 1.0).max(0.0)));
        }
    }
}

#[test]
fn full_loop_closed_at_four_corners_and_origin_wrapping_is_periodic() {
    let f = BorderField::new(960.0, 540.0, base()).unwrap();
    for (x, y) in [(1.0, 1.0), (959.0, 1.0), (959.0, 539.0), (1.0, 539.0)] {
        assert!(f.sample(x, y) < 0.0);
    }
    let mut a = base();
    a.gaps = vec![Gap {
        center_pct: 0.0,
        width_pct: 6.0,
    }];
    let mut b = base();
    b.gaps = vec![Gap {
        center_pct: 100.0,
        width_pct: 6.0,
    }];
    let fa = BorderField::new(960.0, 540.0, a).unwrap();
    let fb = BorderField::new(960.0, 540.0, b).unwrap();
    assert_eq!(fa.intervals(), fb.intervals());
    assert_eq!(fa.intervals(), &[(90.0, 2910.0)]);
    for y in (0..540).step_by(7) {
        for x in (0..960).step_by(7) {
            assert!((fa.sample(x as f64, y as f64) - fb.sample(x as f64, y as f64)).abs() < 1e-9);
        }
    }
}

#[test]
fn gap_complement_overlap_and_continuity_properties() {
    for center in [0.0, 16.0, 32.0, 50.0, 82.0, 100.0] {
        let mut s = base();
        s.gaps = vec![
            Gap {
                center_pct: center,
                width_pct: 6.0,
            },
            Gap {
                center_pct: center,
                width_pct: 6.0,
            },
        ];
        let f = BorderField::new(960.0, 540.0, s).unwrap();
        let length: f64 = f.intervals().iter().map(|(a, b)| b - a).sum();
        assert!((length - 2820.0).abs() < 1e-9);
        for w in f.intervals().windows(2) {
            assert!(w[0].1 <= w[1].0);
        }
        for y in (0..540).step_by(11) {
            for x in (0..960).step_by(11) {
                let (x, y) = (x as f64, y as f64);
                let d = f.sample(x, y);
                assert!(d.is_finite());
                assert!(
                    (d - f.sample(x + 1e-4, y)).abs() < 2e-4,
                    "continuity failed at {x},{y}"
                );
                assert!(
                    (d - f.sample(x, y + 1e-4)).abs() < 2e-4,
                    "continuity failed at {x},{y}"
                );
            }
        }
    }
}

#[test]
fn native_retains_sub_two_dip_interval_as_documented_generalization() {
    let mut s = base();
    // A 0.5 DIP complement intentionally differs from the reference's pieces(<2) omission.
    s.gaps = vec![Gap {
        center_pct: 50.0,
        width_pct: 100.0 - 0.5 / 3000.0 * 100.0,
    }];
    let f = BorderField::new(960.0, 540.0, s).unwrap();
    let remaining: f64 = f.intervals().iter().map(|(a, b)| b - a).sum();
    assert!((remaining - 0.5).abs() < 1e-9);
    for &(a, b) in f.intervals() {
        assert!(b > a);
    }
    // The interval must survive normalization; a fixed radius may consume visible coverage.
    assert!(f.sample(0.1, 0.1).is_finite());
}

#[test]
fn zero_plateau_at_screen_edge_cannot_create_corner_input_islands() {
    use awl_core::{BorderField, BorderSpec, FrameGeometry, Gap, Rect};
    for gaps in [
        vec![Gap {
            center_pct: 0.,
            width_pct: 8.,
        }],
        vec![Gap {
            center_pct: 50.,
            width_pct: 100.,
        }],
    ] {
        let field = BorderField::new(
            320.,
            240.,
            BorderSpec {
                gaps,
                ..BorderSpec::default()
            },
        )
        .unwrap();
        let geometry = FrameGeometry::from_field(
            Rect {
                x: 0,
                y: 0,
                width: 320,
                height: 240,
            },
            96,
            &field,
        )
        .unwrap();
        for (x, y) in [(0.2, 0.2), (0.5, 0.5), (1., 1.)] {
            assert!(field.sample(x, y) > 0.);
            assert!(
                !geometry.contains(x, y),
                "zero screen-edge plateau became an occupied triangle"
            );
        }
        if field.intervals().is_empty() {
            assert!(geometry.polygons.is_empty());
        }
    }
}
