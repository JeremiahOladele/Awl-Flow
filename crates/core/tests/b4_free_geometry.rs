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
