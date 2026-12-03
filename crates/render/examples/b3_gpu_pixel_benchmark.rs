//! One-round B3-GPU production pixel-shader scalability timing. No HWND or capture.
use awl_core::{
    BorderField, BorderSpec, Edge, FrameGeometry, Rect, Section, WindowBite, WindowSpec,
};
use awl_render::Renderer;

fn percentile(mut values: Vec<u128>, numerator: usize, denominator: usize) -> u128 {
    values.sort_unstable();
    values[(values.len() * numerator).div_ceil(denominator) - 1]
}
fn field(width: f64, height: f64, covered: bool) -> BorderField {
    let sections = vec![
        Section {
            id: "dashboard".into(),
            label: "Dashboard".into(),
            edge: Edge::Top,
            from: width * 0.08,
            to: width * 0.20,
            depth: 150.,
            corner_radius: 20.,
        },
        Section {
            id: "launcher".into(),
            label: "Launcher".into(),
            edge: Edge::Bottom,
            from: width * 0.66,
            to: width * 0.77,
            depth: 90.,
            corner_radius: 20.,
        },
        Section {
            id: "media".into(),
            label: "Media".into(),
            edge: Edge::Right,
            from: height * 0.36,
            to: height * 0.44,
            depth: 130.,
            corner_radius: 20.,
        },
    ];
    let windows = if covered {
        vec![WindowBite {
            creation_id: 1,
            piece_index: 0,
            x0: 0.,
            y0: 0.,
            x1: width,
            y1: height,
        }]
    } else {
        vec![
            WindowBite {
                creation_id: 1,
                piece_index: 0,
                x0: width * 0.28,
                y0: 120.,
                x1: width * 0.72,
                y1: height * 0.78,
            },
            WindowBite {
                creation_id: 2,
                piece_index: 0,
                x0: width * 0.82,
                y0: height * 0.32,
                x1: width * 0.96,
                y1: height * 0.75,
            },
        ]
    };
    BorderField::new(width, height, BorderSpec::default())
        .unwrap()
        .with_sections(sections, 40.)
        .unwrap()
        .with_section_depths(&[100., 60., 90.])
        .unwrap()
        .with_windows(windows, WindowSpec::default())
        .unwrap()
        .with_straight_edge_guard()
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let renderer = Renderer::new()?;
    if !renderer.gpu_active() {
        return Err(format!("pixel shader unavailable: {:?}", renderer.gpu_failure()).into());
    }
    for (width, height) in [(1600, 900), (2560, 1440), (3840, 2160)] {
        let active = field(width as f64, height as f64, false);
        let outer = Rect {
            x: 0,
            y: 0,
            width,
            height,
        };
        let frame = FrameGeometry::from_field(outer, 96, &active)?;
        let snapshot = active.shader_snapshot(outer, 96)?;
        let measured = renderer.benchmark_shader_gpu(&snapshot, &frame.strips, 5, 60)?;
        let median = percentile(measured.samples_ns.clone(), 50, 100) as f64 / 1e6;
        let p99 = percentile(measured.samples_ns.clone(), 99, 100) as f64 / 1e6;
        let maximum = *measured.samples_ns.iter().max().unwrap() as f64 / 1e6;
        println!(
            "B3_GPU_SCALE width={width} height={height} strips={:?} samples=60 warmup=5 gpu_ms_median={median:.6} gpu_ms_p99={p99:.6} gpu_ms_max={maximum:.6} target_bytes={} label_bytes={}",
            frame.strips, measured.target_bytes, measured.label_bytes
        );
        if width == 1600 {
            let control = field(width as f64, height as f64, true).shader_snapshot(outer, 96)?;
            let control = renderer.benchmark_shader_gpu(&control, &frame.strips, 5, 60)?;
            println!(
                "B3_GPU_CONTROL covered=true samples=60 gpu_ms_median={:.6} gpu_ms_p99={:.6}",
                percentile(control.samples_ns.clone(), 50, 100) as f64 / 1e6,
                percentile(control.samples_ns.clone(), 99, 100) as f64 / 1e6
            );
        }
    }
    Ok(())
}
