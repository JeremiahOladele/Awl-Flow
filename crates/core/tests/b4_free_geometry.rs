use awl_core::{BorderField, BorderSpec, Edge, FrameGeometry, Rect, Section};

#[test]
fn free_section_keeps_size_merges_and_has_contour_coverage() {
    let base = BorderField::new(640., 480., BorderSpec::default())
        .unwrap()
        .with_sections(
            vec![Section {
                id: "fixture".into(),
                edge: Edge::Top,
                from: 240.,
                to: 340.,
                depth: 70.,
                corner_radius: 20.,
                label: "Fixture".into(),
            }],
            40.,
        )
        .unwrap();
    let near = base
        .clone()
        .with_free_section(0, [290., 63.], [100., 70.])
        .unwrap();
    assert!(near.sample(290., 27.) < 0., "blend bridges the small gap");
    let far = base
        .with_free_section(0, [290., 230.], [100., 70.])
        .unwrap()
        .with_section_depths(&[0.])
        .unwrap();
    assert!(far.sample(290., 230.) < 0.);
    assert!(far.sample(290., 130.) > 0.);
    let outer = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 480,
    };
    let frame = FrameGeometry::from_field(outer, 96, &far).unwrap();
    assert!(frame.contains(290., 230.));
    assert!(!frame.contains(290., 130.));
    assert_eq!(frame.labels[0].bounds, [240., 195., 340., 265.]);
    assert_eq!(
        far.shader_snapshot(outer, 96).unwrap().sections[0].bounds,
        [290., 230., 50., 35.]
    );
    for (index, strip) in frame.strips.iter().enumerate() {
        for other in &frame.strips[..index] {
            assert!(
                strip.right() <= other.x
                    || other.right() <= strip.x
                    || strip.bottom() <= other.y
                    || other.bottom() <= strip.y
            );
        }
    }
}

#[test]
fn report_attached_and_free_strip_bytes() {
    let outer = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 480,
    };
    let base = BorderField::new(640., 480., BorderSpec::default())
        .unwrap()
        .with_sections(
            vec![Section {
                id: "fixture".into(),
                edge: Edge::Top,
                from: 240.,
                to: 340.,
                depth: 70.,
                corner_radius: 20.,
                label: String::new(),
            }],
            40.,
        )
        .unwrap();
    let attached = FrameGeometry::from_field(outer, 96, &base).unwrap();
    assert_eq!(attached.strips.len(), 4);
    let free = FrameGeometry::from_field(
        outer,
        96,
        &base
            .with_free_section(0, [320., 280.], [100., 70.])
            .unwrap(),
    )
    .unwrap();
    assert_eq!(&free.strips[..4], &attached.strips[..]);
    for strip in &free.strips[4..] {
        assert!(strip.x >= 227 && strip.right() <= 413);
        assert!(strip.y >= 202 && strip.bottom() <= 358);
    }
    println!(
        "attached strips={:?} bytes={}",
        attached.strips,
        attached.buffer_bytes()
    );
    println!(
        "free strips={:?} bytes={}",
        free.strips,
        free.buffer_bytes()
    );
}

#[test]
fn free_label_contours_close_at_each_viewport_edge() {
    let bounds = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 480,
    };
    for center in [[320., 0.], [320., 480.], [0., 240.], [640., 240.]] {
        let field = BorderField::new(640., 480., BorderSpec::default())
            .unwrap()
            .with_sections(
                vec![Section {
                    id: "edge".into(),
                    edge: Edge::Top,
                    from: 240.,
                    to: 340.,
                    depth: 70.,
                    corner_radius: 20.,
                    label: "Fixture".into(),
                }],
                40.,
            )
            .unwrap()
            .with_free_section(0, center, [100., 70.])
            .unwrap();
        let geometry = FrameGeometry::from_field(bounds, 96, &field).unwrap();
        assert!(!geometry.labels[0].clip.is_empty());
        assert!(
            geometry.labels[0].clip.iter().flatten().all(|point| {
                point.x >= 0. && point.x <= 640. && point.y >= 0. && point.y <= 480.
            })
        );
    }
}

#[test]
fn motion_metadata_does_no_pixel_or_contour_work() {
    for (width, height) in [(640, 480), (1600, 900)] {
        let base = BorderField::new(f64::from(width), f64::from(height), BorderSpec::default())
            .unwrap()
            .with_sections(
                vec![Section {
                    id: "motion".into(),
                    edge: Edge::Top,
                    from: 240.,
                    to: 340.,
                    depth: 70.,
                    corner_radius: 20.,
                    label: "Fixture".into(),
                }],
                40.,
            )
            .unwrap();
        let outer = Rect {
            x: 0,
            y: 0,
            width,
            height,
        };
        let attached = FrameGeometry::from_field(outer, 96, &base).unwrap();
        let moving = base
            .with_free_section(0, [320., 230.], [100., 70.])
            .unwrap();
        awl_core::profile_start();
        let metadata = moving.motion_frame(outer, 96, &attached.strips).unwrap();
        let _snapshot = moving.shader_snapshot(outer, 96).unwrap();
        let profile = awl_core::profile_finish();
        assert_eq!(profile.calls, 0);
        assert!(metadata.polygons.is_empty());
        assert!(metadata.labels.is_empty());
        assert_eq!(metadata.strips.len(), 5);
        assert_eq!(metadata.contour_micros, 0);
    }
}
