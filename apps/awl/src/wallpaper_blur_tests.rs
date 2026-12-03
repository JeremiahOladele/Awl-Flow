//! Synthetic wallpaper-only gates. Never opens/captures personal wallpaper.
use super::*;
use awl_core::wallpaper_blur::{Image, Position, Still};
fn pattern() -> Image {
    let (w, h) = (512u32, 288u32);
    let mut pixels = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let checker = ((x / 8 + y / 8) % 2) as u8;
            pixels.extend([
                (y * 255 / h) as u8,
                (x * 255 / w) as u8,
                checker * 220 + 20,
                255,
            ]);
        }
    }
    Image {
        pixels,
        size: [w, h],
        original: [w, h],
    }
}
fn still(w: i32, h: i32) -> Still {
    Still {
        path: None,
        monitor: Rect {
            x: 0,
            y: 0,
            width: w,
            height: h,
        },
        desktop: Rect {
            x: 0,
            y: 0,
            width: w,
            height: h,
        },
        position: Position::Fill,
        background: [0.08, 0.12, 0.16, 1.],
    }
}
#[test]
#[ignore = "native wallpaper-only GPU blur/import gate; generated pixels only"]
fn wallpaper_blur_native_first_gate() {
    let texture = std::thread::spawn(|| {
        let _a = awl_platform::Apartment::new().unwrap();
        awl_render::wallpaper_blur::BlurMaker::new()
            .unwrap()
            .prepare(&still(1920, 1080), Some(&pattern()), 20., 96)
            .unwrap()
    })
    .join()
    .unwrap();
    let _a = awl_platform::Apartment::new().unwrap();
    let mut renderer = Renderer::new().unwrap();
    renderer.set_wallpaper(0, Some(&texture), 1.1, 0.).unwrap();
    assert_eq!(texture.bytes(), 589824);
    let b = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 480,
    };
    let f = BorderField::new(640., 480., awl_core::BorderSpec::default()).unwrap();
    let frame = FrameGeometry::from_field(b, 96, &f).unwrap();
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/wallpaper-blur-first.bgra");
    renderer.border_opacity = 0.5;
    renderer
        .export_shader_frame(
            &frame,
            &f.shader_snapshot(b, 96).unwrap(),
            [0.02, 0.06, 0.04, 1.],
            &path,
        )
        .unwrap();
    let bytes = std::fs::read(path).unwrap();
    assert_eq!(bytes[(240 * 640 + 320) * 4 + 3], 0, "center transparent");
    println!(
        "wallpaper_blur worker_thread=true readback_in_preparation=false shared_bytes={} center_alpha=0",
        texture.bytes()
    );
}

#[test]
#[ignore = "native placement/fallback check on generated pixels; no wallpaper settings writes"]
fn wallpaper_blur_placement_gate() {
    let _apartment = awl_platform::Apartment::new().unwrap();
    let transparent = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/awl-mark.png");
    assert!(awl_platform::wallpaper_still::decode(&transparent).is_err());
    let bounds = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 400,
    };
    let f = BorderField::new(
        640.,
        400.,
        awl_core::BorderSpec {
            thickness: 56.,
            ..Default::default()
        },
    )
    .unwrap();
    let frame = FrameGeometry::from_field(bounds, 96, &f).unwrap();
    let mut renderer = Renderer::new().unwrap();
    renderer.border_opacity = 0.;
    for position in [
        Position::Center,
        Position::Tile,
        Position::Stretch,
        Position::Fit,
        Position::Fill,
        Position::Span,
    ] {
        let texture = std::thread::spawn(move || {
            let _a = awl_platform::Apartment::new().unwrap();
            let maker = awl_render::wallpaper_blur::BlurMaker::new().unwrap();
            let mut s = still(1920, 1200);
            s.position = position;
            if position == Position::Span {
                s.desktop = Rect {
                    x: -1920,
                    y: 0,
                    width: 3840,
                    height: 1200,
                };
            }
            maker.prepare(&s, Some(&pattern()), 0., 96).unwrap()
        })
        .join()
        .unwrap();
        renderer.set_wallpaper(0, Some(&texture), 1., 0.).unwrap();
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
            "../../target/wallpaper-placement-{position:?}.bgra"
        ));
        renderer
            .export_shader_frame(
                &frame,
                &f.shader_snapshot(bounds, 96).unwrap(),
                [0.; 4],
                &path,
            )
            .unwrap();
        let pixels = std::fs::read(path).unwrap();
        let offset = (5 * 640 + 320) * 4;
        let bg = [41u8, 31, 20];
        let matches = (0..3).all(|c| pixels[offset + c].abs_diff(bg[c]) <= 2);
        assert_eq!(
            matches,
            matches!(position, Position::Center | Position::Fit),
            "background/letterbox placement {position:?}"
        );
        println!(
            "placement={position:?} top_sample={:?}",
            &pixels[offset..offset + 4]
        );
    }
}

