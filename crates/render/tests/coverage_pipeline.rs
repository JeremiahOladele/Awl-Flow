//! Real hardware readback: half coverage and tile joins in the shared raster path.
use awl_core::{FrameGeometry, Point, Rect};
use awl_render::Renderer;
use windows::Win32::System::Com::*;

#[test]
#[ignore = "requires Windows D3D11 hardware; creates no HWND or desktop capture"]
fn half_coverage_and_tile_joins_survive_resolve() {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap() };
    let renderer = Renderer::new().unwrap();
    let outer = Rect {
        x: 0,
        y: 0,
        width: 33,
        height: 33,
    };
    let cases = [
        (
            "half-rectangle",
            vec![(0.5, 0.), (32.5, 0.), (32.5, 33.), (0.5, 33.)],
        ),
        ("diagonal", vec![(0., 0.), (33., 33.), (0., 33.)]),
    ];
    for (name, coordinates) in cases {
        let points: Vec<_> = coordinates
            .into_iter()
            .map(|(x, y)| Point { x, y })
            .collect();
        let frame = FrameGeometry {
            outer,
            strips: vec![outer],
            vertex_count: points.len(),
            polygons: vec![points],
            contour_micros: 0,
        };
        let path = std::env::temp_dir().join(format!(
            "awl-native-coverage-{}-{name}.bgra",
            std::process::id()
        ));
        renderer
            .export_frame(&frame, [0.1, 0.2, 0.3, 1.], &path)
            .unwrap();
        let raw = std::fs::read(&path).unwrap();
        let alpha = |x: usize, y: usize| raw[(y * 33 + x) * 4 + 3];
        if name == "half-rectangle" {
            for y in 0..33 {
                assert_eq!(alpha(0, y), 128, "left exact half row{y}");
                assert_eq!(alpha(32, y), 128, "right exact half row{y}");
                for x in 1..32 {
                    assert_eq!(alpha(x, y), 255, "opaque tile join ({x},{y})");
                }
            }
        } else {
            for i in 0..33 {
                assert_eq!(alpha(i, i), 128, "diagonal exact half {i}");
            }
            assert_eq!(alpha(1, 20), 255);
            assert_eq!(alpha(20, 1), 0);
        }
        println!(
            "{name}: exact half alpha128 and tile joins passed; scratch_bytes={}",
            renderer.raster_scratch_bytes()
        );
        std::fs::remove_file(path).unwrap();
    }
    drop(renderer);
    unsafe { CoUninitialize() };
}
