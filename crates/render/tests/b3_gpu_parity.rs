//! Hardware pixel-shader vs production CPU f64 field parity. No desktop capture.
use awl_core::{
    BorderField, BorderSpec, Edge, FrameGeometry, Gap, Rect, Section, WindowBite, WindowSpec,
};
use awl_render::Renderer;

fn section(edge: Edge, index: usize, depth: f64) -> Section {
    let (from, to) = match edge {
        Edge::Top | Edge::Bottom => (50. + index as f64 * 40., 210. + index as f64 * 40.),
        Edge::Left | Edge::Right => (40. + index as f64 * 30., 160. + index as f64 * 30.),
    };
    Section {
        id: format!("s-{edge:?}-{index}"),
        label: "B3 GPU".into(),
        edge,
        from,
        to,
        depth,
        corner_radius: 20.,
    }
}

#[test]
#[ignore = "requires hardware D3D11 pixel shader; no HWND or desktop capture"]
fn production_pixel_shader_matches_cpu_field_on_frozen_fixture_grid() {
    let renderer = Renderer::new().unwrap();
    assert!(
        renderer.gpu_active(),
        "shader startup: {:?}",
        renderer.gpu_failure()
    );
    let mut differences = Vec::new();
    let mut sign_checks = 0usize;
    let mut sign_failures = 0usize;
    let mut cases = 0usize;
    for dpi in [96u32, 120, 144, 192] {
        let scale = dpi as f64 / 96.;
        let outer = Rect {
            x: -120,
            y: 40,
            width: (640. * scale) as i32,
            height: (360. * scale) as i32,
        };
        for edge in [Edge::Top, Edge::Right, Edge::Bottom, Edge::Left] {
            let spec = BorderSpec {
                gaps: vec![
                    Gap {
                        center_pct: 1.5,
                        width_pct: 0.35,
                    },
                    Gap {
                        center_pct: 47.,
                        width_pct: 5.,
                    },
                ],
                ..BorderSpec::default()
            };
            let sections = vec![section(edge, 0, 120.), section(edge, 1, 72.)];
            let windows = vec![
                WindowBite {
                    creation_id: 1,
                    piece_index: 0,
                    x0: 90.,
                    y0: -5.,
                    x1: 330.,
                    y1: 170.,
                },
                WindowBite {
                    creation_id: 2,
                    piece_index: 0,
                    x0: 260.,
                    y0: 220.,
                    x1: 610.,
                    y1: 355.,
                },
            ];
            for depths in [[120., 72.], [48., 22.], [0., 0.]] {
                let field = BorderField::new(640., 360., spec.clone())
                    .unwrap()
                    .with_sections(sections.clone(), 40.)
                    .unwrap()
                    .with_section_depths(&depths)
                    .unwrap()
                    .with_windows(windows.clone(), WindowSpec::default())
                    .unwrap()
                    .with_straight_edge_guard()
                    .without_rects(vec![WindowBite {
                        creation_id: 99,
                        piece_index: 0,
                        x0: 500.,
                        y0: 40.,
                        x1: 550.,
                        y1: 100.,
                    }])
                    .unwrap();
                let frame = FrameGeometry::from_field(outer, dpi, &field).unwrap();
                let snapshot = field.shader_snapshot(outer, dpi).unwrap();
                for band in &frame.strips {
                    let values = renderer.sample_shader_distance(&snapshot, *band).unwrap();
                    for y in (0..band.height).step_by(3) {
                        for x in (0..band.width).step_by(3) {
                            let px = (band.x - outer.x + x) as f64 + 0.5;
                            let py = (band.y - outer.y + y) as f64 + 0.5;
                            let cpu = field.sample(px / scale, py / scale);
                            let gpu = values[y as usize * band.width as usize + x as usize] as f64;
                            if cpu > 1e8 && gpu > 1e8 {
                                continue;
                            }
                            let difference_px = (cpu - gpu).abs() * scale;
                            differences.push(difference_px);
                            if cpu.abs() * scale > 0.25 {
                                sign_checks += 1;
                                if (cpu < 0.) != (gpu < 0.) {
                                    sign_failures += 1;
                                }
                            }
                        }
                    }
                }
                cases += 1;
            }
        }
    }
    differences.sort_by(f64::total_cmp);
    let maximum = *differences.last().unwrap();
    let p99 = differences[(differences.len() * 99).div_ceil(100) - 1];
    println!(
        "B3_GPU_PARITY cases={cases} samples={} max_difference_physical_px={maximum:.9} p99_difference_physical_px={p99:.9} sign_checks={sign_checks} sign_failures={sign_failures} frozen_max=0.25 frozen_p99=0.10",
        differences.len()
    );
    assert!(maximum <= 0.25, "maximum={maximum}");
    assert!(p99 <= 0.10, "p99={p99}");
    assert_eq!(sign_failures, 0);
}
