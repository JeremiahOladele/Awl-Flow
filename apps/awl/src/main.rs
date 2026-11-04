#![windows_subsystem = "windows"]

use awl_config::Config;
use awl_core::{BorderField, ContourCache, FrameGeometry, Rect, WindowBite, WindowSpec};
use awl_platform::{Apartment, Overlay, QuitHotkey};
use awl_render::Renderer;
use std::{error::Error, fs::File, io::Write, path::PathBuf};

struct Options {
    config: Option<PathBuf>,
    log: PathBuf,
    diagnose: bool,
    quit: bool,
    export: Option<PathBuf>,
    width: i32,
    height: i32,
    dpi: u32,
    window_fixture: Option<PathBuf>,
    opaque_fixture: Option<PathBuf>,
}
fn options() -> Result<Options, Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let mut result = Options {
        config: None,
        log: PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is unavailable")?)
            .join("Awl-Rust-Dev/logs/b2.log"),
        diagnose: false,
        quit: false,
        export: None,
        width: 960,
        height: 540,
        dpi: 96,
        window_fixture: None,
        opaque_fixture: None,
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--config" => result.config = Some(args.next().ok_or("--config needs a path")?.into()),
            "--log" => result.log = args.next().ok_or("--log needs a path")?.into(),
            "--diagnose" => result.diagnose = true,
            "--quit" => result.quit = true,
            "--export" => {
                result.export = Some(args.next().ok_or("--export needs raw BGRA path")?.into())
            }
            "--opaque-fixture" => {
                result.opaque_fixture = Some(
                    args.next()
                        .ok_or("--opaque-fixture needs JSON path")?
                        .into(),
                )
            }
            "--window-fixture" => {
                result.window_fixture = Some(
                    args.next()
                        .ok_or("--window-fixture needs JSON path")?
                        .into(),
                )
            }
            "--width" => result.width = args.next().ok_or("--width needs pixels")?.parse()?,
            "--height" => result.height = args.next().ok_or("--height needs pixels")?.parse()?,
            "--dpi" => result.dpi = args.next().ok_or("--dpi needs DPI")?.parse()?,
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    Ok(result)
}

