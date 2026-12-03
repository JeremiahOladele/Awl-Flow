//! Independent native D2D label clipping and shared-region checks; no desktop capture.
use awl_core::{BorderField, BorderSpec, Edge, FrameGeometry, Point, Rect, Section, WindowBite};
use awl_platform::{Apartment, Region};
use awl_render::Renderer;

fn inside(p: Point, rings: &[Vec<Point>]) -> bool {
    let mut result = false;
    for ring in rings {
        for i in 0..ring.len() {
            let a = ring[i];
            let b = ring[(i + 1) % ring.len()];
            if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
                result = !result;
            }
        }
    }
    result
}
fn distance(p: Point, rings: &[Vec<Point>]) -> f64 {
    let mut best = f64::INFINITY;
    for ring in rings {
        for i in 0..ring.len() {
            let a = ring[i];
            let b = ring[(i + 1) % ring.len()];
            let dx = b.x - a.x;
            let dy = b.y - a.y;
            let length = dx * dx + dy * dy;
            let t = if length == 0. {
                0.
            } else {
                (((p.x - a.x) * dx + (p.y - a.y) * dy) / length).clamp(0., 1.)
            };
            best = best.min((p.x - a.x - t * dx).hypot(p.y - a.y - t * dy));
        }
    }
    best
}

#[test]
#[ignore = "explicit native D3D11/DirectWrite evidence, no HWND or desktop capture"]
fn oversized_labels_are_clipped_and_native_region_covers_section_paint() {
    let _apartment = Apartment::new().unwrap();
    let renderer = Renderer::new().unwrap();
    let out =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/b3-label-input");
    std::fs::create_dir_all(&out).unwrap();
    let mut cases = 0;
    for dpi in [96u32, 120] {
        let scale = dpi as f64 / 96.;
        for edge in [Edge::Top, Edge::Right, Edge::Bottom, Edge::Left] {
            for depth in [90., 30.] {
                let section = Section {
                    id: "oversized-label".into(),
                    edge,
                    from: 160.,
                    to: 310.,
                    depth: 90.,
                    corner_radius: 20.,
                    label: "B3 OVERSIZED LABEL CLIP ".repeat(120),
                };
                let field = BorderField::new(960., 540., BorderSpec::default())
                    .unwrap()
                    .with_sections(vec![section], 40.)
                    .unwrap()
                    .with_section_depths(&[depth])
                    .unwrap();
                let outer = Rect {
                    x: 0,
                    y: 0,
                    width: (960. * scale) as i32,
                    height: (540. * scale) as i32,
                };
                let mut frame = FrameGeometry::from_field(outer, dpi, &field).unwrap();
                assert_eq!(frame.labels.len(), 1);
                let clip = frame.labels[0].clip.clone();
                assert!(!clip.is_empty());
                let region = Region::for_frame(&frame).unwrap();
                let name = format!("{edge:?}-{dpi}-{depth}");
                let file = out.join(format!("{name}-labels.bgra"));
                renderer
                    .export_frame(&frame, [24. / 255., 37. / 255., 45. / 255., 1.], &file)
                    .unwrap();
                let labels = std::fs::read(file).unwrap();
                frame.labels.clear();
                let file = out.join(format!("{name}-plain.bgra"));
                renderer
                    .export_frame(&frame, [24. / 255., 37. / 255., 45. / 255., 1.], &file)
                    .unwrap();
                let plain = std::fs::read(file).unwrap();
                let mut ink = 0;
                let mut misses = 0;
                let mut escaped_clip = 0;
                let mut escaped_final = 0;
                let mut painted = 0;
                for y in 0..outer.height {
                    for x in 0..outer.width {
                        let i = ((y * outer.width + x) * 4) as usize;
                        if labels[i + 3] > 0 {
                            painted += 1;
                            if !region.contains(x, y) {
                                misses += 1;
                            }
                        }
                        if labels[i..i + 4] != plain[i..i + 4] {
                            ink += 1;
                            let p = Point {
                                x: x as f64 + 0.5,
                                y: y as f64 + 0.5,
                            };
                            if !inside(p, &clip) && distance(p, &clip) > 2. {
                                escaped_clip += 1;
                            }
                            if !inside(p, &frame.polygons) && distance(p, &frame.polygons) > 2. {
                                escaped_final += 1;
                            }
                        }
                    }
                }
                println!(
                    "case={name} changed_label_pixels={ink} painted={painted} region_misses={misses} label_escape_beyond_2px={escaped_clip} final_escape_beyond_2px={escaped_final}"
                );
                assert!(ink > 100, "label not visibly rasterized");
                assert_eq!(escaped_clip, 0, "label escaped own section clip");
                assert_eq!(escaped_final, 0, "label escaped final frame clip");
                assert_eq!(
                    misses, 0,
                    "native region clipped actual section/label paint"
                );
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 16);
}

#[test]
#[ignore = "explicit native D3D11 final-field-hole clipping evidence; no desktop capture"]
fn oversized_label_does_not_paint_through_final_frame_hole() {
    let _apartment = Apartment::new().unwrap();
    let renderer = Renderer::new().unwrap();
    let out =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/b3-label-input");
    std::fs::create_dir_all(&out).unwrap();
    for dpi in [96, 120] {
        let scale = dpi as f64 / 96.;
        let field = BorderField::new(960., 540., BorderSpec::default())
            .unwrap()
            .with_sections(
                vec![Section {
                    id: "final-field-hole".into(),
                    edge: Edge::Top,
                    from: 160.,
                    to: 310.,
                    depth: 90.,
                    corner_radius: 20.,
                    label: "B3 OVERSIZED LABEL ".repeat(120),
                }],
                40.,
            )
            .unwrap()
            .without_rects(vec![WindowBite {
                creation_id: 0,
                piece_index: 0,
                x0: 210.,
                y0: 0.,
                x1: 260.,
                y1: 75.,
            }])
            .unwrap();
        let outer = Rect {
            x: 0,
            y: 0,
            width: (960. * scale) as i32,
            height: (540. * scale) as i32,
        };
        let frame = FrameGeometry::from_field(outer, dpi, &field).unwrap();
        let region = Region::for_frame(&frame).unwrap();
        let file = out.join(format!("final-field-hole-{dpi}.bgra"));
        renderer
            .export_frame(&frame, [24. / 255., 37. / 255., 45. / 255., 1.], &file)
            .unwrap();
        let raw = std::fs::read(file).unwrap();
        let mut checked = 0;
        let mut escaped = 0;
        for y in 3..(75. * scale) as i32 - 3 {
            for x in (210. * scale) as i32 + 3..(260. * scale) as i32 - 3 {
                let i = ((y * outer.width + x) * 4) as usize;
                checked += 1;
                if raw[i + 3] != 0 || region.contains(x, y) {
                    escaped += 1;
                }
            }
        }
        println!(
            "final_field_hole dpi={dpi} checked={checked} painted_or_input_escape_beyond_2px={escaped}"
        );
        assert!(checked > 1000);
        assert_eq!(escaped, 0);
    }
}
