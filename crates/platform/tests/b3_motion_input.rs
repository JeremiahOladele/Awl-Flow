//! Native installed motion-region coverage; diagnostic offscreen pixels, no desktop capture.
use awl_core::{BorderField, BorderSpec, Edge, FrameGeometry, Rect, Section};
use awl_platform::{Apartment, Monitor, Overlay, Region};
use awl_render::Renderer;
use windows::Win32::Graphics::Gdi::*;

#[test]
#[ignore = "requires native Windows GDI and hardware D3D11"]
fn installed_motion_superset_loses_no_painted_shape_pixels_then_restores_exact_region() {
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let bounds = Rect {
        x: 0,
        y: 0,
        width: 320,
        height: 240,
    };
    let overlay = Overlay::new(Monitor {
        name: "dedicated native region test".into(),
        bounds,
        work: bounds,
    })
    .unwrap();
    let renderer = Renderer::new().unwrap();
    let dir = std::path::Path::new("../../target/b3-motion-input");
    std::fs::create_dir_all(dir).unwrap();
    let mut checked = 0usize;
    for edge in [Edge::Top, Edge::Right, Edge::Bottom, Edge::Left] {
        let section = Section {
            id: "motion".into(),
            edge,
            from: 70.,
            to: 170.,
            depth: 70.,
            corner_radius: 20.,
            label: "B3".into(),
        };
        let nominal = BorderField::new(320., 240., BorderSpec::default())
            .unwrap()
            .with_sections(vec![section], 40.)
            .unwrap();
        let nominal_frame = FrameGeometry::from_field(bounds, 96, &nominal).unwrap();
        let superset = Region::for_frame(&nominal_frame).unwrap();
        for depth in [70., 40., 10., 0., 10., 40., 70.] {
            let section = Section {
                id: "motion".into(),
                edge,
                from: 70.,
                to: 170.,
                depth: 70.,
                corner_radius: 20.,
                label: "B3".into(),
            };
            let field = BorderField::new(320., 240., BorderSpec::default())
                .unwrap()
                .with_sections(vec![section], 40.)
                .unwrap()
                .with_section_depths(&[depth])
                .unwrap();
            let frame = FrameGeometry::from_field(bounds, 96, &field).unwrap();
            overlay.apply_motion_region(&superset, &[]).unwrap();
            let installed = unsafe { CreateRectRgn(0, 0, 0, 0) };
            assert_ne!(unsafe { GetWindowRgn(overlay.hwnd, installed) }, RGN_ERROR);
            let path = dir.join("current.bgra");
            renderer
                .export_frame(&frame, [0.1, 0.2, 0.3, 1.], &path)
                .unwrap();
            let bytes = std::fs::read(path).unwrap();
            for (i, pixel) in bytes.chunks_exact(4).enumerate() {
                if pixel[3] > 0 {
                    checked += 1;
                    assert!(
                        unsafe { PtInRegion(installed, (i % 320) as i32, (i / 320) as i32) }
                            .as_bool(),
                        "lost painted pixel edge={edge:?} depth={depth} index={i}"
                    );
                }
            }
            unsafe {
                let _ = DeleteObject(installed.into());
            }
            overlay.apply_region(&frame).unwrap();
            let exact = Region::for_frame(&frame).unwrap();
            let settled = unsafe { CreateRectRgn(0, 0, 0, 0) };
            assert_ne!(unsafe { GetWindowRgn(overlay.hwnd, settled) }, RGN_ERROR);
            for y in (0..240).step_by(3) {
                for x in (0..320).step_by(3) {
                    assert_eq!(
                        unsafe { PtInRegion(settled, x, y) }.as_bool(),
                        exact.contains(x, y)
                    );
                }
            }
            unsafe {
                let _ = DeleteObject(settled.into());
            }
        }
    }
    println!(
        "installed native superset painted pixels checked={checked}; misses=0; exact settle membership restored; four edges seven depth/reversal states"
    );
}
