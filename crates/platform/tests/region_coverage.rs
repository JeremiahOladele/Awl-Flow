// Independent actual-D2D alpha coverage vs the production native GDI input-region builder.
// No HWND or UI automation. Generate the artifact matrix before this explicitly ignored test.
use awl_core::{FrameGeometry, Point, Rect};
use awl_platform::Region;
use serde_json::Value;
#[test]
#[ignore = "requires a complete native artifact matrix; AWL_REGION_MATRIX and AWL_REGION_EXPECTED select B2"]
fn native_input_region_covers_every_drawn_antialiasing_pixel() {
    let root = std::env::var_os("AWL_REGION_MATRIX")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../docs/evidence/b1/visual/verified")
        });
    let expected = std::env::var("AWL_REGION_EXPECTED")
        .map(|v| {
            v.parse::<usize>()
                .expect("AWL_REGION_EXPECTED must be a positive count")
        })
        .unwrap_or(52);
    assert!(expected > 0);
    let mut cases = 0;
    let mut covered = 0;
    let mut misses = Vec::new();
    for entry in std::fs::read_dir(root).unwrap() {
        let dir = entry.unwrap().path();
        if !dir.join("native.bgra").exists() || !dir.join("native.contours.json").exists() {
            continue;
        }
        let v: Value =
            serde_json::from_slice(&std::fs::read(dir.join("native.contours.json")).unwrap())
                .unwrap();
        let width = v["width"].as_i64().unwrap() as i32;
        let height = v["height"].as_i64().unwrap() as i32;
        let strips = v["strips"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| Rect {
                x: r[0].as_i64().unwrap() as i32,
                y: r[1].as_i64().unwrap() as i32,
                width: r[2].as_i64().unwrap() as i32,
                height: r[3].as_i64().unwrap() as i32,
            })
            .collect();
        let polygons: Vec<Vec<Point>> = v["polygons"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                p.as_array()
                    .unwrap()
                    .iter()
                    .map(|p| Point {
                        x: p[0].as_f64().unwrap(),
                        y: p[1].as_f64().unwrap(),
                    })
                    .collect()
            })
            .collect();
        let vertex_count = polygons.iter().map(Vec::len).sum();
        let frame = FrameGeometry {
            labels: Vec::new(),
            outer: Rect {
                x: 0,
                y: 0,
                width,
                height,
            },
            strips,
            polygons,
            contour_micros: 0,
            vertex_count,
        };
        let region = Region::for_frame(&frame).unwrap();
        let pixels = std::fs::read(dir.join("native.bgra")).unwrap();
        assert_eq!(pixels.len(), width as usize * height as usize * 4);
        let mut case_misses = 0;
        for y in 0..height {
            for x in 0..width {
                let alpha = pixels[(y as usize * width as usize + x as usize) * 4 + 3];
                if alpha > 0 {
                    covered += 1;
                    if !region.contains(x, y) {
                        if case_misses < 2 {
                            let mut d2 = f64::INFINITY;
                            for ring in &frame.polygons {
                                for i in 0..ring.len() {
                                    let a = ring[i];
                                    let b = ring[(i + 1) % ring.len()];
                                    let dx = b.x - a.x;
                                    let dy = b.y - a.y;
                                    let l = dx * dx + dy * dy;
                                    let t = if l == 0. {
                                        0.
                                    } else {
                                        (((x as f64 - a.x) * dx + (y as f64 - a.y) * dy) / l)
                                            .clamp(0., 1.)
                                    };
                                    d2 = d2.min(
                                        (x as f64 - a.x - t * dx).powi(2)
                                            + (y as f64 - a.y - t * dy).powi(2),
                                    );
                                }
                            }
                            println!(
                                "miss {} ({x},{y}) alpha={alpha} distance={}",
                                dir.display(),
                                d2.sqrt()
                            );
                        }
                        case_misses += 1
                    }
                }
            }
        }
        if case_misses > 0 {
            misses.push((
                dir.file_name().unwrap().to_string_lossy().into_owned(),
                case_misses,
            ));
        }
        cases += 1;
    }
    println!("cases={cases} drawn_pixels={covered} cases_with_clipped_aa={misses:?}");
    assert_eq!(cases, expected, "incomplete real D2D artifact matrix");
    assert!(
        misses.is_empty(),
        "input/window region would clip real drawn AA pixels"
    );
}
