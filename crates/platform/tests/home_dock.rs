use awl_core::{BorderField, BorderSpec, FrameGeometry, Rect, home_dock::State};
use awl_platform::{Apartment, Monitor, Overlay, Region};
use awl_render::{DockIcon, Renderer};
use std::time::Duration;
fn icons(count: usize) -> Vec<DockIcon> {
    (0..count)
        .map(|i| {
            let mut pixels = vec![0u8; 32 * 32 * 4];
            for y in 3..29 {
                for x in 3..29 {
                    let p = (y * 32 + x) * 4;
                    pixels[p..p + 4].copy_from_slice(&[
                        100 + (i % 4) as u8 * 30,
                        120 + (i % 3) as u8 * 30,
                        210 - (i % 5) as u8 * 25,
                        255,
                    ]);
                }
            }
            DockIcon {
                pixels: pixels.into(),
                size: 32,
                running: true,
                active: i == 0,
            }
        })
        .collect()
}
#[test]
#[ignore = "native Home dock paint, content-only surface reuse, idle and recovery"]
fn home_dock_native() {
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/home-dock-fixtures");
    std::fs::create_dir_all(&out).unwrap();
    let field = BorderField::new(
        640.,
        480.,
        BorderSpec {
            thickness: 39.,
            edge_thickness: Some([12., 12., 12., 58.5]),
            ..BorderSpec::default()
        },
    )
    .unwrap();
    for dpi in [96, 120] {
        let scale = dpi as f32 / 96.;
        let bounds = Rect {
            x: 0,
            y: 0,
            width: (640. * scale) as i32,
            height: (480. * scale) as i32,
        };
        let frame = FrameGeometry::from_field(bounds, dpi, &field).unwrap();
        let (region, _, _, _) = Region::for_frame_simplified(&frame, 0.25).unwrap();
        renderer.dock_icons = icons(6);
        renderer.invalidate_dock();
        for expanded in [false, true] {
            renderer.home_dock = State { expanded, first: 0 }.layout(58.5, 480., scale, 6);
            for gpu in [false, true] {
                let path = out.join(format!("dpi-{dpi}-expanded-{expanded}-gpu-{gpu}.bgra"));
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
                let bytes = std::fs::read(&path).unwrap();
                let mut glyph = 0;
                for (i, p) in bytes.chunks_exact(4).enumerate() {
                    let x = (i % bounds.width as usize) as i32;
                    let y = (i / bounds.width as usize) as i32;
                    if p[3] > 0 {
                        assert!(
                            region.contains(x, y),
                            "Home paint escapes region gpu={gpu} dpi={dpi} at {x},{y}"
                        );
                    }
                    if x as f32 > 8. * scale
                        && (x as f32) < 31. * scale
                        && y as f32 > 70. * scale
                        && (y as f32) < 96. * scale
                        && p[0] > 180
                    {
                        glyph += 1;
                    }
                }
                assert!(glyph > 5, "Home vector icon missing");
                println!("home_preview dpi={dpi} expanded={expanded} gpu={gpu} lost_pixels=0");
            }
        }
    }
    let bounds = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 480,
    };
    let frame = FrameGeometry::from_field(bounds, 96, &field).unwrap();
    let shader = field.shader_snapshot(bounds, 96).unwrap();
    let overlay = Overlay::new(Monitor {
        name: "Home dock fixture".into(),
        bounds,
        work: bounds,
    })
    .unwrap();
    renderer.home_dock = State::default().layout(58.5, 480., 1., 6);
    let mut scene = renderer
        .attach_field(
            overlay.hwnd,
            &frame,
            &shader,
            [8. / 255., 8. / 255., 8. / 255., 1.],
        )
        .unwrap();
    let ids = scene.surface_ids();
    for count in [0, 1, 6, 128, 2, 0] {
        for expanded in [false, true] {
            renderer.dock_icons = icons(count);
            renderer.invalidate_dock();
            renderer.home_dock = State { expanded, first: 0 }.layout(58.5, 480., 1., count);
            renderer
                .update_scene(
                    &mut scene,
                    &frame,
                    &shader,
                    [8. / 255., 8. / 255., 8. / 255., 1.],
                )
                .unwrap();
            assert_eq!(scene.surface_ids(), ids);
        }
    }
    assert_eq!(renderer.scene_rebuilds, 0);
    assert_eq!(renderer.empty_content_commits, 0);
    println!("home_content_updates=12 strip_rebuilds=0 empty_root_commits=0");
    let before = (renderer.presents, renderer.commits);
    println!("HOME_IDLE_BEGIN presents={} commits={}", before.0, before.1);
    std::thread::sleep(Duration::from_secs(10));
    assert_eq!(before, (renderer.presents, renderer.commits));
    println!(
        "HOME_IDLE_END presents={} commits={}",
        renderer.presents, renderer.commits
    );
    for trial in 1..=20 {
        renderer.dock_icons = icons(3);
        renderer.invalidate_dock();
        renderer.home_dock = State {
            expanded: trial % 2 == 0,
            first: 0,
        }
        .layout(58.5, 480., 1., 3);
        Renderer::set_injected_device_loss_trials(1);
        let err = renderer
            .update_scene(
                &mut scene,
                &frame,
                &shader,
                [8. / 255., 8. / 255., 8. / 255., 1.],
            )
            .unwrap_err();
        assert!(Renderer::is_device_loss(&err));
        let view = renderer.home_dock.clone();
        renderer.release_scene(scene);
        drop(renderer);
        let mut cpu = Renderer::new_cpu().unwrap();
        cpu.frame_underlay = true;
        cpu.home_dock = view.clone();
        cpu.dock_icons = icons(3);
        let fallback = cpu
            .attach(overlay.hwnd, &frame, [8. / 255., 8. / 255., 8. / 255., 1.])
            .unwrap();
        cpu.release_scene(fallback);
        drop(cpu);
        renderer = Renderer::new().unwrap();
        assert!(renderer.gpu_active());
        renderer.frame_underlay = true;
        renderer.home_dock = view;
        renderer.dock_icons = icons(3);
        scene = renderer
            .attach_field(
                overlay.hwnd,
                &frame,
                &shader,
                [8. / 255., 8. / 255., 8. / 255., 1.],
            )
            .unwrap();
        assert!(scene.content_surfaces() > 0);
        println!("home_recovery_trial={trial} recovered=true");
    }
    Renderer::set_injected_device_loss_trials(0);
    renderer.release_scene(scene);
}
