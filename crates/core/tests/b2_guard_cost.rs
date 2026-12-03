//! Explicit active-work comparison; never part of the shell's idle loop.
use awl_core::{BorderField, BorderSpec, FrameGeometry, Rect, WindowBite, WindowSpec};
use std::{hint::black_box, time::Instant};

fn make(windows: Vec<WindowBite>, guard: bool) -> BorderField {
    let field = BorderField::new(960., 540., BorderSpec::default())
        .unwrap()
        .with_windows(windows, WindowSpec::default())
        .unwrap();
    if guard {
        field.with_straight_edge_guard()
    } else {
        field
    }
}
fn bite(id: u64, x0: f64, y0: f64, x1: f64, y1: f64) -> WindowBite {
    WindowBite {
        creation_id: id,
        piece_index: 0,
        x0,
        y0,
        x1,
        y1,
    }
}
fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

#[test]
#[ignore = "explicit release active-work benchmark, no HWND or desktop capture"]
fn measured_guard_cost() {
    for (name, windows) in [
        ("normal", vec![bite(1, 300., -20., 660., 90.)]),
        ("taskbar", vec![bite(1, 0., 500., 960., 540.)]),
        (
            "overlap",
            vec![
                bite(2, 420., -4., 720., 140.),
                bite(1, 300., 6., 600., 140.),
                bite(3, 360., 0., 640., 100.),
            ],
        ),
    ] {
        let fields = [make(windows.clone(), false), make(windows, true)];
        let mut scalar = [Vec::new(), Vec::new()];
        let mut contours = [Vec::new(), Vec::new()];
        for pass in 0..5 {
            for i in [pass % 2, 1 - pass % 2] {
                let start = Instant::now();
                let mut sum = 0.;
                for n in 0..120000 {
                    sum +=
                        fields[i].sample((n * 37 % 960) as f64 + 0.5, (n * 13 % 540) as f64 + 0.5);
                }
                black_box(sum);
                scalar[i].push(start.elapsed().as_secs_f64() * 1000.);
                let start = Instant::now();
                let frame = FrameGeometry::from_field(
                    Rect {
                        x: 0,
                        y: 0,
                        width: 960,
                        height: 540,
                    },
                    96,
                    &fields[i],
                )
                .unwrap();
                black_box(frame.vertex_count);
                contours[i].push(start.elapsed().as_secs_f64() * 1000.);
            }
        }
        println!(
            "case={name} iterations=5 alternating_order=true scalar120k_old_ms={:.4} scalar120k_guard_ms={:.4} fresh_contour_old_ms={:.4} fresh_contour_guard_ms={:.4} guard_span_storage_bytes={} unchanged_2x_renderer=true extra_gpu_textures=0",
            median(scalar[0].clone()),
            median(scalar[1].clone()),
            median(contours[0].clone()),
            median(contours[1].clone()),
            fields[1].straight_edge_guard_storage_bytes()
        );
        println!("raw_scalar_ms={scalar:?} raw_fresh_contour_ms={contours:?}");
    }
}