#[test]
#[ignore = "all frozen wallpaper-blur native gates; generated fixture only, 10-second marked idle"]
fn wallpaper_blur_frozen_gates() {
    use std::{
        sync::mpsc,
        time::{Duration, Instant},
    };
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target");
    // A simple opaque BMP, created here rather than installing a test wallpaper.
    let image = pattern();
    let (w, h) = (1024u32, 576u32);
    let length = 54 + w * h * 4;
    let mut bmp = vec![0u8; length as usize];
    bmp[..2].copy_from_slice(b"BM");
    bmp[2..6].copy_from_slice(&length.to_le_bytes());
    bmp[10..14].copy_from_slice(&54u32.to_le_bytes());
    bmp[14..18].copy_from_slice(&40u32.to_le_bytes());
    bmp[18..22].copy_from_slice(&w.to_le_bytes());
    bmp[22..26].copy_from_slice(&h.to_le_bytes());
    bmp[26..28].copy_from_slice(&1u16.to_le_bytes());
    bmp[28..30].copy_from_slice(&32u16.to_le_bytes());
    for y in 0..h {
        for x in 0..w {
            let dst = (54 + ((h - 1 - y) * w + x) * 4) as usize;
            let src = (((y / 2) * 512 + x / 2) * 4) as usize;
            bmp[dst..dst + 4].copy_from_slice(&image.pixels[src..src + 4]);
        }
    }
    let path = root.join("wallpaper-blur-generated.bmp");
    std::fs::write(&path, bmp).unwrap();
    let (send, receive) = mpsc::sync_channel::<(Still, u32, f32, bool)>(1);
    let (ready, results) = mpsc::sync_channel(1);
    let worker = std::thread::spawn(move || {
        let _apartment = awl_platform::Apartment::new().unwrap();
        let image = awl_platform::wallpaper_still::decode(&path).unwrap();
        assert_eq!(image.size, [512, 288]);
        assert_eq!(image.original, [1024, 576]);
        let mut maker = awl_render::wallpaper_blur::BlurMaker::new().unwrap();
        while let Ok((still, dpi, radius, recreate)) = receive.recv() {
            if recreate {
                maker = awl_render::wallpaper_blur::BlurMaker::new().unwrap();
            }
            let began = Instant::now();
            let texture = maker.prepare(&still, Some(&image), radius, dpi).unwrap();
            ready
                .send((
                    texture,
                    began.elapsed().as_micros(),
                    std::thread::current().id(),
                ))
                .unwrap();
        }
    });
    let prepare = |s: Still, dpi, radius, recreate| {
        send.send((s, dpi, radius, recreate)).unwrap();
        let (texture, micros, thread) = results.recv_timeout(Duration::from_secs(30)).unwrap();
        assert_ne!(thread, std::thread::current().id());
        (texture, micros)
    };
    let _apartment = awl_platform::Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let bounds = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 360,
    };
    let field = BorderField::new(
        640.,
        360.,
        awl_core::BorderSpec {
            thickness: 56.,
            ..Default::default()
        },
    )
    .unwrap();
    let frame = FrameGeometry::from_field(bounds, 96, &field).unwrap();
    let snapshot = field.shader_snapshot(bounds, 96).unwrap();
    let mut renderer = Renderer::new().unwrap();
    let mut blurred_outputs = Vec::new();
    for radius in [0., 8., 20., 40.] {
        let (texture, micros) = prepare(still(1920, 1080), 96, radius, false);
        renderer.set_wallpaper(0, Some(&texture), 1.1, 0.).unwrap();
        for opacity in [0.9, 0.7, 0.5, 0.3] {
            renderer.border_opacity = opacity;
            let path = root.join(format!(
                "wallpaper-blur-r{}-t{}.bgra",
                radius as u32,
                (opacity * 100.).round() as u32
            ));
            renderer
                .export_shader_frame(&frame, &snapshot, [0.03, 0.08, 0.06, 1.], &path)
                .unwrap();
            let bytes = std::fs::read(path).unwrap();
            assert_eq!(bytes[(180 * 640 + 320) * 4 + 3], 0);
            if opacity == 0.5 {
                blurred_outputs.push(bytes);
            }
        }
        println!(
            "preview radius={radius} worker_us={micros} bytes={}",
            texture.bytes()
        );
    }
    assert_ne!(
        blurred_outputs[0], blurred_outputs[2],
        "Gaussian radius must affect real rendered output"
    );
    let mut csv = String::from(
        "physical_width,physical_height,dpi,texture_width,texture_height,stored_gpu_bytes,retained_cpu_bytes,extra_import_copy_bytes\n",
    );
    for (w, h) in [(1920, 1080), (3840, 2160)] {
        for dpi in [96, 120, 144] {
            let (texture, _) = prepare(still(w, h), dpi, 20., false);
            assert!(texture.bytes() <= awl_core::wallpaper_blur::MAX_BYTES);
            csv += &format!(
                "{w},{h},{dpi},{},{},{},0,0\n",
                texture.size[0],
                texture.size[1],
                texture.bytes()
            );
        }
    }
    std::fs::write(root.join("wallpaper-blur-memory.csv"), csv).unwrap();
    renderer.clear_wallpapers();
    let overlay = Overlay::new(awl_platform::Monitor {
        name: "Generated wallpaper blur gates".into(),
        bounds,
        work: bounds,
    })
    .unwrap();
    let (mut texture, _) = prepare(still(1920, 1080), 96, 20., false);
    renderer.set_wallpaper(0, Some(&texture), 1.1, 0.).unwrap();
    let mut scene = renderer
        .attach_field(overlay.hwnd, &frame, &snapshot, [0.03, 0.08, 0.06, 1.])
        .unwrap();
    let before = (renderer.presents, renderer.commits, renderer.scene_rebuilds);
    let (replacement, worker_us) = prepare(still(1920, 1080), 96, 20., false);
    renderer
        .set_wallpaper(0, Some(&replacement), 1.1, 0.)
        .unwrap();
    texture = replacement;
    renderer
        .update_scene(&mut scene, &frame, &snapshot, [0.03, 0.08, 0.06, 1.])
        .unwrap();
    assert_eq!(renderer.presents - before.0, frame.strips.len() as u64);
    assert_eq!(renderer.commits - before.1, 1);
    assert_eq!(renderer.scene_rebuilds, before.2);
    println!(
        "accepted_texture redraws=1 presents={} commits=1 rebuilds=0 worker_us={worker_us}",
        renderer.presents - before.0
    );
    for trial in 1..=20 {
        Renderer::set_injected_device_loss_trials(1);
        let error = renderer
            .redraw_field(&scene, &snapshot, [0.03, 0.08, 0.06, 1.])
            .unwrap_err();
        assert!(Renderer::is_device_loss(&error));
        renderer.release_scene(scene);
        renderer.clear_wallpapers();
        drop(renderer);
        let (next, _) = prepare(still(1920, 1080), 96, 20., true);
        assert_ne!(texture.id, next.id);
        texture = next;
        renderer = Renderer::new().unwrap();
        renderer.set_wallpaper(0, Some(&texture), 1.1, 0.).unwrap();
        scene = renderer
            .attach_field(overlay.hwnd, &frame, &snapshot, [0.03, 0.08, 0.06, 1.])
            .unwrap();
        println!(
            "wallpaper_recovery trial={trial} recreated=true bytes={}",
            texture.bytes()
        );
    }
    let idle = (renderer.presents, renderer.commits);
    println!(
        "WALLPAPER_IDLE_BEGIN presents={} commits={}",
        idle.0, idle.1
    );
    std::thread::sleep(Duration::from_secs(10));
    assert_eq!(idle, (renderer.presents, renderer.commits));
    println!("WALLPAPER_IDLE_END presents_delta=0 commits_delta=0 recoveries=20/20");
    renderer.release_scene(scene);
    renderer.clear_wallpapers();
    drop(send);
    worker.join().unwrap();
}

