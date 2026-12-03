//! Regression for runtime panels moving partly beyond the monitor while opening.
use awl_core::{BorderField, BorderSpec, FrameGeometry, Rect, app_search, quick_controls};
#[test]
fn opening_panels_clip_their_attached_label_contours_to_the_monitor() {
    for section in [
        app_search::section(256., 256.),
        quick_controls::Panel::section(256., 256.),
    ] {
        let nominal = section.depth;
        let base = BorderField::new(256., 256., BorderSpec::default())
            .unwrap()
            .with_sections(vec![section.clone()], 40.)
            .unwrap();
        for growth in [0.5, 0.25, 0.75, 0.01, 1., 0.] {
            let field = base
                .clone()
                .with_section_depths(&[nominal * growth])
                .unwrap();
            for dpi in [96, 120, 144] {
                let scale = dpi as f64 / 96.;
                let size = (256. * scale) as i32;
                let b = Rect {
                    x: 0,
                    y: 0,
                    width: size,
                    height: size,
                };
                let frame = FrameGeometry::from_field(b, dpi, &field).unwrap_or_else(|error| {
                    panic!("panel={} growth={growth} dpi={dpi}: {error}", section.id)
                });
                for label in &frame.labels {
                    for p in label.clip.iter().flatten() {
                        assert!(p.x >= 0. && p.y >= 0. && p.x <= size as f64 && p.y <= size as f64);
                    }
                }
                if growth >= 0.5 {
                    assert!(!frame.labels.is_empty());
                }
            }
        }
    }
}
