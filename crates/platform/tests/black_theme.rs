use awl_core::{BorderField, BorderSpec, Edge, FrameGeometry, Rect, Section};
use awl_platform::{Apartment, Region};
use awl_render::Renderer;

#[test]
#[ignore = "native CPU/GPU appearance and unchanged input-fringe containment"]
fn black_fill_and_white_underlay_fit_existing_region() {
    let _apartment = Apartment::new().unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(
        renderer.gpu_active(),
        "GPU output must actually be GPU evidence"
    );
    renderer.frame_underlay = true;
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/black-theme-fixtures");
    std::fs::create_dir_all(&out).unwrap();
    for dpi in [96, 120] {
        let scale = f64::from(dpi) / 96.;
        let bounds = Rect {
            x: 0,
            y: 0,
            width: (400. * scale) as i32,
            height: (300. * scale) as i32,
        };
        for (name, edge) in [
            ("top", Edge::Top),
            ("right", Edge::Right),
            ("bottom", Edge::Bottom),
            ("left", Edge::Left),
        ] {
            for detached in [false, true] {
                let mut field = BorderField::new(400., 300., BorderSpec::default())
                    .unwrap()
                    .with_sections(
                        vec![Section {
                            id: "appearance-fixture".into(),
                            edge,
                            from: 110.,
                            to: 190.,
                            depth: 70.,
                            corner_radius: 20.,
                            label: String::new(),
                        }],
                        40.,
                    )
                    .unwrap();
                if detached {
                    field = field
                        .with_free_section(0, [210., 170.], [80., 60.])
                        .unwrap();
                }
                let frame = FrameGeometry::from_field(bounds, dpi, &field).unwrap();
                let (region, _, _, _) = Region::for_frame_simplified(&frame, 0.25).unwrap();
                for gpu in [false, true] {
                    let path = out.join(format!("{name}-{dpi}-free-{detached}-gpu-{gpu}.bgra"));
                    if gpu {
                        renderer
                            .export_shader_frame(
                                &frame,
                                &field.shader_snapshot(bounds, dpi).unwrap(),
                                [8. / 255., 8. / 255., 8. / 255., 1.],
                                &path,
                            )
                            .unwrap();
                    } else {
                        renderer
                            .export_frame(&frame, [8. / 255., 8. / 255., 8. / 255., 1.], &path)
                            .unwrap();
                    }
                    let bytes = std::fs::read(path).unwrap();
                    let mut black = 0;
                    let mut white = 0;
                    for (index, pixel) in bytes.chunks_exact(4).enumerate() {
                        assert!(
                            pixel[0] <= pixel[3] && pixel[1] <= pixel[3] && pixel[2] <= pixel[3]
                        );
                        assert_eq!(pixel[0], pixel[1]);
                        assert_eq!(pixel[1], pixel[2]);
                        if pixel[3] > 0 {
                            assert!(
                                region.contains(
                                    (index % bounds.width as usize) as i32,
                                    (index / bounds.width as usize) as i32
                                ),
                                "paint outside input region: edge={name} dpi={dpi} free={detached} gpu={gpu} index={index}"
                            );
                        }
                        if pixel == [8, 8, 8, 255] {
                            black += 1;
                        }
                        if pixel[0] > 8 {
                            white += 1;
                            assert!(pixel[0] <= 36, "underlay too bright");
                        }
                    }
                    assert!(black > 1000);
                    assert!(white > 0);
                    println!(
                        "edge={name} dpi={dpi} detached={detached} gpu={gpu} opaque_black={black} white_underlay={white} lost_pixels=0"
                    );
                }
            }
        }
    }
}
