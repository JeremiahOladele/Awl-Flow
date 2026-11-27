use awl_config::Config;
use awl_core::BorderField;
#[test]
fn shipped_widths_and_legacy_fallback() {
    let config = Config::load(None).unwrap();
    assert_eq!(
        config.border_spec(960., 540.).unwrap().edge_thickness,
        Some([12., 12., 12., 46.8])
    );
    let old = Config::parse("schema_version=2\n[frame]\nborder_thickness=26\n").unwrap();
    assert_eq!(old.border_spec(960., 540.).unwrap().edge_thickness, None);
    let spec = config.border_spec(960., 540.).unwrap();
    let field = BorderField::new(960., 540., spec).unwrap();
    for (x, y) in [(480., 12.), (948., 270.), (480., 528.), (46.8, 270.)] {
        assert!(
            field.sample(x, y).abs() < 1e-9,
            "wrong flat edge at {x},{y}"
        );
    }
    assert!(field.sample(20., 270.) < 0.);
    assert!(field.sample(940., 270.) > 0.);
}
#[test]
fn edge_width_validation() {
    for edge in ["top", "right", "bottom", "left"] {
        for value in ["nan", "inf", "-1", "0", "1", "257"] {
            assert!(
                Config::parse(&format!(
                    "schema_version=2\n[frame]\nborder_{edge}_thickness={value}\n"
                ))
                .is_err()
            );
        }
    }
}
