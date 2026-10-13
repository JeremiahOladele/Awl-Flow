//! Independent B1 attacks use the shipped parser and geometry entry points.
use awl_config::Config;

fn schema2(frame: &str, tail: &str) -> String {
    format!("schema_version = 2\n[frame]\n{frame}\n[theme]\nframe_color = \"#18252D\"\n{tail}")
}

#[test]
fn numeric_parameters_reject_nonfinite_negative_and_excessive_values() {
    for key in [
        "border_thickness",
        "inner_corner_radius",
        "end_fillet",
        "merge_blend_radius",
        "snap_back_distance",
        "border_box_corner_radius",
        "window_margin",
        "window_smoothing",
        "window_corner_radius",
        "section_push_margin",
    ] {
        for value in [
            "nan", "+nan", "-nan", "inf", "+inf", "-inf", "-1.0", "1e300",
        ] {
            let input = schema2(&format!("{key} = {value}"), "");
            assert!(Config::parse(&input).is_err(), "accepted {key}={value}");
        }
    }
    for value in ["0.0", "1.0", "256.01"] {
        assert!(Config::parse(&schema2(&format!("border_thickness = {value}"), "")).is_err());
    }
}

#[test]
fn zero_is_valid_for_optional_radii_blends_and_margins() {
    for key in [
        "inner_corner_radius",
        "end_fillet",
        "merge_blend_radius",
        "snap_back_distance",
        "border_box_corner_radius",
        "window_margin",
        "window_smoothing",
        "window_corner_radius",
        "section_push_margin",
    ] {
        let config = Config::parse(&schema2(&format!("{key} = -0.0"), "")).unwrap();
        config.border_spec(960.0, 540.0).unwrap();
    }
}

#[test]
fn unknown_duplicate_and_ambiguous_fields_fail_closed() {
    for input in [
        "schema_version = 3\n",
        "schema_version = 2\nschema_version = 2\n",
        "schema_version = 2\nunknown = true\n",
    ] {
        assert!(Config::parse(input).is_err(), "accepted {input}");
    }
    for frame in [
        "unknown = 1",
        "thickness = 8",
        "bar_edge = \"top\"",
        "radius = 24",
        "yield_to_taskbar = \"yes\"",
        "reservation = \"appbar\"",
    ] {
        assert!(
            Config::parse(&schema2(frame, "")).is_err(),
            "accepted {frame}"
        );
    }
    assert!(Config::parse(&schema2("", "[[section]]\nid = \"not-yet-implemented\"\nedge = \"top\"\nfrom_pct = 10\nto_pct = 20\ndepth = 50\ncorner_radius = 10\ncontent_id = \"none\"\n")).is_err());
}

#[test]
fn gap_extrema_counts_and_unknown_fields_are_validated() {
    for (key, value) in [
        ("center_pct", "-0.01"),
        ("center_pct", "100.01"),
        ("center_pct", "nan"),
        ("width_pct", "-1"),
        ("width_pct", "100.01"),
        ("width_pct", "inf"),
    ] {
        let gap = if key == "center_pct" {
            format!("[[gap]]\ncenter_pct = {value}\nwidth_pct = 4\n")
        } else {
            format!("[[gap]]\ncenter_pct = 20\nwidth_pct = {value}\n")
        };
        assert!(Config::parse(&schema2("", &gap)).is_err(), "accepted {gap}");
    }
    for tail in [
        "[[gap]]\ncenter_pct = 20\nwidth_pct = 4\nunknown = true\n",
        "[[gap]]\ncenter_pct = 20\n",
        "[[gap]]\nwidth_pct = 4\n",
    ] {
        assert!(Config::parse(&schema2("", tail)).is_err());
    }
    let gap = "[[gap]]\ncenter_pct = 20\nwidth_pct = 4\n";
    assert!(Config::parse(&schema2("", &gap.repeat(64))).is_ok());
    assert!(Config::parse(&schema2("", &gap.repeat(65))).is_err());
    for tail in [
        "[[gap]]\ncenter_pct = 100\nwidth_pct = 0\n",
        "[[gap]]\ncenter_pct = 0\nwidth_pct = 100\n",
        "[[gap]]\ncenter_pct = 0\nwidth_pct = 0.000001\n",
    ] {
        Config::parse(&schema2("", tail))
            .unwrap()
            .border_spec(960.0, 540.0)
            .unwrap();
    }
}

