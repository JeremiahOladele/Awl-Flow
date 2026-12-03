//! Real, read-only Explorer taskbar snapshot -> shipped tracking/field/D2D/region.
//! No HWND injection, desktop screenshot, settings change, or work-area mutation.
use awl_core::{BorderField, BorderSpec, FrameGeometry, WindowSpec};
use awl_platform::{Apartment, Region, tracking::Tracker};
use awl_render::Renderer;
use windows::Win32::{Foundation::HWND, UI::HiDpi::GetDpiForWindow};

#[test]
#[ignore = "requires the owner's revealed real Explorer taskbar and D3D11; no desktop capture"]
fn actual_taskbar_yield_ab_pixels_and_input() {
    let _apartment = Apartment::new().unwrap();
    let mut tracker = Tracker::new();
    tracker.enumerate(false).unwrap();
    tracker.records.retain(|_, w| w.taskbar);
    let bar = tracker
        .records
        .values()
        .find(|w| w.eligible(true))
        .expect("UNAVAILABLE: no visible taskbar")
        .clone();
    let monitor = awl_platform::monitors()
        .unwrap()
        .into_iter()
        .find(|m| {
            bar.bounds.x < m.bounds.right()
                && bar.bounds.right() > m.bounds.x
                && bar.bounds.y < m.bounds.bottom()
                && bar.bounds.bottom() > m.bounds.y
        })
        .unwrap();
    let dpi = unsafe { GetDpiForWindow(HWND(bar.hwnd as *mut _)) };
    assert!(dpi > 0);
    let scale = dpi as f64 / 96.;
    let bounds = monitor.bounds;
    let point = (bounds.width / 2, bounds.height - 8);
    assert!(
        bar.bounds.x <= bounds.x + point.0
            && bar.bounds.right() > bounds.x + point.0
            && bar.bounds.y <= bounds.y + point.1
            && bar.bounds.bottom() > bounds.y + point.1,
        "UNAVAILABLE: reveal the bottom taskbar for this bounded native case"
    );
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/b2-taskbar-native-ab");
    std::fs::create_dir_all(&out).unwrap();
    let renderer = Renderer::new().unwrap();
    println!(
        "actual_taskbar={:?} monitor={bounds:?} work={:?} dpi={dpi} diagnostic_startup_enumerations={} isolated_taskbar_only=true",
        bar.bounds, monitor.work, tracker.enumerations
    );
    for enabled in [true, false] {
        let windows = tracker.influences(bounds, dpi, enabled, 100.);
        assert_eq!(windows.len(), usize::from(enabled));
        let field = BorderField::new(
            bounds.width as f64 / scale,
            bounds.height as f64 / scale,
            BorderSpec::default(),
        )
        .unwrap()
        .with_windows(windows, WindowSpec::default())
        .unwrap()
        .with_straight_edge_guard();
        let frame = FrameGeometry::from_field(bounds, dpi, &field).unwrap();
        let region = Region::for_frame(&frame).unwrap();
        let file = out.join(format!("yield-{enabled}.bgra"));
        renderer
            .export_frame(&frame, [24. / 255., 37. / 255., 45. / 255., 1.], &file)
            .unwrap();
        let raw = std::fs::read(&file).unwrap();
        let alpha = raw[((point.1 * bounds.width + point.0) * 4 + 3) as usize];
        let input = region.contains(point.0, point.1);
        assert_eq!(
            alpha,
            if enabled { 0 } else { 255 },
            "real taskbar A/B production paint"
        );
        assert_eq!(input, !enabled, "real taskbar A/B native input region");
        if enabled {
            // Central straight bottom span: no residual visible rim under the bar.
            let inset = (40. * scale).ceil() as i32;
            for x in inset..bounds.width - inset {
                assert_eq!(
                    raw[(((bounds.height - 1) * bounds.width + x) * 4 + 3) as usize],
                    0,
                    "straight bottom rim x={x}"
                );
            }
        }
        println!(
            "yield_to_taskbar={enabled} point_local={point:?} production_alpha={alpha} native_region={input} vertices={} buffers={} shared_2x_scratch={} guard_span_bytes={}",
            frame.vertex_count,
            frame.buffer_bytes(),
            renderer.raster_scratch_bytes(),
            field.straight_edge_guard_storage_bytes()
        );
    }
    println!(
        "PASS: actual taskbar A/B D2D pixels and native regions; taskbar_settings_changed=false reservation=false"
    );
}