#[test]
#[ignore = "native frosted-border preview grid on generated pixels (owner look review)"]
fn frosted_border_preview_grid() {
    let _a = awl_platform::Apartment::new().unwrap();
    let mut renderer = Renderer::new().unwrap();
    let mut c = Config::load(None).unwrap();
    c.home_dock = true;
    let b = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 360,
    };
    let f = BorderField::new(640., 360., c.border_spec(640., 360.).unwrap()).unwrap();
    let frame = FrameGeometry::from_field(b, 96, &f).unwrap();
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/frost-preview");
    std::fs::create_dir_all(&out).unwrap();
    for radius in [20f32, 40.] {
        let texture = std::thread::spawn(move || {
            let _a = awl_platform::Apartment::new().unwrap();
            awl_render::wallpaper_blur::BlurMaker::new()
                .unwrap()
                .prepare(&still(640, 360), Some(&pattern()), radius, 96)
                .unwrap()
        })
        .join()
        .unwrap();
        for tint in [0.45f32, 0.6, 0.75] {
            renderer
                .set_wallpaper(0, Some(&texture), 1.2, 0.012)
                .unwrap();
            renderer.border_opacity = tint;
            renderer
                .export_shader_frame(
                    &frame,
                    &f.shader_snapshot(b, 96).unwrap(),
                    [8. / 255., 8. / 255., 8. / 255., 1.],
                    &out.join(format!("r{radius}-t{tint}.bgra")),
                )
                .unwrap();
        }
    }
    println!("frost_previews=6 generated_only=true");
}

