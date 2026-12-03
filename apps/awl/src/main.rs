#![windows_subsystem = "windows"]

#[cfg(test)]
mod animation_lag_tests;
mod app_search;
#[cfg(test)]
mod app_search_tests;
#[cfg(test)]
mod auto_hide_tests;
mod background;
mod capture;
mod dock;
mod drag_summary;
#[cfg(test)]
mod favorite_dock_tests;
mod hover_detail;
#[cfg(test)]
mod hover_review_tests;
#[cfg(test)]
mod pinned_power_tests;
mod power_section;
mod search_descriptions;
mod search_preferences;
mod settings;
mod shell_geometry;
mod system_drawer;
#[cfg(test)]
mod system_drawer_native_tests;
mod updater;
mod wallpaper_blur;
#[cfg(test)]
mod wallpaper_blur_tests;
mod wallpaper_library;
mod wallpaper_replay;
mod wallpaper_switch;
mod wallpaper_theme;

use awl_config::Config;
use awl_core::{BorderField, ContourCache, FrameGeometry, Rect, WindowBite, WindowSpec};
use awl_platform::{Apartment, Overlay, QuitHotkey};
use awl_render::Renderer;
use std::{error::Error, fs::File, io::Write, path::PathBuf};

const DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED: i32 = 0x88980800u32 as i32;

fn home_layout(
    config: &Config,
    state: &awl_core::home_dock::Groups,
    bounds: Rect,
    dpi: u32,
    categories: &[awl_core::home_dock::Category],
) -> Option<awl_core::home_dock::Layout> {
    if !config.home_dock {
        return None;
    }
    let scale = dpi as f32 / 96.;
    let ui_scale = 0.8;
    let mut state = state.clone();
    state.status_enabled = true;
    state.viewport_width = Some(bounds.width as f32 / (scale * ui_scale));
    state.background_enabled = true;
    state.clock_disabled = !config.clock_enabled
        || bounds.height as f32 / scale < awl_core::home_dock::CLOCK_MIN_HEIGHT;
    state
        .layout(
            config
                .frame
                .border_left_thickness
                .unwrap_or(config.frame.border_thickness) as f32
                / ui_scale,
            bounds.height as f32 / (scale * ui_scale),
            scale * ui_scale,
            categories,
        )
        .map(|mut layout| {
            if let Some(r) = &mut layout.logo {
                let pad = (r[2] - r[0]) * 0.125;
                r[0] -= pad;
                r[1] -= pad;
                r[2] += pad;
                r[3] += pad;
            }
            layout
        })
}
/// The runner's sounds, synthesized once and kept for the process
/// (PlaySound reads them asynchronously).
fn runner_sound(sound: awl_core::runner::Sound) -> &'static [u8] {
    use awl_core::runner::{Sound, wav};
    static JUMP: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    static LEVEL: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    match sound {
        Sound::Jump => JUMP.get_or_init(|| wav(Sound::Jump)),
        Sound::Level => LEVEL.get_or_init(|| wav(Sound::Level)),
    }
}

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
    switch_wallpaper: Option<PathBuf>,
    /// The switch target is a still image for the Windows wallpaper.
    local: bool,
    monitor: usize,
    /// Started by Windows at sign-in (the Run value): the update prompt may
    /// show (AWL_100.md).
    autostart: bool,
}
fn options() -> Result<Options, Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let mut log_explicit = false;
    let mut result = Options {
        config: None,
        log: PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is unavailable")?)
            .join(awl_core::product::DATA_DIR)
            .join("logs/b2.log"),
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
        switch_wallpaper: None,
        local: false,
        autostart: false,
        monitor: 0,
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--switch-wallpaper" => {
                result.switch_wallpaper = Some(
                    args.next()
                        .ok_or("--switch-wallpaper needs a project or media path")?
                        .into(),
                )
            }
            "--local" => result.local = true,
            "--monitor" => {
                result.monitor = args.next().ok_or("--monitor needs an index")?.parse()?
            }
            "--config" => result.config = Some(args.next().ok_or("--config needs a path")?.into()),
            "--log" => {
                result.log = args.next().ok_or("--log needs a path")?.into();
                log_explicit = true;
            }
            "--diagnose" => result.diagnose = true,
            "--quit" => result.quit = true,
            "--autostart" => result.autostart = true,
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
    if result.switch_wallpaper.is_some() && !log_explicit {
        result
            .log
            .set_file_name(format!("wallpaper-switch-{}.log", std::process::id()));
    }
    Ok(result)
}

/// An installed copy (AWL_100.md) keeps `config` next to the exe.
fn installed_config() -> Option<PathBuf> {
    let dir = std::env::current_exe().ok()?.parent()?.join("config");
    dir.join("app-descriptions.json").is_file().then_some(dir)
}

fn startup<T>(
    call: &str,
    result: Result<T, awl_platform::NativeError>,
) -> Result<T, Box<dyn Error>> {
    result.map_err(|error| format!("startup call={call} error={error}").into())
}