#[test]
fn byte_and_monitor_bounds_are_checked_before_geometry_use() {
    let oversized = format!("{}{}", schema2("", ""), "# x\n".repeat(262_145));
    assert!(Config::parse(&oversized).is_err());
    let config = Config::parse(&schema2("", "")).unwrap();
    for (w, h) in [
        (0.0, 540.0),
        (-1.0, 540.0),
        (f64::NAN, 540.0),
        (960.0, f64::INFINITY),
    ] {
        assert!(config.border_spec(w, h).is_err(), "accepted extent {w}x{h}");
    }
}

#[test]
fn color_is_strict_hex_and_remains_opaque() {
    for invalid in ["18252D", "#18252", "#18252DD", "#GGGGGG", "#１２３４５６"] {
        assert!(Config::parse(&schema2("", "").replace("#18252D", invalid)).is_err());
    }
    let color = Config::parse(&schema2("", "")).unwrap().color().unwrap();
    assert_eq!(color[3], 1.0);
}

#[test]
fn legacy_bar_is_real_geometry_on_each_selected_edge_not_silently_dropped() {
    use awl_core::{BorderField, Edge};
    for (name, edge, deep, shallow) in [
        ("top", Edge::Top, (480.0, 24.0), (480.0, 40.0)),
        ("right", Edge::Right, (936.0, 270.0), (920.0, 270.0)),
        ("bottom", Edge::Bottom, (480.0, 516.0), (480.0, 500.0)),
        ("left", Edge::Left, (24.0, 270.0), (40.0, 270.0)),
    ] {
        let text = format!(
            "schema_version = 1\n[frame]\nbar_edge = \"{name}\"\nthickness = 8.0\nbar_thickness = 32.0\nradius = 24.0\n[theme]\nframe_color = \"#18252D\"\n"
        );
        let config = Config::parse(&text).unwrap();
        let spec = config.border_spec(960.0, 540.0).unwrap();
        assert_eq!(spec.legacy_bar, Some((edge, 32.0)));
        assert!(
            config
                .migration
                .as_deref()
                .unwrap()
                .contains("input file unchanged")
        );
        assert_eq!(config.frame.border_thickness, 8.0);
        assert_eq!(config.frame.inner_corner_radius, 24.0);
        let field = BorderField::new(960.0, 540.0, spec).unwrap();
        assert!(
            field.sample(deep.0, deep.1) < 0.0,
            "missing {name} extension"
        );
        assert!(
            field.sample(shallow.0, shallow.1) > 0.0,
            "unbounded {name} extension"
        );
        Config::parse(&text.replace("schema_version = 1\n", "")).unwrap();
        assert!(
            Config::parse(&text.replace("bar_thickness = 32.0", "bar_thickness = 4.0")).is_err()
        );
        assert!(
            Config::parse(
                &text.replace("radius = 24.0", "radius = 24.0\ninner_corner_radius = 24.0")
            )
            .is_err()
        );
    }
}

#[test]
fn taskbar_policy_default_and_opt_out_are_explicit_config_only() {
    assert!(
        Config::parse(&schema2("", ""))
            .unwrap()
            .frame
            .yield_to_taskbar
    );
    assert!(
        !Config::parse(&schema2("yield_to_taskbar = false", ""))
            .unwrap()
            .frame
            .yield_to_taskbar
    );
    for value in ["0", "1", "\"false\"", "nan"] {
        assert!(Config::parse(&schema2(&format!("yield_to_taskbar = {value}"), "")).is_err());
    }
    for value in ["0.0", "-0.1", "1.0001", "nan", "inf"] {
        assert!(Config::parse(&schema2(&format!("push_factor_60hz = {value}"), "")).is_err());
    }
}