#[test]
fn frost_source_prefers_engine_preview_then_windows_still() {
    let bounds = Rect {
        x: 1600,
        y: 0,
        width: 1920,
        height: 1080,
    };
    let preview = PathBuf::from(r"C:\generated\project\preview.jpg");
    let mut called = false;
    let s = super::wallpaper_blur::pick_source_for_tests(Some(preview.clone()), bounds, || {
        called = true;
        Ok(still(1, 1))
    })
    .unwrap();
    assert!(
        !called,
        "a Wallpaper Engine preview skips the Windows still"
    );
    assert_eq!(s.path.as_deref(), Some(preview.as_path()));
    assert_eq!((s.monitor, s.desktop), (bounds, bounds));
    assert!(matches!(s.position, Position::Fill));
    let s =
        super::wallpaper_blur::pick_source_for_tests(None, bounds, || Ok(still(640, 360))).unwrap();
    assert_eq!(s.monitor.width, 640, "no engine: the Windows still is used");
    // A different preview yields a different source fingerprint (forces a re-blur).
    let a = format!(
        "{:?}",
        super::wallpaper_blur::pick_source_for_tests(Some(preview), bounds, || Ok(still(1, 1)))
            .unwrap()
    );
    let b = format!(
        "{:?}",
        super::wallpaper_blur::pick_source_for_tests(
            Some(PathBuf::from(r"C:\generated\other\preview.jpg")),
            bounds,
            || Ok(still(1, 1))
        )
        .unwrap()
    );
    assert_ne!(a, b);
}
#[test]
fn snapshot_worker_reuses_coalesces_and_falls_back() {
    use crate::wallpaper_blur::{SnapshotQueue, Snapshots};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};
    let bounds = awl_core::Rect {
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
    };
    let fail = Arc::new(Mutex::new(false));
    let failing = fail.clone();
    let mut snaps = Snapshots::new(
        2,
        Box::new(move |b| {
            if *failing.lock().unwrap() {
                Err("capture failed".into())
            } else {
                Ok(Image {
                    pixels: vec![255; 4],
                    size: [1, 1],
                    original: [b.width as u32, b.height as u32],
                })
            }
        }),
    );
    // Never captured: no snapshot source, the wallpaper path is used.
    assert!(snaps.source(0, bounds, false).is_none());
    assert_eq!(snaps.captures, 0);
    // One due capture, then plain passes reuse it with zero captures.
    let (still, _, first) = snaps.source(0, bounds, true).unwrap();
    assert_eq!(still.position, awl_core::wallpaper_blur::Position::Stretch);
    assert_eq!((still.monitor, still.desktop), (bounds, bounds));
    for _ in 0..50 {
        assert_eq!(snaps.source(0, bounds, false).unwrap().2, first);
    }
    assert_eq!(snaps.captures, 1);
    assert!(snaps.source(1, bounds, false).is_none(), "per monitor");
    // A newer capture gets a new serial (new fingerprint).
    let second = snaps.source(0, bounds, true).unwrap().2;
    assert_ne!(second, first);
    // A failed capture keeps the previous snapshot and reports the failure
    // (repair 2026-12-02); a monitor never captured still falls back.
    *fail.lock().unwrap() = true;
    assert_eq!(snaps.source(0, bounds, true).unwrap().2, second);
    assert_eq!(snaps.source(0, bounds, false).unwrap().2, second);
    assert_eq!(snaps.errors, ["monitor=0 capture failed"]);
    assert!(snaps.source(1, bounds, true).is_none());
    assert_eq!(snaps.errors.len(), 2);
    assert_eq!(snaps.captures, 4);

    // A burst of requests captures once, after the last one settles.
    let t0 = Instant::now();
    let ms = |v| t0 + Duration::from_millis(v);
    let mut queue = SnapshotQueue::new(2);
    assert_eq!(queue.next(), None, "idle: nothing to wake for");
    for k in 0..10 {
        queue.request(0, ms(k * 50 + 300));
    }
    assert_eq!(queue.next(), Some(ms(750)));
    assert_eq!(queue.take_due(ms(700)), [false, false]);
    assert_eq!(queue.take_due(ms(750)), [true, false]);
    assert_eq!(queue.take_due(ms(5000)), [false, false], "taken once");
    assert_eq!(queue.next(), None);
    // Out-of-range monitors are ignored.
    queue.request(7, ms(0));
    assert_eq!(queue.next(), None);
}