fn run(options: Options, log: &mut File) -> Result<(), Box<dyn Error>> {
    let config = Config::load(options.config.as_deref())?;
    writeln!(
        log,
        "Awl-Rust-Dev v0.0.0 checkpoint=B3 pid={} config={:?} settings={config:?}",
        std::process::id(),
        options.config
    )?;
    let _apartment = Apartment::new()?;
    if let Some(path) = &options.export {
        let scale = options.dpi as f64 / 96.;
        let field = BorderField::new(
            options.width as f64 / scale,
            options.height as f64 / scale,
            config.border_spec(options.width as f64 / scale, options.height as f64 / scale)?,
        )?;
        let field = field.with_sections(
            config.sections_for(options.width as f64 / scale, options.height as f64 / scale)?,
            config.frame.merge_blend_radius,
        )?;
        let field = if let Some(path) = &options.window_fixture {
            let bytes = std::fs::read(path)?;
            if bytes.len() > 1024 * 1024 {
                return Err("window fixture exceeds diagnostic budget".into());
            }
            let v: serde_json::Value = serde_json::from_slice(&bytes)?;
            let windows = v
                .as_array()
                .ok_or("window fixture must be array")?
                .iter()
                .map(|w| -> Result<WindowBite, Box<dyn Error>> {
                    Ok(WindowBite {
                        creation_id: w["creation_id"].as_u64().ok_or("creation_id missing")?,
                        x0: w["x0"].as_f64().ok_or("x0 missing")?,
                        y0: w["y0"].as_f64().ok_or("y0 missing")?,
                        x1: w["x1"].as_f64().ok_or("x1 missing")?,
                        y1: w["y1"].as_f64().ok_or("y1 missing")?,
                    })
                })
                .collect::<Result<Vec<_>, _>>()?;
            field
                .with_windows(
                    windows,
                    WindowSpec {
                        margin: config.frame.window_margin,
                        smoothing: config.frame.window_smoothing,
                        corner_radius: config.frame.window_corner_radius,
                    },
                )?
                .with_straight_edge_guard()
        } else {
            field
        };
        let field = if let Some(path) = &options.opaque_fixture {
            let bytes = std::fs::read(path)?;
            if bytes.len() > 1024 * 1024 {
                return Err("opaque fixture exceeds budget".into());
            }
            let v: serde_json::Value = serde_json::from_slice(&bytes)?;
            let rects = v
                .as_array()
                .ok_or("opaque fixture must be array")?
                .iter()
                .map(|w| -> Result<WindowBite, Box<dyn Error>> {
                    Ok(WindowBite {
                        creation_id: w["creation_id"].as_u64().ok_or("creation_id missing")?,
                        x0: w["x0"].as_f64().ok_or("x0 missing")?,
                        y0: w["y0"].as_f64().ok_or("y0 missing")?,
                        x1: w["x1"].as_f64().ok_or("x1 missing")?,
                        y1: w["y1"].as_f64().ok_or("y1 missing")?,
                    })
                })
                .collect::<Result<Vec<_>, _>>()?;
            field.without_rects(rects)?
        } else {
            field
        };
        let frame = FrameGeometry::from_field(
            Rect {
                x: 0,
                y: 0,
                width: options.width,
                height: options.height,
            },
            options.dpi,
            &field,
        )?;
        let renderer = Renderer::new()?;
        renderer.export_frame(&frame, config.color()?, path)?;
        writeln!(
            log,
            "raster_scale=2 shared_strip_scratch_bytes={}",
            renderer.raster_scratch_bytes()
        )?;
        let mut contour_file = File::create(path.with_extension("contours.json"))?;
        write!(
            contour_file,
            "{{\"width\":{},\"height\":{},\"dpi\":{},\"strips\":[",
            frame.outer.width, frame.outer.height, options.dpi
        )?;
        for (i, b) in frame.strips.iter().enumerate() {
            if i > 0 {
                write!(contour_file, ",")?
            }
            write!(contour_file, "[{},{},{},{}]", b.x, b.y, b.width, b.height)?;
        }
        write!(contour_file, "],\"tiles\":[")?;
        for (i, b) in frame.contour_tiles().iter().enumerate() {
            if i > 0 {
                write!(contour_file, ",")?;
            }
            write!(contour_file, "[{},{},{},{}]", b.x, b.y, b.width, b.height)?;
        }
        write!(contour_file, "],\"polygons\":[")?;
        for (i, p) in frame.polygons.iter().enumerate() {
            if i > 0 {
                write!(contour_file, ",")?
            }
            write!(contour_file, "[")?;
            for (j, v) in p.iter().enumerate() {
                if j > 0 {
                    write!(contour_file, ",")?
                }
                write!(contour_file, "[{:.8},{:.8}]", v.x, v.y)?;
            }
            write!(contour_file, "]")?;
        }
        writeln!(contour_file, "]}}")?;
        writeln!(
            log,
            "offscreen_export={path:?} physical={}x{} dpi={} contour_us={} vertices={} bounded_buffer_bytes={}",
            options.width,
            options.height,
            options.dpi,
            frame.contour_micros,
            frame.vertex_count,
            frame.buffer_bytes()
        )?;
        return Ok(());
    }
    awl_platform::register_class()?;
    let _hotkey = QuitHotkey::new()?;
    let monitors = awl_platform::monitors()?;
    writeln!(
        log,
        "monitors={} no_taskbar_mutation=true reservation=false topology_hot_reload=false",
        monitors.len()
    )?;
    let mut renderer = Renderer::new()?;
    let overlays = monitors
        .into_iter()
        .map(Overlay::new)
        .collect::<Result<Vec<_>, _>>()?;
    let hooks = awl_platform::tracking::Hooks::subscribe(overlays[0].hwnd)?;
    let mut tracker = awl_platform::tracking::Tracker::new();
    tracker.enumerate(false)?;
    awl_platform::reconcile_startup_messages()?;
    let (startup_events, startup_lost) = hooks.take();
    for note in tracker.update(&startup_events, startup_lost)? {
        writeln!(log, "startup {note}")?;
    }
    writeln!(
        log,
        "straight_edge_guard=true tracking_subscribed_before_enumeration=true startup_enumerations={} first_observed_startup_order=true titles_logged=false",
        tracker.enumerations
    )?;
    let spec = WindowSpec {
        margin: config.frame.window_margin,
        smoothing: config.frame.window_smoothing,
        corner_radius: config.frame.window_corner_radius,
    };
    let section_reach = config.sections.iter().map(|s| s.depth).fold(0f64, f64::max)
        + config.frame.section_push_margin
        + config.frame.merge_blend_radius;
    let influence = section_reach
        + spec.margin
        + spec.smoothing
        + spec.corner_radius
        + config.frame.end_fillet
        + config.frame.border_thickness
        + config.frame.inner_corner_radius / 4.
        + 3.;
    let mut scenes = Vec::new();
    let mut frames = Vec::new();
    let mut signatures = Vec::new();
    let mut caches = Vec::new();
    let mut section_depths: Vec<Vec<f64>> = Vec::new();
    let mut motion_active = false;
    let mut motion_regions = Vec::new();
    let mut region_conservative = Vec::new();
    let mut last_tick = std::time::Instant::now();
    for overlay in &overlays {
        let scale = overlay.dpi as f64 / 96.;
        let b = overlay.frame_bounds();
        let windows = tracker.influences(
            overlay.monitor.bounds,
            overlay.dpi,
            config.frame.yield_to_taskbar,
            influence,
        );
        let opaque = tracker.opaque_rects(overlay.monitor.bounds);
        let fullscreen = tracker.fullscreen(overlay.monitor.bounds);
        let nominal = config.sections_for(b.width as f64 / scale, b.height as f64 / scale)?;
        let superset_field = BorderField::new(
            b.width as f64 / scale,
            b.height as f64 / scale,
            config.border_spec(b.width as f64 / scale, b.height as f64 / scale)?,
        )?
        .with_sections(nominal.clone(), config.frame.merge_blend_radius)?;
        let superset_frame = FrameGeometry::from_field(b, overlay.dpi, &superset_field)?;
        motion_regions.push(awl_platform::Region::for_frame(&superset_frame)?);
        region_conservative.push(false);
        let depths: Vec<f64> = nominal
            .iter()
            .map(|s| {
                s.push_target(
                    b.width as f64 / scale,
                    b.height as f64 / scale,
                    &windows,
                    config.frame.section_push_margin,
                )
            })
            .collect();
        section_depths.push(depths.clone());
        let mut field = BorderField::new(
            b.width as f64 / scale,
            b.height as f64 / scale,
            config.border_spec(b.width as f64 / scale, b.height as f64 / scale)?,
        )?
        .with_sections(nominal, config.frame.merge_blend_radius)?
        .with_section_depths(&depths)?
        .with_windows(windows.clone(), spec)?
        .with_straight_edge_guard();
        field = field.without_rects(
            opaque
                .iter()
                .enumerate()
                .map(|(i, r)| WindowBite {
                    creation_id: i as u64,
                    x0: r.x as f64 / scale,
                    y0: r.y as f64 / scale,
                    x1: r.right() as f64 / scale,
                    y1: r.bottom() as f64 / scale,
                })
                .collect(),
        )?;
        let mut cache = ContourCache::default();
        let frame = FrameGeometry::from_field_cached(b, overlay.dpi, &field, &mut cache)?;
        caches.push(cache);
        let (build, install) = overlay.apply_region_excluding(&frame, &opaque)?;
        let scene = if fullscreen {
            None
        } else {
            Some(renderer.attach(overlay.hwnd, &frame, config.color()?)?)
        };
        if fullscreen {
            overlay.hide();
        } else {
            overlay.show();
        }
        writeln!(
            log,
            "monitor={:?} dpi={} windows={} opaque={} fullscreen={} contour_us={} region_build_us={build} region_install_us={install} buffers={} vertices={}",
            overlay.monitor,
            overlay.dpi,
            windows.len(),
            opaque.len(),
            fullscreen,
            frame.contour_micros,
            scene.as_ref().map(|s| s.pixel_buffer_bytes).unwrap_or(0),
            frame.vertex_count
        )?;
        if !fullscreen {
            for row in overlay.probe(&frame, &field)? {
                writeln!(log, "{row}")?;
            }
        }
        frames.push(frame);
        scenes.push(scene);
        signatures.push((windows, opaque, fullscreen));
    }
    for note in tracker.unavailable.drain(..) {
        writeln!(log, "{note}")?;
    }
    writeln!(
        log,
        "startup presents={} commits={} shared_strip_scratch_bytes={} raster_scale=2 tracking=true taskbar_mutation=false reservation=false",
        renderer.presents,
        renderer.commits,
        renderer.raster_scratch_bytes()
    )?;
    log.flush()?;
    let mut generation = 0u64;
    if !options.diagnose {
        awl_platform::message_loop_motion(|| {
            let (events, lost) = hooks.take();
            if events.is_empty() && !lost && !motion_active {
                return Ok(false);
            }
            let dt = if motion_active {
                last_tick.elapsed().as_secs_f64()
            } else {
                0.
            };
            last_tick = std::time::Instant::now();
            motion_active = false;
            for note in tracker.update(&events, lost)? {
                let _ = writeln!(log, "{note}");
            }
            for note in tracker.unavailable.drain(..) {
                let _ = writeln!(log, "{note}");
            }
            for (i, overlay) in overlays.iter().enumerate() {
                let scale = overlay.dpi as f64 / 96.;
                let b = overlay.frame_bounds();
                let windows = tracker.influences(
                    overlay.monitor.bounds,
                    overlay.dpi,
                    config.frame.yield_to_taskbar,
                    influence,
                );
                let opaque = tracker.opaque_rects(overlay.monitor.bounds);
                let fullscreen = tracker.fullscreen(overlay.monitor.bounds);
                let nominal = config
                    .sections_for(b.width as f64 / scale, b.height as f64 / scale)
                    .map_err(|e| windows_error(e.to_string()))?;
                let old_depths = section_depths[i].clone();
                let mut section_moving = false;
                for (depth, section) in section_depths[i].iter_mut().zip(&nominal) {
                    let target = section.push_target(
                        b.width as f64 / scale,
                        b.height as f64 / scale,
                        &windows,
                        config.frame.section_push_margin,
                    );
                    *depth =
                        awl_core::ease_depth(*depth, target, dt, config.frame.push_factor_60hz);
                    section_moving |= *depth != target;
                }
                motion_active |= section_moving;
                if signatures[i] == (windows.clone(), opaque.clone(), fullscreen)
                    && old_depths == section_depths[i]
                    && !region_conservative[i]
                {
                    continue;
                }
                if fullscreen {
                    overlay.hide();
                    signatures[i] = (windows, opaque, true);
                    let _ = writeln!(
                        log,
                        "fullscreen_yield monitor={i} presents_suppressed=true input_suppressed=true"
                    );
                    continue;
                }
                let start = std::time::Instant::now();
                let cpu_start = awl_platform::process_cpu_100ns()?;
                let field = BorderField::new(
                    b.width as f64 / scale,
                    b.height as f64 / scale,
                    config
                        .border_spec(b.width as f64 / scale, b.height as f64 / scale)
                        .map_err(|e| windows_error(e.to_string()))?,
                )
                .and_then(|f| f.with_sections(nominal, config.frame.merge_blend_radius))
                .and_then(|f| f.with_section_depths(&section_depths[i]))
                .and_then(|f| f.with_windows(windows.clone(), spec))
                .map(BorderField::with_straight_edge_guard)
                .and_then(|f| {
                    f.without_rects(
                        opaque
                            .iter()
                            .enumerate()
                            .map(|(j, r)| WindowBite {
                                creation_id: j as u64,
                                x0: r.x as f64 / scale,
                                y0: r.y as f64 / scale,
                                x1: r.right() as f64 / scale,
                                y1: r.bottom() as f64 / scale,
                            })
                            .collect(),
                    )
                })
                .map_err(|e| windows_error(e.into()))?;
                let profiling = std::env::var_os("AWL_PROFILE_CONTOURS").is_some();
                if profiling {
                    awl_core::profile_start();
                }
                let frame =
                    FrameGeometry::from_field_cached(b, overlay.dpi, &field, &mut caches[i])
                        .map_err(|e| windows_error(e.into()))?;
                let profile = if profiling {
                    Some(awl_core::profile_finish())
                } else {
                    None
                };
                if frame.polygons == frames[i].polygons
                    && frame.labels == frames[i].labels
                    && opaque == signatures[i].1
                    && !signatures[i].2
                    && !region_conservative[i]
                {
                    signatures[i] = (windows, opaque, false);
                    let _ = writeln!(
                        log,
                        "geometry_unchanged monitor={i} rebuilt_tiles={} presents={} commits={}",
                        caches[i].rebuilt_tiles, renderer.presents, renderer.commits
                    );
                    continue;
                }
                let (build, install) = if section_moving {
                    overlay.apply_motion_region(&motion_regions[i], &opaque)?
                } else {
                    overlay.apply_region_excluding(&frame, &opaque)?
                };
                region_conservative[i] = section_moving;

                let color = config.color().map_err(|e| windows_error(e.to_string()))?;
                if let Some(scene) = &scenes[i] {
                    renderer.redraw(scene, &frame, color)?;
                } else {
                    scenes[i] = Some(renderer.attach(overlay.hwnd, &frame, color)?);
                }
                if let Some(p) = profile {
                    let _ = writeln!(
                        log,
                        "profile monitor={i} field_ns={} extraction_ns={} polygon_ns={} field_calls={} d2d_path_ns={} draw_submission_ns={} present_wait_ns={} region_build_us={build} region_install_us={install} contour_total_us={}",
                        p.field_ns,
                        p.extraction_ns,
                        p.polygon_ns,
                        p.calls,
                        renderer.last_path_ns,
                        renderer.last_draw_ns,
                        renderer.last_present_wait_ns,
                        frame.contour_micros
                    );
                }
                let cpu_ns = (awl_platform::process_cpu_100ns()?.saturating_sub(cpu_start)) * 100;
                let work_ns = start
                    .elapsed()
                    .as_nanos()
                    .saturating_sub(renderer.last_present_wait_ns);
                let _ = writeln!(
                    log,
                    "work monitor={i} wall_cpu_work_ns={work_ns} aggregate_process_cpu_ns={cpu_ns} present_wait_ns={} d2d_path_ns={} draw_submission_ns={} conservative_region={section_moving}",
                    renderer.last_present_wait_ns, renderer.last_path_ns, renderer.last_draw_ns
                );
                overlay.show();
                generation += 1;
                let _ = writeln!(
                    log,
                    "generation={generation} monitor={i} events={} windows={} opaque={} contour_us={} region_build_us={build} region_install_us={install} total_us={} rebuilt_tiles={} presents={} commits={} enumerations={}",
                    events.len(),
                    windows.len(),
                    opaque.len(),
                    frame.contour_micros,
                    start.elapsed().as_micros(),
                    caches[i].rebuilt_tiles,
                    renderer.presents,
                    renderer.commits,
                    tracker.enumerations
                );
                let _ = writeln!(
                    log,
                    "section_motion monitor={i} dt_ms={} depths={:?} active={motion_active}",
                    dt * 1000.,
                    section_depths[i]
                );
                frames[i] = frame;
                signatures[i] = (windows, opaque, false);
            }
            let _ = log.flush();
            Ok(motion_active)
        })?;
    }
    writeln!(
        log,
        "captured_native_border_clicks={:?}",
        awl_platform::captured_clicks()
    )?;
    writeln!(
        log,
        "exit presents={} commits={} enumerations={} generations={generation}",
        renderer.presents, renderer.commits, tracker.enumerations
    )?;
    drop(hooks);
    // Drop composition content before its target HWNDs, while COM apartment is live.
    drop(scenes);
    drop(overlays);
    Ok(())
}

fn windows_error(message: String) -> awl_platform::NativeError {
    awl_platform::native_error(message)
}

fn main() {
    let options = match options() {
        Ok(value) => value,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };
    if options.quit {
        if let Err(error) = awl_platform::request_shutdown() {
            eprintln!("shutdown: {error}");
            std::process::exit(1);
        }
        return;
    }
    if let Some(parent) = options
        .log
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        eprintln!("log directory: {error}");
        std::process::exit(2);
    }
    let mut log = match File::create(&options.log) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("log: {error}");
            std::process::exit(2);
        }
    };
    if let Err(error) = run(options, &mut log) {
        let _ = writeln!(log, "FAILED {error}");
        let _ = log.flush();
        std::process::exit(1);
    }
}
