use awl_core::{BorderField, BorderSpec, Edge, FrameGeometry, Rect, Section};
use awl_platform::{Apartment, dock};
use awl_render::{DockIcon, Renderer};

#[test]
#[ignore = "native offscreen D3D11 evidence"]
fn running_and_active_dock_pixels_use_both_renderers() {
    let _apartment = Apartment::new().unwrap();
    let mut renderer = Renderer::new().unwrap();
    let pixels = dock::generic(32, 0);
    renderer.dock_icons = vec![
        DockIcon {
            pixels: pixels.clone(),
            size: 32,
            running: true,
            active: false,
        },
        DockIcon {
            pixels,
            size: 32,
            running: true,
            active: true,
        },
    ];
    let outer = Rect {
        x: 0,
        y: 0,
        width: 480,
        height: 300,
    };
    let field = BorderField::new(480., 300., BorderSpec::default())
        .unwrap()
        .with_sections(
            vec![Section {
                id: "dock".into(),
                edge: Edge::Bottom,
                from: 100.,
                to: 380.,
                depth: 76.,
                corner_radius: 20.,
                label: String::new(),
            }],
            40.,
        )
        .unwrap();
    let frame = FrameGeometry::from_field(outer, 96, &field).unwrap();
    let snapshot = field.shader_snapshot(outer, 96).unwrap();
    let out =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/d1b-dock.bgra");
    let color = [0.1, 0.15, 0.2, 1.];
    for gpu in [false, true] {
        if gpu {
            renderer
                .export_shader_frame(&frame, &snapshot, color, &out)
                .unwrap();
        } else {
            renderer.export_frame(&frame, color, &out).unwrap();
        }
        let bytes = std::fs::read(&out).unwrap();
        let blue = |x: usize, y: usize| bytes[(y * 480 + x) * 4];
        assert!(
            blue(219, 249) > 150 && blue(261, 249) > 150,
            "gpu={gpu} icons"
        );
        assert!(blue(219, 277) > 150, "gpu={gpu} running");
        assert!(
            blue(267, 277) > 150 && blue(225, 277) < 100,
            "gpu={gpu} active"
        );
        assert_eq!(blue(240, 200), 0, "gpu={gpu} outside");
    }
    std::fs::remove_file(out).unwrap();
}
