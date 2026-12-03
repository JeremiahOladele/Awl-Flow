use awl_config::Config;
use awl_core::{BorderField, FrameGeometry, Rect, WindowBite};

const DOCK: &str = r#"
schema_version = 2
[dock]
edge = "bottom"
from_pct = 35
to_pct = 65
depth = 76
corner_radius = 20
"#;

#[test]
fn dock_schema_is_strict() {
    assert!(Config::parse(DOCK).is_ok());
    for (from, to) in [
        ("bottom", "diagonal"),
        ("35", "-1"),
        ("65", "35"),
        ("76", "26"),
        ("76", "nan"),
        ("20", "-1"),
    ] {
        assert!(Config::parse(&DOCK.replace(from, to)).is_err(), "{to}");
    }
    assert!(Config::parse(&format!("{DOCK}\nunknown = true")).is_err());
}

#[test]
fn bottom_and_left_use_shared_contour_and_push_target() {
    let outer = Rect {
        x: 0,
        y: 0,
        width: 960,
        height: 540,
    };
    for (edge, inside, outside, bar) in [
        ("bottom", (480., 485.), (300., 485.), [0., 492., 960., 540.]),
        ("left", (55., 270.), (55., 130.), [0., 0., 48., 540.]),
    ] {
        let config = Config::parse(&DOCK.replace("bottom", edge)).unwrap();
        let sections = config.sections_for(960., 540.).unwrap();
        let [x0, y0, x1, y1] = bar;
        let taskbar = WindowBite {
            creation_id: 1,
            piece_index: 0,
            x0,
            y0,
            x1,
            y1,
        };
        let depth = |windows: &[WindowBite]| {
            sections[0].push_target(960., 540., windows, config.frame.section_push_margin)
        };
        let nominal = depth(&[]);
        let revealed = depth(&[taskbar]);
        assert_eq!(nominal, 76.);
        assert_eq!(revealed, 0.);
        let field = BorderField::new(960., 540., config.border_spec(960., 540.).unwrap())
            .unwrap()
            .with_sections(sections, config.frame.merge_blend_radius)
            .unwrap();
        assert!(field.sample(inside.0, inside.1) < 0., "{edge}");
        let frame = FrameGeometry::from_field(outer, 96, &field).unwrap();
        assert!(frame.contains(inside.0, inside.1), "{edge}");
        assert!(!frame.contains(outside.0, outside.1), "{edge}");
        let retreated = field.with_section_depths(&[revealed]).unwrap();
        assert!(
            !FrameGeometry::from_field(outer, 96, &retreated)
                .unwrap()
                .contains(inside.0, inside.1),
            "{edge}"
        );
        let recovered = retreated.with_section_depths(&[nominal]).unwrap();
        assert!(
            FrameGeometry::from_field(outer, 96, &recovered)
                .unwrap()
                .contains(inside.0, inside.1),
            "{edge}"
        );
    }
}

#[test]
fn dock_pins_require_one_strict_target() {
    use awl_config::DockPin;
    let packaged = "[[dock.pin]]\naumid = 'Microsoft.WindowsCalculator_8wekyb3d8bbwe!App'";
    let config = Config::parse(&format!("{DOCK}{packaged}")).unwrap();
    assert!(matches!(&config.dock_pins[..], [DockPin::Packaged(_)]));
    for invalid in [
        "[[dock.pin]]",
        "[[dock.pin]]\nexe = 'winver.exe'",
        "[[dock.pin]]\naumid = 'missing-app-id'",
        "[[dock.pin]]\naumid = 'Family!App'\nextra = true",
        "[[dock.pin]]\naumid = 'Family!App'\nexe = 'C:\\Windows\\winver.exe'",
    ] {
        assert!(
            Config::parse(&format!("{DOCK}{invalid}")).is_err(),
            "{invalid}"
        );
    }
    #[cfg(windows)]
    assert!(matches!(
        &Config::parse(&format!(
            "{DOCK}[[dock.pin]]\nexe = 'C:\\Windows\\winver.exe'"
        ))
        .unwrap()
        .dock_pins[..],
        [DockPin::Exe(_)]
    ));
}

#[test]
fn detach_settings_are_strict_and_preserve_existing_defaults() {
    let defaults = Config::parse(DOCK).unwrap().frame;
    assert_eq!(defaults.detach_distance, 6.);
    assert_eq!(defaults.snap_back_distance, 90.);
    assert_eq!(defaults.merge_blend_radius, 40.);
    for key in [
        "detach_distance",
        "snap_back_distance",
        "merge_blend_radius",
    ] {
        let input = |value: &str| format!("{DOCK}\n[frame]\n{key} = {value}");
        assert!(Config::parse(&input("12")).is_ok());
        assert!(Config::parse(&input("-1")).is_err());
        assert!(Config::parse(&input("nan")).is_err());
    }
}
