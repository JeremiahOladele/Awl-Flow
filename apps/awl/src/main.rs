#![windows_subsystem = "windows"]

mod dock;

use awl_config::Config;
use awl_core::{BorderField, ContourCache, FrameGeometry, Rect, WindowBite, WindowSpec};
use awl_platform::{Apartment, Overlay, QuitHotkey};
use awl_render::Renderer;
use std::{error::Error, fs::File, io::Write, path::PathBuf};

const DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED: i32 = 0x88980800u32 as i32;

struct Options {
    config: Option<PathBuf>,
    log: PathBuf,
    diagnose: bool,
    quit: bool,
    quit_pid: Option<u32>,
    export: Option<PathBuf>,
    gpu_export: bool,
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
        quit_pid: None,
        export: None,
        gpu_export: false,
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
            "--quit-pid" => {
                result.quit = true;
                result.quit_pid = Some(args.next().ok_or("--quit-pid needs a PID")?.parse()?);
            }
            "--export" => {
                result.export = Some(args.next().ok_or("--export needs raw BGRA path")?.into())
            }
            "--gpu-export" => result.gpu_export = true,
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

fn startup<T>(
    call: &str,
    result: Result<T, awl_platform::NativeError>,
) -> Result<T, Box<dyn Error>> {
    result.map_err(|error| format!("startup call={call} error={error}").into())
}

fn run(options: Options, log: &mut File) -> Result<(), Box<dyn Error>> {
    let config = Config::load(options.config.as_deref())?;
    writeln!(
        log,
        "Awl-Rust-Dev v0.0.0 checkpoint=B3 pid={} config={:?} settings={config:?}",
        std::process::id(),
        options.config
    )?;
    let _apartment = startup("Apartment::new()", Apartment::new())?;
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
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| format!("startup call=Overlay::new error={error}"))?;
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
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| format!("startup call=Overlay::new error={error}"))?;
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
        let renderer = startup("Renderer::new()", Renderer::new())?;
        if options.gpu_export {
            let snapshot = field.shader_snapshot(frame.outer, options.dpi)?;
            renderer.export_shader_frame(&frame, &snapshot, config.color()?, path)?;
        } else {
            renderer.export_frame(&frame, config.color()?, path)?;
        }
        writeln!(
            log,
            "raster_scale={} gpu_export={} shared_strip_scratch_bytes={}",
            if options.gpu_export { 1 } else { 2 },
            options.gpu_export,
            renderer.raster_scratch_bytes(),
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
    startup(
        "awl_platform::register_class()",
        awl_platform::register_class(),
    )?;
    let _hotkey = startup("QuitHotkey::new()", QuitHotkey::new())?;
    let monitors = startup("awl_platform::monitors()", awl_platform::monitors())?;
    writeln!(
        log,
        "monitors={} no_taskbar_mutation=true reservation=false topology_hot_reload=false",
        monitors.len()
    )?;
    let mut renderer = Renderer::new()?;
    let mut overlays = monitors
        .into_iter()
        .map(Overlay::new)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("startup call=Overlay::new error={error}"))?;
    let mut hooks = startup(
        "awl_platform::tracking::Hooks::subscribe(overlays[0].hwnd)",
        awl_platform::tracking::Hooks::subscribe(overlays[0].hwnd),
    )?;
    let mut tracker = awl_platform::tracking::Tracker::new();
    startup("tracker.enumerate(false)", tracker.enumerate(false))?;
    startup(
        "awl_platform::reconcile_startup_messages()",
        awl_platform::reconcile_startup_messages(),
    )?;
    let (startup_events, startup_lost) = hooks.take();
    for note in startup(
        "tracker.update(&startup_events, startup_lost)",
        tracker.update(&startup_events, startup_lost),
    )? {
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
    let mut dock = if config
        .sections
        .iter()
        .any(|s| s.id == "dock" && s.label.is_empty())
    {
        let dpi = overlays.iter().map(|o| o.dpi).max().unwrap_or(96);
        Some(dock::RunningDock::new(
            awl_platform::dock::Icons::new()?,
            dpi,
            config.color()?,
            config.dock_pins.clone(),
        ))
    } else {
        None
    };
    if let Some(dock) = &mut dock {
        dock.refresh(&tracker);
        renderer.dock_icons = dock.icons();
    }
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
    let mut fields = Vec::new();
    let mut dock_layouts = Vec::new();
    let mut exact_generation = 0u64;
    let mut exact_requested = vec![0u64; overlays.len()];
    let exact_regions = awl_platform::ExactRegionWorker::new(overlays[0].hwnd);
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
        let snapshot = field.shader_snapshot(b, overlay.dpi)?;
        dock_layouts.push(dock::layout(&snapshot, renderer.dock_icons.len()));
        let scene = if fullscreen {
            None
        } else if renderer.gpu_active() {
            Some(renderer.attach_field(overlay.hwnd, &frame, &snapshot, config.color()?)?)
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
        fields.push(field);
        scenes.push(scene);
        signatures.push((windows, opaque, fullscreen));
    }
    for note in tracker.unavailable.drain(..) {
        writeln!(log, "{note}")?;
    }
    writeln!(
        log,
        "startup presents={} commits={} shared_strip_scratch_bytes={} gpu_active={} gpu_failure={:?} shader_compile=startup_system_d3dcompiler third_party_dll=false tracking=true taskbar_mutation=false reservation=false",
        renderer.presents,
        renderer.commits,
        renderer.raster_scratch_bytes(),
        renderer.gpu_active(),
        renderer.gpu_failure()
    )?;
    let initial_texture_bytes: u64 = scenes
        .iter()
        .flatten()
        .map(|scene| scene.pixel_buffer_bytes + scene.label_texture_bytes)
        .sum();
    writeln!(
        log,
        "memory startup_bounded_texture_bytes={initial_texture_bytes} adapter_video_memory={:?} adapter_scope=system_wide_not_process",
        renderer.video_memory_snapshot().ok()
    )?;
    log.flush()?;
    let mut generation = 0u64;
    if !options.diagnose {
        awl_platform::message_loop_motion(|| {
            for (hwnd, x, y) in awl_platform::take_dock_clicks() {
                let Some(index) = overlays
                    .iter()
                    .position(|overlay| overlay.hwnd.0 as usize == hwnd)
                else {
                    continue;
                };
                let scale = f64::from(overlays[index].dpi) / 96.;
                if !signatures[index].2
                    && fields[index]
                        .dock_contains((f64::from(x) + 0.5) / scale, (f64::from(y) + 0.5) / scale)
                    && let Some(dock) = &dock
                    && let Some(slot) = dock_layouts[index]
                        .as_ref()
                        .and_then(|layout| layout.slot_at(x as f32 + 0.5, y as f32 + 0.5))
                    && let Some(accepted) = dock.click(slot, &tracker)
                {
                    let _ = writeln!(log, "dock_click slot={slot} accepted={accepted}");
                }
            }
            let (events, lost) = hooks.take();
            let mut completion_activity = false;
            while let Some(completion) = exact_regions.try_recv() {
                completion_activity = true;
                match completion {
                    awl_platform::ExactRegionCompletion::Ready(prepared) => {
                        if prepared.is_current(
                            &exact_requested,
                            motion_active || tracker.move_size_active(),
                        ) {
                            let monitor = prepared.monitor;
                            let generation = prepared.generation;
                            let contour_micros = prepared.contour_micros;
                            let build_micros = prepared.build_micros;
                            let original_vertices = prepared.original_vertices;
                            let simplified_vertices = prepared.simplified_vertices;
                            let fallback = prepared.simplification_fallback;
                            let install =
                                overlays[monitor].install_prepared_region(prepared.region)?;
                            region_conservative[monitor] = false;
                            let _ = writeln!(
                                log,
                                "exact_region monitor={monitor} generation={generation} contour_us={contour_micros} build_us={build_micros} install_us={install} original_vertices={original_vertices} simplified_vertices={simplified_vertices} simplification_tolerance_px=0.25 fallback={fallback} latest=true"
                            );
                        } else {
                            let _ = writeln!(
                                log,
                                "exact_region_stale_or_moving monitor={} generation={} requested={} section_motion={} window_motion={} discarded=true",
                                prepared.monitor,
                                prepared.generation,
                                exact_requested.get(prepared.monitor).copied().unwrap_or(0),
                                motion_active,
                                tracker.move_size_active()
                            );
                        }
                    }
                    awl_platform::ExactRegionCompletion::Failed(failure) => {
                        let _ = writeln!(
                            log,
                            "exact_region_failed monitor={} generation={} message={:?}",
                            failure.monitor, failure.generation, failure.message
                        );
                    }
                }
            }
            let icons_ready = dock.as_ref().is_some_and(|dock| dock.has_completion());
            if events.is_empty() && !lost && !motion_active && !completion_activity && !icons_ready
            {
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
            let dock_changed = dock.as_mut().is_some_and(|dock| dock.refresh(&tracker));
            if dock_changed {
                renderer.dock_icons = dock.as_ref().unwrap().icons();
            }
            for i in 0..overlays.len() {
                let scale = overlays[i].dpi as f64 / 96.;
                let b = overlays[i].frame_bounds();
                let windows = tracker.influences(
                    overlays[i].monitor.bounds,
                    overlays[i].dpi,
                    config.frame.yield_to_taskbar,
                    influence,
                );
                let opaque = tracker.opaque_rects(overlays[i].monitor.bounds);
                let fullscreen = tracker.fullscreen(overlays[i].monitor.bounds);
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
                if !dock_changed
                    && signatures[i] == (windows.clone(), opaque.clone(), fullscreen)
                    && old_depths == section_depths[i]
                    && !region_conservative[i]
                {
                    continue;
                }
                if fullscreen {
                    overlays[i].hide();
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
                let color = config.color().map_err(|e| windows_error(e.to_string()))?;
                fields[i] = field.clone();
                if dock.is_some() {
                    let snapshot = field
                        .shader_snapshot(b, overlays[i].dpi)
                        .map_err(|e| windows_error(e.into()))?;
                    dock_layouts[i] = dock::layout(&snapshot, renderer.dock_icons.len());
                }
                let mut build = 0u128;
                let mut install = 0u128;
                let mut contour_micros = 0u128;
                let mut rebuilt_tiles = 0usize;
                let mut profile = None;
                if renderer.gpu_active() {
                    // One exact-region worker stays below normal priority while
                    // either finite section motion or an interactive window drag
                    // is active. It returns to normal at settle.
                    exact_regions.set_motion_active(section_moving || tracker.move_size_active());
                    if !region_conservative[i] {
                        (build, install) =
                            overlays[i].apply_motion_region(&motion_regions[i], &opaque)?;
                    }
                    region_conservative[i] = true;
                    exact_generation += 1;
                    exact_requested[i] = exact_generation;
                    exact_regions.submit(
                        i,
                        exact_generation,
                        b,
                        overlays[i].dpi,
                        field.clone(),
                        opaque.clone(),
                    );
                    let snapshot = field
                        .shader_snapshot(b, overlays[i].dpi)
                        .map_err(|e| windows_error(e.into()))?;
                    let render = if let Some(scene) = &scenes[i] {
                        renderer.redraw_field(scene, &snapshot, color)
                    } else {
                        renderer
                            .attach_field(overlays[i].hwnd, &frames[i], &snapshot, color)
                            .map(|scene| scenes[i] = Some(scene))
                    };
                    if let Err(error) = render {
                        if !Renderer::is_device_loss(&error) {
                            return Err(error);
                        }
                        let simulated = std::env::var_os("AWL_TEST_DEVICE_LOSS_ONCE").is_some()
                            || std::env::var_os("AWL_TEST_DEVICE_LOSS_TRIALS").is_some();
                        let handles_before = awl_platform::process_handle_count();
                        let _ = writeln!(
                            log,
                            "device_loss code={:?} simulated={} handles_before={}",
                            error.code(),
                            simulated,
                            handles_before
                        );
                        renderer.report_live_objects();

                        // 1. Release all scenes on the old renderer before dropping it
                        for s in scenes.drain(..).flatten() {
                            renderer.release_scene(s);
                        }
                        renderer.purge_caches();

                        // 2. CPU fallback during the loss window
                        let cpu_renderer = Renderer::new_cpu()?;
                        let old_renderer = std::mem::replace(&mut renderer, cpu_renderer);
                        renderer.dock_icons = dock
                            .as_ref()
                            .map_or_else(Vec::new, dock::RunningDock::icons);
                        drop(old_renderer);
                        let handles_intermediate = awl_platform::process_handle_count();

                        let mut cpu_scenes = Vec::with_capacity(overlays.len());
                        let mut cpu_frames = Vec::with_capacity(overlays.len());
                        for j in 0..overlays.len() {
                            let replacement_frame = FrameGeometry::from_field(
                                overlays[j].frame_bounds(),
                                overlays[j].dpi,
                                &fields[j],
                            )
                            .map_err(|e| windows_error(e.into()))?;

                            let scene = match renderer.attach(
                                overlays[j].hwnd,
                                &replacement_frame,
                                color,
                            ) {
                                Ok(s) => s,
                                Err(e)
                                    if e.code().0 == DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED =>
                                {
                                    let _ = writeln!(
                                        log,
                                        "target release blocked by leaked holder, recreating overlay HWND for monitor {:?}",
                                        overlays[j].monitor
                                    );
                                    let old_hwnd = overlays[j].hwnd;
                                    overlays[j] = Overlay::new(overlays[j].monitor.clone())?;
                                    let _ = writeln!(
                                        log,
                                        "recreated overlay old_hwnd={:?} new_hwnd={:?}",
                                        old_hwnd, overlays[j].hwnd
                                    );
                                    if j == 0 {
                                        exact_regions.set_wake_hwnd(overlays[j].hwnd);
                                        hooks.update_target(overlays[j].hwnd);
                                    }
                                    overlays[j].show();
                                    renderer.attach(overlays[j].hwnd, &replacement_frame, color)?
                                }
                                Err(e) => return Err(e),
                            };
                            overlays[j].apply_region(&replacement_frame)?;
                            cpu_scenes.push(Some(scene));
                            cpu_frames.push(replacement_frame);
                            exact_generation += 1;
                            exact_requested[j] = exact_generation;
                            region_conservative[j] = false;
                        }
                        let handles_cpu = awl_platform::process_handle_count();
                        let _ = writeln!(
                            log,
                            "device_loss_cpu_fallback handles_before={} handles_intermediate={} handles_cpu={}",
                            handles_before, handles_intermediate, handles_cpu
                        );

                        // 3. Re-probe GPU (CPU fallback used only during loss window)
                        match Renderer::new() {
                            Ok(gpu_renderer) if gpu_renderer.gpu_active() => {
                                for s in cpu_scenes.drain(..).flatten() {
                                    renderer.release_scene(s);
                                }
                                renderer.purge_caches();
                                let old_cpu = std::mem::replace(&mut renderer, gpu_renderer);
                                drop(old_cpu);
                                renderer.dock_icons = dock
                                    .as_ref()
                                    .map_or_else(Vec::new, dock::RunningDock::icons);

                                let mut gpu_scenes = Vec::with_capacity(overlays.len());
                                for j in 0..overlays.len() {
                                    let snapshot = fields[j]
                                        .shader_snapshot(
                                            overlays[j].frame_bounds(),
                                            overlays[j].dpi,
                                        )
                                        .map_err(|e| windows_error(e.into()))?;
                                    let scene = match renderer.attach_field(
                                        overlays[j].hwnd,
                                        &cpu_frames[j],
                                        &snapshot,
                                        color,
                                    ) {
                                        Ok(s) => s,
                                        Err(e)
                                            if e.code().0
                                                == DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED =>
                                        {
                                            let _ = writeln!(
                                                log,
                                                "gpu target release blocked, recreating overlay HWND for monitor {:?}",
                                                overlays[j].monitor
                                            );
                                            let old_hwnd = overlays[j].hwnd;
                                            overlays[j] =
                                                Overlay::new(overlays[j].monitor.clone())?;
                                            let _ = writeln!(
                                                log,
                                                "recreated overlay old_hwnd={:?} new_hwnd={:?}",
                                                old_hwnd, overlays[j].hwnd
                                            );
                                            if j == 0 {
                                                exact_regions.set_wake_hwnd(overlays[j].hwnd);
                                                hooks.update_target(overlays[j].hwnd);
                                            }
                                            overlays[j].show();
                                            renderer.attach_field(
                                                overlays[j].hwnd,
                                                &cpu_frames[j],
                                                &snapshot,
                                                color,
                                            )?
                                        }
                                        Err(e) => return Err(e),
                                    };
                                    gpu_scenes.push(Some(scene));
                                }
                                scenes = gpu_scenes;
                                frames = cpu_frames;
                                let handles_after = awl_platform::process_handle_count();
                                let _ = writeln!(
                                    log,
                                    "device_recovery gpu_active=true handles_before={} handles_intermediate={} handles_after={} handle_delta={}",
                                    handles_before,
                                    handles_intermediate,
                                    handles_after,
                                    handles_after as i64 - handles_before as i64
                                );
                            }
                            _ => {
                                scenes = cpu_scenes;
                                frames = cpu_frames;
                                let handles_after = awl_platform::process_handle_count();
                                let _ = writeln!(
                                    log,
                                    "device_recovery gpu_active=false handles_before={} handles_intermediate={} handles_after={} handle_delta={}",
                                    handles_before,
                                    handles_intermediate,
                                    handles_after,
                                    handles_after as i64 - handles_before as i64
                                );
                            }
                        }
                    }
                } else {
                    let profiling = std::env::var_os("AWL_PROFILE_CONTOURS").is_some();
                    if profiling {
                        awl_core::profile_start();
                    }
                    let frame = FrameGeometry::from_field_cached(
                        b,
                        overlays[i].dpi,
                        &field,
                        &mut caches[i],
                    )
                    .map_err(|e| windows_error(e.into()))?;
                    profile = profiling.then(awl_core::profile_finish);
                    contour_micros = frame.contour_micros;
                    rebuilt_tiles = caches[i].rebuilt_tiles;
                    if !dock_changed
                        && frame.polygons == frames[i].polygons
                        && frame.labels == frames[i].labels
                        && opaque == signatures[i].1
                        && !signatures[i].2
                        && !region_conservative[i]
                    {
                        signatures[i] = (windows, opaque, false);
                        continue;
                    }
                    (build, install) = if section_moving {
                        overlays[i].apply_motion_region(&motion_regions[i], &opaque)?
                    } else {
                        overlays[i].apply_region_excluding(&frame, &opaque)?
                    };
                    region_conservative[i] = section_moving;
                    if let Some(scene) = &scenes[i] {
                        renderer.redraw(scene, &frame, color)?;
                    } else {
                        scenes[i] = Some(renderer.attach(overlays[i].hwnd, &frame, color)?);
                    }
                    frames[i] = frame;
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
                        contour_micros
                    );
                }
                let cpu_ns = (awl_platform::process_cpu_100ns()?.saturating_sub(cpu_start)) * 100;
                let work_ns = start
                    .elapsed()
                    .as_nanos()
                    .saturating_sub(renderer.last_present_wait_ns);
                let _ = writeln!(
                    log,
                    "work monitor={i} wall_cpu_work_ns={work_ns} aggregate_process_cpu_ns={cpu_ns} present_wait_ns={} d2d_path_ns={} draw_submission_ns={} gpu_ns={:?} conservative_region={} renderer_gpu={}",
                    renderer.last_present_wait_ns,
                    renderer.last_path_ns,
                    renderer.last_draw_ns,
                    renderer.last_gpu_ns,
                    region_conservative[i],
                    renderer.gpu_active()
                );
                for (chain, stats) in renderer.last_frame_statistics.iter().enumerate() {
                    let _ = writeln!(log, "frame_stats monitor={i} chain={chain} stats={stats:?}");
                }
                overlays[i].show();
                generation += 1;
                let _ = writeln!(
                    log,
                    "generation={generation} monitor={i} events={} windows={} opaque={} contour_us={} region_build_us={build} region_install_us={install} total_us={} rebuilt_tiles={} presents={} commits={} enumerations={}",
                    events.len(),
                    windows.len(),
                    opaque.len(),
                    contour_micros,
                    start.elapsed().as_micros(),
                    rebuilt_tiles,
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
    writeln!(
        log,
        "memory exit_adapter_video_memory={:?} adapter_scope=system_wide_not_process",
        renderer.video_memory_snapshot().ok()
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
        if let Err(error) = awl_platform::request_shutdown_for(options.quit_pid) {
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
