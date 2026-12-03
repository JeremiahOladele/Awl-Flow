use awl_core::{BorderField, BorderSpec, Edge, FrameGeometry, Rect, Section};
use awl_platform::{Apartment, Region};
use awl_render::Renderer;
#[test]
#[ignore = "native asymmetric paint containment and appearance preview"]
fn asymmetric_edges_contain_cpu_and_gpu_paint() {
    let _apartment = Apartment::new().unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/edge-sizing-fixtures");
    std::fs::create_dir_all(&out).unwrap();
    for dpi in [96, 120] {
        let scale = f64::from(dpi) / 96.;
        let bounds = Rect {
            x: 0,
            y: 0,
            width: (640. * scale) as i32,
            height: (400. * scale) as i32,
        };
        for content in [false, true] {
            let mut field = BorderField::new(
                640.,
                400.,
                BorderSpec {
                    edge_thickness: Some([12., 12., 12., 26.]),
                    ..BorderSpec::default()
                },
            )
            .unwrap();
            if content {
                field = field
                    .with_sections(
                        vec![Section {
                            id: "fixture".into(),
                            edge: Edge::Top,
                            from: 140.,
                            to: 240.,
                            depth: 70.,
                            corner_radius: 20.,
                            label: String::new(),
                        }],
                        40.,
                    )
                    .unwrap();
            }
            let frame = FrameGeometry::from_field(bounds, dpi, &field).unwrap();
            let (region, _, _, _) = Region::for_frame_simplified(&frame, 0.25).unwrap();
            let snapshot = field.shader_snapshot(bounds, dpi).unwrap();
            // The GPU consumes exactly the same ordered rectangles.
            assert_eq!(snapshot.boxes.len(), 4);
            assert_eq!(snapshot.boxes[0][1] + snapshot.boxes[0][3], 12.);
            assert_eq!(snapshot.boxes[3][0] + snapshot.boxes[3][2], 26.);
            for gpu in [false, true] {
                let path = out.join(format!("{dpi}-content-{content}-gpu-{gpu}.bgra"));
                let color = [8. / 255., 8. / 255., 8. / 255., 1.];
                if gpu {
                    renderer
                        .export_shader_frame(&frame, &snapshot, color, &path)
                        .unwrap();
                } else {
                    renderer.export_frame(&frame, color, &path).unwrap();
                }
                let bytes = std::fs::read(path).unwrap();
                for (index, pixel) in bytes.chunks_exact(4).enumerate() {
                    if pixel[3] > 0 {
                        assert!(
                            region.contains(
                                (index % bounds.width as usize) as i32,
                                (index / bounds.width as usize) as i32
                            ),
                            "lost paint dpi={dpi} content={content} gpu={gpu} index={index}"
                        );
                    }
                }
                println!("dpi={dpi} content={content} gpu={gpu} lost_pixels=0");
            }
        }
    }
}
