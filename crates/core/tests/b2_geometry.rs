//! Independent B2 scalar/parity properties; OS tracking is a separate test role.
use awl_core::{BorderField, BorderSpec, Gap, WindowBite, WindowSpec};
use serde_json::Value;

fn make(c: &Value) -> BorderField {
    let spec = BorderSpec {
        edge_thickness: None,
        thickness: c["thickness"].as_f64().unwrap(),
        inner_corner_radius: c["inner_corner_radius"].as_f64().unwrap(),
        end_fillet: c["end_fillet"].as_f64().unwrap(),
        border_box_corner_radius: c["border_box_corner_radius"].as_f64().unwrap(),
        gaps: c["gaps"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| Gap {
                center_pct: g["center_pct"].as_f64().unwrap(),
                width_pct: g["width_pct"].as_f64().unwrap(),
            })
            .collect(),
        legacy_bar: None,
    };
    let windows = c["windows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| WindowBite {
            creation_id: w["creation_id"].as_u64().unwrap(),
            piece_index: 0,
            x0: w["x0"].as_f64().unwrap(),
            y0: w["y0"].as_f64().unwrap(),
            x1: w["x1"].as_f64().unwrap(),
            y1: w["y1"].as_f64().unwrap(),
        })
        .collect();
    let w = &c["window_spec"];
    let field = BorderField::new(960.0, 540.0, spec)
        .unwrap()
        .with_windows(
            windows,
            WindowSpec {
                margin: w["margin"].as_f64().unwrap(),
                smoothing: w["smoothing"].as_f64().unwrap(),
                corner_radius: w["corner_radius"].as_f64().unwrap(),
            },
        )
        .unwrap();
    if let Some(rects) = c.get("opaque_rects") {
        field
            .without_rects(
                rects
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|w| WindowBite {
                        creation_id: w["creation_id"].as_u64().unwrap(),
                        piece_index: 0,
                        x0: w["x0"].as_f64().unwrap(),
                        y0: w["y0"].as_f64().unwrap(),
                        x1: w["x1"].as_f64().unwrap(),
                        y1: w["y1"].as_f64().unwrap(),
                    })
                    .collect(),
            )
            .unwrap()
    } else {
        field
    }
}

#[test]
fn separately_labeled_reference_plus_guard_goldens_match() {
    let o: Value = serde_json::from_str(include_str!(
        "../../../docs/evidence/b2/geometry/guard-goldens.json"
    ))
    .unwrap();
    assert_eq!(
        o["source_sha256"],
        "907bf05a720165bb1fbaab2b9415a43778599aa91662b857337f6b0b38781a24"
    );
    assert!(o["policy"].as_str().unwrap().contains("straight-edge"));
    let tolerance = o["tolerance"].as_f64().unwrap();
    let mut count = 0;
    let mut maximum = 0f64;
    for case in o["cases"].as_array().unwrap() {
        let field = make(&case["config"]).with_straight_edge_guard();
        for p in case["samples"].as_array().unwrap() {
            let x = p[0].as_f64().unwrap();
            let y = p[1].as_f64().unwrap();
            let error = (field.sample(x, y) - p[2].as_f64().unwrap()).abs();
            maximum = maximum.max(error);
            count += 1;
            assert!(
                error <= tolerance,
                "guard oracle {} ({x},{y}) err={error}",
                case["name"]
            );
        }
    }
    assert_eq!(o["cases"].as_array().unwrap().len(), 21);
    println!(
        "separate reference-plus-guard samples={count} max_error={maximum} tolerance={tolerance}; original oracle unchanged"
    );
}
fn oracle() -> Value {
    serde_json::from_str(include_str!(
        "../../../docs/evidence/b2/geometry/goldens.json"
    ))
    .unwrap()
}

#[test]
fn b2_original_script_and_stable_order_goldens_match() {
    let o = oracle();
    assert_eq!(
        o["source_sha256"],
        "907bf05a720165bb1fbaab2b9415a43778599aa91662b857337f6b0b38781a24"
    );
    let tolerance = o["tolerance"].as_f64().unwrap();
    let mut maximum = 0.0_f64;
    let mut count = 0;
    for case in o["cases"].as_array().unwrap() {
        let f = make(&case["config"]);
        for p in case["samples"].as_array().unwrap() {
            let x = p[0].as_f64().unwrap();
            let y = p[1].as_f64().unwrap();
            let expected = p[2].as_f64().unwrap();
            let actual = f.sample(x, y);
            let err = (actual - expected).abs();
            maximum = maximum.max(err);
            count += 1;
            assert!(
                err <= tolerance,
                "fixture={} x={x} y={y} expected={expected} actual={actual} err={err}",
                case["name"]
            );
        }
    }
    println!(
        "B2 oracle samples={count}, max absolute error={maximum:.16} DIP, tolerance={tolerance}"
    );
}

