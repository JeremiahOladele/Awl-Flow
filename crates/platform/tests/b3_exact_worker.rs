use awl_core::{BorderField, BorderSpec, Edge, FrameGeometry, Rect, Section};
use awl_platform::{Apartment, ExactRegionCompletion, ExactRegionWorker, Monitor, Overlay};
use awl_render::Renderer;
use std::time::{Duration, Instant};

#[test]
#[ignore = "native GDI and offscreen D3D11"]
fn worker_rejects_stale_results_and_contains_paint() {
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let bounds = Rect {
        x: 0,
        y: 0,
        width: 320,
        height: 240,
    };
    let overlay = Overlay::new(Monitor {
        name: "exact region fixture".into(),
        bounds,
        work: bounds,
    })
    .unwrap();
    let field = BorderField::new(320., 240., BorderSpec::default())
        .unwrap()
        .with_sections(
            vec![Section {
                id: "fixture".into(),
                edge: Edge::Bottom,
                from: 70.,
                to: 170.,
                depth: 70.,
                corner_radius: 20.,
                label: "Fixture".into(),
            }],
            40.,
        )
        .unwrap();
    let worker = ExactRegionWorker::new(overlay.hwnd);
    let receive = || {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match worker.try_recv() {
                Some(ExactRegionCompletion::Ready(region)) => break region,
                Some(ExactRegionCompletion::Failed(err)) => panic!("{}", err.message),
                None => {
                    assert!(Instant::now() < deadline, "worker completion timed out");
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
        }
    };
    worker.submit(0, 1, bounds, 96, field.clone(), vec![]);
    let stale = receive();
    for generation in 2..=20 {
        worker.submit(0, generation, bounds, 96, field.clone(), vec![]);
    }
    assert!(!stale.is_current(&[20], false));
    let mut prepared = receive();
    while prepared.generation < 20 {
        assert!(!prepared.is_current(&[20], false));
        prepared = receive();
    }
    assert!(prepared.is_current(&[20], false));
    assert!(!prepared.is_current(&[20], true));
    assert!(prepared.simplified_vertices < prepared.original_vertices);
    let frame = FrameGeometry::from_field(bounds, 96, &field).unwrap();
    let path = std::env::temp_dir().join(format!("awl-exact-{}.bgra", std::process::id()));
    Renderer::new()
        .unwrap()
        .export_frame(&frame, [0.1, 0.2, 0.3, 1.], &path)
        .unwrap();
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    let mut painted = 0;
    let mut misses = 0;
    for (i, pixel) in bytes.chunks_exact(4).enumerate() {
        if pixel[3] > 0 {
            painted += 1;
            misses += usize::from(!prepared.region.contains((i % 320) as i32, (i / 320) as i32));
        }
    }
    assert!(painted > 0);
    assert_eq!(misses, 0, "lost pixels out of {painted} painted");
    println!(
        "generation={} painted={painted} misses={misses}",
        prepared.generation
    );
}
