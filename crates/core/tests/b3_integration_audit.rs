//! Independent integration invariants; no renderer substitutes or new reference oracle.
use awl_core::{BorderField, BorderSpec, ContourCache, Edge, FrameGeometry, Rect, Section};

fn field(depth: f64) -> BorderField {
    BorderField::new(320., 240., BorderSpec::default())
        .unwrap()
        .with_sections(
            vec![Section {
                id: "audit".into(),
                edge: Edge::Top,
                from: 80.,
                to: 240.,
                depth: 60.,
                corner_radius: 20.,
                label: "Oversized placeholder label repeated beyond the section".into(),
            }],
            40.,
        )
        .unwrap()
        .with_section_depths(&[depth])
        .unwrap()
}

#[test]
fn active_depth_changes_keep_nominal_surface_rectangles_and_buffer_sizes_stable() {
    let outer = Rect {
        x: -320,
        y: 50,
        width: 320,
        height: 240,
    };
    let mut cache = ContourCache::default();
    let nominal = FrameGeometry::from_field_cached(outer, 96, &field(60.), &mut cache).unwrap();
    for depth in [30., 1., 0., 60., 66.] {
        let frame = FrameGeometry::from_field_cached(outer, 96, &field(depth), &mut cache).unwrap();
        assert_eq!(frame.strips, nominal.strips);
        assert_eq!(frame.buffer_bytes(), nominal.buffer_bytes());
    }
}

#[test]
fn label_clip_coordinates_translate_with_negative_monitor_origins() {
    let base = FrameGeometry::from_field(
        Rect {
            x: 0,
            y: 0,
            width: 320,
            height: 240,
        },
        96,
        &field(60.),
    )
    .unwrap();
    let moved = FrameGeometry::from_field(
        Rect {
            x: -320,
            y: 50,
            width: 320,
            height: 240,
        },
        96,
        &field(60.),
    )
    .unwrap();
    assert_eq!(base.labels.len(), 1);
    assert_eq!(moved.labels.len(), 1);
    assert_eq!(base.labels[0].text, moved.labels[0].text);
    assert_eq!(base.labels[0].clip.len(), moved.labels[0].clip.len());
    let b = base.labels[0].bounds;
    let m = moved.labels[0].bounds;
    assert_eq!(m, [b[0] - 320., b[1] + 50., b[2] - 320., b[3] + 50.]);
    for (a, b) in base.labels[0].clip.iter().zip(&moved.labels[0].clip) {
        assert_eq!(a.len(), b.len());
        for (p, q) in a.iter().zip(b) {
            assert!((q.x - p.x + 320.).abs() < 1e-9);
            assert!((q.y - p.y - 50.).abs() < 1e-9);
        }
    }
}

#[test]
fn active_depth_input_cannot_exceed_nominal_or_contain_nonfinite_values() {
    for depths in [
        vec![],
        vec![0., 0.],
        // Nominal 60 plus the approved 10% overshoot room (SPRING_MOTION.md B1).
        vec![66.01],
        vec![-0.01],
        vec![f64::NAN],
        vec![f64::INFINITY],
    ] {
        assert!(field(60.).with_section_depths(&depths).is_err());
    }
    assert!(field(60.).with_section_depths(&[0.]).is_ok());
    assert!(field(60.).with_section_depths(&[66.]).is_ok());
}