#[test]
fn b2_creation_order_is_stable_not_enumeration_order() {
    let o = oracle();
    let cases = o["cases"].as_array().unwrap();
    let case = cases
        .iter()
        .find(|c| c["name"] == "overlap-stable-order")
        .unwrap();
    let mut config = case["config"].clone();
    let first = make(&config);
    config["windows"].as_array_mut().unwrap().reverse();
    let second = make(&config);
    for p in case["samples"].as_array().unwrap() {
        let x = p[0].as_f64().unwrap();
        let y = p[1].as_f64().unwrap();
        assert_eq!(first.sample(x, y), second.sample(x, y));
    }
    // Changing identity order may change smooth subtraction, and must not be sold as associative.
    let reverse = cases
        .iter()
        .find(|c| c["name"] == "overlap-reversed-creation")
        .unwrap();
    let different = make(&reverse["config"]);
    let mut maximum = 0.0_f64;
    for p in case["samples"].as_array().unwrap() {
        let x = p[0].as_f64().unwrap();
        let y = p[1].as_f64().unwrap();
        maximum = maximum.max((first.sample(x, y) - different.sample(x, y)).abs());
    }
    assert!(
        maximum > 1e-6,
        "Fixture must exercise actual order dependence"
    );
    println!("B2 changed-identity-order max field delta={maximum} DIP");
}

#[test]
fn b2_full_monitor_safety_policy_removes_edge_residue() {
    let o = oracle();
    let c = o["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "full-monitor-maximized")
        .unwrap();
    let f = make(&c["config"]);
    for (x, y) in [
        (0.0, 0.0),
        (960.0, 0.0),
        (960.0, 540.0),
        (0.0, 540.0),
        (480.0, 0.0),
        (960.0, 270.0),
        (480.0, 540.0),
        (0.0, 270.0),
        (480.0, 270.0),
    ] {
        assert!(f.sample(x, y) > 1e6);
    }
}

#[test]
fn b2_subtraction_cannot_add_inside_coverage_and_removal_restores() {
    let o = oracle();
    let cases = o["cases"].as_array().unwrap();
    let bare = cases.iter().find(|c| c["name"] == "no-windows").unwrap();
    let base = make(&bare["config"]);
    for name in [
        "top-bite",
        "right-bite",
        "bottom-bite",
        "left-bite",
        "workarea-plus-taskbar",
        "overlap-stable-order",
    ] {
        let c = cases.iter().find(|c| c["name"] == name).unwrap();
        let bitten = make(&c["config"]);
        for p in c["samples"].as_array().unwrap() {
            let x = p[0].as_f64().unwrap();
            let y = p[1].as_f64().unwrap();
            assert!(bitten.sample(x, y) + 1e-9 >= base.sample(x, y));
        }
        let mut removed = c["config"].clone();
        removed["windows"] = Value::Array(vec![]);
        let restored = make(&removed);
        for (x, y) in [(480.0, 12.0), (948.0, 270.0), (480.0, 528.0), (12.0, 270.0)] {
            assert_eq!(restored.sample(x, y), base.sample(x, y));
        }
    }
}

#[test]
fn b2_non_full_cover_bite_is_finite_and_continuous() {
    let o = oracle();
    for c in o["cases"].as_array().unwrap() {
        if c["full_cover_suppressed"].as_bool().unwrap()
            || c["opaque_exclusion_policy"].as_bool().unwrap()
        {
            continue;
        }
        let f = make(&c["config"]);
        for y in (0..540).step_by(11) {
            for x in (0..960).step_by(11) {
                let (x, y) = (x as f64, y as f64);
                let v = f.sample(x, y);
                assert!(v.is_finite());
                assert!((v - f.sample(x + 1e-4, y)).abs() <= 2e-4);
                assert!((v - f.sample(x, y + 1e-4)).abs() <= 2e-4);
            }
        }
    }
}

#[test]
fn b2_maximized_opaque_exclusion_is_inclusive_and_preserves_outside_math() {
    let o = oracle();
    let cases = o["cases"].as_array().unwrap();
    let max_case = cases
        .iter()
        .find(|c| c["name"] == "workarea-maximized")
        .unwrap();
    let normal_case = cases
        .iter()
        .find(|c| c["name"] == "workarea-normal-bounds")
        .unwrap();
    let excluded = make(&max_case["config"]);
    let normal = make(&normal_case["config"]);
    for (x, y) in [
        (0.0, 0.0),
        (960.0, 0.0),
        (960.0, 500.0),
        (0.0, 500.0),
        (480.0, 250.0),
    ] {
        assert!(excluded.sample(x, y) > 1e6);
    }
    for (x, y) in [
        (0.0, 500.0001),
        (0.0, 539.0),
        (959.0, 539.0),
        (480.0, 520.0),
    ] {
        assert_eq!(excluded.sample(x, y), normal.sample(x, y));
    }
    // This is an intentional hard policy boundary, not a globally continuous SDF.
    assert!(
        normal.sample(0.0, 0.0) < 0.0,
        "Original end fillet actually leaves residue here"
    );
}
