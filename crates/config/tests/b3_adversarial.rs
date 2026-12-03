//! Independent B3 parser attacks. These test fixtures are not production UI data.
use awl_config::Config;
use awl_core::{BorderField, Edge};

fn input(section: &str) -> String {
    format!("schema_version=2\n[[section]]\n{section}\n")
}
fn section() -> String {
    "id='test'\ncoordinate_space='edge'\nedge='top'\nfrom_pct=8\nto_pct=20\ndepth=150\ncorner_radius=20\nlabel='Placeholder'".into()
}

#[test]
fn all_edges_resolve_explicit_percentages_in_dips_in_configuration_order() {
    for (name, edge, expected) in [
        ("top", Edge::Top, (76.8, 192.)),
        ("right", Edge::Right, (43.2, 108.)),
        ("bottom", Edge::Bottom, (76.8, 192.)),
        ("left", Edge::Left, (43.2, 108.)),
    ] {
        let config = Config::parse(&input(
            &section().replace("edge='top'", &format!("edge='{name}'")),
        ))
        .unwrap();
        let sections = config.sections_for(960., 540.).unwrap();
        assert_eq!(sections[0].edge, edge);
        assert!((sections[0].from - expected.0).abs() < 1e-10);
        assert!((sections[0].to - expected.1).abs() < 1e-10);
        BorderField::new(960., 540., config.border_spec(960., 540.).unwrap())
            .unwrap()
            .with_sections(sections, config.frame.merge_blend_radius)
            .unwrap();
    }
}

#[test]
fn nonfinite_negative_and_excessive_section_parameters_are_rejected() {
    for (key, original) in [
        ("from_pct", "8"),
        ("to_pct", "20"),
        ("depth", "150"),
        ("corner_radius", "20"),
    ] {
        for invalid in ["nan", "inf", "-inf", "-0.01", "1e300"] {
            let candidate =
                section().replace(&format!("{key}={original}"), &format!("{key}={invalid}"));
            assert!(
                Config::parse(&input(&candidate)).is_err(),
                "accepted {key}={invalid}"
            );
        }
    }
    for candidate in [
        section().replace("to_pct=20", "to_pct=8"),
        section().replace("from_pct=8", "from_pct=21"),
        section().replace("to_pct=20", "to_pct=100.01"),
        section().replace("depth=150", "depth=512.01"),
        section().replace("corner_radius=20", "corner_radius=512.01"),
    ] {
        assert!(Config::parse(&input(&candidate)).is_err());
    }
}

#[test]
fn identity_label_coordinate_and_table_budgets_fail_closed() {
    for candidate in [
        section().replace("id='test'", "id=''"),
        section().replace("id='test'", &format!("id='{}'", "x".repeat(65))),
        section().replace(
            "label='Placeholder'",
            &format!("label='{}'", "x".repeat(4097)),
        ),
        section().replace("label='Placeholder'", "label=\"bad\\u0000label\""),
        section().replace("coordinate_space='edge'", "coordinate_space='pixels'"),
        section().replace("coordinate_space='edge'", "coordinate_space='perimeter'"),
        section().replace("edge='top'", "edge='diagonal'"),
        section().replace("edge='top'\n", ""),
        format!("{}\nunknown=true", section()),
    ] {
        assert!(
            Config::parse(&input(&candidate)).is_err(),
            "accepted {candidate}"
        );
    }
    assert!(
        Config::parse(&format!(
            "{}\n[[section]]\n{}",
            input(&section()),
            section()
        ))
        .is_err()
    );
    let many = |count| {
        let mut text = "schema_version=2\n".to_owned();
        for i in 0..count {
            text.push_str(&format!(
                "[[section]]\n{}\n",
                section().replace("id='test'", &format!("id='section-{i}'"))
            ));
        }
        text
    };
    assert!(Config::parse(&many(32)).is_ok());
    assert!(Config::parse(&many(33)).is_err());
}

#[test]
fn perimeter_corner_crossing_is_rejected_without_truncation_per_monitor() {
    let perimeter = section()
        .replace("coordinate_space='edge'", "coordinate_space='perimeter'")
        .replace("edge='top'\n", "");
    let crossing = perimeter
        .replace("from_pct=8", "from_pct=30")
        .replace("to_pct=20", "to_pct=35");
    let config = Config::parse(&input(&crossing)).unwrap();
    assert!(config.sections_for(960., 540.).is_err());
    let legal = Config::parse(&input(&perimeter))
        .unwrap()
        .sections_for(960., 540.)
        .unwrap();
    assert_eq!((legal[0].from, legal[0].to), (240., 600.));
    // 30..35% stays entirely on the top edge at a very wide aspect ratio.
    assert!(config.sections_for(2000., 500.).is_ok());
}

#[test]
fn section_byte_mutations_and_truncations_do_not_panic() {
    let baseline = input(&section());
    let mut state = 0xb3a9_1075_u32;
    for _ in 0..2048 {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let mut bytes = baseline.as_bytes().to_vec();
        let i = state as usize % bytes.len();
        bytes[i] = (state >> 8) as u8 % 128;
        let candidate = String::from_utf8(bytes).unwrap();
        assert!(
            std::panic::catch_unwind(|| {
                if let Ok(config) = Config::parse(&candidate) {
                    let _ = config.sections_for(960., 540.);
                }
            })
            .is_ok()
        );
    }
    for end in 0..baseline.len() {
        assert!(std::panic::catch_unwind(|| Config::parse(&baseline[..end])).is_ok());
    }
}