/// A live input result is installed only if it is newer than the last live
/// install and not older than the last synchronous/settled request.
fn accept_live(generation: u64, floor: u64, installed: u64) -> bool {
    generation >= floor && generation > installed
}
/// Edge-contact changes invalidate pending settle jobs but install nothing, so
/// they must NOT raise the live floor: doing so discarded the final live input
/// of an edge-opened panel and left the old (small) window region clipping it.
fn invalidate_pending_exact(requested: &mut [u64], generation: &mut u64) {
    for r in requested {
        *generation += 1;
        *r = *generation;
    }
}
fn run(options: Options, log: &mut File) -> Result<(), Box<dyn Error>> {
    if let Some(path) = &options.switch_wallpaper {
        return wallpaper_switch::run(path, options.monitor, options.local, log);
    }
    let config = Config::load(options.config.as_deref())?;
    writeln!(
        log,
        "{} v{} pid={} config={:?} settings={config:?}",
        awl_core::product::NAME,
        env!("CARGO_PKG_VERSION"),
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
                        piece_index: 0,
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
                        piece_index: 0,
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
        let mut renderer = startup("Renderer::new()", Renderer::new())?;
        renderer.frame_underlay = config.theme.frame_underlay;
        renderer.border_opacity = if config.home_dock {
            config.theme.wallpaper_blur.tint_opacity
        } else {
            1.
        };
        renderer.section_tint = config.theme.wallpaper_blur.section_tint_opacity;
        renderer.home_dock =
            home_layout(&config, &Default::default(), frame.outer, options.dpi, &[]);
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
    let logo_pixels =
        awl_platform::image::decode(include_bytes!("../../../assets/awl-mark.png"), 48, 48)?;
    renderer.logo = Some(awl_render::DockIcon {
        pixels: logo_pixels.into(),
        size: 48,
        active: false,
        running: false,
    });
    renderer.reveal = if options.diagnose { 1. } else { 0. };
    renderer.frame_underlay = config.theme.frame_underlay;
    renderer.border_opacity = if config.home_dock {
        config.theme.wallpaper_blur.tint_opacity
    } else {
        1.
    };
    renderer.section_tint = config.theme.wallpaper_blur.section_tint_opacity;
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
    let mut dock = if config.home_dock
        || config
            .sections
            .iter()
            .any(|s| s.id == "dock" && s.label.is_empty())
    {
        let dpi = overlays.iter().map(|o| o.dpi).max().unwrap_or(96);
        Some(dock::RunningDock::new(
            awl_platform::dock::Icons::new()?,
            dpi,
            config.color()?,
            if config.home_dock {
                Vec::new()
            } else {
                config.dock_pins.clone()
            },
        ))
    } else {
        None
    };
    if let Some(dock) = &mut dock {
        if config.home_dock {
            dock.enable_taskbar_pins()?;
        }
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
    let mut motion_active = true;
    let mut motion_regions = Vec::new();
    let mut region_conservative = Vec::new();
    let mut fields = Vec::new();
    let mut dock_layouts = Vec::new();
    let mut drags = Vec::new();
    let mut drag_regions = Vec::new();
    let mut drag_summaries: Vec<Option<drag_summary::Summary>> = Vec::new();
    let mut backgrounds: Vec<background::Background> = (0..overlays.len())
        .map(|_| background::Background::new())
        .collect::<Result<_, _>>()?;
    let mut monitor_themes = vec![awl_core::theme::Theme::default(); overlays.len()];
    let mut theme_motions = vec![awl_core::theme::Transition::default(); overlays.len()];
    let mut shape_reveals = vec![None; overlays.len()];
    let mut shape_from = vec![awl_core::theme::Theme::default(); overlays.len()];
    let mut shape_progress = vec![0f32; overlays.len()];
    let blur_settings = config.theme.wallpaper_blur.clone();
    // Snapshot frost is possible with this config; it runs only while Awl is
    // hidden from capture (Config view, SEARCH_CONFIG.md), set below.
    let frost_capable =
        blur_settings.enabled && blur_settings.source == awl_config::FrostSource::Snapshot;
    let blur_worker = if blur_settings.enabled {
        Some(wallpaper_blur::Worker::with_engine(
            overlays
                .iter()
                .map(|o| (o.monitor.clone(), o.dpi))
                .collect(),
            blur_settings.blur_radius,
            frost_capable,
        )?)
    } else {
        None
    };
    // Snapshot frost (owner, 2026-12-02): one planner per monitor decides when
    // the screen snapshot is stale; only window or wallpaper changes count.
    let mut frost_plans: Vec<awl_core::frost_snapshot::Planner<shell_geometry::FrostKey>> =
        (0..overlays.len()).map(|_| Default::default()).collect();
    let mut frost_opening = vec![false; overlays.len()];
    let mut blurred_wallpapers: Vec<Option<wallpaper_blur::Texture>> = vec![None; overlays.len()];
    // A local switch target's blurred backdrop, shown inside the reveal shape.
    let mut next_wallpapers: Vec<Option<wallpaper_blur::Texture>> = vec![None; overlays.len()];
    let wallpaper_worker = if config.theme.wallpaper && !options.diagnose {
        Some(wallpaper_theme::Worker::new(
            overlays.iter().map(|o| o.monitor.clone()).collect(),
        )?)
    } else {
        None
    };
    let mut logo_vibrations: Vec<awl_core::refresh::Vibration> =
        (0..overlays.len()).map(|_| Default::default()).collect();
    let mut refresh_clicks: Vec<awl_core::refresh::TripleClick> =
        (0..overlays.len()).map(|_| Default::default()).collect();
    let mut home_states = vec![awl_core::home_dock::Groups::default(); overlays.len()];
    let mut home_categories = dock
        .as_ref()
        .map_or_else(Vec::new, dock::RunningDock::categories);
    let mut home_pointer: Vec<Option<[f32; 2]>> = vec![None; overlays.len()];
    let mut home_motions: Vec<awl_core::ui_motion::DockMotion> =
        (0..overlays.len()).map(|_| Default::default()).collect();
    let mut home_views: Vec<Option<awl_core::home_dock::Layout>> = vec![None; overlays.len()];
    let description_path = options
        .config
        .as_deref()
        .and_then(|p| p.parent())
        .map(std::path::Path::to_path_buf)
        .or_else(installed_config)
        .unwrap_or_else(|| "config".into())
        .join("app-descriptions.json");
    // AWL_FLOW_RENAME.md: settings from the folder used before 0.8.0, once.
    if config.home_dock {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let copied = awl_core::product::carry_over(std::path::Path::new(&local));
            let _ = writeln!(log, "carry_over files={}", copied.len());
        }
    }
    let mut app_search =
        app_search::Search::with_descriptions(overlays.len(), config.home_dock, description_path)?;
    // Auto start (AWL_070.md): the user's Run key, with this run's exe,
    // config and log (made absolute; sign-in starts in another folder).
    if config.home_dock {
        if let (Ok(exe), Ok(cwd)) = (std::env::current_exe(), std::env::current_dir()) {
            let args: Vec<String> = std::env::args().skip(1).collect();
            app_search.set_autostart(
                Box::new(awl_platform::autostart::Registry),
                awl_platform::autostart::value_name(&exe),
                awl_platform::autostart::command(&exe, &args, &cwd),
            );
        }
        // AWL_100.md: Update Awl, and the sign-in prompt on an auto start.
        app_search.updates = Box::new(updater::GitHub::new(awl_platform::current_thread()));
        let _ = writeln!(log, "updates autostart={}", options.autostart);
        if options.autostart {
            let pid = std::process::id();
            updater::sign_in_check(move || {
                let _ = awl_platform::request_shutdown_for(Some(pid));
            });
        }
    }
    // Hide Awl from recordings: the saved choice, else on for snapshot frost.
    let mut hide_recordings = app_search.recording_default(frost_capable);
    let mut frost_snapshot = frost_capable && hide_recordings;
    for overlay in &overlays {
        exclude_from_capture(overlay, hide_recordings, log);
    }
    if let Some(worker) = blur_worker
        .as_ref()
        .filter(|_| frost_capable && !frost_snapshot)
    {
        worker.set_snapshots(false);
    }
    let _ = writeln!(
        log,
        "recording_hidden={hide_recordings} frost_snapshot={frost_snapshot}"
    );
    // Owner appearance (CONFIG_SLIDERS.md): saved values over the defaults.
    let appearance = app_search.appearance_default(config.theme.wallpaper_blur.tint_opacity);
    apply_appearance(&mut renderer, &appearance, &config);
    // Awl Capture (AWL_CAPTURE_SCREENSHOTS.md): Print Screen opens it when on.
    let print_screen = app_search.print_screen_default() && config.home_dock;
    awl_platform::app_search::set_print_screen(print_screen);
    writeln!(log, "print_screen_capture={print_screen}")?;
    let mut capture: Option<capture::Session> = None;
    awl_platform::edge_reveal::set_search_regions(if config.home_dock {
        overlays
            .iter()
            .map(|o| awl_core::app_search::trigger(o.monitor.bounds, o.dpi))
            .collect()
    } else {
        Vec::new()
    });
    let mut quick_panels: Vec<awl_core::quick_controls::Panel> =
        (0..overlays.len()).map(|_| Default::default()).collect();
    let mut quick_views: Vec<Option<awl_core::quick_controls::View>> = vec![None; overlays.len()];
    let quick_workers = overlays
        .iter()
        .map(|o| o.monitor.clone())
        .map(awl_platform::quick_controls::Worker::new)
        .collect::<Result<Vec<_>, _>>()?;
    let mut drawer_shared = system_drawer::Shared::load(system_drawer::Shared::default_path());
    // Outcome only; slot contents are enum IDs and never logged.
    writeln!(log, "system_drawer slots_load={:?}", drawer_shared.load)?;
    // Read-only; never prompts (NOTIFICATION_ACCESS.md).
    let notification_access = awl_platform::notification_access::status();
    drawer_shared.feed.set_access(notification_access);
    writeln!(log, "notification_access status={notification_access:?}")?;
    // With access, the first loop pass starts the list load (needs devices).
    let mut startup_list_load = true;
    let mut drawer_monitors: Vec<system_drawer::Monitor> =
        (0..overlays.len()).map(|_| Default::default()).collect();
    // Top-edge Performance panel (PERFORMANCE_PANEL.md): one per monitor,
    // one sampler that runs only while any panel is visible.
    let mut perf_panels: Vec<awl_core::performance::Panel> =
        (0..overlays.len()).map(|_| Default::default()).collect();
    let mut perf_views: Vec<Option<awl_core::performance::View>> = vec![None; overlays.len()];
    // Awl Capture's border section per monitor: its drawn view and its
    // placed rectangle (DIP), AWL_CAPTURE_ATTACHED.md.
    let mut capture_views: Vec<Option<awl_core::capture::View>> = vec![None; overlays.len()];
    let mut capture_rects: Vec<Option<[f64; 4]>> = vec![None; overlays.len()];
    let perf_worker = config
        .home_dock
        .then(|| awl_platform::performance::Worker::new().ok())
        .flatten();
    let mut perf_escape = vec![false; overlays.len()];
    let perf_border = config
        .frame
        .border_top_thickness
        .unwrap_or(config.frame.border_thickness);
    let mut drawer_views: Vec<Option<awl_core::system_panel::DrawerView>> =
        vec![None; overlays.len()];
    let mut quick_diagnostics: Vec<Option<(bool, bool, bool, bool, bool, bool)>> =
        vec![None; overlays.len()];
    let mut edge_reveals: Vec<awl_core::auto_hide::Reveal> =
        (0..overlays.len()).map(|_| Default::default()).collect();
    let mut opening = awl_core::ui_motion::Ease::spring(0., 0.24);
    opening.target(1.);

    let mut detail_close_pressed = vec![false; overlays.len()];
    let mut home_pressed: Vec<Option<(awl_core::home_dock::Hit, u64)>> = vec![None; overlays.len()];
    let mut holds: Vec<awl_core::hold::Hold> =
        (0..overlays.len()).map(|_| Default::default()).collect();
    let mut hold_ticks = vec![std::time::Instant::now(); overlays.len()];
    let mut power_focus = vec![None; overlays.len()];
    let status_watcher = if config.home_dock {
        Some(awl_platform::system_status::Watcher::new()?)
    } else {
        None
    };
    let mut status_values = awl_core::system_status::Snapshot::default();
    let mut clock_time = None;
    let mut clock_from: Option<awl_core::system_status::Clock> = None;
    let mut clock_roll = awl_core::ui_motion::Ease::new(1., awl_core::system_status::ROLL_SECONDS);
    let mut clock_timer = if config.home_dock
        && config.clock_enabled
        && !options.diagnose
        && overlays.iter().any(|o| {
            o.frame_bounds().height as f32 / (o.dpi as f32 / 96.)
                >= awl_core::home_dock::CLOCK_MIN_HEIGHT
        }) {
        Some(awl_platform::clock::ClockTimer::start(overlays[0].hwnd)?)
    } else {
        None
    };
    let usage_worker = awl_platform::usage::Worker::new()?;
    let mut previous_usage_targets = Vec::new();
    let hover_epoch = std::time::Instant::now();
    let mut details: Vec<hover_detail::Detail> =
        (0..overlays.len()).map(|_| Default::default()).collect();
    let mut input_geometry_keys: Vec<Option<(usize, Rect, Vec<Vec<awl_core::Point>>, Vec<Rect>)>> =
        vec![None; overlays.len()];
    let mut exact_generation = 0u64;
    let mut exact_requested = vec![0u64; overlays.len()];
    // Live input results older than this (any synchronous/settled request) or
    // than the last installed live result are never installed.
    let mut live_floor = vec![0u64; overlays.len()];
    let mut live_installed = vec![0u64; overlays.len()];
    let exact_regions = awl_platform::ExactRegionWorker::new(overlays[0].hwnd);
    let mut last_tick: std::time::Instant;
    for overlay in &overlays {
        let scale = overlay.dpi as f64 / 96.;
        let b = overlay.frame_bounds();
        let windows = shell_geometry::windows(
            &config,
            tracker.influences(
                overlay.monitor.bounds,
                overlay.dpi,
                config.frame.yield_to_taskbar,
                influence,
            ),
            b.width as f64 / scale,
            b.height as f64 / scale,
            [0.; 4],
        );
        let opaque = shell_geometry::opaque(
            &config,
            shell_geometry::covered(&tracker, overlay.monitor.bounds),
            overlay.dpi,
            b.width,
            b.height,
            [0.; 4],
        );
        let fullscreen = tracker.fullscreen(overlay.monitor.bounds);
        let mut nominal = hover_detail::sections(
            &config,
            b.width as f64 / scale,
            b.height as f64 / scale,
            &details[frames.len()],
        )?;
        system_drawer::reserve(
            &mut nominal,
            b.width as f64 / scale,
            b.height as f64 / scale,
            0.,
        );
        if config.home_dock {
            awl_core::performance::reserve(
                &mut nominal,
                b.width as f64 / scale,
                b.height as f64 / scale,
            );
            awl_core::capture::reserve(&mut nominal);
        }
        let mut reserve = nominal.clone();
        // The wallpaper picker widens search to both screen edges.
        if let Some(section) = reserve
            .iter_mut()
            .find(|s| s.id == awl_core::app_search::ID)
        {
            section.from = 0.;
            section.to = b.width as f64 / scale;
        }
        if config.home_dock {
            let index = reserve.len() - 2;
            reserve[index].from = 8.;
            reserve[index].to = b.height as f64 / scale - 8.;
        }
        let superset_field = BorderField::new(
            b.width as f64 / scale,
            b.height as f64 / scale,
            config.border_spec(b.width as f64 / scale, b.height as f64 / scale)?,
        )?
        .with_sections(reserve, config.frame.merge_blend_radius)?;
        let superset_frame = FrameGeometry::from_field(b, overlay.dpi, &superset_field)?;
        motion_regions.push(awl_platform::Region::for_frame(&superset_frame)?);
        region_conservative.push(false);
        let depths: Vec<f64> = nominal
            .iter()
            .map(|s| {
                if s.id == awl_core::home_dock::OVERFLOW_ID
                    || s.id == power_section::ID
                    || s.id == hover_detail::ID
                    || s.id == background::ID
                    || s.id == background::TITLE_ID
                    || s.id == awl_core::quick_controls::ID
                    || s.id == awl_core::quick_controls::DRAWER_ID
                    || s.id == awl_core::app_search::ID
                    || s.id == awl_core::performance::ID
                    || s.id == awl_core::capture::SECTION_ID
                {
                    return 0.;
                }
                s.push_target(
                    b.width as f64 / scale,
                    b.height as f64 / scale,
                    &windows,
                    config.frame.section_push_margin,
                )
            })
            .collect();
        drags.push(awl_core::drag::SectionDrag::new(nominal.len()));
        drag_regions.push(awl_platform::motion::MotionRegion::default());
        drag_summaries.push(None);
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
                    piece_index: 0,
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
        let index = frames.len();
        let target = home_layout(
            &config,
            &home_states[index],
            b,
            overlay.dpi,
            &home_categories,
        );
        home_views[index] = target.map(|l| home_motions[index].update(l, 0.).0);
        renderer.home_dock = home_views[index].clone();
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
    let edge_hook = if !options.diagnose {
        Some(startup(
            "SetWindowsHookExW(WH_MOUSE_LL)",
            awl_platform::edge_reveal::Hook::new(
                overlays
                    .iter()
                    .map(|o| awl_core::auto_hide::EdgeContact {
                        bounds: o.monitor.bounds,
                        retention: shell_geometry::retention(&config)
                            .map(|v| (v * f64::from(o.dpi) / 96.).ceil() as i32),
                        revealed: [false; 4],
                    })
                    .collect(),
            ),
        )?)
    } else {
        None
    };
    let taskbar_guard = if config.hide_taskbar && !options.diagnose {
        Some(startup(
            "TaskbarGuard::start()",
            awl_platform::taskbar_guard::Guard::start(),
        )?)
    } else {
        None
    };
    if let Some(guard) = &taskbar_guard {
        writeln!(
            log,
            "taskbar_guard pid={} temporary_visibility=true registry_changed=false work_area_changed=false",
            guard.pid()
        )?;
    }
    if let Some(hook) = &edge_hook {
        hook.set_trigger_regions(
            overlays
                .iter()
                .map(|o| {
                    let b = o.monitor.bounds;
                    let scale = o.dpi as f64 / 96.;
                    let half = (awl_core::quick_controls::half_height(b.height as f64 / scale)
                        * scale)
                        .ceil() as i32;
                    Rect {
                        x: b.right() - 1,
                        y: b.y + b.height / 2 - half,
                        width: 1,
                        height: half * 2 + 1,
                    }
                })
                .collect(),
        );
    }
    if !options.diagnose {
        last_tick = std::time::Instant::now();
        awl_platform::motion::wake(overlays[0].hwnd)?;
        awl_platform::message_loop_motion(|| {
            let clock_counters_before = (renderer.presents, renderer.commits);
            let mut renderer_recovered = false;
            let was_animating = motion_active;
            let update_started = std::time::Instant::now();
            let mut callback_present_wait = 0u128;
            let mut profiled_updates = vec![false; overlays.len()];
            let mut pointer_changed = vec![false; overlays.len()];
            let mut dragged_release = vec![false; overlays.len()];
            let mut home_changed = false;
            let mut search_activity = app_search.poll(&overlays, 0);
            let mut capture_activity = false;
            let mut capture_close = false;
            let mut capture_stop = false;
            let mut capture_record: Option<[i32; 4]> = None;
            let mut capture_prefs = false;
            if let Some(outcome) = awl_platform::capture::take_save_as() {
                let _ = writeln!(log, "capture save_as={outcome:?}");
                if let Some(session) = &mut capture {
                    session.save_as_done(outcome);
                    capture_activity = true;
                }
            }
            if let Some(session) = &mut capture {
                // Recording: the pill's time and size; a writing error stops.
                let (changed, failed) = session.tick();
                capture_activity |= changed;
                capture_stop |= failed;
            }
            let mut blur_changed = vec![false; overlays.len()];
            let mut quick_activity = false;
            let mut shape_changed = vec![false; overlays.len()];
            if let Some(event) = awl_platform::wallpaper_switch::take() {
                let i = event.monitor as usize;
                if i < overlays.len() && (event.stage != 2 || shape_reveals[i].is_some()) {
                    if event.stage == 2 {
                        shape_reveals[i] = None;
                        next_wallpapers[i] = None;
                        let _ = renderer.set_next_wallpaper(i, None);
                        theme_motions[i] = awl_core::theme::Transition::default();
                        theme_motions[i].target(shape_from[i]);
                        monitor_themes[i] = shape_from[i];
                        if let Some(worker) = &wallpaper_worker {
                            worker.request();
                        }
                    } else {
                        if shape_reveals[i].is_none() {
                            shape_from[i] = theme_motions[i].current;
                            if let (Some(path), Some(worker)) =
                                (wallpaper_switch::take_target(i), &blur_worker)
                            {
                                worker.prepare_next(i, path);
                            }
                        }
                        let theme = event.theme();
                        theme_motions[i] = awl_core::theme::Transition::default();
                        theme_motions[i].target(theme);
                        monitor_themes[i] = theme;
                        shape_reveals[i] = Some(event);
                    }
                    shape_changed[i] = true;
                    home_changed = true;
                    renderer.invalidate_dock();
                    let _ = writeln!(
                        log,
                        "wallpaper_reveal monitor={i} stage={} sides={}",
                        event.stage, event.sides
                    );
                }
            }
            for i in 0..overlays.len() {
                if let Some(event) = shape_reveals[i] {
                    let progress = if event.stage == 0 {
                        0.
                    } else {
                        event.progress().min(1.)
                    };
                    shape_changed[i] |= shape_progress[i] != progress;
                    shape_progress[i] = progress;
                    if (event.stage == 1 && progress >= 1.)
                        || (event.stage == 0
                            && awl_platform::wallpaper_switch::ticks() > event.started)
                    {
                        shape_reveals[i] = None;
                        // Release the target's import before it may be
                        // imported again as the current backdrop.
                        let _ = renderer.set_next_wallpaper(i, None);
                        if event.stage == 0 {
                            theme_motions[i] = awl_core::theme::Transition::default();
                            theme_motions[i].target(shape_from[i]);
                            monitor_themes[i] = shape_from[i];
                            next_wallpapers[i] = None;
                        } else if let Some(next) = next_wallpapers[i].take() {
                            // The shape covered the screen: the target is the
                            // backdrop until the normal refresh replaces it.
                            blurred_wallpapers[i] = Some(next);
                            blur_changed[i] = true;
                        }
                        shape_changed[i] = true;
                        if let Some(worker) = &wallpaper_worker {
                            worker.request();
                        }
                    } else {
                        motion_active = true;
                    }
                }
            }
            if awl_platform::wallpaper::take_changed() {
                if let Some(worker) = &blur_worker {
                    worker.request(false);
                    for (i, plan) in frost_plans.iter_mut().enumerate() {
                        if let Some(c) = plan.invalidate() {
                            worker.snapshot(i, c.delay_ms());
                        }
                    }
                }
                if let Some(worker) = &wallpaper_worker {
                    worker.request();
                }
            }
            if let Some(samples) = wallpaper_worker.as_ref().and_then(|w| w.take()) {
                // The wallpaper changed (or was resolved): refresh the frost source.
                if let Some(worker) = &blur_worker {
                    worker.request(false);
                    for (i, plan) in frost_plans.iter_mut().enumerate() {
                        if let Some(c) = plan.invalidate() {
                            worker.snapshot(i, c.delay_ms());
                        }
                    }
                }
                for (i, sample) in samples.into_iter().enumerate() {
                    let theme = sample
                        .palette
                        .map(|p| p.theme())
                        .unwrap_or(monitor_themes[i]);
                    if shape_reveals[i].is_none() && monitor_themes[i] != theme {
                        monitor_themes[i] = theme;
                        theme_motions[i].target(theme);
                        home_changed = true;
                        pointer_changed[i] = true;
                        renderer.invalidate_dock();
                    }
                    let _ = writeln!(
                        log,
                        "wallpaper_palette monitor={i} source={} colors={:?}",
                        sample.source,
                        sample.palette.map(|p| p.named())
                    );
                }
            }
            if let Some(completion) = blur_worker.as_ref().and_then(|w| w.take()) {
                for e in &completion.snapshot_errors {
                    let _ = writeln!(log, "frost_snapshot keep=previous error={e}");
                }
                for (i, value) in completion.textures.into_iter().enumerate() {
                    if let Some(value) = value {
                        let old = blurred_wallpapers[i].as_ref().map(|v| v.id);
                        blurred_wallpapers[i] = match value {
                            Ok(v) => Some(v),
                            Err(e) => {
                                let _ = writeln!(
                                    log,
                                    "wallpaper_blur fallback=tint monitor={i} error={e}"
                                );
                                None
                            }
                        };
                        blur_changed[i] = old != blurred_wallpapers[i].as_ref().map(|v| v.id);
                        let _ = writeln!(
                            log,
                            "wallpaper_blur completion={} monitor={i} worker_ms={} bytes={} redraw_requested={}",
                            completion.generation,
                            completion.elapsed_ms,
                            blurred_wallpapers[i].as_ref().map_or(0, |v| v.bytes()),
                            blur_changed[i]
                        );
                    }
                }
            }
            if let Some((i, result)) = blur_worker.as_ref().and_then(|w| w.take_next()) {
                match result {
                    Ok(texture) if i < overlays.len() && shape_reveals[i].is_some() => {
                        match renderer.set_next_wallpaper(i, Some(&texture)) {
                            Ok(()) => next_wallpapers[i] = Some(texture),
                            Err(e) => {
                                let _ = writeln!(log, "wallpaper_blur next_import_failed={e}");
                            }
                        }
                        shape_changed[i] = true;
                        let _ = writeln!(log, "wallpaper_blur next monitor={i} ready=true");
                    }
                    Ok(_) => {}
                    Err(e) => {
                        let _ = writeln!(log, "wallpaper_blur next monitor={i} error={e}");
                    }
                }
            }
            let clock_update = awl_platform::clock::take_update();
            let mut clock_changed = false;
            if let Some(update) = clock_update {
                let time = update.clock;
                clock_changed = clock_time != Some(time)
                    && home_views.iter().flatten().any(|v| v.clock.is_some());
                home_changed |= clock_changed;
                if clock_changed && clock_time.is_some() {
                    clock_from = clock_time;
                    clock_roll =
                        awl_core::ui_motion::Ease::new(0., awl_core::system_status::ROLL_SECONDS);
                    clock_roll.target(1.);
                }
                clock_time = Some(time);
            }
            let mut status_changed = false;
            if let Some(values) = status_watcher.as_ref().and_then(|w| w.take()) {
                status_changed = status_values != values;
                home_changed |= status_changed;
                status_values = values;
                drawer_shared.status(&status_values);
                quick_activity |= status_changed;
            }
            {
                let mut devices = system_drawer::Windows {
                    hwnd: overlays[0].hwnd.0 as usize,
                    quick: &quick_workers,
                    log: &mut *log,
                };
                for outcome in awl_platform::radio_control::take() {
                    match outcome {
                        awl_platform::radio_control::Outcome::Access(kind, access) => {
                            drawer_shared.access(kind, access, &mut devices)
                        }
                        awl_platform::radio_control::Outcome::Queued(kind, queued) => {
                            drawer_shared.queued(kind, queued)
                        }
                    }
                    quick_activity = true;
                }
                quick_activity |= drawer_shared.expire(std::time::Instant::now());
                if let Some(access) = awl_platform::notification_access::take() {
                    let _ = writeln!(devices.log, "notification_access outcome={access:?}");
                    drawer_shared.notification_outcome(access, &mut devices);
                    quick_activity = true;
                }
                // Performance panel: Esc closes, sampling only while visible.
                // Awl Capture takes Esc first while it is open.
                if awl_platform::take_escape() {
                    if capture.as_ref().is_some_and(|c| !c.recording()) {
                        capture_close = true;
                        capture_activity = true;
                    } else {
                        for p in &mut perf_panels {
                            p.set_open(false);
                        }
                        quick_activity = true;
                    }
                }
                for (j, p) in perf_panels.iter().enumerate() {
                    // While recording, Esc stays with the other apps.
                    let want = p.open
                        || capture
                            .as_ref()
                            .is_some_and(|c| c.monitor == j && !c.recording());
                    if perf_escape[j] != want {
                        perf_escape[j] = want;
                        awl_platform::escape_hotkey(overlays[j].hwnd, want);
                    }
                }
                if let Some(worker) = &perf_worker {
                    let visible = perf_panels.iter().any(|p| p.visible());
                    if worker.set_enabled(visible) {
                        let _ = writeln!(
                            devices.log,
                            "performance sampling {}",
                            if visible { "started" } else { "stopped" }
                        );
                    }
                    if let Some(stats) = worker.take() {
                        for p in &mut perf_panels {
                            p.push(stats.clone());
                        }
                        quick_activity = true;
                    }
                }
                if std::mem::take(&mut startup_list_load) {
                    drawer_shared.load_notifications(&mut devices);
                }
                // Counts and outcomes only; contents are never logged.
                if let Some(result) = awl_platform::notification_feed::take_loaded() {
                    let _ = match &result {
                        Ok(l) => writeln!(
                            devices.log,
                            "notification_list loaded count={} apps_with_logo={}",
                            l.entries.len(),
                            l.logos.len()
                        ),
                        Err(()) => writeln!(devices.log, "notification_list load_failed"),
                    };
                    drawer_shared
                        .notifications_loaded(result.map(|l| (l.entries, l.logos)), &mut devices);
                    quick_activity = true;
                }
                if awl_platform::notification_feed::take_changed()
                    | awl_platform::notification_feed::take_cleared()
                {
                    drawer_shared.load_notifications(&mut devices);
                }
            }
            for state in &mut backgrounds {
                home_changed |= state.ready();
            }
            let outside_presses = awl_platform::edge_reveal::take_presses();
            search_activity |= app_search.outside(&overlays, &outside_presses);
            let had_outside_presses = !outside_presses.is_empty();
            for point in outside_presses {
                for i in 0..overlays.len() {
                    let b = overlays[i].frame_bounds();
                    let s = f64::from(overlays[i].dpi) / 96.;
                    let strip = quick_views[i]
                        .as_ref()
                        .map(|v| v.bounds.map(|c| f64::from(c) / s));
                    quick_activity |= perf_panels[i].outside(
                        f64::from(point[0] - b.x) / s,
                        f64::from(point[1] - b.y) / s,
                        b.width as f64 / s,
                        b.height as f64 / s,
                    );
                    quick_activity |= drawer_monitors[i].outside_press(
                        b.width as f64 / s,
                        b.height as f64 / s,
                        f64::from(point[0] - b.x) / s,
                        f64::from(point[1] - b.y) / s,
                        strip,
                    );
                    let hit = home_views[i]
                        .as_ref()
                        .and_then(|v| v.hit((point[0] - b.x) as f32, (point[1] - b.y) as f32));
                    if backgrounds[i].open
                        && !matches!(
                            hit,
                            Some(
                                awl_core::home_dock::Hit::Background
                                    | awl_core::home_dock::Hit::BackgroundApp(_)
                                    | awl_core::home_dock::Hit::BackgroundPage(_)
                            )
                        )
                    {
                        backgrounds[i].open = false;
                        backgrounds[i].growth.target(0.);
                        holds[i].cancel();
                        home_changed = true;
                    }
                    if home_states[i].power_open
                        && !matches!(
                            hit,
                            Some(
                                awl_core::home_dock::Hit::Power
                                    | awl_core::home_dock::Hit::PowerAction(_)
                            )
                        )
                    {
                        home_states[i].power_open = false;
                        holds[i].cancel();
                        home_changed = true;
                    }
                }
            }
            let (edge_contacts, edge_changed) = edge_hook.as_ref().unwrap().take();
            let quick_entered = edge_hook.as_ref().unwrap().take_trigger_entries();
            search_activity |=
                app_search.poll(&overlays, awl_platform::edge_reveal::take_search_entries());
            if edge_changed {
                invalidate_pending_exact(&mut exact_requested, &mut exact_generation);
                // A previously conservative region may still subtract the old
                // window coverage. Replace it once when edge contact changes.
                region_conservative.fill(false);
                for region in &mut drag_regions {
                    region.clear();
                }
            }
            if config.home_dock {
                if let Some([x, y]) = awl_platform::pointer::position() {
                    for (i, o) in overlays.iter().enumerate() {
                        let b = o.monitor.bounds;
                        let scale = o.dpi as f32 / 96.;
                        let was = quick_panels[i].growth.value;
                        // A slider hold exists only during a captured gesture. If its
                        // release was consumed elsewhere, the stale hold would make the
                        // slim panel ignore the edge until restart.
                        if quick_panels[i].held.is_some()
                            && drawer_monitors[i].drawer.gesture.is_none()
                        {
                            quick_panels[i].held = None;
                            let _ = writeln!(log, "quick_held_repaired monitor={i}");
                        }
                        let entered = quick_entered & 1u32.checked_shl(i as u32).unwrap_or(0) != 0;
                        let exact_edge = (x == b.right() - 1
                            || (entered
                                && x >= b.right()
                                    - ((awl_core::quick_controls::WIDTH + 12.) * scale).ceil()
                                        as i32
                                && x < b.right()))
                            && y >= b.y
                            && y < b.bottom();
                        quick_panels[i].offset = awl_core::quick_controls::drawer_depth(
                            drawer_monitors[i].drawer.progress(),
                            f64::from(b.width as f32 / scale),
                        ) as f32;
                        let changed = quick_panels[i].observe(
                            (x - b.x) as f32 / scale,
                            (y - b.y) as f32 / scale,
                            b.width as f32 / scale,
                            b.height as f32 / scale,
                            exact_edge,
                        );
                        // Edge-activation diagnostics (pointer DIP and decision only),
                        // written near the right edge and only when the decision changes.
                        let h_dip = b.height as f32 / scale;
                        let y_dip = (y - b.y) as f32 / scale;
                        let in_span = (y_dip - h_dip / 2.).abs()
                            <= awl_core::quick_controls::half_height(f64::from(h_dip)) as f32;
                        let near = x >= b.right() - (120. * scale) as i32 && x < b.right();
                        let state = (
                            x == b.right() - 1,
                            entered,
                            exact_edge,
                            in_span,
                            quick_panels[i].held.is_some(),
                            quick_panels[i].growth.value > 0.,
                        );
                        if near && quick_diagnostics[i] != Some(state) {
                            let _ = writeln!(
                                log,
                                "quick_edge monitor={i} x_from_right={} y_dip={:.0} h_dip={:.0} at_edge={} entered={} exact_edge={} in_span={} held={} open={} drawer_gesture={}",
                                b.right() - 1 - x,
                                y_dip,
                                h_dip,
                                state.0,
                                state.1,
                                state.2,
                                state.3,
                                state.4,
                                state.5,
                                drawer_monitors[i].drawer.gesture.is_some()
                            );
                        }
                        quick_diagnostics[i] = near.then_some(state);
                        if changed {
                            quick_activity = true;
                            if was == 0. {
                                quick_workers[i].refresh();
                                if let Some(worker) = &blur_worker {
                                    worker.request(false);
                                }
                            }
                        }
                    }
                }
                for i in 0..overlays.len() {
                    if let Some(levels) = quick_workers[i].take() {
                        for lane in 0..2 {
                            if quick_panels[i].held != Some(lane) {
                                quick_panels[i].values[lane] = levels.values[lane];
                            }
                        }
                        for error in levels.errors {
                            let _ = writeln!(log, "quick_controls monitor={i} error={error}");
                        }
                        quick_activity = true;
                    }
                }
            }
            let pointer_events = awl_platform::pointer::take();
            let had_pointer_events = !pointer_events.is_empty();
            for event in pointer_events {
                let Some(i) = overlays
                    .iter()
                    .position(|o| o.hwnd.0 as usize == event.hwnd)
                else {
                    continue;
                };
                let scale = f64::from(overlays[i].dpi) / 96.;
                let point = [f64::from(event.x) / scale, f64::from(event.y) / scale];
                use awl_core::drag::Phase;
                use awl_platform::pointer::Kind;
                // Awl Capture takes all input on its monitor while picking;
                // while recording or reviewing only its section's box.
                if let Some(session) = capture.as_mut().filter(|c| c.monitor == i) {
                    let (x, y) = (event.x as f32, event.y as f32);
                    let own = session.model.owns(x, y);
                    // Leaving the section's box: one Leave clears its hover.
                    let kind = if own { event.kind } else { Kind::Leave };
                    if own
                        || event.kind == Kind::Leave
                        || session.model.pill.hovered
                        || session.model.pointer.is_some()
                    {
                        let pressed = session.model.pill_pressed();
                        let step =
                            session.pointer(kind, x, y, &overlays[i], &mut renderer, &mut *log);
                        // Dragging the report keeps the pointer.
                        match (pressed, session.model.pill_pressed()) {
                            (false, true) => {
                                awl_platform::pointer::capture(event.hwnd, false);
                            }
                            (true, false) => awl_platform::pointer::release(event.hwnd),
                            _ => {}
                        }
                        awl_platform::set_move_cursor(
                            session.model.cursor() == awl_core::capture::Cursor::Move,
                        );
                        capture_activity |= step.changed;
                        capture_close |= step.close;
                        capture_stop |= step.stop;
                        capture_prefs |= step.prefs;
                        if step.record.is_some() {
                            capture_record = step.record;
                        }
                    }
                    if own {
                        continue;
                    }
                }
                if opening.active() && matches!(event.kind, Kind::Down | Kind::Up) {
                    continue;
                }
                if app_search.pointer(i, event, &overlays) {
                    search_activity = true;
                    continue;
                }
                if config.home_dock {
                    // Performance panel: a click on the top border opens it;
                    // presses on the open panel belong to it.
                    let b = overlays[i].frame_bounds();
                    let (w, h) = (b.width as f64 / scale, b.height as f64 / scale);
                    let panel = &mut perf_panels[i];
                    match event.kind {
                        Kind::Down => {
                            if panel.press(point[0], point[1], w, h, perf_border).is_some() {
                                quick_activity = true;
                                continue;
                            }
                        }
                        Kind::Hover | Kind::Leave => {
                            quick_activity |= panel.hover(point[0], point[1], w, h);
                        }
                        _ => {
                            if panel.open && panel.press_inside(point[0], point[1], w, h) {
                                continue;
                            }
                        }
                    }
                }
                if config.home_dock {
                    let b = overlays[i].frame_bounds();
                    let slim = quick_views[i].clone();
                    let mut devices = system_drawer::Windows {
                        hwnd: overlays[i].hwnd.0 as usize,
                        quick: &quick_workers,
                        log: &mut *log,
                    };
                    let response = drawer_monitors[i].pointer(
                        i,
                        event.kind,
                        event.x,
                        event.y,
                        scale,
                        b.width as f64 / scale,
                        b.height as f64 / scale,
                        &mut quick_panels[i],
                        slim.as_ref(),
                        &mut drawer_shared,
                        &mut devices,
                    );
                    if response.capture {
                        awl_platform::pointer::capture(event.hwnd, true);
                    }
                    if response.release {
                        awl_platform::pointer::release(event.hwnd);
                    }
                    quick_activity |= response.changed;
                    if response.handled {
                        continue;
                    }
                }
                if config.home_dock {
                    let index = drags[i].free.len() - 2;
                    let close_hit = opening.value >= 1.
                        && !signatures[i].2
                        && details[i].close_window.is_some()
                        && details[i].growth.value > 0.
                        && fields[i].sample(point[0], point[1]) <= 0.
                        && awl_core::usage::close_rect(fields[i].detail_text_bounds(index), 1.)
                            .is_some_and(|r| {
                                point[0] >= r[0]
                                    && point[0] < r[2]
                                    && point[1] >= r[1]
                                    && point[1] < r[3]
                            });
                    if matches!(event.kind, Kind::Down) && close_hit {
                        detail_close_pressed[i] = awl_platform::pointer::capture(event.hwnd, true);
                        home_pressed[i] = None;
                        continue;
                    }
                    if detail_close_pressed[i] && matches!(event.kind, Kind::Up | Kind::Cancel) {
                        detail_close_pressed[i] = false;
                        awl_platform::pointer::release(event.hwnd);
                        if matches!(event.kind, Kind::Up)
                            && close_hit
                            && let Some(window) = &details[i].close_window
                        {
                            let accepted = awl_platform::dock::request_close(window, &tracker);
                            details[i].close_requested |= accepted;
                            let _ = writeln!(log, "detail_close accepted={accepted}");
                        }
                        continue;
                    }
                    let layout = home_views[i].clone();
                    let hit = layout
                        .as_ref()
                        .and_then(|l| l.hit(event.x as f32 + 0.5, event.y as f32 + 0.5));
                    let visible = opening.value >= 1.
                        && !signatures[i].2
                        && fields[i].sample(point[0], point[1]) <= 0.;
                    if matches!(event.kind, Kind::Hover | Kind::Move | Kind::Down | Kind::Up) {
                        home_pointer[i] = Some([event.x as f32 + 0.5, event.y as f32 + 0.5]);
                        let hovered = if visible { hit } else { None };
                        home_changed |= home_states[i].hovered != hovered;
                        home_states[i].hovered = hovered;
                    } else if matches!(event.kind, Kind::Leave) {
                        if home_pressed[i]
                            .is_some_and(|(hit, _)| hit == awl_core::home_dock::Hit::Logo)
                        {
                            home_pressed[i] = None;
                            refresh_clicks[i].reset();
                        }
                        home_pointer[i] = None;
                        home_changed |= home_states[i].hovered.take().is_some();
                    }
                    let revision = dock.as_ref().map_or(0, dock::RunningDock::revision);
                    if holds[i].active()
                        && (matches!(event.kind, Kind::Up | Kind::Cancel | Kind::Leave)
                            || (matches!(event.kind, Kind::Move | Kind::Hover)
                                && holds[i].progress().map(|p| p.0) != hit))
                    {
                        holds[i].cancel();
                        home_changed = true;
                    }
                    if matches!(event.kind, Kind::Down) {
                        if let Some(worker) = &blur_worker {
                            worker.request(false);
                        }
                        if hit != Some(awl_core::home_dock::Hit::Logo) {
                            refresh_clicks[i].reset();
                        }
                        home_pressed[i] = None;
                        if visible && let Some(hit) = hit {
                            if hit == awl_core::home_dock::Hit::Logo {
                                home_pressed[i] = Some((hit, revision));
                                continue;
                            }
                            if awl_platform::pointer::capture(event.hwnd, true) {
                                home_pressed[i] = Some((hit, revision));
                                if matches!(
                                    hit,
                                    awl_core::home_dock::Hit::BackgroundApp(_)
                                        | awl_core::home_dock::Hit::PowerAction(1)
                                        | awl_core::home_dock::Hit::PowerAction(2)
                                        | awl_core::home_dock::Hit::Status(_)
                                ) {
                                    holds[i].start(hit);
                                    hold_ticks[i] = std::time::Instant::now();
                                    home_changed = true;
                                }
                            } else {
                                awl_platform::pointer::release(event.hwnd);
                                let _ = writeln!(log, "home_dock_capture_denied monitor={i}");
                            }
                            continue;
                        }
                    }
                    if matches!(event.kind, Kind::Cancel) {
                        home_changed |= backgrounds[i].cancel_press(home_pressed[i].is_some());
                    }
                    if matches!(event.kind, Kind::Cancel) && home_pressed[i].take().is_some() {
                        awl_platform::pointer::release(event.hwnd);
                        continue;
                    }
                    if matches!(event.kind, Kind::Up)
                        && let Some((pressed, version)) = home_pressed[i].take()
                    {
                        awl_platform::pointer::release(event.hwnd);
                        if visible && hit == Some(pressed) && version == revision {
                            if pressed == awl_core::home_dock::Hit::Logo {
                                logo_vibrations[i].click();
                                home_changed = true;
                                if refresh_clicks[i].click(
                                    hover_epoch.elapsed().as_secs_f64(),
                                    awl_platform::pointer::click_interval_seconds(),
                                ) {
                                    for j in 0..overlays.len() {
                                        home_states[j] = Default::default();
                                        home_motions[j] = Default::default();
                                        backgrounds[j].open = false;
                                        backgrounds[j].page = 0;
                                        backgrounds[j].focus = None;
                                        backgrounds[j].growth =
                                            awl_core::ui_motion::Ease::spring(0., 0.18);
                                        backgrounds[j].title = "Background apps".into();
                                        details[j] = Default::default();
                                        holds[j].cancel();
                                        home_pressed[j] = None;
                                        home_pointer[j] = None;
                                        drags[j].cancel();
                                        for section in 0..drags[j].free.len() {
                                            drags[j].reset(section);
                                        }
                                        drag_regions[j].clear();
                                        drag_summaries[j] = None;
                                        pointer_changed[j] = true;
                                        awl_platform::pointer::dwell(overlays[j].hwnd, None);
                                        awl_platform::pointer::release(overlays[j].hwnd.0 as usize);
                                        refresh_clicks[j].reset();
                                    }
                                    renderer.invalidate_dock();
                                    home_changed = true;
                                    if let Some(worker) = &blur_worker {
                                        worker.request(true);
                                    }
                                    if let Some(worker) = &wallpaper_worker {
                                        worker.request();
                                    }
                                    awl_platform::clock::refresh_current();
                                    awl_platform::system_status::device_changed();
                                    let _ = writeln!(
                                        log,
                                        "awl_refresh triple_click=true sections_reset=true wallpaper_requested={}",
                                        wallpaper_worker.is_some()
                                    );
                                }
                            } else if pressed == awl_core::home_dock::Hit::Background {
                                home_states[i].power_open = false;
                                if let Err(error) = backgrounds[i].toggle() {
                                    let _ = writeln!(log, "background_open_failed {error}");
                                }
                                let _ = writeln!(
                                    log,
                                    "background_disclosure monitor={i} open={} entries={}",
                                    backgrounds[i].open,
                                    backgrounds[i].apps.len()
                                );
                                home_changed = true;
                            } else if let awl_core::home_dock::Hit::BackgroundPage(next) = pressed {
                                if next {
                                    backgrounds[i].page += 1;
                                } else {
                                    backgrounds[i].page = backgrounds[i].page.saturating_sub(1);
                                }
                                home_changed = true;
                            } else if let awl_core::home_dock::Hit::BackgroundApp(index) = pressed {
                                if let Some(app) = backgrounds[i].apps.get(index) {
                                    if let Err(error) = awl_platform::background::open(app) {
                                        let _ = writeln!(log, "background_launch_failed {error}");
                                        awl_platform::background::show_error(
                                            overlays[i].hwnd.0 as usize,
                                            false,
                                        );
                                    }
                                }
                                home_changed = true;
                            } else if pressed == awl_core::home_dock::Hit::Power {
                                backgrounds[i].open = false;
                                backgrounds[i].growth.target(0.);
                                if let Some(layout) = &layout {
                                    home_changed |= home_states[i].act(pressed, layout);
                                }
                            } else if let awl_core::home_dock::Hit::PowerAction(index) = pressed {
                                if matches!(index, 1 | 2) {
                                    continue;
                                } // Shutdown and Restart are hold-only.
                                let action = match index {
                                    0 => awl_platform::power::Action::Sleep,
                                    1 => awl_platform::power::Action::Shutdown,
                                    _ => awl_platform::power::Action::Restart,
                                };
                                home_states[i].power_open = false;
                                home_changed = true;
                                let _ = writeln!(
                                    log,
                                    "power_action={action:?} requested_by_physical_click=true"
                                );
                                if let Err(error) = awl_platform::power::request(action) {
                                    let _ = writeln!(
                                        log,
                                        "power_action_failed action={action:?} error={error}"
                                    );
                                    awl_platform::power::show_error(overlays[i].hwnd);
                                }
                            } else if let awl_core::home_dock::Hit::App(slot)
                            | awl_core::home_dock::Hit::CategoryApp(_, slot) = pressed
                            {
                                if let Some(accepted) =
                                    dock.as_ref().and_then(|d| d.click(slot, &tracker))
                                {
                                    home_changed |= home_states[i].app_selected(pressed, accepted);
                                    let _ = writeln!(
                                        log,
                                        "home_dock_click slot={slot} accepted={accepted}"
                                    );
                                }
                            } else if let Some(layout) = &layout {
                                home_changed |= home_states[i].act(pressed, layout);
                                let _ = writeln!(
                                    log,
                                    "home_dock_state monitor={i} selected={:?}",
                                    home_states[i].selected
                                );
                            }
                        }
                        continue;
                    }
                }
                match event.kind {
                    Kind::Down if !signatures[i].2 => {
                        if let Some((section, mut pose)) =
                            fields[i].section_at(point[0], point[1], 2. / scale)
                        {
                            if config.home_dock && section == drags[i].free.len() - 7 {
                                continue;
                            }
                            if config.home_dock
                                && (section == drags[i].free.len() - 3
                                    || section == drags[i].free.len() - 4
                                    || section == drags[i].free.len() - 5
                                    || section == drags[i].free.len() - 6)
                            {
                                continue;
                            }
                            if config.home_dock
                                && section == drags[i].free.len() - 1
                                && home_views[i]
                                    .as_ref()
                                    .is_none_or(|l| l.panel_progress < 0.999)
                            {
                                continue;
                            }
                            if config.home_dock
                                && section == drags[i].free.len() - 2
                                && drags[i].free[section].is_none()
                            {
                                let rail = config
                                    .frame
                                    .border_left_thickness
                                    .unwrap_or(config.frame.border_thickness);
                                let body = Some([
                                    pose.center[0] - pose.size[0] / 2.,
                                    pose.center[1] - pose.size[1] / 2.,
                                    pose.center[0] + pose.size[0] / 2.,
                                    pose.center[1] + pose.size[1] / 2.,
                                ]);
                                if !hover_detail::Detail::clickable(point, body, rail, false) {
                                    continue;
                                }
                                pose = hover_detail::Detail::drag_pose(
                                    pose,
                                    config
                                        .frame
                                        .border_left_thickness
                                        .unwrap_or(config.frame.border_thickness),
                                );
                            }
                            drags[i].press(section, point, pose);
                            let _ = writeln!(log, "section_press monitor={i} section={section}");
                            if !awl_platform::pointer::capture(event.hwnd, true) {
                                let _ = writeln!(log, "section_capture_denied monitor={i}");
                                pointer_changed[i] |= drags[i].cancel();
                                awl_platform::pointer::release(event.hwnd);
                            }
                        }
                    }
                    Kind::Move => {
                        pointer_changed[i] |= drags[i].move_to(point, config.frame.detach_distance);
                    }
                    Kind::Up => {
                        pointer_changed[i] |= drags[i].move_to(point, config.frame.detach_distance);
                        dragged_release[i] = drags[i].release(config.frame.snap_back_distance);
                        pointer_changed[i] |= dragged_release[i];
                        let _ = writeln!(
                            log,
                            "section_release monitor={i} returning={} detached_count={}",
                            drags[i].is_returning(),
                            drags[i].free.iter().flatten().count()
                        );
                        awl_platform::pointer::release(event.hwnd);
                    }
                    Kind::Cancel => {
                        dragged_release[i] |= drags[i].phase() == Phase::Dragging;
                        pointer_changed[i] |= drags[i].cancel();
                        awl_platform::pointer::release(event.hwnd);
                    }
                    _ => {}
                }
            }
            for (i, overlay) in overlays.iter().enumerate() {
                if home_pressed[i].is_some_and(|(hit, _)| hit != awl_core::home_dock::Hit::Logo)
                    && !awl_platform::pointer::owns_capture(overlay.hwnd.0 as usize)
                {
                    home_pressed[i] = None;
                    holds[i].cancel();
                    home_changed = true;
                    awl_platform::pointer::release(overlay.hwnd.0 as usize);
                }
                if matches!(
                    drags[i].phase(),
                    awl_core::drag::Phase::Pressed | awl_core::drag::Phase::Dragging
                ) && !awl_platform::pointer::owns_capture(overlay.hwnd.0 as usize)
                {
                    dragged_release[i] = true;
                    pointer_changed[i] |= drags[i].cancel();
                    awl_platform::pointer::release(overlay.hwnd.0 as usize);
                }
            }
            for (hwnd, x, y) in awl_platform::take_dock_clicks() {
                if config.home_dock || opening.active() {
                    continue;
                }
                let Some(index) = overlays
                    .iter()
                    .position(|overlay| overlay.hwnd.0 as usize == hwnd)
                else {
                    continue;
                };
                if dragged_release[index] {
                    continue;
                }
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
            for i in 0..pointer_changed.len() {
                if pointer_changed[i] {
                    exact_generation += 1;
                    exact_requested[i] = exact_generation;
                }
            }
            let (events, lost) = hooks.take();
            let mut completion_activity = false;
            while let Some(completion) = exact_regions.try_recv() {
                completion_activity = true;
                match completion {
                    awl_platform::ExactRegionCompletion::Ready(prepared) if prepared.live => {
                        let monitor = prepared.monitor;
                        if accept_live(
                            prepared.generation,
                            live_floor[monitor],
                            live_installed[monitor],
                        ) {
                            let install =
                                overlays[monitor].install_prepared_region(prepared.region)?;
                            live_installed[monitor] = prepared.generation;
                            region_conservative[monitor] = false;
                            input_geometry_keys[monitor] = None;
                            let _ = writeln!(
                                log,
                                "live_input monitor={monitor} generation={} requested={} contour_us={} build_us={} install_us={install}",
                                prepared.generation,
                                exact_requested[monitor],
                                prepared.contour_micros,
                                prepared.build_micros
                            );
                        }
                    }
                    awl_platform::ExactRegionCompletion::Ready(prepared) => {
                        if prepared.is_current(
                            &exact_requested,
                            motion_active
                                || tracker.move_size_active()
                                || drags
                                    .iter()
                                    .any(|d| d.phase() == awl_core::drag::Phase::Dragging),
                        ) {
                            let monitor = prepared.monitor;
                            renderer.home_dock = home_views[monitor].clone();
                            let generation = prepared.generation;
                            let contour_micros = prepared.contour_micros;
                            let build_micros = prepared.build_micros;
                            let original_vertices = prepared.original_vertices;
                            let simplified_vertices = prepared.simplified_vertices;
                            let fallback = prepared.simplification_fallback;
                            let install =
                                overlays[monitor].install_prepared_region(prepared.region)?;
                            region_conservative[monitor] = false;
                            drag_regions[monitor].clear();
                            frames[monitor] = fields[monitor]
                                .surface_frame(prepared.frame, overlays[monitor].dpi)
                                .map_err(|e| windows_error(e.into()))?;
                            if !renderer.gpu_active() {
                                let snapshot = fields[monitor]
                                    .shader_snapshot(
                                        overlays[monitor].frame_bounds(),
                                        overlays[monitor].dpi,
                                    )
                                    .map_err(|e| windows_error(e.into()))?;
                                renderer.quick_controls = quick_views[monitor].clone();
                                renderer.system_drawer = drawer_views[monitor].clone();
                                renderer.theme = theme_motions[monitor].current;
                                app_search.sync(monitor, &mut renderer);
                                if let Err(e) = renderer.set_wallpaper(
                                    monitor,
                                    blurred_wallpapers[monitor].as_ref(),
                                    blur_settings.saturation,
                                    blur_settings.grain,
                                ) {
                                    let _ = writeln!(log, "wallpaper_blur import_failed={e}");
                                    blurred_wallpapers[monitor] = None;
                                    if let Some(w) = &blur_worker {
                                        w.request(true);
                                    }
                                }
                                renderer.theme_wipe = theme_motions[monitor].active().then_some(
                                    awl_render::ThemeWipe {
                                        from: theme_motions[monitor].from,
                                        progress: theme_motions[monitor].progress,
                                        bounds: overlays[monitor].frame_bounds(),
                                        shape: None,
                                    },
                                );
                                wallpaper_switch::apply(
                                    &mut renderer,
                                    shape_reveals[monitor],
                                    shape_from[monitor],
                                    overlays[monitor].frame_bounds(),
                                );
                                if let Some(scene) = &mut scenes[monitor] {
                                    renderer.update_scene(
                                        scene,
                                        &frames[monitor],
                                        &snapshot,
                                        if theme_motions[monitor].current.themed {
                                            theme_motions[monitor].current.border
                                        } else {
                                            config
                                                .color()
                                                .map_err(|e| windows_error(e.to_string()))?
                                        },
                                    )?;
                                }
                            }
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
            for i in 0..overlays.len() {
                if let Some((target, _)) = holds[i].progress() {
                    let under_pointer = home_pointer[i]
                        .and_then(|p| home_views[i].as_ref().and_then(|v| v.hit(p[0], p[1])));
                    if under_pointer != Some(target) {
                        holds[i].cancel();
                        home_pressed[i] = None;
                        awl_platform::pointer::release(overlays[i].hwnd.0 as usize);
                        home_changed = true;
                    }
                }
                if holds[i].active()
                    && awl_platform::dock::foreground() != overlays[i].hwnd.0 as usize
                {
                    holds[i].cancel();
                    home_pressed[i] = None;
                    awl_platform::pointer::release(overlays[i].hwnd.0 as usize);
                    home_changed = true;
                }
                if holds[i].active() {
                    home_changed = true;
                    let elapsed = hold_ticks[i].elapsed().as_secs_f64();
                    hold_ticks[i] = std::time::Instant::now();
                    if let Some(target) = holds[i].advance(elapsed) {
                        home_pressed[i] = None;
                        awl_platform::pointer::release(overlays[i].hwnd.0 as usize);
                        home_states[i].power_open = false;
                        match target {
                            awl_core::home_dock::Hit::BackgroundApp(index) => {
                                if let Some(app) = backgrounds[i].apps.get(index) {
                                    let result = awl_platform::background::terminate_program(app);
                                    if result.is_err() {
                                        awl_platform::background::show_error(
                                            overlays[i].hwnd.0 as usize,
                                            true,
                                        );
                                    }
                                    let _ = writeln!(
                                        log,
                                        "background_terminate physical_hold_seconds=2 success={}",
                                        result.is_ok()
                                    );
                                }
                                let _ = backgrounds[i].refresh();
                                home_changed = true;
                            }
                            awl_core::home_dock::Hit::PowerAction(index @ (1 | 2)) => {
                                let action = if index == 1 {
                                    awl_platform::power::Action::Shutdown
                                } else {
                                    awl_platform::power::Action::Restart
                                };
                                let _ = writeln!(
                                    log,
                                    "power_action={action:?} requested_by_physical_hold=true hold_seconds=1"
                                );
                                if let Err(error) = awl_platform::power::request(action) {
                                    let _ = writeln!(log, "power_hold_failed error={error}");
                                    awl_platform::power::show_error(overlays[i].hwnd);
                                }
                            }
                            awl_core::home_dock::Hit::Status(index) => {
                                let accepted = awl_platform::radio_control::open_settings(
                                    drawer_shared.slots.0[index.min(2)].settings_uri(),
                                );
                                let _ = writeln!(
                                    log,
                                    "status_settings index={index} physical_hold_seconds=1 accepted={accepted}"
                                );
                            }
                            _ => {}
                        }
                    }
                }
                let foreground = awl_platform::dock::foreground();
                let external = (!overlays.iter().any(|o| o.hwnd.0 as usize == foreground))
                    .then_some(foreground);
                if backgrounds[i].observe_focus(external) {
                    holds[i].cancel();
                    home_changed = true;
                }
                if home_states[i].power_open {
                    let foreground = awl_platform::dock::foreground();
                    if !overlays.iter().any(|o| o.hwnd.0 as usize == foreground) {
                        if power_focus[i].is_some_and(|old| old != foreground) {
                            home_states[i].power_open = false;
                            holds[i].cancel();
                            home_changed = true;
                        } else {
                            power_focus[i] = Some(foreground);
                        }
                    }
                } else {
                    power_focus[i] = None;
                }
            }
            if let Some(favorites) = app_search.take_dock_favorites() {
                if let Some(dock) = dock.as_mut() {
                    dock.set_favorites(favorites);
                    home_changed = true;
                }
            }
            search_activity |= app_search.observe_edge(&overlays, &tracker);
            awl_platform::edge_reveal::watch_presses(
                drawer_monitors.iter().any(|m| m.drawer.open)
                    || perf_panels.iter().any(|p| p.open)
                    || home_states.iter().any(|s| s.power_open)
                    || backgrounds.iter().any(|s| s.open)
                    || app_search.any_open(),
            );
            // Observe dwell before the early idle return. The deadline wakes once
            // through a native timer; it does not keep the render loop running.
            for i in 0..overlays.len() {
                if !config.home_dock {
                    continue;
                }
                let index = drags[i].free.len() - 2;
                let scale = overlays[i].dpi as f64 / 96.;
                let b = overlays[i].frame_bounds();
                let source = details[i]
                    .shown
                    .and_then(|hit| home_views[i].as_ref()?.rect_for(hit))
                    .map(|r| r.map(|v| f64::from(v) / scale));
                let detail_section = hover_detail::sections(
                    &config,
                    b.width as f64 / scale,
                    b.height as f64 / scale,
                    &details[i],
                )
                .map_err(|_| windows_error("Detail geometry unavailable".into()))?
                .into_iter()
                .find(|section| section.id == hover_detail::ID);
                let body = detail_section.as_ref().and_then(|section| {
                    hover_detail::coverage(
                        section,
                        details[i].active_depth(section.depth),
                        drags[i].free[index],
                    )
                });
                let over_panel = home_pointer[i].is_some_and(|p| {
                    let point = [p[0] as f64 / scale, p[1] as f64 / scale];
                    fields[i].sample(point[0], point[1]) <= 0.
                        && details[i].retains(point, source, body, drags[i].free[index].is_some())
                });
                let over_body = home_pointer[i].is_some_and(|p| {
                    let point = [p[0] as f64 / scale, p[1] as f64 / scale];
                    fields[i].sample(point[0], point[1]) <= 0.
                        && hover_detail::Detail::clickable(
                            point,
                            body,
                            config
                                .frame
                                .border_left_thickness
                                .unwrap_or(config.frame.border_thickness),
                            drags[i].free[index].is_some(),
                        )
                        && !source.is_some_and(|r| {
                            point[0] >= r[0]
                                && point[0] < r[2]
                                && point[1] >= r[1]
                                && point[1] < r[3]
                        })
                });
                home_changed |= details[i].enter_body(over_body);
                let dragging = matches!(
                    drags[i].phase(),
                    awl_core::drag::Phase::Pressed
                        | awl_core::drag::Phase::Dragging
                        | awl_core::drag::Phase::Returning
                );
                let candidate = if home_pressed[i].is_none() && !dragging && !signatures[i].2 {
                    home_states[i].hovered.filter(|hit| {
                        !matches!(hit, awl_core::home_dock::Hit::BackgroundApp(_))
                            || home_views[i]
                                .as_ref()
                                .and_then(|v| v.background.as_ref())
                                .is_some_and(|p| !p.grid)
                    })
                } else {
                    None
                };
                let now = hover_epoch.elapsed().as_secs_f64();
                let revision = dock.as_ref().map_or(0, dock::RunningDock::revision);
                if details[i].observe(
                    candidate,
                    revision,
                    now,
                    over_panel || dragging || drags[i].free[index].is_some(),
                ) {
                    awl_platform::pointer::dwell(
                        overlays[i].hwnd,
                        details[i]
                            .deadline
                            .map(|deadline| ((deadline - now) * 1000.).ceil() as u32),
                    );
                    home_changed = true;
                }
                let before_deadline = details[i].deadline;
                let ready = details[i].ready(now);
                if before_deadline.is_some() && details[i].deadline.is_none() {
                    home_changed = true;
                    pointer_changed[i] = true;
                }
                if let Some(hit) = ready {
                    if let Some(worker) = &blur_worker {
                        worker.request(false);
                    }
                    drags[i].reset(index);
                    pointer_changed[i] = true;
                    let mut view = home_views[i].clone();
                    if let Some(view) = &mut view {
                        view.hovered = home_states[i].hovered;
                        if let Some(r) = view.hover_rect() {
                            details[i].y = f64::from(r[1] + r[3]) / 2. / scale;
                        }
                    }
                    details[i].usage = Default::default();
                    details[i].text = match hit {
                        awl_core::home_dock::Hit::Logo => hover_detail::logo_title(),
                        awl_core::home_dock::Hit::BackgroundApp(index) => backgrounds[i]
                            .apps
                            .get(index)
                            .map(|app| app.name.clone())
                            .unwrap_or_default(),
                        awl_core::home_dock::Hit::App(slot)
                        | awl_core::home_dock::Hit::CategoryApp(_, slot) => dock
                            .as_ref()
                            .and_then(|d| d.name(slot))
                            .unwrap_or_else(|| "Application".into()),
                        awl_core::home_dock::Hit::Status(index) => system_drawer::slot_text(
                            drawer_shared.slots.0[index.min(2)],
                            &status_values,
                            quick_panels[i].values,
                        ),
                        _ => String::new(),
                    };
                    // Bind the process at the same moment as the title. Catalog/window
                    // reordering during dwell must not put another process under the old name.
                    details[i].usage_target = match hit {
                        awl_core::home_dock::Hit::Logo => awl_platform::usage::current(),
                        awl_core::home_dock::Hit::App(slot)
                        | awl_core::home_dock::Hit::CategoryApp(_, slot) => {
                            dock.as_ref().and_then(|d| d.usage_target(slot, &tracker))
                        }
                        awl_core::home_dock::Hit::BackgroundApp(index) => backgrounds[i]
                            .apps
                            .get(index)
                            .map(|app| awl_platform::usage::Target {
                                pid: app.pid,
                                born: app.born,
                            }),
                        _ => None,
                    };
                    details[i].close_window = match hit {
                        awl_core::home_dock::Hit::App(slot)
                        | awl_core::home_dock::Hit::CategoryApp(_, slot) => {
                            dock.as_ref().and_then(|d| d.detail_window(slot, &tracker))
                        }
                        awl_core::home_dock::Hit::BackgroundApp(index) => {
                            backgrounds[i].apps.get(index).and_then(|app| {
                                tracker
                                    .records
                                    .values()
                                    .filter(|w| {
                                        w.identity.pid == app.pid
                                            && w.identity.process_created == app.born
                                    })
                                    .min_by_key(|w| w.order)
                                    .and_then(|w| tracker.current_dock_window(w))
                            })
                        }
                        _ => None,
                    };
                    home_changed = true;
                }
                // After an accepted X close, dismiss once the window is gone or
                // hidden (some apps close to the tray); a cancelled close keeps it.
                if details[i].close_requested
                    && details[i].close_window.as_ref().is_none_or(|w| {
                        tracker
                            .current_dock_window(w)
                            .filter(awl_platform::dock::running)
                            .is_none()
                    })
                {
                    details[i].closed_by_x();
                    home_changed = true;
                    let _ = writeln!(log, "detail_closed_with_app monitor={i}");
                }
                if let Some(awl_core::home_dock::Hit::Status(index)) = details[i].shown {
                    let text = system_drawer::slot_text(
                        drawer_shared.slots.0[index.min(2)],
                        &status_values,
                        quick_panels[i].values,
                    );
                    home_changed |= details[i].text != text;
                    details[i].text = text;
                }
            }
            let usage_targets: Vec<_> = details
                .iter()
                .map(|d| {
                    (d.has_usage() && (d.growth.value > 0. || d.growth.active()))
                        .then_some(d.usage_target)
                        .flatten()
                })
                .collect();
            if previous_usage_targets != usage_targets {
                for (i, detail) in details.iter_mut().enumerate() {
                    if previous_usage_targets.get(i).copied().flatten() != usage_targets[i]
                        && detail.usage != Default::default()
                    {
                        detail.usage = Default::default();
                        home_changed = true;
                    }
                }
                previous_usage_targets = usage_targets.clone();
            }
            usage_worker.set(usage_targets);
            if let Some(values) = usage_worker.take() {
                for (detail, value) in details.iter_mut().zip(values) {
                    if detail.usage != value {
                        detail.usage = value;
                        home_changed = true;
                        renderer.invalidate_dock();
                    }
                }
            }
            if events.is_empty()
                && !lost
                && !motion_active
                && (!completion_activity
                    || drags
                        .iter()
                        .any(|d| d.phase() == awl_core::drag::Phase::Dragging))
                && !icons_ready
                && !home_changed
                && !quick_activity
                && !capture_activity
                && !capture_close
                && !capture_stop
                && capture_record.is_none()
                && !capture_prefs
                && !search_activity
                && !blur_changed.iter().any(|v| *v)
                && !edge_changed
                && !pointer_changed.iter().any(|changed| *changed)
            {
                return Ok(false);
            }
            let dt = if motion_active {
                last_tick.elapsed().as_secs_f64()
            } else {
                0.
            };
            last_tick = std::time::Instant::now();
            let was_opening = opening.active();
            let old_reveal = opening.value;
            opening.advance(dt);
            if clock_roll.active() {
                clock_roll.advance(dt);
                home_changed = true;
                if !clock_roll.active() {
                    clock_from = None;
                }
            }
            renderer.reveal = opening.value;
            if opening.value != old_reveal {
                for scene in scenes.iter().flatten() {
                    renderer.reveal_scene(scene, opening.value)?;
                }
            }
            let mut theme_paint_changed = vec![false; overlays.len()];
            motion_active = opening.active() || shape_reveals.iter().any(Option::is_some);
            for (i, theme) in theme_motions.iter_mut().enumerate() {
                let moving = theme.active();
                theme.advance(dt);
                if moving {
                    theme_paint_changed[i] = true;
                }
                motion_active |= theme.active();
            }
            motion_active |= holds.iter().any(|h| h.active());
            if let Some(session) = &mut capture {
                motion_active |= session.advance(dt);
                // A recording plays in the review page: keep the frames coming.
                motion_active |= session.playing();
            }
            {
                // Notification swipes and the clear-all fall (shared by every
                // monitor's drawer); active only while something moves.
                let mut devices = system_drawer::Windows {
                    hwnd: overlays[0].hwnd.0 as usize,
                    quick: &quick_workers,
                    log: &mut *log,
                };
                motion_active |= drawer_shared.advance_list(dt, &mut devices);
            }
            for note in tracker.update(&events, lost)? {
                let _ = writeln!(log, "{note}");
            }
            for note in tracker.unavailable.drain(..) {
                let _ = writeln!(log, "{note}");
            }
            let apps_changed = dock.as_mut().is_some_and(|dock| dock.refresh(&tracker));
            let dock_changed = apps_changed || home_changed;
            if dock_changed {
                renderer.dock_icons = dock.as_ref().unwrap().icons();
                renderer.invalidate_dock();
                home_categories = dock.as_ref().unwrap().categories();
                for state in &mut home_states {
                    state.sync(&home_categories);
                }
            }
            if let Some(on) = app_search.take_print_screen_change() {
                awl_platform::app_search::set_print_screen(on && config.home_dock);
                let _ = writeln!(log, "print_screen_capture={on}");
            }
            let capture_request = app_search.take_capture_request() && config.home_dock;
            if capture_request && capture.as_ref().is_some_and(|c| c.recording()) {
                // Print Screen again ends the recording.
                capture_stop = true;
            }
            if capture_request && capture.is_none() {
                let p = awl_platform::pointer::position();
                let i = overlays
                    .iter()
                    .position(|o| {
                        p.is_some_and(|p| {
                            let b = o.monitor.bounds;
                            p[0] >= b.x && p[0] < b.right() && p[1] >= b.y && p[1] < b.bottom()
                        })
                    })
                    .unwrap_or(0);
                if let Some(scene) = &scenes[i] {
                    let left = config
                        .frame
                        .border_left_thickness
                        .unwrap_or(config.frame.border_thickness);
                    let right = config
                        .frame
                        .border_right_thickness
                        .unwrap_or(config.frame.border_thickness);
                    let bottom = config
                        .frame
                        .border_bottom_thickness
                        .unwrap_or(config.frame.border_thickness);
                    match capture::Session::open(
                        i,
                        &overlays,
                        scene,
                        &renderer,
                        [perf_border as f32, left as f32, right as f32, bottom as f32],
                        app_search.capture_prefs(),
                    ) {
                        Ok(session) => {
                            let _ = writeln!(
                                log,
                                "capture opened monitor={i} windows={}",
                                session.model.windows.len()
                            );
                            capture = Some(session);
                            // The bar slides in from the border: keep ticking.
                            motion_active = true;
                        }
                        Err(error) => {
                            let _ = writeln!(log, "capture open_failed error={error}");
                        }
                    }
                }
            }
            // AWL_100.md: Update Awl's progress; a started setup quits.
            if app_search.poll_updates() {
                let _ = writeln!(log, "update status");
            }
            if app_search.take_quit() {
                // QUIT_COMMAND.md: the same path as `--quit` and the quit
                // hotkey; the loop ends and the normal teardown runs.
                let _ = writeln!(log, "quit_command requested");
                if let Err(error) = awl_platform::request_shutdown_for(Some(std::process::id())) {
                    let _ = writeln!(log, "quit_command failed error={error}");
                }
            }
            if let Some(a) = app_search.take_appearance_change() {
                // Live: border and sections redraw with the new frost,
                // elements with the new contrast; motion uses the new speed
                // and springiness from now on.
                apply_appearance(&mut renderer, &a, &config);
                for changed in theme_paint_changed.iter_mut() {
                    *changed = true;
                }
                renderer.invalidate_dock();
                let _ = writeln!(
                    log,
                    "appearance frost={:.2} contrast={:.1} speed={:.1} springiness={:.2}",
                    a.frost, a.contrast, a.speed, a.springiness
                );
            }
            if let Some(hide) = app_search.take_recording_change() {
                // Order matters: Awl must never be in a snapshot. Hiding
                // excludes Awl before snapshots restart; showing stops
                // snapshots before Awl becomes capturable.
                let snapshots = frost_capable && hide;
                if hide {
                    for overlay in &overlays {
                        exclude_from_capture(overlay, true, log);
                    }
                }
                if let Some(worker) = blur_worker.as_ref().filter(|_| frost_capable) {
                    worker.set_snapshots(snapshots);
                    if snapshots {
                        for i in 0..overlays.len() {
                            worker.snapshot(i, 0);
                        }
                    }
                }
                if !hide {
                    for overlay in &overlays {
                        exclude_from_capture(overlay, false, log);
                    }
                }
                hide_recordings = hide;
                frost_snapshot = snapshots;
                let _ = writeln!(log, "recording_hidden={hide} frost_snapshot={snapshots}");
            }
            for i in 0..overlays.len() {
                renderer.quick_controls = quick_views[i].clone();
                renderer.system_drawer = drawer_views[i].clone();
                renderer.theme = theme_motions[i].current;
                app_search.sync(i, &mut renderer);
                if let Err(e) = renderer.set_wallpaper(
                    i,
                    blurred_wallpapers[i].as_ref(),
                    blur_settings.saturation,
                    blur_settings.grain,
                ) {
                    let _ = writeln!(log, "wallpaper_blur import_failed={e}");
                    blurred_wallpapers[i] = None;
                    if let Some(w) = &blur_worker {
                        w.request(true);
                    }
                }
                renderer.theme_wipe = theme_motions[i].active().then_some(awl_render::ThemeWipe {
                    from: theme_motions[i].from,
                    progress: theme_motions[i].progress,
                    bounds: overlays[i].frame_bounds(),
                    shape: None,
                });
                wallpaper_switch::apply(
                    &mut renderer,
                    shape_reveals[i],
                    shape_from[i],
                    overlays[i].frame_bounds(),
                );
                motion_active |= quick_panels[i].advance(dt);
                perf_panels[i].set_power(perf_power(&status_values));
                motion_active |= perf_panels[i].advance(dt);
                {
                    let levels = quick_panels[i].values;
                    let shared = &drawer_shared;
                    let snapshot = &status_values;
                    motion_active |=
                        drawer_monitors[i]
                            .drawer
                            .advance_with(dt, &shared.slots, |s| {
                                Some(shared.value(s, snapshot, levels).lit())
                            });
                }
                // Awl Runner (AWL_RUNNER.md): it leaves with its tab or the
                // drawer; while open it has the keys; frames only while running.
                {
                    let b = overlays[i].frame_bounds();
                    let s = overlays[i].dpi as f64 / 96.;
                    let (dw, dh) = (b.width as f64 / s, b.height as f64 / s);
                    let m = &mut drawer_monitors[i];
                    motion_active |= m.runner_keep();
                    if m.runner.open() {
                        let (jumps, duck) = awl_platform::app_search::take_game_keys();
                        if jumps > 0 {
                            m.runner.jump();
                        }
                        m.runner.set_duck(duck);
                        let vp = m.runner_viewport(&drawer_shared, dw, dh);
                        m.runner.advance(dt, vp[2] - vp[0]);
                        motion_active |= m.runner.running();
                        // AWL_070.md: the jump blip and the level-up chime.
                        if let Some(sound) = m.runner.take_sound() {
                            awl_platform::sound::play(runner_sound(sound));
                        }
                    }
                    awl_platform::app_search::set_game_keys(
                        drawer_monitors.iter().any(|m| m.runner.open()),
                    );
                }
                let b = overlays[i].frame_bounds();
                let panel_scale = overlays[i].dpi as f32 / 96.;
                // The slim strip rides on the drawer's left edge (slice 3).
                quick_panels[i].offset = awl_core::quick_controls::drawer_depth(
                    drawer_monitors[i].drawer.progress(),
                    b.width as f64 / f64::from(panel_scale),
                ) as f32;
                let new_quick = quick_panels[i].view(
                    b.width as f32 / panel_scale,
                    b.height as f32 / panel_scale,
                    panel_scale,
                );
                let new_drawer = {
                    let levels = quick_panels[i].values;
                    drawer_monitors[i].drawer.feed = drawer_shared.feed.state();
                    let (dw, dh) = (
                        b.width as f64 / f64::from(panel_scale),
                        b.height as f64 / f64::from(panel_scale),
                    );
                    let mut view = drawer_monitors[i].drawer.view(
                        dw,
                        dh,
                        panel_scale,
                        &drawer_shared.slots,
                        drawer_shared.feed.state(),
                        |s| drawer_shared.value(s, &status_values, levels),
                    );
                    if let Some(v) = view.as_mut() {
                        let now = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map_or(0, |d| d.as_secs());
                        v.feed_list =
                            drawer_monitors[i].list_view(&drawer_shared, dw, dh, panel_scale, now);
                        v.runner =
                            drawer_monitors[i].runner_view(&drawer_shared, dw, dh, panel_scale);
                    }
                    view
                };
                let new_perf = perf_panels[i].view(
                    b.width as f64 / f64::from(panel_scale),
                    b.height as f64 / f64::from(panel_scale),
                    panel_scale,
                    perf_power(&status_values),
                );
                let mut quick_changed = quick_views[i] != new_quick
                    || drawer_views[i] != new_drawer
                    || perf_views[i] != new_perf;
                perf_views[i] = new_perf;
                renderer.performance = perf_views[i].clone();
                // Awl Capture's section: it rides under the open topdash
                // when their spans meet, frame by frame.
                let (new_capture, capture_rect) = match capture.as_mut().filter(|c| c.monitor == i)
                {
                    Some(session) => {
                        let (dw, dh) = (
                            b.width as f64 / f64::from(panel_scale),
                            b.height as f64 / f64::from(panel_scale),
                        );
                        let topdash = perf_panels[i].depth(awl_core::performance::depth(dh));
                        let ride = if session.model.rides(
                            awl_core::performance::span(dw),
                            config.frame.merge_blend_radius,
                        ) {
                            topdash
                        } else {
                            0.
                        };
                        session.model.set_ride(ride as f32);
                        (Some(session.model.view()), Some(session.model.section()))
                    }
                    None => (None, None),
                };
                quick_changed |= capture_views[i] != new_capture;
                capture_views[i] = new_capture;
                renderer.capture = capture_views[i].clone();
                if capture_rects[i] != capture_rect {
                    capture_rects[i] = capture_rect;
                    pointer_changed[i] = true;
                }

                quick_views[i] = new_quick;
                drawer_views[i] = new_drawer;
                renderer.quick_controls = quick_views[i].clone();
                renderer.system_drawer = drawer_views[i].clone();
                let (search_changed, search_active) = app_search.frame(
                    i,
                    b,
                    overlays[i].dpi,
                    dt,
                    overlays[i].hwnd.0 as usize,
                    &mut renderer,
                );
                motion_active |= search_active;
                let scale = overlays[i].dpi as f64 / 96.;
                let b = overlays[i].frame_bounds();
                if config.home_dock {
                    let index = drags[i].free.len() - 1;
                    home_states[i].power_detached = drags[i].free[index].is_some();
                    home_states[i].power_hold =
                        !home_states[i].power_open && drags[i].free[index].is_some();
                    if home_states[i].power_hold {
                        drags[i].return_home(index);
                    }
                }
                let contacts =
                    system_drawer::hold_reveal(edge_contacts[i], &drawer_monitors[i].drawer);

                let edge_changed_now = edge_reveals[i].update(
                    contacts,
                    awl_platform::pointer::owns_capture(overlays[i].hwnd.0 as usize),
                    dt,
                );
                motion_active |= edge_reveals[i].active();
                let mut edge_values = if shape_reveals[i].is_some() {
                    [1.; 4]
                } else {
                    edge_reveals[i].values()
                };
                if app_search.visible(i) {
                    edge_values[2] = 1.;
                }
                if edge_changed_now {
                    let _ = writeln!(
                        log,
                        "edge_reveal monitor={i} values={edge_values:?} active={}",
                        edge_reveals[i].active()
                    );
                }
                let mut windows = shell_geometry::tracked_windows_search(
                    &config,
                    &tracker,
                    tracker.influences(
                        overlays[i].monitor.bounds,
                        overlays[i].dpi,
                        config.frame.yield_to_taskbar,
                        influence,
                    ),
                    [b.width as f64 / scale, b.height as f64 / scale],
                    edge_values,
                    app_search.depth_ratio(i, b, overlays[i].dpi),
                );
                let mut opaque = shell_geometry::opaque_search(
                    &config,
                    shell_geometry::covered(&tracker, overlays[i].monitor.bounds),
                    overlays[i].dpi,
                    b.width,
                    b.height,
                    edge_values,
                    app_search.depth_ratio(i, b, overlays[i].dpi),
                );
                // Re-evaluate a stationary pointer against moving capsules.
                let hovered = home_pointer[i].and_then(|p| {
                    if signatures[i].2
                        || opening.value < 1.
                        || fields[i].sample(f64::from(p[0]) / scale, f64::from(p[1]) / scale) > 0.
                    {
                        None
                    } else {
                        home_views[i].as_ref().and_then(|v| v.hit(p[0], p[1]))
                    }
                });
                home_states[i].hovered = hovered;
                let target = home_layout(
                    &config,
                    &home_states[i],
                    b,
                    overlays[i].dpi,
                    &home_categories,
                );
                let old_view = home_views[i].clone();
                let mut ui_active = false;
                home_views[i] = target.map(|mut l| {
                    backgrounds[i].place(&mut l, b.width as f32, 0.);
                    let (mut view, active) = home_motions[i].update(l, dt);
                    let logo_dx = logo_vibrations[i].advance(dt);
                    view.logo_offset = [logo_dx * view.scale, 0.];
                    motion_active |= logo_vibrations[i].active();
                    view.status_values = status_values.clone();
                    view.status_slots = drawer_shared.slots.0;
                    view.clock_time = view.clock.and(clock_time);
                    view.clock_from = view.clock.and(clock_from);
                    view.clock_roll = clock_roll.value;
                    motion_active |= clock_roll.active();
                    view.hold = holds[i].progress();
                    motion_active |= backgrounds[i].place(&mut view, b.width as f32, dt);
                    if let Some(panel) = &mut view.background {
                        let available = (panel.header[2] - panel.header[0]) / view.scale - 16.;
                        panel.title = renderer
                            .fit_detail_text(&panel.title, available)
                            .map(|v| v.0)
                            .unwrap_or_default();
                    }
                    motion_active |= active;
                    ui_active = active;
                    view
                });
                let mut ui_changed = old_view != home_views[i]
                    || theme_paint_changed[i]
                    || shape_changed[i]
                    || quick_changed
                    || search_changed
                    || blur_changed[i];
                renderer.background_icons = backgrounds[i].icons.clone();
                renderer.detail_close = details[i].close_window.is_some();
                renderer.detail_usage = details[i].has_usage().then_some(details[i].usage);
                renderer.usage_reveal = details[i].rings.value;
                renderer.home_dock = home_views[i].clone();
                if let Some(view) = &renderer.home_dock {
                    for tab in &view.tabs {
                        if home_states[i].selected == Some(tab.category) {
                            home_states[i].first[tab.category.index()] = tab.first;
                        }
                    }
                }
                let fullscreen = tracker.fullscreen(overlays[i].monitor.bounds)
                    && !app_search.visible(i)
                    && !edge_reveals[i].visible()
                    && shape_reveals[i].is_none();
                if let Some(worker) = blur_worker.as_ref().filter(|_| frost_snapshot) {
                    let key = shell_geometry::frost_key(&tracker, overlays[i].monitor.bounds);
                    if let Some(c) = frost_plans[i].observe(key, !fullscreen) {
                        worker.snapshot(i, c.delay_ms());
                        let _ = writeln!(log, "frost_snapshot monitor={i} capture={c:?}");
                    }
                    // A panel or section starts opening: retake the snapshot
                    // now if windows changed since the last reveal capture,
                    // since a settle capture can land mid-animation.
                    let opening = edge_reveals[i].visible()
                        || drawer_monitors[i].drawer.progress() > 0.
                        || app_search.visible(i)
                        || quick_panels[i].growth.value > 0.;
                    if opening && !frost_opening[i] {
                        if let Some(c) = frost_plans[i].reveal() {
                            worker.snapshot(i, c.delay_ms());
                            let _ = writeln!(
                                log,
                                "frost_snapshot monitor={i} capture={c:?} reason=reveal"
                            );
                        }
                    }
                    frost_opening[i] = opening;
                }
                let detail_was_active = details[i].growth.active() || details[i].metrics.active();
                let old_detail_depth = details[i].depth;
                details[i].fit(
                    &renderer,
                    config
                        .frame
                        .border_left_thickness
                        .unwrap_or(config.frame.border_thickness),
                    b.width as f64 / scale,
                )?;
                details[i].growth.advance(dt);
                let old_height = details[i].height();
                details[i].metrics.advance(dt);
                let rings_before = details[i].rings.value;
                motion_active |= details[i].advance_rings(dt);
                // The ring reveal redraws the detail without any layout change.
                ui_changed |= details[i].rings.value != rings_before;
                if details[i].height() != old_height || details[i].depth != old_detail_depth {
                    let index = drags[i].free.len() - 2;
                    if let Some(pose) = &mut drags[i].free[index] {
                        let rail = config
                            .frame
                            .border_left_thickness
                            .unwrap_or(config.frame.border_thickness);
                        pose.size = [
                            (details[i].body_depth(b.width as f64 / scale) - rail).max(2.),
                            details[i].height(),
                        ];
                    }
                    pointer_changed[i] = true;
                }
                motion_active |= details[i].growth.active() || details[i].metrics.active();
                let mut nominal = hover_detail::sections(
                    &config,
                    b.width as f64 / scale,
                    b.height as f64 / scale,
                    &details[i],
                )
                .map_err(|e| windows_error(e.to_string()))?;
                system_drawer::reserve(
                    &mut nominal,
                    b.width as f64 / scale,
                    b.height as f64 / scale,
                    drawer_monitors[i].drawer.progress(),
                );
                if config.home_dock {
                    awl_core::performance::reserve(
                        &mut nominal,
                        b.width as f64 / scale,
                        b.height as f64 / scale,
                    );
                    awl_core::capture::reserve(&mut nominal);
                }
                if let Some(section) = nominal
                    .iter_mut()
                    .find(|s| s.id == awl_core::app_search::ID)
                {
                    (section.from, section.to) =
                        app_search.span(i, b.width as f64 / scale, b.height as f64 / scale);
                }
                if let Some(panel) = home_views[i].as_ref().and_then(|v| v.background.as_ref()) {
                    if let Some(section) = nominal.iter_mut().find(|s| s.id == background::TITLE_ID)
                    {
                        section.from = panel.header[1] as f64 / scale;
                        section.to = panel.header[3] as f64 / scale;
                        section.depth = panel.header[2] as f64 / scale;
                    }
                    if let Some(section) = nominal.iter_mut().find(|s| s.id == background::ID) {
                        background::configure(section, panel, scale);
                        if backgrounds[i].apps.is_empty() && panel.progress > 0. {
                            section.label = "No background apps".into();
                        }
                    }
                }
                if let Some((bounds, _)) = home_views[i]
                    .as_ref()
                    .and_then(|v| dock::overflow_geometry(v, scale))
                {
                    if let Some(section) = nominal
                        .iter_mut()
                        .find(|s| s.id == awl_core::home_dock::OVERFLOW_ID)
                    {
                        section.from = bounds[1];
                        section.to = bounds[3];
                        section.depth = bounds[2];
                    }
                }
                let was_returning = drags[i].is_returning();
                pointer_changed[i] |= drags[i].advance(dt);
                let returning = drags[i].is_returning();
                if was_returning && !returning {
                    let _ = writeln!(
                        log,
                        "section_return_settled monitor={i} detached_count={}",
                        drags[i].free.iter().flatten().count()
                    );
                }
                let old_depths = section_depths[i].clone();
                let mut section_moving = returning || edge_reveals[i].active() || detail_was_active;
                for (section_index, (depth, section)) in
                    section_depths[i].iter_mut().zip(&nominal).enumerate()
                {
                    if section.id == awl_core::home_dock::OVERFLOW_ID {
                        let progress = home_views[i]
                            .as_ref()
                            .and_then(|v| v.tabs.iter().find(|t| t.panel.is_some()))
                            .map_or(0., |t| t.selection);
                        *depth = section.depth * f64::from(progress);
                        section_moving |= old_depths[section_index] != *depth;
                        drags[i].reset(section_index);
                        continue;
                    }
                    if section.id == awl_core::app_search::ID {
                        *depth = awl_core::app_search::section_depth(
                            section.depth,
                            app_search.depth_ratio(i, b, overlays[i].dpi),
                        );
                        section_moving |= old_depths[section_index] != *depth;
                        continue;
                    }
                    if section.id == awl_core::performance::ID {
                        *depth = perf_panels[i].depth(section.depth);
                        section_moving |= old_depths[section_index] != *depth;
                        continue;
                    }
                    if section.id == awl_core::capture::SECTION_ID {
                        // Shaped by Awl Capture as a placed section below.
                        *depth = 0.;
                        continue;
                    }
                    if section.id == awl_core::quick_controls::DRAWER_ID {
                        *depth = awl_core::quick_controls::drawer_depth(
                            drawer_monitors[i].drawer.progress(),
                            b.width as f64 / scale,
                        );
                        section_moving |= old_depths[section_index] != *depth;
                        continue;
                    }
                    if section.id == awl_core::quick_controls::ID {
                        *depth = awl_core::quick_controls::depth(
                            quick_panels[i].growth.value,
                            drawer_monitors[i].drawer.progress(),
                            b.width as f64 / scale,
                        );
                        section_moving |= old_depths[section_index] != *depth;
                        continue;
                    }
                    if section.id == background::TITLE_ID {
                        *depth = 0.; // Header and grid share one field primitive to avoid union bulges.
                        section_moving |= old_depths[section_index] != *depth;
                        continue;
                    }
                    if section.id == background::ID {
                        let progress = home_views[i]
                            .as_ref()
                            .and_then(|v| v.background.as_ref())
                            .map_or(0., |p| if p.grid { p.progress } else { 0. });
                        *depth = section.depth * f64::from(progress);
                        section_moving |= old_depths[section_index] != *depth;
                        continue;
                    }
                    if section.id == hover_detail::ID {
                        *depth = details[i].active_depth(section.depth);
                        section_moving |= old_depths[section_index] != *depth;
                        if *depth == 0. {
                            drags[i].reset(section_index);
                        }
                        continue;
                    }
                    if section.id == power_section::ID {
                        let progress =
                            home_views[i].as_ref().map_or(0., |l| l.panel_progress) as f64;
                        *depth = section.depth * progress;
                        section_moving |= old_depths[section_index] != *depth;
                        if progress == 0.
                            && !home_states[i].power_open
                            && !home_states[i].power_hold
                        {
                            drags[i].reset(section_index);
                        }
                        continue;
                    }
                    if drags[i].ignores_push(section_index) {
                        continue;
                    }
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
                if let Some(index) = nominal.iter().position(|s| s.id == hover_detail::ID) {
                    shell_geometry::protect_detail(
                        &config,
                        &tracker,
                        &mut windows,
                        &mut opaque,
                        overlays[i].dpi,
                        hover_detail::coverage(
                            &nominal[index],
                            section_depths[i][index],
                            drags[i].free[index],
                        ),
                    );
                }
                if let Some(index) = nominal
                    .iter()
                    .position(|s| s.id == awl_core::home_dock::OVERFLOW_ID)
                {
                    let section = &nominal[index];
                    let bounds = (section_depths[i][index] > 0.).then_some([
                        0.,
                        section.from,
                        section_depths[i][index],
                        section.to,
                    ]);
                    shell_geometry::protect_detail(
                        &config,
                        &tracker,
                        &mut windows,
                        &mut opaque,
                        overlays[i].dpi,
                        bounds,
                    );
                }
                shell_geometry::protect_runtime_panels(
                    &config,
                    &tracker,
                    &mut windows,
                    &mut opaque,
                    overlays[i].dpi,
                    &nominal,
                    &section_depths[i],
                    |index| drags[i].free[index].is_some(),
                    [b.width as f64 / scale, b.height as f64 / scale],
                );
                shell_geometry::protect_detail(
                    &config,
                    &tracker,
                    &mut windows,
                    &mut opaque,
                    overlays[i].dpi,
                    capture_rects[i].map(|r| [r[0], 0., r[2], r[3]]),
                );
                motion_active |= section_moving;
                let content_only = (dock_changed || ui_changed)
                    && !pointer_changed[i]
                    && !section_moving
                    && old_depths == section_depths[i]
                    && signatures[i] == (windows.clone(), opaque.clone(), fullscreen)
                    && !region_conservative[i];
                if !pointer_changed[i]
                    && !dock_changed
                    && !ui_changed
                    && signatures[i] == (windows.clone(), opaque.clone(), fullscreen)
                    && old_depths == section_depths[i]
                    && !region_conservative[i]
                {
                    continue;
                }
                if fullscreen {
                    drags[i].cancel();
                    awl_platform::pointer::release(overlays[i].hwnd.0 as usize);
                    overlays[i].hide();
                    signatures[i] = (windows, opaque, true);
                    let _ = writeln!(
                        log,
                        "fullscreen_yield monitor={i} presents_suppressed=true input_suppressed=true"
                    );
                    continue;
                }
                if !renderer.gpu_active() && drags[i].phase() == awl_core::drag::Phase::Dragging {
                    drags[i].cancel();
                    dragged_release[i] = true;
                    awl_platform::pointer::release(overlays[i].hwnd.0 as usize);
                    let _ = writeln!(
                        log,
                        "section_drag_cancel monitor={i} reason=gpu_unavailable"
                    );
                }
                if drag_summaries[i].is_none()
                    && pointer_changed[i]
                    && (drags[i].phase() == awl_core::drag::Phase::Dragging
                        || drags[i].is_returning()
                        || dragged_release[i])
                {
                    drag_summaries[i] = Some(drag_summary::Summary::new());
                }
                let preparation_started = std::time::Instant::now();
                let rebuild_before = renderer.scene_rebuilds;
                let surfaces_before = scenes[i]
                    .as_ref()
                    .map_or(0, |scene| scene.content_surfaces());
                let start = std::time::Instant::now();
                let cpu_start = awl_platform::process_cpu_100ns()?;
                let capture_index = nominal
                    .iter()
                    .position(|s| s.id == awl_core::capture::SECTION_ID);
                let field = BorderField::new(
                    b.width as f64 / scale,
                    b.height as f64 / scale,
                    config
                        .border_spec(b.width as f64 / scale, b.height as f64 / scale)
                        .map_err(|e| windows_error(e.to_string()))?,
                )
                .and_then(|f| f.with_sections(nominal, config.frame.merge_blend_radius))
                .and_then(|f| f.with_section_depths(&section_depths[i]))
                .and_then(|f| drags[i].apply(f))
                .and_then(|f| match (capture_index, capture_rects[i]) {
                    // Awl Capture's bar, report or review page.
                    (Some(index), Some(r)) => f.with_free_section(
                        index,
                        [(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.],
                        [r[2] - r[0], r[3] - r[1]],
                    ),
                    _ => Ok(f),
                })
                .and_then(|f| f.with_windows(windows.clone(), spec))
                .map(BorderField::with_straight_edge_guard)
                .and_then(|f| {
                    f.without_rects(
                        opaque
                            .iter()
                            .enumerate()
                            .map(|(j, r)| WindowBite {
                                creation_id: j as u64,
                                piece_index: 0,
                                x0: r.x as f64 / scale,
                                y0: r.y as f64 / scale,
                                x1: r.right() as f64 / scale,
                                y1: r.bottom() as f64 / scale,
                            })
                            .collect(),
                    )
                })
                .map_err(|e| windows_error(e.into()))?;
                let color = if theme_motions[i].current.themed {
                    theme_motions[i].current.border
                } else {
                    config.color().map_err(|e| windows_error(e.to_string()))?
                };
                fields[i] = field.clone();
                if config.home_dock {
                    if let Some(layout) = &mut home_views[i] {
                        let snapshot = field
                            .shader_snapshot(b, overlays[i].dpi)
                            .map_err(|e| windows_error(e.into()))?;
                        power_section::place(layout, &snapshot);
                        if let Some(hook) = &edge_hook {
                            let mut rectangles = snapshot
                                .labels
                                .iter()
                                .zip(&section_depths[i])
                                .filter(|(_, depth)| **depth > 0.5)
                                .map(|(label, _)| {
                                    let r = label.bounds_physical;
                                    Rect {
                                        x: b.x + r[0].floor() as i32 - 6,
                                        y: b.y + r[1].floor() as i32 - 6,
                                        width: (r[2] - r[0]).ceil() as i32 + 12,
                                        height: (r[3] - r[1]).ceil() as i32 + 12,
                                    }
                                })
                                .collect::<Vec<_>>();
                            if let Some(view) = &drawer_views[i] {
                                let mon = overlays[i].monitor.bounds;
                                let strip = ((awl_core::quick_controls::WIDTH + 12.) * view.scale)
                                    .ceil() as i32;
                                let x = mon.x + view.rect[0].floor() as i32 - strip;
                                rectangles.push(Rect {
                                    x,
                                    y: mon.y,
                                    width: mon.right() - x,
                                    height: mon.height,
                                });
                            }
                            if quick_views[i].is_some() {
                                let mon = overlays[i].monitor.bounds;
                                let scale = overlays[i].dpi as f64 / 96.;
                                let width = ((awl_core::quick_controls::WIDTH as f64 + 12.) * scale)
                                    .ceil() as i32;
                                let half = (168. * scale).ceil() as i32;
                                let top = (mon.y + mon.height / 2 - half).max(mon.y);
                                let bottom = (mon.y + mon.height / 2 + half + 1).min(mon.bottom());
                                rectangles.push(Rect {
                                    x: mon.right() - width,
                                    y: top,
                                    width,
                                    height: bottom - top,
                                });
                            }
                            hook.set_controls(i, rectangles);
                        }
                    }
                    renderer.background_icons = backgrounds[i].icons.clone();
                    renderer.detail_close = details[i].close_window.is_some();
                    renderer.detail_usage = details[i].has_usage().then_some(details[i].usage);
                    renderer.usage_reveal = details[i].rings.value;
                    renderer.home_dock = home_views[i].clone();
                }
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
                let has_free = drags[i].free.iter().any(Option::is_some);
                let drag_active = drags[i].phase() == awl_core::drag::Phase::Dragging;
                let free_frame =
                    if renderer.gpu_active() && (has_free || pointer_changed[i] || was_returning) {
                        Some(
                            field
                                .motion_frame(b, overlays[i].dpi, &frames[i].strips)
                                .map_err(|e| windows_error(e.into()))?,
                        )
                    } else {
                        None
                    };
                let preparation_us = preparation_started.elapsed().as_micros() as u64;
                let mut region_us = 0;
                let mut region_reinstalled = false;
                // Keep all potentially revealed pixels in the motion superset.
                // The shader clips actual coverage; the worker restores exact input at settle.
                let motion_exclusions = if edge_reveals[i].visible() {
                    &[][..]
                } else {
                    &opaque[..]
                };
                let submission_started = std::time::Instant::now();
                // Interactive home UI never installs a larger invisible input
                // superset. Reuse the CPU contour path on geometry updates;
                // rendering keeps its fixed composition surfaces.
                let live_ui_input = config.home_dock;
                let geometry_moving = section_moving
                    || tracker.move_size_active()
                    || drag_active
                    || opening.active()
                    || ui_active;
                if renderer.gpu_active() {
                    exact_regions.set_motion_active(geometry_moving && !live_ui_input);
                    let region_started = std::time::Instant::now();
                    if !content_only {
                        if live_ui_input && geometry_moving {
                            // Draw first, input follows (owner decision 2026-12-01):
                            // the worker computes the same exact input and the
                            // newest generation is installed as soon as it is ready.
                            exact_generation += 1;
                            exact_requested[i] = exact_generation;
                            exact_regions.submit_live(
                                i,
                                exact_generation,
                                b,
                                overlays[i].dpi,
                                field.clone(),
                                opaque.clone(),
                            );
                            input_geometry_keys[i] = None;
                            region_conservative[i] = false;
                        } else if live_ui_input {
                            exact_generation += 1;
                            exact_requested[i] = exact_generation;
                            live_floor[i] = exact_generation;
                            let input_frame = FrameGeometry::input_from_field_cached(
                                b,
                                overlays[i].dpi,
                                &field,
                                &mut caches[i],
                            )
                            .map_err(|e| windows_error(e.into()))?;
                            contour_micros = input_frame.contour_micros;
                            rebuilt_tiles = caches[i].rebuilt_tiles;
                            let window = overlays[i].hwnd.0 as usize;
                            let unchanged = input_geometry_keys[i].as_ref().is_some_and(
                                |(hwnd, bounds, polygons, cuts)| {
                                    *hwnd == window
                                        && *bounds == b
                                        && polygons == &input_frame.polygons
                                        && cuts == &opaque
                                },
                            ) && !region_conservative[i];
                            if !unchanged {
                                (build, install) =
                                    overlays[i].apply_region_excluding(&input_frame, &opaque)?;
                                input_geometry_keys[i] =
                                    Some((window, b, input_frame.polygons, opaque.clone()));
                                region_reinstalled = true;
                            }
                            region_conservative[i] = false;
                        } else if let Some(frame) = &free_frame {
                            if let Some((built, installed)) = drag_regions[i].ensure(
                                &overlays[i],
                                &motion_regions[i],
                                &frame.strips[4..],
                                motion_exclusions,
                            )? {
                                build = built;
                                install = installed;
                                region_reinstalled = true;
                            }
                        } else if !region_conservative[i] {
                            (build, install) = overlays[i]
                                .apply_motion_region(&motion_regions[i], motion_exclusions)?;
                            region_reinstalled = true;
                        }
                    }
                    region_us = region_started.elapsed().as_micros() as u64;
                    region_conservative[i] |= !content_only && !live_ui_input;
                    if !content_only
                        && !live_ui_input
                        && !drag_active
                        && !section_moving
                        && !tracker.move_size_active()
                        && !opening.active()
                        && !ui_active
                    {
                        exact_generation += 1;
                        exact_requested[i] = exact_generation;
                        live_floor[i] = exact_generation;
                        exact_regions.submit(
                            i,
                            exact_generation,
                            b,
                            overlays[i].dpi,
                            field.clone(),
                            opaque.clone(),
                        );
                    }
                    let snapshot = field
                        .shader_snapshot(b, overlays[i].dpi)
                        .map_err(|e| windows_error(e.into()))?;
                    let render = if let Some(scene) = &mut scenes[i] {
                        renderer.update_scene(
                            scene,
                            free_frame.as_ref().unwrap_or(&frames[i]),
                            &snapshot,
                            color,
                        )
                    } else {
                        renderer
                            .attach_field(
                                overlays[i].hwnd,
                                free_frame.as_ref().unwrap_or(&frames[i]),
                                &snapshot,
                                color,
                            )
                            .map(|scene| scenes[i] = Some(scene))
                    };
                    if let Err(error) = render {
                        if !Renderer::is_device_loss(&error) {
                            return Err(error);
                        }
                        renderer_recovered = true;
                        input_geometry_keys.iter_mut().for_each(|key| *key = None);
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
                        app_search.suspend_input(&overlays);
                        renderer.report_live_objects();
                        for scene in scenes.drain(..).flatten() {
                            renderer.release_scene(scene);
                        }
                        renderer.purge_caches();
                        let mut cpu_renderer = Renderer::new_cpu()?;
                        cpu_renderer.frame_underlay = config.theme.frame_underlay;
                        // Keep the owner's live appearance (CONFIG_SLIDERS.md).
                        cpu_renderer.border_opacity = renderer.border_opacity;
                        cpu_renderer.section_tint = renderer.section_tint;
                        cpu_renderer.contrast = renderer.contrast;
                        cpu_renderer.reveal = opening.value;
                        cpu_renderer.logo = renderer.logo.clone();
                        cpu_renderer.theme = renderer.theme;
                        motion_active = true;
                        let old_renderer = std::mem::replace(&mut renderer, cpu_renderer);
                        if let Some(worker) = &blur_worker {
                            worker.request(true);
                        }
                        renderer.dock_icons = dock
                            .as_ref()
                            .map_or_else(Vec::new, dock::RunningDock::icons);
                        drop(old_renderer);
                        let handles_intermediate = awl_platform::process_handle_count();
                        let mut cpu_scenes = Vec::with_capacity(overlays.len());
                        let mut cpu_frames = Vec::with_capacity(overlays.len());
                        for j in 0..overlays.len() {
                            renderer.quick_controls = quick_views[j].clone();
                            renderer.system_drawer = drawer_views[j].clone();
                            renderer.theme = theme_motions[j].current;
                            app_search.sync(j, &mut renderer);
                            if let Err(e) = renderer.set_wallpaper(
                                j,
                                blurred_wallpapers[j].as_ref(),
                                blur_settings.saturation,
                                blur_settings.grain,
                            ) {
                                let _ = writeln!(log, "wallpaper_blur import_failed={e}");
                                blurred_wallpapers[j] = None;
                                if let Some(w) = &blur_worker {
                                    w.request(true);
                                }
                            }
                            renderer.theme_wipe =
                                theme_motions[j].active().then_some(awl_render::ThemeWipe {
                                    from: theme_motions[j].from,
                                    progress: theme_motions[j].progress,
                                    bounds: overlays[j].frame_bounds(),
                                    shape: None,
                                });
                            wallpaper_switch::apply(
                                &mut renderer,
                                shape_reveals[j],
                                shape_from[j],
                                overlays[j].frame_bounds(),
                            );
                            let color = if theme_motions[j].current.themed {
                                theme_motions[j].current.border
                            } else {
                                config.color().map_err(|e| windows_error(e.to_string()))?
                            };
                            renderer.detail_close = details[j].close_window.is_some();
                            renderer.detail_usage =
                                details[j].has_usage().then_some(details[j].usage);
                            renderer.home_dock = home_views[j].clone();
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
                                    exclude_from_capture(&overlays[j], hide_recordings, log);
                                    let _ = writeln!(
                                        log,
                                        "recreated overlay old_hwnd={:?} new_hwnd={:?}",
                                        old_hwnd, overlays[j].hwnd
                                    );
                                    if j == 0 {
                                        exact_regions.set_wake_hwnd(overlays[j].hwnd);
                                        hooks.update_target(overlays[j].hwnd);
                                        if let Some(clock) = &mut clock_timer {
                                            clock.set_window(overlays[j].hwnd)?;
                                        }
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
                            live_floor[j] = exact_generation;
                            region_conservative[j] = false;
                            drag_regions[j].clear();
                        }
                        let handles_cpu = awl_platform::process_handle_count();
                        let _ = writeln!(
                            log,
                            "device_loss_cpu_fallback handles_before={} handles_intermediate={} handles_cpu={}",
                            handles_before, handles_intermediate, handles_cpu
                        );

                        // 3. Re-probe GPU (CPU fallback used only during loss window)
                        match Renderer::new() {
                            Ok(mut gpu_renderer) if gpu_renderer.gpu_active() => {
                                gpu_renderer.frame_underlay = config.theme.frame_underlay;
                                // Keep the owner's live appearance (CONFIG_SLIDERS.md).
                                gpu_renderer.border_opacity = renderer.border_opacity;
                                gpu_renderer.section_tint = renderer.section_tint;
                                gpu_renderer.contrast = renderer.contrast;
                                gpu_renderer.logo = renderer.logo.clone();
                                gpu_renderer.theme = renderer.theme;
                                gpu_renderer.reveal = opening.value;
                                for s in cpu_scenes.drain(..).flatten() {
                                    renderer.release_scene(s);
                                }
                                renderer.purge_caches();
                                let old_cpu = std::mem::replace(&mut renderer, gpu_renderer);
                                if let Some(worker) = &blur_worker {
                                    worker.request(true);
                                }
                                drop(old_cpu);
                                renderer.dock_icons = dock
                                    .as_ref()
                                    .map_or_else(Vec::new, dock::RunningDock::icons);

                                let mut gpu_scenes = Vec::with_capacity(overlays.len());
                                for j in 0..overlays.len() {
                                    renderer.quick_controls = quick_views[j].clone();
                                    renderer.system_drawer = drawer_views[j].clone();
                                    renderer.theme = theme_motions[j].current;
                                    app_search.sync(j, &mut renderer);
                                    if let Err(e) = renderer.set_wallpaper(
                                        j,
                                        blurred_wallpapers[j].as_ref(),
                                        blur_settings.saturation,
                                        blur_settings.grain,
                                    ) {
                                        let _ = writeln!(log, "wallpaper_blur import_failed={e}");
                                        blurred_wallpapers[j] = None;
                                        if let Some(w) = &blur_worker {
                                            w.request(true);
                                        }
                                    }
                                    renderer.theme_wipe = theme_motions[j].active().then_some(
                                        awl_render::ThemeWipe {
                                            from: theme_motions[j].from,
                                            progress: theme_motions[j].progress,
                                            bounds: overlays[j].frame_bounds(),
                                            shape: None,
                                        },
                                    );
                                    wallpaper_switch::apply(
                                        &mut renderer,
                                        shape_reveals[j],
                                        shape_from[j],
                                        overlays[j].frame_bounds(),
                                    );
                                    let color = if theme_motions[j].current.themed {
                                        theme_motions[j].current.border
                                    } else {
                                        config.color().map_err(|e| windows_error(e.to_string()))?
                                    };
                                    renderer.detail_close = details[j].close_window.is_some();
                                    renderer.detail_usage =
                                        details[j].has_usage().then_some(details[j].usage);
                                    renderer.home_dock = home_views[j].clone();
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
                                            exclude_from_capture(
                                                &overlays[j],
                                                hide_recordings,
                                                log,
                                            );
                                            let _ = writeln!(
                                                log,
                                                "recreated overlay old_hwnd={:?} new_hwnd={:?}",
                                                old_hwnd, overlays[j].hwnd
                                            );
                                            if j == 0 {
                                                exact_regions.set_wake_hwnd(overlays[j].hwnd);
                                                hooks.update_target(overlays[j].hwnd);
                                                if let Some(clock) = &mut clock_timer {
                                                    clock.set_window(overlays[j].hwnd)?;
                                                }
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
                        app_search.resume_input().map_err(|_| {
                            awl_platform::native_error("Search input restart failed".into())
                        })?;
                    }
                } else {
                    let profiling = std::env::var_os("AWL_PROFILE_CONTOURS").is_some();
                    if profiling {
                        awl_core::profile_start();
                    }
                    if let Some(summary) = &mut drag_summaries[i] {
                        summary.contours += 1;
                    }
                    let frame = FrameGeometry::from_field_cached(
                        b,
                        overlays[i].dpi,
                        &field,
                        &mut caches[i],
                    )
                    .and_then(|frame| field.surface_frame(frame, overlays[i].dpi))
                    .map_err(|e| windows_error(e.into()))?;
                    profile = profiling.then(awl_core::profile_finish);
                    contour_micros = frame.contour_micros;
                    rebuilt_tiles = caches[i].rebuilt_tiles;
                    if !pointer_changed[i]
                        && !dock_changed
                        && !ui_changed
                        && frame.polygons == frames[i].polygons
                        && frame.labels == frames[i].labels
                        && opaque == signatures[i].1
                        && !signatures[i].2
                        && !region_conservative[i]
                    {
                        signatures[i] = (windows, opaque, false);
                        continue;
                    }
                    (build, install) = if has_free || pointer_changed[i] {
                        overlays[i].apply_region_excluding(&frame, &opaque)?
                    } else if section_moving {
                        overlays[i].apply_motion_region(&motion_regions[i], motion_exclusions)?
                    } else {
                        overlays[i].apply_region_excluding(&frame, &opaque)?
                    };
                    region_conservative[i] = section_moving;
                    if let Some(scene) = &mut scenes[i] {
                        let snapshot = field
                            .shader_snapshot(b, overlays[i].dpi)
                            .map_err(|e| windows_error(e.into()))?;
                        renderer.update_scene(scene, &frame, &snapshot, color)?;
                    } else {
                        scenes[i] = Some(renderer.attach(overlays[i].hwnd, &frame, color)?);
                    }
                    frames[i] = frame;
                }
                callback_present_wait += renderer.last_present_wait_ns;
                if let Some(summary) = &mut drag_summaries[i] {
                    let wait = renderer.last_present_wait_ns;
                    profiled_updates[i] = true;
                    summary.preparation_us += preparation_us;
                    summary.region_us += region_us;
                    summary.submission_us += (submission_started
                        .elapsed()
                        .as_nanos()
                        .saturating_sub(wait)
                        .saturating_sub(u128::from(region_us) * 1000)
                        / 1000) as u64;
                    summary.regions += u64::from(region_reinstalled);
                    let rebuilds = renderer.scene_rebuilds.saturating_sub(rebuild_before);
                    summary.rebuilds += rebuilds;
                    if scenes[i]
                        .as_ref()
                        .map_or(0, |scene| scene.content_surfaces())
                        == surfaces_before
                    {
                        summary.position_rebuilds += rebuilds;
                    }
                    generation += 1;
                    signatures[i] = (windows, opaque, false);
                    continue;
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
                let _ = writeln!(
                    log,
                    "scene_content monitor={i} surfaces={} rebuilds={} swaps={}",
                    scenes[i]
                        .as_ref()
                        .map_or(0, |scene| scene.content_surfaces()),
                    renderer.scene_rebuilds,
                    renderer.populated_swaps
                );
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
            let callback_elapsed = update_started.elapsed().as_nanos();
            for i in 0..drag_summaries.len() {
                if profiled_updates[i] {
                    if let Some(summary) = &mut drag_summaries[i] {
                        summary.record(callback_elapsed, callback_present_wait);
                    }
                }
                if !matches!(
                    drags[i].phase(),
                    awl_core::drag::Phase::Dragging | awl_core::drag::Phase::Returning
                ) {
                    if let Some(summary) = drag_summaries[i].take() {
                        let b = overlays[i].monitor.bounds;
                        summary.write(log, i, b.width, b.height);
                        let _ = writeln!(
                            log,
                            "generation={generation} presents={} commits={} drag_settled=true",
                            renderer.presents, renderer.commits
                        );
                    }
                }
            }
            if !drags.iter().any(|drag| {
                matches!(
                    drag.phase(),
                    awl_core::drag::Phase::Dragging | awl_core::drag::Phase::Returning
                )
            }) {
                let _ = log.flush();
            }
            if was_opening && !opening.active() {
                let _ = writeln!(
                    log,
                    "generation={generation} presents={} commits={} opening_settled=true",
                    renderer.presents, renderer.commits
                );
            }
            // Awl Capture recording (step 2). Frost snapshots stop before Awl
            // is lifted into the recording and restart after it is excluded
            // again (the order Config's "Hide Awl from recordings" uses).
            let resume_snapshots = |log: &mut File| {
                if let Some(worker) = blur_worker.as_ref().filter(|_| frost_snapshot) {
                    worker.set_snapshots(true);
                    for j in 0..overlays.len() {
                        worker.snapshot(j, 0);
                    }
                    let _ = writeln!(log, "capture frost_snapshots resumed");
                }
            };
            if capture_prefs {
                if let Some(session) = &capture {
                    app_search.set_capture_prefs(session.model.quality, session.model.mic);
                }
            }
            if let (Some(area), Some(session)) = (capture_record, capture.as_mut()) {
                if let Some(worker) = blur_worker.as_ref().filter(|_| frost_snapshot) {
                    worker.set_snapshots(false);
                }
                match session.start_recording(area, &overlays, &renderer, &mut *log) {
                    // The report hangs from the border at the top right.
                    Ok(()) => motion_active = true,
                    Err(_) => {
                        resume_snapshots(&mut *log);
                        capture_close = true;
                    }
                }
            }
            if capture_stop {
                if let Some(session) = capture.as_mut().filter(|c| c.recording()) {
                    session.stop_recording(&mut renderer, &mut *log);
                    resume_snapshots(&mut *log);
                    // The review page slides out of the border.
                    motion_active = true;
                }
            }
            if let Some(session) = capture.as_mut().filter(|_| !capture_close) {
                if let Some(change) = session.take_region_change() {
                    let i = session.monitor;
                    overlays[i].set_extra_region(change)?;
                    overlays[i].apply_region_excluding(&frames[i], &signatures[i].1)?;
                }
            }
            // Awl Capture: paint its layer or pill, or close it and give the
            // overlay its own region back.
            if capture_close {
                if let Some(session) = capture.take() {
                    let i = session.monitor;
                    let recording = session.recording();
                    session.close(&mut renderer, &overlays[i]);
                    awl_platform::set_move_cursor(false);
                    // The section closes: the field rebuilds without it.
                    capture_views[i] = None;
                    capture_rects[i] = None;
                    motion_active = true;
                    if recording {
                        resume_snapshots(&mut *log);
                    }
                    overlays[i].apply_region_excluding(&frames[i], &signatures[i].1)?;
                    let _ = writeln!(log, "capture closed monitor={i}");
                }
            } else if let Some(session) = &mut capture {
                let i = session.monitor;
                if let Err(error) = session.draw(&mut renderer, scenes[i].as_ref(), &mut *log) {
                    let _ = writeln!(log, "capture draw_failed error={error}");
                    if let Some(session) = capture.take() {
                        let recording = session.recording();
                        session.close(&mut renderer, &overlays[i]);
                        awl_platform::set_move_cursor(false);
                        capture_views[i] = None;
                        capture_rects[i] = None;
                        motion_active = true;
                        if recording {
                            resume_snapshots(&mut *log);
                        }
                        overlays[i].apply_region_excluding(&frames[i], &signatures[i].1)?;
                    }
                }
            }
            if let Some(update) = clock_update {
                let exclusive = !renderer_recovered
                    && renderer.presents >= clock_counters_before.0
                    && renderer.commits >= clock_counters_before.1
                    && update.cause == awl_platform::clock::Cause::Minute
                    && clock_changed
                    && !was_animating
                    && !motion_active
                    && events.is_empty()
                    && !lost
                    && !had_pointer_events
                    && !had_outside_presses
                    && !status_changed
                    && !apps_changed
                    && !edge_changed
                    && !completion_activity
                    && !icons_ready
                    && !pointer_changed.iter().any(|v| *v)
                    && !tracker.move_size_active();
                let _ = writeln!(
                    log,
                    "clock_update cause={} exclusive={exclusive} epoch_minute={} presents_delta={} commits_delta={} presents={} commits={}",
                    update.cause.label(),
                    update.epoch_minute,
                    renderer.presents.saturating_sub(clock_counters_before.0),
                    renderer.commits.saturating_sub(clock_counters_before.1),
                    renderer.presents,
                    renderer.commits
                );
                let _ = log.flush();
            }
            Ok(motion_active)
        })?;
    }
    // Quit first removes interception and deadline wakes, before exit reporting
    // or destroying HWNDs. Search::drop covers error/unwind exits as well.
    app_search.suspend_input(&overlays);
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
    // Never include potentially sensitive text in a panic report. Release the
    // transient hook even for the release profile's aborting panic path.
    std::panic::set_hook(Box::new(|_| awl_platform::app_search::emergency_unhook()));
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|s| s == "--restore-taskbar") {
        let code = if awl_platform::taskbar_guard::restore_all().is_ok() {
            0
        } else {
            1
        };
        std::process::exit(code);
    }
    if args.get(1).is_some_and(|s| s == "--taskbar-guard") {
        let result = (|| -> Result<(), Box<dyn Error>> {
            let owner = args.get(2).ok_or("guard owner missing")?.parse()?;
            let born = args.get(3).ok_or("guard identity missing")?.parse()?;
            awl_platform::taskbar_guard::run_guard(
                owner,
                born,
                args.get(4).ok_or("ready name missing")?,
                args.get(5).ok_or("stop name missing")?,
            )?;
            Ok(())
        })();
        std::process::exit(if result.is_ok() { 0 } else { 1 });
    }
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
/// Snapshot frost: keep Awl's overlay out of its own snapshot. Off restores
/// normal capture (Awl visible in screenshots and recordings).
fn exclude_from_capture(overlay: &Overlay, exclude: bool, log: &mut File) {
    match awl_platform::screen_snapshot::exclude_from_capture(overlay.hwnd, exclude) {
        Ok(()) => {
            if exclude {
                let _ = writeln!(log, "frost_snapshot exclude_from_capture=true");
            }
        }
        Err(e) => {
            let _ = writeln!(log, "frost_snapshot exclude_from_capture_error={e}");
        }
    }
}

/// NOTIFICATION_ACCESS.md gate N4: the embedded manifest and the sparse
/// package manifest name the same identity and the exact capabilities.
#[cfg(test)]
mod identity_manifest_tests {
    fn attr<'a>(xml: &'a str, element: &str, name: &str) -> &'a str {
        let start = xml.find(&format!("<{element} ")).expect(element);
        let tag = &xml[start..start + xml[start..].find('>').unwrap()];
        let key = format!("{name}=\"");
        let at = tag.find(&key).expect(name) + key.len();
        &tag[at..at + tag[at..].find('"').unwrap()]
    }
    #[test]
    fn embedded_and_package_manifests_match() {
        let embedded = include_str!("../awl.manifest");
        let package = include_str!("../../../packaging/identity/AppxManifest.xml");
        assert_eq!(
            attr(embedded, "msix", "packageName"),
            attr(package, "Identity", "Name")
        );
        assert_eq!(attr(embedded, "msix", "packageName"), "Awl.Flow");
        assert_eq!(
            attr(embedded, "msix", "publisher"),
            attr(package, "Identity", "Publisher")
        );
        assert_eq!(
            attr(embedded, "msix", "applicationId"),
            attr(package, "Application", "Id")
        );
        assert_eq!(attr(package, "Application", "Executable"), "Awl-Flow.exe");
        // AWL_100.md U6: publisher CN=Awl-Flow (the unsigned-package OID is
        // refused in an exe manifest), version 1.0.0.0; common controls 6
        // for the update task dialog.
        assert_eq!(attr(package, "Identity", "Publisher"), "CN=Awl-Flow");
        assert_eq!(attr(package, "Identity", "Version"), "1.0.0.0");
        assert!(embedded.contains("Microsoft.Windows.Common-Controls\" version=\"6.0.0.0\""));
        let capabilities: Vec<&str> = package
            .match_indices("Capability Name=\"")
            .map(|(i, m)| {
                let rest = &package[i + m.len()..];
                &rest[..rest.find('"').unwrap()]
            })
            .collect();
        assert_eq!(
            capabilities,
            [
                "userNotificationListener",
                "runFullTrust",
                "unvirtualizedResources"
            ]
        );
        assert_eq!(attr(package, "uap:VisualElements", "AppListEntry"), "none");
    }
}

/// Battery for the Performance panel, from the status watcher.
fn perf_power(s: &awl_core::system_status::Snapshot) -> awl_core::performance::Power {
    use awl_core::{performance::Power, system_status::Battery};
    match (s.battery, s.charge) {
        (Battery::Absent | Battery::Unknown, _) | (_, None) => Power::None,
        (Battery::Charging, Some(c)) => Power::Charging(c),
        (Battery::Discharging, Some(c)) => Power::OnBattery(c),
        (Battery::PluggedIn | Battery::Idle, Some(c)) => Power::PluggedIn(c),
    }
}

/// Apply the owner's appearance (CONFIG_SLIDERS.md) to the renderer and the
/// shared motion settings. The defaults reproduce the config file exactly.
fn apply_appearance(
    renderer: &mut Renderer,
    a: &awl_core::appearance::Appearance,
    config: &awl_config::Config,
) {
    let blur = &config.theme.wallpaper_blur;
    if config.home_dock {
        renderer.border_opacity = a.frost;
    }
    renderer.section_tint =
        awl_core::appearance::section_tint(a.frost, blur.tint_opacity, blur.section_tint_opacity);
    renderer.contrast = a.contrast;
    awl_core::ui_motion::set_speed(a.speed);
    awl_core::ui_motion::set_springiness(a.springiness);
}

#[cfg(test)]
mod rename_tests {
    /// AWL_FLOW_RENAME.md N1: the data files live under Awl-Flow, and no
    /// product source names the old identity outside its tests, except the
    /// carry-over and legacy auto-start constant.
    #[test]
    fn n1_names_and_data_paths() {
        use std::path::{Path, PathBuf};
        let local = Path::new("D:/local");
        for p in [
            awl_core::system_panel::Slots::path(local),
            awl_core::product::data_path(local, "settings.json"),
        ] {
            assert!(p.starts_with("D:/local/Awl-Flow"), "{p:?}");
        }
        if std::env::var_os("LOCALAPPDATA").is_some() {
            for p in [
                super::settings::Settings::path().unwrap(),
                super::search_preferences::Preferences::path().unwrap(),
                super::wallpaper_library::store_path().unwrap(),
            ] {
                assert_eq!(
                    p.parent().unwrap().file_name().unwrap(),
                    "Awl-Flow",
                    "{p:?}"
                );
            }
        }
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut offenders = Vec::new();
        let mut stack = vec![root.join("apps"), root.join("crates")];
        while let Some(dir) = stack.pop() {
            for e in std::fs::read_dir(&dir).unwrap().flatten() {
                let p = e.path();
                let name = p.file_name().unwrap().to_string_lossy().to_string();
                if p.is_dir() {
                    if !["target", "tests", "examples"].contains(&name.as_str()) {
                        stack.push(p);
                    }
                    continue;
                }
                if !name.ends_with(".rs") || name.contains("tests") || name == "product.rs" {
                    continue;
                }
                let text = std::fs::read_to_string(&p).unwrap();
                let product = without_test_modules(&text);
                if product.contains("Awl-Rust-Dev") || product.contains("Awl.Rust.Dev") {
                    offenders.push(p);
                }
            }
        }
        assert!(offenders.is_empty(), "{offenders:?}");
        // The scan sees product code: it finds the name in a product line.
        let sample = concat!(
            "fn a() {}\n#[cfg(test)]\nmod t {\n fn b() { \"{x}\" }\n}\n",
            "const N: &str = \"Awl-Rust-",
            "Dev\";\n"
        );
        assert!(without_test_modules(sample).contains("Awl-Rust-Dev"));
        assert!(!without_test_modules(sample).contains("fn b"));
        // And it keeps this file's product code (late in the file too).
        let main = std::fs::read_to_string(root.join("apps/awl/src/main.rs")).unwrap();
        let kept = without_test_modules(&main);
        assert!(kept.contains("fn options()") && kept.contains("fn runner_sound("));
        assert!(kept.contains("product::carry_over") && !kept.contains("fn n1_names"));
    }
    /// The text with every inline `#[cfg(test)] mod name { ... }` removed
    /// (braces counted; `#[cfg(test)] mod name;` declarations stay).
    fn without_test_modules(text: &str) -> String {
        let mut out = String::new();
        let mut rest = text;
        while let Some(at) = rest.find("#[cfg(test)]") {
            out.push_str(&rest[..at]);
            let after = &rest[at + "#[cfg(test)]".len()..];
            let head = after.trim_start();
            // Brace characters by code so this function's own braces stay
            // balanced when the scan reads this file.
            const OPEN: char = '\u{7b}';
            const CLOSE: char = '\u{7d}';
            let line_end = head.find('\n').unwrap_or(head.len());
            if head.starts_with("mod ") && head[..line_end].trim_end().ends_with(OPEN) {
                let open = after.find(OPEN).unwrap();
                let mut depth = 0i32;
                let mut end = after.len();
                for (i, c) in after[open..].char_indices() {
                    match c {
                        OPEN => depth += 1,
                        CLOSE => {
                            depth -= 1;
                            if depth == 0 {
                                end = open + i + 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                rest = &after[end..];
            } else {
                rest = after;
            }
        }
        out.push_str(rest);
        out
    }
}