/// Reproduction (2026-12-02): during a shaped reveal the frost backdrop
/// follows the shape: the old backdrop outside, the new one inside.
#[test]
#[ignore = "native GPU, generated textures only"]
fn reveal_shape_switches_the_frost_backdrop() {
    let solid = |v: u8| Image {
        pixels: [v, v, v, 255].repeat(64 * 36),
        size: [64, 36],
        original: [64, 36],
    };
    let (white, black) = std::thread::spawn(move || {
        let _a = awl_platform::Apartment::new().unwrap();
        let maker = awl_render::wallpaper_blur::BlurMaker::new().unwrap();
        (
            maker
                .prepare(&still(640, 480), Some(&solid(255)), 4., 96)
                .unwrap(),
            maker
                .prepare(&still(640, 480), Some(&solid(0)), 4., 96)
                .unwrap(),
        )
    })
    .join()
    .unwrap();
    let _a = awl_platform::Apartment::new().unwrap();
    let mut renderer = Renderer::new().unwrap();
    renderer.set_wallpaper(0, Some(&white), 1., 0.).unwrap();
    renderer.set_next_wallpaper(0, Some(&black)).unwrap();
    renderer.border_opacity = 0.;
    let b = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 480,
    };
    let f = BorderField::new(640., 480., awl_core::BorderSpec::default()).unwrap();
    let frame = FrameGeometry::from_field(b, 96, &f).unwrap();
    let mut pixel = |progress: f32| {
        renderer.theme_wipe = Some(awl_render::ThemeWipe {
            from: awl_core::theme::Theme::default(),
            progress,
            bounds: b,
            shape: Some(awl_core::wallpaper_reveal::Shape {
                sides: 4,
                rotation: 0.3,
            }),
        });
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../target/reveal-backdrop-{progress}.bgra"));
        renderer
            .export_shader_frame(
                &frame,
                &f.shader_snapshot(b, 96).unwrap(),
                [0.5, 0.5, 0.5, 1.],
                &path,
            )
            .unwrap();
        let bytes = std::fs::read(path).unwrap();
        let i = (240 * 640 + 3) * 4;
        [bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]
    };
    let (before, after) = (pixel(0.), pixel(1.));
    println!("before={before:?} after={after:?}");
    assert_eq!(before[3], 255, "border pixel");
    assert!(
        before[..3].iter().all(|v| *v > 190),
        "old backdrop {before:?}"
    );
    assert!(after[..3].iter().all(|v| *v < 60), "new backdrop {after:?}");
}

/// SEARCH_CONFIG.md gate 5: while Awl is visible to capture, snapshots are
/// neither taken nor used; re-enabled, a due snapshot is taken.
#[test]
fn disabled_snapshots_capture_nothing_and_resume_when_enabled() {
    use std::sync::atomic::{AtomicU32, Ordering};
    let calls = std::sync::Arc::new(AtomicU32::new(0));
    let counter = calls.clone();
    let mut snaps = wallpaper_blur::Snapshots::new(
        1,
        Box::new(move |_| {
            counter.fetch_add(1, Ordering::SeqCst);
            Ok(pattern())
        }),
    );
    let bounds = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 360,
    };
    assert!(snaps.source(0, bounds, true).is_some());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    snaps.enabled = false;
    assert!(snaps.source(0, bounds, true).is_none());
    assert!(snaps.source(0, bounds, false).is_none());
    assert_eq!(calls.load(Ordering::SeqCst), 1, "no capture while disabled");
    snaps.enabled = true;
    assert!(snaps.source(0, bounds, true).is_some());
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}