#[test]
fn physical_origins_cannot_overflow_win32_coordinates() {
    use awl_core::{BorderField, FrameGeometry, Rect};
    let config = Config::parse(&schema2("", "")).unwrap();
    let field = BorderField::new(960.0, 540.0, config.border_spec(960.0, 540.0).unwrap()).unwrap();
    for (x, y) in [
        (i32::MAX, 0),
        (0, i32::MAX),
        (i32::MAX - 959, 0),
        (0, i32::MAX - 539),
    ] {
        assert!(
            FrameGeometry::from_field(
                Rect {
                    x,
                    y,
                    width: 960,
                    height: 540
                },
                96,
                &field
            )
            .is_err(),
            "accepted overflow origin {x},{y}"
        );
    }
}

#[test]
fn deterministic_byte_mutations_cannot_panic_the_real_parser() {
    let baseline = schema2("", "[[gap]]\ncenter_pct = 0\nwidth_pct = 4\n");
    let mut state = 0x7a19_0235_u32;
    for _ in 0..2048 {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let mut bytes = baseline.as_bytes().to_vec();
        let i = state as usize % bytes.len();
        bytes[i] = (state >> 8) as u8 % 128;
        let mutated = String::from_utf8(bytes).unwrap();
        let outcome = std::panic::catch_unwind(|| {
            if let Ok(config) = Config::parse(&mutated) {
                let _ = config.border_spec(960.0, 540.0);
            }
        });
        assert!(outcome.is_ok(), "parser panicked on {mutated:?}");
    }
    for end in 0..baseline.len() {
        assert!(std::panic::catch_unwind(|| Config::parse(&baseline[..end])).is_ok());
    }
}

#[test]
fn historical_one_dip_thickness_survives_migration_only() {
    use awl_core::{BorderField, FrameGeometry, Rect};
    assert!(Config::parse(&schema2("border_thickness = 1", "")).is_err());
    for edge in ["top", "right", "bottom", "left"] {
        let text = format!(
            "schema_version = 1\n[frame]\nbar_edge = \"{edge}\"\nthickness = 1\nbar_thickness = 32\nradius = 24\n[theme]\nframe_color = \"#18252D\"\n"
        );
        let config = Config::parse(&text).unwrap();
        assert_eq!(config.frame.border_thickness, 1.0);
        let field =
            BorderField::new(320.0, 240.0, config.border_spec(320.0, 240.0).unwrap()).unwrap();
        assert_eq!(field.fillet_cap(), 0.0);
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
        assert!(!geometry.polygons.is_empty());
        for polygon in &geometry.polygons {
            assert!(polygon.len() >= 3);
            for p in polygon {
                assert!(p.x.is_finite() && p.y.is_finite());
                assert!((0.0..=320.0).contains(&p.x));
                assert!((0.0..=240.0).contains(&p.y));
            }
        }
        let point = match edge {
            "top" => (160.0, 16.0),
            "right" => (304.0, 120.0),
            "bottom" => (160.0, 224.0),
            _ => (16.0, 120.0),
        };
        assert!(field.sample(point.0, point.1) < 0.0);
        assert!(geometry.contains(point.0, point.1));
        assert!(!geometry.contains(160.0, 120.0));
    }
}

#[test]
fn legacy_migration_uses_approved_section_blend_not_border_blend() {
    use awl_core::BorderField;
    let legacy = "schema_version=1\n[frame]\nbar_edge=\"top\"\nthickness=8\nbar_thickness=32\nradius=24\n[theme]\nframe_color=\"#18252d\"";
    let config = Config::parse(legacy).unwrap();
    let field = BorderField::new(320., 240., config.border_spec(320., 240.).unwrap()).unwrap();
    // Original attached-section smooth-min: difference24, k40 => growth1.6.
    assert!(field.sample(160., 33.6).abs() < 1e-8);
    assert!(field.sample(160., 33.).is_sign_negative());
    assert!(field.sample(160., 34.).is_sign_positive());
}
