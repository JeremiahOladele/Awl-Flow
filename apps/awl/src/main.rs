#![windows_subsystem = "windows"]

#[cfg(test)]
mod animation_lag_tests;
mod app_search;
#[cfg(test)]
mod app_search_tests;
#[cfg(test)]
mod auto_hide_tests;
mod background;
mod browse;
mod extensions;
mod high_scores;
mod core_ext;
mod scripts;
mod timed;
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
mod recent;
mod search_descriptions;
mod search_preferences;
mod settings;
mod shell_geometry;
mod system_drawer;
#[cfg(test)]
mod system_drawer_native_tests;
mod terminal;
mod tools;
mod updater;
mod wallpaper_blur;
#[cfg(test)]
mod wallpaper_blur_tests;
mod wallpaper_frame;
mod wallpaper_library;
mod wallpaper_replay;
mod wallpaper_switch;
mod wallpaper_theme;
mod weather;
mod lyrics;
mod spotify;

use awl_config::Config;
use awl_core::{BorderField, ContourCache, FrameGeometry, Rect, WindowBite, WindowSpec};
use awl_platform::{Apartment, Overlay, QuitHotkey};
use awl_render::Renderer;
use std::{error::Error, fs::File, io::Write, path::{Path, PathBuf}};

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
/// AWL_155: whose volume the Media tab's slider reads and sets: the
/// playing app, else Awl's own built-in player (Awl Web).
fn volume_target(
    media: &Option<awl_core::dashboard::Media>,
    web: &Option<awl_platform::awl_web::Handle>,
) -> Option<(String, String)> {
    let site = web.as_ref().map(|w| w.site()).unwrap_or_default();
    awl_platform::app_volume::target(media.as_ref().map(|m| (m.app_id.as_str(), m.source.as_str())), &site)
}
/// AWL_155: a game-maker game's sounds, synthesized once.
fn custom_sound(sound: awl_core::game_maker::Sound) -> &'static [u8] {
    use awl_core::game_maker::{Sound, wav};
    static SOUNDS: std::sync::OnceLock<[Vec<u8>; 4]> = std::sync::OnceLock::new();
    let all = SOUNDS.get_or_init(|| [wav(Sound::Point), wav(Sound::Hit), wav(Sound::Jump), wav(Sound::Win)]);
    &all[match sound {
        Sound::Point => 0,
        Sound::Hit => 1,
        Sound::Jump => 2,
        Sound::Win => 3,
    }]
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

/// AWL_146: Awl Snake's eat blip, synthesized once.
fn snake_sound(sound: awl_core::snake::Sound) -> &'static [u8] {
    use awl_core::snake::{Sound, wav};
    static EAT: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    match sound {
        Sound::Eat => EAT.get_or_init(|| wav(Sound::Eat)),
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
    /// AWL_131.md: save the current wallpaper's frame ahead of a switch.
    prepare_wallpaper: bool,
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
        prepare_wallpaper: false,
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
            "--prepare-wallpaper" => result.prepare_wallpaper = true,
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
    if result.prepare_wallpaper && !log_explicit {
        // One file, replaced each time: prepares run every picker open.
        result.log.set_file_name("wallpaper-prepare.log");
    }
    Ok(result)
}

/// AWL_160: the Christmas touches for the local date.
fn festive_now(on: bool) -> Option<awl_core::festive::Festive> {
    let t = awl_platform::clock::local_now();
    awl_core::festive::state(on, t.1, t.2, t.4)
}
/// The saved Recent list when the category is on; turning it off deletes
/// the file (AWL_110 R5).
fn recent_list(on: bool) -> recent::Recent {
    let Some(path) = recent::Recent::path() else {
        return Default::default();
    };
    if on {
        recent::Recent::load(&path)
    } else {
        let _ = recent::Recent::remove(&path);
        Default::default()
    }
}

/// AWL_110 G3: a monitor's overlay hides in game mode or for a fullscreen
/// app, but never while a capture is open on it.
fn yields(game: bool, fullscreen: bool, capture_here: bool) -> bool {
    !capture_here && (game || fullscreen)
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
    if options.prepare_wallpaper {
        return wallpaper_switch::prepare(options.monitor, log);
    }
    let mut config = Config::load(options.config.as_deref())?;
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
    if awl_platform::running_elsewhere() {
        writeln!(log, "already_running=true")?;
        return Ok(());
    }
    // Ctrl+Alt+Shift+Q may belong to another app: Awl Flow still starts
    // (AWL_101 B2); quit stays in search (>Quit Awl).
    let _hotkey = match QuitHotkey::new() {
        Ok(hotkey) => Some(hotkey),
        Err(error) => {
            writeln!(log, "quit_hotkey=unavailable error={error}")?;
            None
        }
    };
    // AWL_110.md game mode: Ctrl+Alt+Shift+G; optional like the quit hotkey.
    let _game_hotkey = match awl_platform::GameHotkey::new() {
        Ok(hotkey) => {
            writeln!(log, "game_hotkey=ctrl+alt+shift+g")?;
            Some(hotkey)
        }
        Err(error) => {
            writeln!(log, "game_hotkey=unavailable error={error}")?;
            None
        }
    };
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
        // The outset slider can grow the border up to OUTSET_MAX (AWL_120 D4).
        + config
            .frame
            .border_thickness
            .max(f64::from(awl_core::appearance::OUTSET_MAX))
        + config.frame.inner_corner_radius / 4.
        + 3.;
    let mut scenes = Vec::new();
    let mut frames = Vec::new();
    let mut signatures = Vec::new();
    let mut caches = Vec::new();
    let mut section_depths: Vec<Vec<f64>> = Vec::new();
    let mut motion_active = true;
    let mut motion_regions = Vec::new();
    // AWL_152: each monitor's motion superset sections, to add border
    // extension sections to when they change.
    let mut motion_bases: Vec<Vec<awl_core::Section>> = Vec::new();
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
        // AWL_130.md: Compressor/Converter workers wake this thread.
        app_search.set_wake(awl_platform::current_thread());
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
    let appearance = app_search.appearance_default_with(
        config.theme.wallpaper_blur.tint_opacity,
        config
            .frame
            .border_top_thickness
            .unwrap_or(config.frame.border_thickness) as f32,
    );
    set_outset(&mut config, appearance.outset);
    apply_appearance(&mut renderer, &appearance, &config);
    // AWL_149: the owner's appearance and the config's shape, under any
    // visual extension (disabling one gives these back exactly).
    let mut user_appearance = appearance;
    let ext_base = (
        config.frame.inner_corner_radius,
        config.frame.border_box_corner_radius,
        config.frame.window_corner_radius,
        config.frame.merge_blend_radius,
    );
    let mut ext_visual: Option<awl_core::extensions::Visual> = None;
    // Awl Capture (AWL_CAPTURE_SCREENSHOTS.md): Print Screen opens it when on.
    let print_screen = app_search.print_screen_default() && config.home_dock;
    awl_platform::app_search::set_print_screen(print_screen);
    writeln!(log, "print_screen_capture={print_screen}")?;
    // Recent apps (AWL_110.md): off unless turned on in Config.
    let recent_apps = app_search.recent_default();
    if let Some(dock) = dock.as_mut() {
        let list = recent_list(recent_apps);
        dock.set_recent(recent_apps, list);
    }
    writeln!(log, "recent_apps={recent_apps}")?;
    renderer.festive = festive_now(app_search.christmas_on());
    writeln!(log, "festive={}", renderer.festive.is_some())?;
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
    // AWL_150: every game's best score.
    drawer_shared.scores = high_scores::HighScores::load(high_scores::HighScores::default_path());
    let mut ext_revision = 0u64;
    // AWL_151: schedules (one alarm at the next boundary; nothing while
    // none is on). AWL_152: core extensions' scripts and sections.
    let mut timed_runner = timed::Runner { applied: app_search.schedule_applied() };
    let schedule_alarm = awl_platform::alarm::Alarm::new(awl_platform::current_thread());
    let mut schedules: Vec<(String, awl_core::schedule::Schedule)> = Vec::new();
    let mut cores = core_ext::Cores::default();
    let mut border_states: Vec<Vec<awl_core::core_extension::SectionState>> = vec![Vec::new(); overlays.len()];
    let mut border_views: Vec<Vec<awl_core::core_extension::SectionView>> = vec![Vec::new(); overlays.len()];
    let mut script_typing: Option<usize> = None;
    let mut border_defs: Vec<(String, awl_core::core_extension::SectionDef)> = Vec::new();
    let mut border_areas: Vec<Vec<[f64; 4]>> = vec![Vec::new(); overlays.len()];
    let mut ext_motion: Vec<Vec<awl_core::Section>> = vec![Vec::new(); overlays.len()];
    let mut device_seen = scripts::Device::default();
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
    // AWL_153: saved songs and playlists (shared by every monitor's panel).
    let playlists_path = std::env::var_os("LOCALAPPDATA")
        .map(|p| awl_core::product::data_path(std::path::Path::new(&p), "playlists.json"));
    {
        let lists = playlists_path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|t| awl_core::playlists::Playlists::from_json(&t))
            .unwrap_or_default();
        writeln!(log, "playlists load lists={} songs={}", lists.lists.len(), lists.lists.iter().map(|l| l.songs.len()).sum::<usize>())?;
        for p in &mut perf_panels {
            p.library.playlists = lists.clone();
        }
    }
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
    // AWL_133.md: the bottom-right status window per monitor, and the one
    // keep-awake request (this thread's; dropped, it is turned off).
    let mut status_panels: Vec<awl_core::status_window::Panel> =
        (0..overlays.len()).map(|_| Default::default()).collect();
    let mut status_views: Vec<Option<awl_core::status_window::View>> = vec![None; overlays.len()];
    let mut keep_awake = awl_platform::keep_awake::Windows::default();
    // AWL_121: rebuild the field while the panel resizes and once after.
    let mut perf_was_reshaping = vec![false; overlays.len()];
    // AWL_147 fix: Search's span last frame. A width change (Quick Browse
    // widening at full height) reshapes the field like a depth change.
    let mut search_spans: Vec<Option<(f64, f64)>> = vec![None; overlays.len()];
    // AWL_120 D5: the Dashboard's weather (fetched when it shows and is
    // stale) and now playing (session events wake the loop).
    let mut weathers =
        weather::Weathers::new(awl_platform::current_thread(), app_search.weather_place());
    let media_watcher = config
        .home_dock
        .then(|| awl_platform::media::Watcher::new(awl_platform::current_thread()))
        .and_then(|w| match w {
            Ok(w) => Some(w),
            Err(error) => {
                let _ = writeln!(log, "media_sessions=unavailable error={error}");
                None
            }
        });
    let mut media_now: Option<awl_core::dashboard::Media> = None;
    // AWL_156: the song stopped from the Media tab (hidden until it plays).
    let mut media_stopped: Option<awl_core::media_tab::Stopped> = None;
    // AWL_135: the Media tab's lyrics (LRCLIB, per song, only while the tab
    // shows) and its one-shot redraw alarm (only while it shows and plays).
    let mut lyrics_cache = lyrics::LyricsCache::new(awl_platform::current_thread());
    // AWL_140: Spotify (signed in once; the sealed token is loaded here),
    // the panel whose library last asked it something, the monitor whose
    // library field holds the keyboard, and the Media tab's last state
    // (opening it asks Windows for the volume).
    // AWL_143: Awl Web, the web player (its thread is idle until a page
    // is opened; no browser runs before that).
    let awl_web = std::env::var_os("LOCALAPPDATA")
        .map(|p| awl_core::product::data_path(std::path::Path::new(&p), "web"))
        .and_then(|profile| match awl_platform::awl_web::AwlWeb::start(profile, awl_platform::current_thread()) {
            Ok(w) => Some(w),
            Err(e) => {
                let _ = writeln!(log, "awl_web=unavailable error={e}");
                None
            }
        });
    let awl_web_handle = awl_web.as_ref().map(|w| w.handle());
    app_search.set_web(awl_web_handle.clone());
    // AWL_149: extensions installed in %LOCALAPPDATA%\Awl-Flow\extensions.
    if let Some(dir) = extensions::default_dir() {
        let enabled = app_search.enabled_extensions();
        app_search.set_extensions(extensions::Manager::new(dir, &enabled, app_search.extension_config(), extensions::https()));
    }
    let mut awl_web_status = awl_platform::awl_web::Status::Idle;
    let mut spotify = spotify::Spotify::new(
        awl_platform::current_thread(),
        spotify::token_path(),
        awl_web_handle.clone(),
    );
    let mut spotify_panel = 0usize;
    let mut media_typing: Option<usize> = None;
    // AWL_157: the Terminal tab: its jobs, folder, typing panel, lines to
    // run, a command waiting on the extensions list or an install, and a
    // Spotify search whose first song should play.
    let mut term_jobs = terminal::Jobs::new(awl_platform::current_thread());
    let mut term_cwd: std::path::PathBuf =
        std::env::var_os("USERPROFILE").map(Into::into).unwrap_or_else(|| ".".into());
    let mut term_typing: Option<usize> = None;
    let mut term_runs: Vec<(usize, String)> = Vec::new();
    let mut term_wait: Option<(usize, TermWait)> = None;
    let mut term_owner = 0usize;
    let mut term_play: Option<usize> = None;
    for p in &mut perf_panels {
        p.terminal.folder = terminal::folder_name(&term_cwd);
        p.terminal.push(
            awl_core::terminal::Kind::Dim,
            "Awl Flow terminal. Type help, or end any command with ? to see its options.",
        );
    }
    let mut media_tab_was_open = vec![false; overlays.len()];
    for p in &mut perf_panels {
        p.library.client_id = spotify.client_id();
        if spotify.signed_in() {
            p.library.account = awl_core::music_library::Account::SignedIn;
        }
    }
    let _ = writeln!(log, "spotify signed_in={}", spotify.signed_in());
    // AWL_144: Spotify ready at start: the Web Player loads hidden in Awl
    // Web and idles until a song is requested.
    if let Some(w) = &awl_web_handle
        && spotify::preload_wanted(spotify.signed_in(), &w.status())
    {
        spotify::preload(w);
        let _ = writeln!(log, "awl_web preload=spotify");
    }
    let media_alarm = awl_platform::alarm::Alarm::new(awl_platform::current_thread());
    let mut media_alarm_at: Option<u64> = None;
    // AWL_136: the output peak meter, held only while the Media tab plays.
    let mut media_meter: Option<awl_platform::meter::Meter> = None;
    // AWL_138: the island (on the main monitor) and lyrics on the desktop.
    let island_monitor = overlays
        .iter()
        .position(|o| o.monitor.bounds.x == 0 && o.monitor.bounds.y == 0)
        .unwrap_or(0);
    let mut island = awl_core::island::Island::default();
    // AWL_153: wheel notches while moving the island, summed to whole turns.
    let mut island_spin = 0f32;
    // AWL_153: the playing app's own volume (the Media tab's slider); the
    // device's stays with the drawer and scripts.
    let app_volume = awl_platform::app_volume::AppVolume::new(awl_platform::current_thread());
    let mut volume_app = String::new();
    let mut device_volume: Option<u8> = None;
    {
        let saved = app_search.saved();
        island.always_on = saved.island_always_on.unwrap_or(false);
        island.above_fullscreen = saved.island_above_fullscreen.unwrap_or(false);
        island.place = saved.island_place;
        island.turn = saved.island_turn.unwrap_or(0) % 4;
    }
    let mut island_rect: Option<[f64; 4]> = None;
    let mut island_view: Option<awl_core::island::View> = None;
    let mut desktop_lyrics_on = app_search.saved().desktop_lyrics.unwrap_or(false);
    let mut desktop_drum = awl_core::desktop_lyrics::Drum::default();
    let mut desktop_lines: Option<Vec<(u64, String)>> = None;
    let mut desktop_dirty = false;
    let mut desktop_layer: Option<awl_platform::desktop_layer::DesktopLayer> = None;
    let mut desktop_failed = false;
    // AWL_139: where the desktop lyrics sit, a drag of them (start screen y,
    // start place), the last wheel seek (target, tick) and Awl's own loop.
    let mut desktop_at = app_search
        .saved()
        .desktop_lyrics_at
        .unwrap_or(awl_core::desktop_lyrics::DEFAULT_AT);
    let mut desktop_drag: Option<(i32, f64)> = None;
    // AWL_154: the desktop lyrics' style (a lyrics extension's, or AWL_138's).
    let mut desktop_style = awl_core::desktop_lyrics::Style::default();
    let mut wheel_seek: Option<(u64, u64)> = None;
    let mut awl_loop = false;
    let mut loop_fired: Option<u64> = None;
    // Notification ids already seen (None until the first load).
    let mut seen_notifications: Option<std::collections::HashSet<u32>> = None;
    let mut perf_border = config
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
    let mut game_seen = false;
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
            awl_core::status_window::reserve(
                &mut nominal,
                b.width as f64 / scale,
                b.height as f64 / scale,
            );
            awl_core::island::reserve(&mut nominal, awl_core::island::H / 2.);
        }
        // AWL_152: fixed slots for extensions' border sections.
        awl_core::core_extension::reserve(&mut nominal, &[]);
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
        .with_sections(reserve.clone(), config.frame.merge_blend_radius)?;
        motion_bases.push(reserve);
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
                    || s.id == awl_core::status_window::ID
                    || s.id == awl_core::island::ID
                    || s.id.starts_with(awl_core::core_extension::SLOT_PREFIX)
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
    STARTED.store(true, std::sync::atomic::Ordering::SeqCst);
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
            // 1.16.1: while Awl Capture picks, the screen is frozen: Awl's
            // own menus take no input and nothing reveals or opens.
            let capture_frozen = capture.as_ref().is_some_and(|c| c.picking());
            let mut pointer_changed = vec![false; overlays.len()];
            let mut dragged_release = vec![false; overlays.len()];
            let mut home_changed = false;
            let mut search_activity = app_search.set_frozen(capture_frozen);
            search_activity |= app_search.poll(&overlays, 0);
            // AWL_147: Quick Browse outcomes (counts only).
            let quick_log = app_search.take_quick_log();
            if !quick_log.is_empty() {
                let _ = log.write_all(&quick_log);
            }
            let game = awl_platform::game_mode();
            if game != game_seen {
                // AWL_110 game mode: everything hides (search too) or comes back.
                game_seen = game;
                if game {
                    app_search.close();
                    for p in &mut status_panels {
                        p.outside();
                    }
                }
                search_activity = true;
                home_changed = true;
                let _ = writeln!(log, "game_mode={game}");
            }
            let mut capture_activity = false;
            let mut capture_close = false;
            let mut capture_stop = false;
            let mut capture_record: Option<[i32; 4]> = None;
            let mut capture_prefs = false;
            // AWL_147: the review sent its file to a tool.
            let mut capture_send: Option<(usize, awl_core::tools::ToolKind, std::path::PathBuf)> = None;
            if let Some(outcome) = awl_platform::capture::take_save_as() {
                let _ = writeln!(log, "capture save_as={outcome:?}");
                if let Some(session) = &mut capture {
                    session.save_as_done(outcome);
                    capture_activity = true;
                }
            }
            if let Some(session) = &mut capture {
                // AWL_133.md: an open status window shows the time too.
                session.status_ticks = status_panels.iter().any(|p| p.visible());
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
                // AWL_132 pages: Wi-Fi and display-mode results, the connect
                // deadline, radio changes and the password field's keys.
                let wifi_page = drawer_monitors
                    .iter()
                    .any(|m| m.page == Some(awl_core::panel_pages::Page::Wifi));
                if status_changed && wifi_page {
                    drawer_shared.wifi_radio(&mut devices);
                }
                for outcome in awl_platform::wifi::take() {
                    drawer_shared.wifi_outcome(outcome, &mut devices);
                    quick_activity = true;
                }
                quick_activity |=
                    drawer_shared.expire_wifi(std::time::Instant::now(), &mut devices);
                if let Some(ok) = awl_platform::display_mode::take() {
                    drawer_shared.project_applied(ok, &mut devices);
                    quick_activity = true;
                }
                let was_media_typing = media_typing.is_some();
                for key in std::mem::take(&mut app_search.drawer_keys) {
                    // AWL_152: a script section's input types here.
                    if let Some(j) = script_typing {
                        use app_search::DrawerKey;
                        use awl_core::core_extension::{Act, KeyIn};
                        let focused = perf_panels[j]
                            .ext_tabs
                            .iter_mut()
                            .chain(drawer_monitors[j].drawer.ext_pages.iter_mut())
                            .chain(border_states[j].iter_mut())
                            .find(|s| s.focus.is_some());
                        if let Some(st) = focused {
                            let named = |k: u16| match k {
                                0x09 => Some("Tab"),
                                0x25 => Some("Left"),
                                0x26 => Some("Up"),
                                0x27 => Some("Right"),
                                0x28 => Some("Down"),
                                _ => None,
                            };
                            match key {
                                DrawerKey::Char(v) => {
                                    if let Some(c) = char::from_u32(u32::from(v)) {
                                        st.key(KeyIn::Char(c));
                                    }
                                }
                                DrawerKey::Key(0x08, _) => {
                                    st.key(KeyIn::Back);
                                }
                                DrawerKey::Key(0x0D, _) => {
                                    st.key(KeyIn::Enter);
                                }
                                DrawerKey::Key(0x1B, _) | DrawerKey::Lost => {
                                    st.key(KeyIn::Escape);
                                }
                                DrawerKey::Key(k, _) => {
                                    if let Some(n) = named(k) {
                                        st.acts.push(Act::Key(n.into(), String::new()));
                                    }
                                }
                                DrawerKey::Ignored => {}
                            }
                        }
                        quick_activity = true;
                        continue;
                    }
                    // AWL_157: the Terminal's prompt types here.
                    if let Some(j) = term_typing.filter(|j| *j < perf_panels.len()) {
                        use app_search::DrawerKey;
                        use awl_core::terminal::{Kind as TK, Out};
                        match key {
                            DrawerKey::Char(v) => perf_panels[j].terminal.char(v),
                            DrawerKey::Key(0x1B, _) => perf_panels[j].set_open(false),
                            DrawerKey::Key(k, ctrl) => {
                                match perf_panels[j].terminal.key(k, ctrl, awl_platform::shift_down()) {
                                    Out::Run(line) => term_runs.push((j, line)),
                                    Out::Complete => {
                                        let ctx = app_search.extensions_mut().map(|m| m.term_context()).unwrap_or_default();
                                        let t = &mut perf_panels[j].terminal;
                                        let (line, opts) = awl_core::terminal::complete(&t.input, &ctx);
                                        if !opts.is_empty() {
                                            let shown = format!("{} {}", t.prompt(), t.input);
                                            t.push(TK::Input, &shown);
                                            let width = opts.iter().map(|o| o.word.chars().count()).max().unwrap_or(0).min(24);
                                            for o in opts {
                                                t.push(TK::Out, &format!("  {:<width$}  {}", o.word, o.about));
                                            }
                                        }
                                        t.set_input(line);
                                    }
                                    Out::Stop => {
                                        term_jobs.stop();
                                        perf_panels[j].terminal.push(TK::Dim, "^C");
                                    }
                                    Out::Copy(text) => {
                                        let _ = awl_platform::capture::copy_text(overlays[j].hwnd, &text);
                                    }
                                    Out::Paste => {
                                        if let Some(text) = awl_platform::wallpaper_set::clipboard_text(overlays[j].hwnd, 4096) {
                                            perf_panels[j].terminal.paste(&text);
                                        }
                                    }
                                    Out::None => {}
                                }
                            }
                            DrawerKey::Lost | DrawerKey::Ignored => {}
                        }
                        quick_activity = true;
                        continue;
                    }
                    // AWL_140: the Media library's field types here.
                    if let Some(j) = media_typing {
                        use app_search::DrawerKey;
                        let panel = &mut perf_panels[j];
                        match key {
                            DrawerKey::Char(v) => panel.library.char(v),
                            DrawerKey::Key(k, ctrl) => {
                                let effect =
                                    panel.library.key(k, ctrl, awl_platform::shift_down());
                                if effect != awl_core::music_library::Effect::None {
                                    panel.effects.push(effect);
                                }
                            }
                            DrawerKey::Lost => panel.library.focus_lost(),
                            DrawerKey::Ignored => {}
                        }
                        quick_activity = true;
                        continue;
                    }
                    // AWL_148: Ctrl+V pastes into the password field.
                    if key == app_search::DrawerKey::Key(0x56, true) && drawer_shared.wifi.typing {
                        if let Some(text) = overlays.first().and_then(|o| {
                            awl_platform::wallpaper_set::clipboard_text(o.hwnd, 256)
                        }) {
                            drawer_shared.wifi.paste(&text);
                        }
                        quick_activity = true;
                        continue;
                    }
                    if drawer_shared.wifi_key(key, &mut devices) {
                        for m in drawer_monitors.iter_mut().filter(|m| m.page.is_some()) {
                            m.drawer.settle(false);
                        }
                    }
                    quick_activity = true;
                }
                // AWL_157: a command waiting on the extensions list or an
                // install; then the lines run at the prompt; then job output.
                if let Some((j, wait)) = term_wait.take() {
                    if let Some(m) = app_search.extensions_mut() {
                        m.poll(&mut devices.log);
                        match wait {
                            TermWait::Rerun(line) => match m.index_state() {
                                None => term_wait = Some((j, TermWait::Rerun(line))),
                                Some(Ok(())) => term_runs.push((j, line)),
                                Some(Err(e)) => {
                                    if let Some(p) = perf_panels.get_mut(j) {
                                        p.terminal.push(awl_core::terminal::Kind::Err, &e);
                                    }
                                    quick_activity = true;
                                }
                            },
                            TermWait::Install => {
                                if m.installing() {
                                    term_wait = Some((j, TermWait::Install));
                                } else if let (Some(note), Some(p)) = (m.take_note(), perf_panels.get_mut(j)) {
                                    let ok = note.starts_with("Installed");
                                    let kind = if ok { awl_core::terminal::Kind::Ok } else { awl_core::terminal::Kind::Err };
                                    p.terminal.push(kind, &note);
                                    quick_activity = true;
                                }
                            }
                        }
                    }
                }
                for (j, line) in std::mem::take(&mut term_runs) {
                    use awl_core::terminal::{self as tm, Cmd, Interp, Kind as K, Level, Media as Md};
                    if j >= perf_panels.len() {
                        continue;
                    }
                    let ctx = app_search.extensions_mut().map(|m| m.term_context()).unwrap_or_default();
                    let mut say: Vec<(K, String)> = Vec::new();
                    let ok = |say: &mut Vec<(K, String)>, t: String| say.push((K::Ok, t));
                    let err = |say: &mut Vec<(K, String)>, t: String| say.push((K::Err, t));
                    let busy = term_jobs.busy().is_some();
                    let pw = {
                        let b = overlays[j].frame_bounds();
                        b.width as f64 / (f64::from(overlays[j].dpi) / 96.)
                    };
                    let switch_text = |on: bool| if on { "on" } else { "off" };
                    match tm::interpret(&line, &ctx) {
                        Interp::Print(l) => say = l,
                        Interp::Clear => perf_panels[j].terminal.clear(),
                        Interp::Cd(t) => match terminal::change_dir(&term_cwd, &t) {
                            Ok(p) => {
                                term_cwd = p;
                                let name = terminal::folder_name(&term_cwd);
                                for p in &mut perf_panels {
                                    p.terminal.folder = name.clone();
                                }
                                if t.trim().is_empty() {
                                    say.push((K::Out, term_cwd.display().to_string()));
                                }
                            }
                            Err(e) => err(&mut say, e),
                        },
                        Interp::Shell(l) => {
                            if busy {
                                err(&mut say, "Wait for the running command, or press Ctrl+C".into());
                            } else {
                                term_jobs.shell(&l, &term_cwd);
                                term_owner = j;
                                let _ = writeln!(devices.log, "terminal shell");
                            }
                        }
                        Interp::Run(cmd) => {
                            let name = format!("{cmd:?}");
                            let _ = writeln!(devices.log, "terminal run={}", name.split(['(', ' ']).next().unwrap_or(""));
                            let job = matches!(cmd, Cmd::Releases | Cmd::Install(_) | Cmd::Compress(..) | Cmd::Convert(..));
                            if job && busy {
                                err(&mut say, "Wait for the running command, or press Ctrl+C".into());
                            } else {
                                if job {
                                    term_owner = j;
                                }
                                match cmd {
                                    Cmd::Help => say = tm::help(),
                                    Cmd::Version => ok(&mut say, format!("Awl Flow {}", env!("CARGO_PKG_VERSION"))),
                                    Cmd::Releases => term_jobs.releases(),
                                    Cmd::Install(spec) => term_jobs.install(spec),
                                    Cmd::ConfigList | Cmd::ConfigGet(_) => {
                                        let only = if let Cmd::ConfigGet(k) = &cmd { Some(k.clone()) } else { None };
                                        for (k, _, about) in tm::CONFIG {
                                            if only.as_deref().is_some_and(|o| o != k) {
                                                continue;
                                            }
                                            let v = if k == "desktop_lyrics" {
                                                switch_text(desktop_lyrics_on).to_string()
                                            } else {
                                                app_search.term_config_value(k)
                                            };
                                            say.push((K::Out, format!("  {k:<24} {v:<10} {about}")));
                                        }
                                    }
                                    Cmd::ConfigSet(k, v) if k == "desktop_lyrics" => {
                                        let on = matches!(v.to_ascii_lowercase().as_str(), "on" | "true" | "yes" | "1");
                                        desktop_lyrics_on = on;
                                        if !app_search.change_settings(|s| s.desktop_lyrics = Some(on)) {
                                            let _ = writeln!(devices.log, "desktop_lyrics_save=failed");
                                        }
                                        desktop_failed = false;
                                        ok(&mut say, format!("desktop_lyrics = {}", switch_text(on)));
                                    }
                                    Cmd::ConfigSet(k, v) => match app_search.term_config(&k, &v) {
                                        Ok(t) => ok(&mut say, t),
                                        Err(e) => err(&mut say, e),
                                    },
                                    Cmd::ExtList => {
                                        if ctx.installed.is_empty() {
                                            say.push((K::Dim, "No extensions installed (awl extension available lists more)".into()));
                                        }
                                        for e in &ctx.installed {
                                            say.push((K::Out, format!("  {:<22} {:<4} {}", e.id, switch_text(e.enabled), e.name)));
                                        }
                                    }
                                    c @ (Cmd::ExtAvailable | Cmd::ExtInstall(_) | Cmd::ExtInfo(_)) => match app_search.extensions_mut() {
                                        None => err(&mut say, "Extensions aren't available".into()),
                                        Some(m) => {
                                            let need_list = match &c {
                                                Cmd::ExtInfo(id) => m.term_info(id).is_none(),
                                                _ => true,
                                            };
                                            if need_list && m.index.is_none() {
                                                m.load_index();
                                                say.push((K::Dim, "Reading the extensions list…".into()));
                                                term_wait = Some((j, TermWait::Rerun(line.clone())));
                                            } else {
                                                match c {
                                                    Cmd::ExtAvailable => {
                                                        for (id, name) in ctx.available.clone().unwrap_or_default() {
                                                            let mark = if ctx.installed.iter().any(|e| e.id == id) { "installed" } else { "" };
                                                            say.push((K::Out, format!("  {id:<22} {mark:<10} {name}")));
                                                        }
                                                    }
                                                    Cmd::ExtInstall(id) => match m.term_install(&id, &mut devices.log) {
                                                        Ok(t) => {
                                                            say.push((K::Dim, t));
                                                            term_wait = Some((j, TermWait::Install));
                                                        }
                                                        Err(e) => err(&mut say, e),
                                                    },
                                                    Cmd::ExtInfo(id) => match m.term_info(&id) {
                                                        Some(lines) => say.extend(lines.into_iter().map(|l| (K::Out, l))),
                                                        None => err(&mut say, format!("No extension {id}")),
                                                    },
                                                    _ => {}
                                                }
                                            }
                                        }
                                    },
                                    c @ (Cmd::ExtRemove(_) | Cmd::ExtReset(_) | Cmd::ExtEnable(..) | Cmd::ExtDisable(_)) => {
                                        let log = &mut devices.log;
                                        let r = app_search.extensions_mut().map(|m| match c {
                                            Cmd::ExtRemove(id) => m.term_remove(&id, log),
                                            Cmd::ExtReset(id) => m.term_reset(&id, log),
                                            Cmd::ExtEnable(id, allow) => m.term_enable(&id, true, allow, log),
                                            Cmd::ExtDisable(id) => m.term_enable(&id, false, false, log),
                                            _ => Ok(String::new()),
                                        });
                                        match r {
                                            Some(Ok(t)) => ok(&mut say, t),
                                            Some(Err(e)) => err(&mut say, e),
                                            None => err(&mut say, "Extensions aren't available".into()),
                                        }
                                    }
                                    Cmd::ExtConfig(id, key, value) => match ctx.installed.iter().find(|e| e.id == id) {
                                        None => err(&mut say, format!("{id} isn't installed")),
                                        Some(e) => match (key, value) {
                                            (None, _) => {
                                                if e.settings.is_empty() {
                                                    say.push((K::Dim, format!("{} has no settings", e.name)));
                                                }
                                                for s in &e.settings {
                                                    say.push((K::Out, format!("  {:<22} {:<12} {}", s.key, s.value, s.label)));
                                                }
                                            }
                                            (Some(k), None) => match e.settings.iter().find(|s| s.key.eq_ignore_ascii_case(&k)) {
                                                Some(s) => {
                                                    say.push((K::Out, format!("  {} = {}  ({})", s.key, s.value, s.label)));
                                                    let path = ["awl".to_string(), "extension".into(), "config".into(), id.clone(), s.key.clone()];
                                                    let list: Vec<String> = tm::options(&path, &ctx).into_iter().map(|o| o.word).collect();
                                                    say.push((K::Dim, format!("  can be: {}", list.join(", "))));
                                                }
                                                None => err(&mut say, format!("{} has no setting {k}", e.name)),
                                            },
                                            (Some(k), Some(v)) => {
                                                let r = app_search.extensions_mut().map(|m| m.term_set(&id, &k, &v, &mut devices.log));
                                                match r {
                                                    Some(Ok(t)) => ok(&mut say, t),
                                                    Some(Err(e)) => err(&mut say, e),
                                                    None => err(&mut say, "Extensions aren't available".into()),
                                                }
                                            }
                                        },
                                    },
                                    Cmd::Media(Md::Status) => match &media_now {
                                        Some(m) => {
                                            let state = if m.playing { "Playing" } else { "Paused" };
                                            say.push((K::Out, format!("{state}: {} — {}", m.title, m.artist)));
                                            let mut extra = format!("on {}", if m.source.is_empty() { "an app" } else { &m.source });
                                            if m.duration_ms > 0 {
                                                let at = awl_core::media_tab::position_ms(m, awl_platform::media::now().tick_ms);
                                                extra.push_str(&format!(
                                                    " · {} / {}",
                                                    awl_core::media_tab::time_text(at),
                                                    awl_core::media_tab::time_text(m.duration_ms)
                                                ));
                                            }
                                            say.push((K::Dim, extra));
                                        }
                                        None => say.push((K::Dim, "Nothing is playing".into())),
                                    },
                                    Cmd::Media(Md::Search(q)) => {
                                        use awl_core::music_library::{Effect, Provider};
                                        if spotify.signed_in() {
                                            perf_panels[j].show_tab(awl_core::dashboard::Tab::Media, pw);
                                            perf_panels[j].library.show(Provider::Spotify);
                                            perf_panels[j].library.query = q.clone();
                                            perf_panels[j].effects.push(Effect::Search(q));
                                            ok(&mut say, "Searching Spotify in the Media tab".into());
                                        } else {
                                            perf_panels[j].effects.push(Effect::OpenYouTube(q));
                                            ok(&mut say, "Opened YouTube Music's search".into());
                                        }
                                    }
                                    Cmd::Media(Md::Volume(level)) => match volume_target(&media_now, &awl_web_handle) {
                                        Some((id, name)) => match (level, perf_panels[j].volume) {
                                            (Level::Get, Some(v)) => say.push((K::Out, format!("{name}: {v}%"))),
                                            (Level::Get, None) => {
                                                app_volume.read(&id, &name);
                                                volume_app = id;
                                                say.push((K::Dim, "Reading it; run it again in a moment".into()));
                                            }
                                            (level, now) => {
                                                let v = level.apply(now.unwrap_or(100));
                                                app_volume.set(&id, &name, f32::from(v) / 100.);
                                                for p in &mut perf_panels {
                                                    p.volume = Some(v);
                                                }
                                                ok(&mut say, format!("{name}: {v}%"));
                                            }
                                        },
                                        None => err(&mut say, "Nothing is playing".into()),
                                    },
                                    Cmd::Media(Md::Loop(l)) => {
                                        use awl_core::music_library::LoopMode;
                                        let mode = match l {
                                            tm::Loop::Off => LoopMode::Queue,
                                            tm::Loop::Song => LoopMode::Track,
                                            tm::Loop::Queue => LoopMode::QueueLoop,
                                        };
                                        perf_panels[j].library.loop_mode = mode;
                                        perf_panels[j].effects.push(awl_core::music_library::Effect::Repeat(mode));
                                        let what = match l {
                                            tm::Loop::Off => "off",
                                            tm::Loop::Song => "this song",
                                            tm::Loop::Queue => "the queue",
                                        };
                                        ok(&mut say, format!("Loop {what}"));
                                    }
                                    Cmd::Media(md) => match &media_watcher {
                                        None => err(&mut say, "Media control isn't available".into()),
                                        Some(w) => {
                                            let playing = media_now.as_ref().map(|m| m.playing);
                                            match md {
                                                Md::Play | Md::Pause | Md::Toggle | Md::Seek(_) if playing.is_none() => {
                                                    err(&mut say, "Nothing is playing (awl play <song> finds one)".into())
                                                }
                                                Md::Play | Md::Pause | Md::Toggle => {
                                                    let want = match md {
                                                        Md::Play => true,
                                                        Md::Pause => false,
                                                        _ => playing != Some(true),
                                                    };
                                                    if playing != Some(want) {
                                                        w.control(0);
                                                    }
                                                    ok(&mut say, if want { "Playing".into() } else { "Paused".into() });
                                                }
                                                Md::Next => {
                                                    w.control(1);
                                                    ok(&mut say, "Next".into());
                                                }
                                                Md::Previous => {
                                                    w.control(-1);
                                                    ok(&mut say, "Previous".into());
                                                }
                                                Md::Stop => {
                                                    let own = media_now
                                                        .as_ref()
                                                        .is_none_or(|n| awl_platform::app_volume::is_own(&n.app_id, &n.source));
                                                    if own && let Some(h) = &awl_web_handle {
                                                        h.send(awl_platform::awl_web::Command::Stop);
                                                    }
                                                    w.press(awl_core::media_tab::Press::Stop);
                                                    awl_loop = false;
                                                    loop_fired = None;
                                                    media_stopped = media_now.as_ref().map(awl_core::media_tab::Stopped::of);
                                                    media_now = None;
                                                    volume_app.clear();
                                                    let _ = writeln!(devices.log, "media stop own={own}");
                                                    ok(&mut say, "Stopped".into());
                                                }
                                                Md::Seek(t) => match &media_now {
                                                    Some(m) if m.can_seek => {
                                                        let ms = (t * 1000.) as u64;
                                                        let ms = if m.duration_ms > 0 { ms.min(m.duration_ms) } else { ms };
                                                        w.seek_ms(ms);
                                                        ok(&mut say, format!("At {}", awl_core::media_tab::time_text(ms)));
                                                    }
                                                    _ => err(&mut say, "This app can't seek".into()),
                                                },
                                                _ => {}
                                            }
                                        }
                                    },
                                    Cmd::Play(q) => {
                                        use awl_core::music_library::{Effect, Provider};
                                        if spotify.signed_in() {
                                            perf_panels[j].library.provider = Provider::Spotify;
                                            perf_panels[j].library.query = q.clone();
                                            perf_panels[j].effects.push(Effect::Search(q));
                                            term_play = Some(j);
                                            say.push((K::Dim, "Searching Spotify…".into()));
                                        } else {
                                            perf_panels[j].effects.push(Effect::OpenYouTube(q));
                                            ok(&mut say, "Opened YouTube Music's search: pick a song there (sign in to Spotify in the Media tab to play straight away)".into());
                                        }
                                    }
                                    Cmd::Volume(level) | Cmd::Brightness(level) => {
                                        let (lane, what) = if matches!(cmd, Cmd::Volume(_)) { (0, "Volume") } else { (1, "Brightness") };
                                        let m = if lane == 0 { 0 } else { j };
                                        let now = quick_panels
                                            .get(m)
                                            .and_then(|q| q.values[lane])
                                            .or(if lane == 0 { device_volume } else { None });
                                        match (level, now) {
                                            (Level::Get, Some(v)) => say.push((K::Out, format!("{what}: {v}%"))),
                                            (Level::Set(v), _) => {
                                                quick_workers[m].set(lane, v);
                                                ok(&mut say, format!("{what}: {v}%"));
                                            }
                                            (Level::Add(_), Some(n)) => {
                                                let v = level.apply(n);
                                                quick_workers[m].set(lane, v);
                                                ok(&mut say, format!("{what}: {v}%"));
                                            }
                                            (_, None) => {
                                                quick_workers[m].refresh();
                                                say.push((K::Dim, format!("Reading the {}; run it again in a moment", what.to_lowercase())));
                                            }
                                        }
                                    }
                                    Cmd::Radio(r, want) => {
                                        use awl_core::system_panel::RadioKind;
                                        use awl_core::system_status::Radio as R;
                                        let (kind, label) = match r {
                                            tm::Radio::Wifi => (RadioKind::Wifi, "Wi-Fi"),
                                            tm::Radio::Bluetooth => (RadioKind::Bluetooth, "Bluetooth"),
                                            tm::Radio::Hotspot => (RadioKind::Hotspot, "Mobile hotspot"),
                                            tm::Radio::Cellular => (RadioKind::Cellular, "Mobile data"),
                                        };
                                        let state = drawer_shared.toggles.iter().find(|t| t.kind == kind).map(|t| t.actual());
                                        match (want, state) {
                                            (None, Some(R::On)) => say.push((K::Out, format!("{label} is on"))),
                                            (None, Some(R::Off)) => say.push((K::Out, format!("{label} is off"))),
                                            (None, _) => say.push((K::Dim, format!("{label}: not known yet"))),
                                            (Some(on), Some(s)) if s != R::Unknown && (s == R::On) == on => {
                                                say.push((K::Out, format!("{label} is already {}", switch_text(on))))
                                            }
                                            (Some(on), _) => {
                                                drawer_shared.run(awl_core::system_panel::Action::Toggle(kind), &mut devices);
                                                ok(&mut say, format!("Turning {label} {}…", switch_text(on)));
                                            }
                                        }
                                    }
                                    Cmd::Lyrics(want) => {
                                        let on = want.unwrap_or(!desktop_lyrics_on);
                                        desktop_lyrics_on = on;
                                        if !app_search.change_settings(|s| s.desktop_lyrics = Some(on)) {
                                            let _ = writeln!(devices.log, "desktop_lyrics_save=failed");
                                        }
                                        desktop_failed = false;
                                        ok(&mut say, format!("Desktop lyrics {}", switch_text(on)));
                                    }
                                    Cmd::Island(want) => {
                                        let now = app_search.saved().island_always_on.unwrap_or(false);
                                        let on = want.unwrap_or(!now);
                                        match app_search.term_config("island_always_on", switch_text(on)) {
                                            Ok(_) => ok(&mut say, format!("Island always on: {}", switch_text(on))),
                                            Err(e) => err(&mut say, e),
                                        }
                                    }
                                    Cmd::Open(tab) => {
                                        perf_panels[j].show_tab(tab, pw);
                                    }
                                    Cmd::Compress(path, target) => {
                                        term_jobs.compress(terminal::resolve(&term_cwd, &path), target);
                                    }
                                    Cmd::Convert(path, format) => {
                                        term_jobs.convert(terminal::resolve(&term_cwd, &path), &format);
                                    }
                                    Cmd::Capture => {
                                        app_search.request_capture();
                                        for p in &mut perf_panels {
                                            p.set_open(false);
                                        }
                                    }
                                    Cmd::Quit => {
                                        ok(&mut say, "Closing Awl Flow".into());
                                        app_search.request_quit();
                                    }
                                }
                            }
                        }
                    }
                    perf_panels[j].terminal.print(say);
                    quick_activity = true;
                }
                {
                    let lines = term_jobs.take();
                    if !lines.is_empty() {
                        if let Some(p) = perf_panels.get_mut(term_owner) {
                            p.terminal.print(lines);
                        }
                        quick_activity = true;
                    }
                    let busy = term_jobs.busy().map(str::to_owned);
                    for p in &mut perf_panels {
                        if p.terminal.busy != busy {
                            p.terminal.busy = busy.clone();
                            quick_activity = true;
                        }
                    }
                }
                for m in drawer_monitors.iter_mut() {
                    quick_activity |= m.reconcile(&mut drawer_shared, &mut devices);
                }
                // Native keyboard focus follows the password field (and,
                // AWL_140, the Media library's search / Client ID field).
                let media_want = perf_panels
                    .iter()
                    .position(|p| p.typing())
                    .filter(|_| !app_search.any_open());
                let media_changed = media_want != media_typing;
                media_typing = media_want;
                // AWL_157: the Terminal tab holds the keyboard while it shows.
                let term_want = perf_panels
                    .iter()
                    .position(|p| p.terminal_open())
                    .filter(|_| !app_search.any_open() && media_want.is_none());
                if term_want != term_typing {
                    let _ = writeln!(devices.log, "terminal typing={}", term_want.is_some());
                }
                term_typing = term_want;
                // AWL_152: a script section's input (needs `input`).
                script_typing = (0..overlays.len())
                    .find(|&j| {
                        perf_panels[j].ext_tabs.iter().any(|s| s.focus.is_some())
                            || drawer_monitors[j].drawer.ext_pages.iter().any(|s| s.focus.is_some())
                            || border_states[j].iter().any(|s| s.focus.is_some())
                    })
                    .filter(|_| !app_search.any_open() && media_want.is_none() && term_want.is_none());
                let want = media_want
                    .or(term_want)
                    .or(script_typing)
                    .or_else(|| {
                        drawer_monitors
                            .iter()
                            .position(|m| m.wants_typing(&drawer_shared))
                            .filter(|_| !app_search.any_open())
                    })
                    .and_then(|i| overlays.get(i))
                    .map(|o| o.hwnd);
                if media_changed {
                    let _ = writeln!(devices.log, "media typing={}", media_want.is_some());
                }
                let have = app_search.drawer_typing;
                if want.map(|h| h.0 as usize) != have {
                    if let Some(h) = have
                        && !app_search.any_open()
                        && awl_platform::app_search::active_id() == h
                    {
                        awl_platform::app_search::end();
                    }
                    app_search.drawer_typing = None;
                    if let Some(h) = want {
                        awl_platform::app_search::begin(h);
                        app_search.drawer_typing = Some(h.0 as usize);
                    }
                    let _ = writeln!(devices.log, "wifi typing={}", want.is_some());
                }
                if let Some(access) = awl_platform::notification_access::take() {
                    let _ = writeln!(devices.log, "notification_access outcome={access:?}");
                    drawer_shared.notification_outcome(access, &mut devices);
                    quick_activity = true;
                }
                // Performance panel: Esc closes, sampling only while visible.
                // Awl Capture takes Esc first while it is open.
                if awl_platform::take_escape() {
                    if was_media_typing {
                        // AWL_140: Esc in the library's field only leaves it.
                        for p in &mut perf_panels {
                            p.library.focus_lost();
                        }
                        quick_activity = true;
                    } else if capture.as_ref().is_some_and(|c| !c.recording()) {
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
                if let Some(place) = app_search.take_weather_change() {
                    weathers.set_place(&place);
                    let _ = writeln!(devices.log, "weather place_set={}", !place.is_empty());
                    quick_activity = true;
                }
                if let Some(outcome) = weathers.take() {
                    let _ = writeln!(devices.log, "weather {outcome}");
                    quick_activity = true;
                }
                if let Some(m) = media_watcher.as_ref().and_then(|w| w.take()) {
                    media_now = awl_core::media_tab::after_stop(m, &mut media_stopped);
                    // AWL_153: the song playing, when Awl knows its URI (♥).
                    for p in &mut perf_panels {
                        p.library.now_song = media_now.as_ref().and_then(|m| p.library.find_song(m));
                    }
                    quick_activity = true;
                }
                // AWL_150: the top panel's Extensions tab: its presses go to
                // the manager; its rows follow the manager's changes.
                for j in 0..perf_panels.len() {
                    for action in std::mem::take(&mut perf_panels[j].extensions.actions) {
                        app_search.extension_panel_act(j, &overlays, action);
                        quick_activity = true;
                    }
                }
                let revision = app_search.extension_revision();
                if revision != ext_revision {
                    ext_revision = revision;
                    let (items, page, details, note) = app_search.extension_panel(Some(timed::now().1));
                    for p in &mut perf_panels {
                        p.extensions.items = items.clone();
                        p.extensions.page = page.clone();
                        p.extensions.details = details.clone();
                        p.extensions.note = note.clone();
                    }
                    quick_activity = true;
                }
                // AWL_152: the scripts' new trees and stops reach every
                // placement; presses, toggles and typing go back to them.
                let updates = cores.poll(&mut devices.log);
                if !updates.is_empty() {
                    for p in &mut perf_panels {
                        quick_activity |= core_ext::apply(&mut p.ext_tabs, &updates);
                    }
                    for m in &mut drawer_monitors {
                        quick_activity |= core_ext::apply(&mut m.drawer.ext_pages, &updates);
                    }
                    for b in &mut border_states {
                        quick_activity |= core_ext::apply(b, &updates);
                    }
                    for u in &updates {
                        if let core_ext::Update::Pick(id) = u {
                            // The owner picks; the script only gets that file.
                            let title = format!("Choose a file for {}", app_search.extension_name(id));
                            let picked = overlays
                                .first()
                                .and_then(|o| awl_platform::file_dialog::choose(o.hwnd, &title, &[]).ok().flatten());
                            let _ = writeln!(devices.log, "extension pick id={id} chosen={}", picked.is_some());
                            if let Some(path) = picked {
                                cores.picked(id, path);
                            }
                        }
                    }
                }
                {
                    let mut acts = Vec::new();
                    let mut take = |states: &mut Vec<awl_core::core_extension::SectionState>| {
                        for st in states.iter_mut() {
                            for a in st.acts.drain(..) {
                                acts.push((st.ext.clone(), st.section.clone(), a));
                            }
                        }
                    };
                    for p in &mut perf_panels {
                        take(&mut p.ext_tabs);
                    }
                    for m in &mut drawer_monitors {
                        take(&mut m.drawer.ext_pages);
                    }
                    for b in &mut border_states {
                        take(b);
                    }
                    for (ext, section, act) in acts {
                        cores.act(&ext, &section, &act);
                    }
                }
                // AWL_152: Awl's latest readings for scripts allowed device
                // data (CPU and memory are read when a script asks).
                if cores.wants_device() {
                    let mut d = device_seen.clone();
                    d.battery = status_values.charge.map(|c| {
                        use awl_core::system_status::Battery as B;
                        (f64::from(c), matches!(status_values.battery, B::Charging | B::PluggedIn))
                    });
                    d.connected = status_values.network.is_some();
                    d.wifi = status_values.network.clone().unwrap_or_default();
                    d.media = media_now.as_ref().map(|m| (m.title.clone(), m.artist.clone(), m.playing));
                    d.volume = device_volume.map_or(0., |v| f64::from(v) / 100.);
                    if d != device_seen {
                        if let Ok(mut shared) = cores.device.lock() {
                            let (cpu, memory) = (shared.cpu, shared.memory);
                            *shared = d.clone();
                            shared.cpu = cpu;
                            shared.memory = memory;
                        }
                        device_seen = d;
                    }
                }
                // AWL_151: a slot that has come on is applied once; one
                // alarm waits for the next boundary.
                if !schedules.is_empty() || !timed_runner.applied.is_empty() {
                    let (day, minute, exact) = timed::now();
                    let before = timed_runner.applied.clone();
                    for due in timed_runner.due(&schedules, day, minute) {
                        if let (Some(w), Some(folder)) = (&due.wallpaper, app_search.extension_folder(&due.id)) {
                            match app_search.apply_scheduled(w, &folder, overlays.len()) {
                                Ok(()) => {
                                    let _ = writeln!(devices.log, "schedule wallpaper id={} monitors={}", due.id, overlays.len());
                                }
                                Err(_) => {
                                    let _ = writeln!(devices.log, "schedule wallpaper id={} failed", due.id);
                                    app_search.extension_note(format!(
                                        "{}: this time's wallpaper couldn't be shown",
                                        app_search.extension_name(&due.id)
                                    ));
                                }
                            }
                        }
                        if let Some(name) = &due.event {
                            cores.schedule_event(&due.id, name);
                        }
                    }
                    if timed_runner.applied != before {
                        let applied = timed_runner.applied.clone();
                        if !app_search.change_settings(|s| s.schedule_applied = Some(applied)) {
                            let _ = writeln!(devices.log, "schedule_save=failed");
                        }
                        app_search.extension_touch();
                    }
                    schedule_alarm.set(timed::next_wait(&schedules, exact));
                } else {
                    schedule_alarm.set(None);
                }
                // AWL_140: the library's effects, Spotify's answers, and the
                // volume asked of Windows when the Media tab opens.
                // AWL_153: the app's volume answer; another app playing
                // while the Media tab shows is read again (no polling).
                if let Some(level) = app_volume.take() {
                    for p in &mut perf_panels {
                        if !p.volume_drag {
                            p.volume = level.map(|v| (v * 100.).round().clamp(0., 100.) as u8);
                        }
                    }
                    quick_activity = true;
                }
                if let Some((id, name)) = volume_target(&media_now, &awl_web_handle)
                    && id != volume_app
                    && perf_panels.iter().any(|p| p.media_open())
                {
                    app_volume.read(&id, &name);
                    volume_app = id;
                }
                for j in 0..perf_panels.len() {
                    let open = perf_panels[j].media_open();
                    if open && !media_tab_was_open[j] {
                        quick_workers[j].refresh();
                        // AWL_153: the playing app's volume, read on opening.
                        if let Some((id, name)) = volume_target(&media_now, &awl_web_handle) {
                            app_volume.read(&id, &name);
                            volume_app = id;
                        }
                    }
                    media_tab_was_open[j] = open;
                    for effect in perf_panels[j].take_effects() {
                        use awl_core::music_library::{Account, Effect, LoopMode, Provider};
                        let spotify_ready = spotify.signed_in()
                            && perf_panels[j].library.provider == Provider::Spotify;
                        match effect {
                            Effect::None => {}
                            Effect::Search(q) => {
                                spotify_panel = j;
                                spotify.search(q);
                                let _ = writeln!(devices.log, "spotify search");
                            }
                            Effect::OpenYouTube(q) => {
                                let url = awl_core::music_library::ytmusic_search_url(&q);
                                // AWL_143: in Awl Web, else the browser.
                                let in_awl = awl_web_handle.as_ref().filter(|w| {
                                    !matches!(w.status(), awl_platform::awl_web::Status::Failed(_))
                                });
                                let opened = match in_awl {
                                    Some(w) => {
                                        use awl_platform::awl_web::Command;
                                        w.send(Command::Navigate(url.clone()));
                                        w.send(Command::Show);
                                        Ok(())
                                    }
                                    None => awl_platform::http::open_url(&url),
                                };
                                let _ = writeln!(devices.log, "ytmusic search_opened={}", opened.is_ok());
                                if let Err(e) = opened {
                                    perf_panels[j].library.note = Some(e);
                                }
                            }
                            Effect::SignIn(id) => {
                                spotify_panel = j;
                                spotify.sign_in(id);
                                let _ = writeln!(devices.log, "spotify sign_in=started");
                            }
                            Effect::SignOut => {
                                spotify.sign_out();
                                for p in &mut perf_panels {
                                    p.library.account = Account::SignedOut;
                                }
                                let _ = writeln!(devices.log, "spotify signed_out");
                            }
                            Effect::PlayTracks { uris, offset } => {
                                spotify_panel = j;
                                let _ = writeln!(devices.log, "spotify play tracks={} offset={offset}", uris.len());
                                spotify.play(uris, offset);
                            }
                            Effect::Control(k) => {
                                if spotify_ready {
                                    spotify_panel = j;
                                    spotify.control(k);
                                } else if let Some(m) = &media_watcher {
                                    m.control(i32::from(k));
                                }
                            }
                            Effect::Repeat(mode) => {
                                if spotify_ready {
                                    spotify_panel = j;
                                    spotify.repeat(mode);
                                } else {
                                    // No Spotify: loop this song in the app,
                                    // or with Awl's own loop.
                                    let want = mode == LoopMode::Track;
                                    match media_now.as_ref().and_then(|m| m.repeat) {
                                        Some(_) => {
                                            if let Some(m) = &media_watcher {
                                                m.press(awl_core::media_tab::Press::RepeatTo(repeat_code(mode)));
                                            }
                                        }
                                        None => {
                                            awl_loop = want;
                                            loop_fired = None;
                                        }
                                    }
                                }
                                let _ = writeln!(devices.log, "library loop={mode:?}");
                            }
                            Effect::SavePlaylists => {
                                // AWL_153: every panel shows the same lists.
                                let lists = perf_panels[j].library.playlists.clone();
                                let text = lists.to_json();
                                let saved = playlists_path.as_ref().is_some_and(|p| {
                                    p.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok())
                                        && {
                                            let temp = p.with_extension("json.tmp");
                                            std::fs::write(&temp, text.as_bytes()).and_then(|_| std::fs::rename(&temp, p)).is_ok()
                                        }
                                });
                                let _ = writeln!(
                                    devices.log,
                                    "playlists save={saved} lists={} songs={}",
                                    lists.lists.len(),
                                    lists.lists.iter().map(|l| l.songs.len()).sum::<usize>()
                                );
                                for (k, p) in perf_panels.iter_mut().enumerate() {
                                    if k != j {
                                        p.library.playlists = lists.clone();
                                    }
                                    p.library.now_song = media_now.as_ref().and_then(|m| p.library.find_song(m));
                                }
                            }
                            Effect::FetchArt(images) => {
                                let _ = writeln!(devices.log, "spotify art_fetch count={}", images.len());
                                spotify.fetch_arts(images);
                            }
                            Effect::ShowWeb(provider) => {
                                use awl_platform::awl_web::Command;
                                let url = match provider {
                                    Provider::Spotify => awl_platform::web_player::PLAYER_URL,
                                    Provider::YouTubeMusic => "https://music.youtube.com/",
                                };
                                match &awl_web_handle {
                                    Some(w) if !matches!(w.status(), awl_platform::awl_web::Status::Failed(_)) => {
                                        w.send(Command::Open(url.into()));
                                        w.send(Command::Show);
                                    }
                                    _ => {
                                        let _ = awl_platform::http::open_url(url);
                                    }
                                }
                                let _ = writeln!(devices.log, "awl_web show");
                            }
                            Effect::Copy(text) => {
                                let _ = awl_platform::capture::copy_text(overlays[j].hwnd, &text);
                            }
                            Effect::Paste => {
                                if let Some(text) =
                                    awl_platform::wallpaper_set::clipboard_text(overlays[j].hwnd, 4096)
                                {
                                    perf_panels[j].library.paste(&text);
                                }
                            }
                        }
                        quick_activity = true;
                    }
                }
                // AWL_143: Awl Web's state, logged when it changes.
                if let Some(w) = &awl_web_handle {
                    let now = w.status();
                    if now != awl_web_status {
                        let shown = match &now {
                            awl_platform::awl_web::Status::Failed(e) => format!("failed error={e}"),
                            s => format!("{s:?}").to_lowercase(),
                        };
                        let _ = writeln!(devices.log, "awl_web status={shown}");
                        awl_web_status = now;
                    }
                }
                for reply in spotify.take() {
                    use spotify::Reply;
                    match reply {
                        Reply::SignedIn(result) => {
                            let _ = writeln!(devices.log, "spotify sign_in ok={}", result.is_ok());
                            let id = spotify.client_id();
                            if let Some(w) = &awl_web_handle
                                && spotify::preload_wanted(result.is_ok(), &w.status())
                            {
                                spotify::preload(w);
                                let _ = writeln!(devices.log, "awl_web preload=spotify");
                            }
                            for p in &mut perf_panels {
                                p.library.signed_in(result.clone());
                                if result.is_ok() {
                                    p.library.client_id = id.clone();
                                }
                            }
                        }
                        Reply::Found(generation, result) => {
                            let _ = writeln!(devices.log, "spotify search ok={}", result.is_ok());
                            if spotify.current(generation)
                                && let Some(p) = perf_panels.get_mut(spotify_panel)
                            {
                                p.library.found(result);
                                // AWL_157: `awl play`: the first song plays.
                                if term_play.take() == Some(spotify_panel) {
                                    let first = p.library.results.first().map(|t| (t.name.clone(), t.artist.clone()));
                                    match first {
                                        Some((name, artist)) => {
                                            let uris = p.library.results.iter().map(|t| t.uri.clone()).collect();
                                            p.effects.push(awl_core::music_library::Effect::PlayTracks { uris, offset: 0 });
                                            p.terminal.push(awl_core::terminal::Kind::Ok, &format!("Playing {name} — {artist}"));
                                        }
                                        None => p.terminal.push(awl_core::terminal::Kind::Err, "No songs found"),
                                    }
                                }
                            }
                        }
                        Reply::Failed(e) => {
                            let _ = writeln!(devices.log, "spotify request=failed");
                            if let Some(p) = perf_panels.get_mut(spotify_panel) {
                                p.library.note = Some(e);
                            }
                        }
                        // AWL_141: a player is starting; then it plays.
                        Reply::Note(n) => {
                            let _ = writeln!(devices.log, "spotify starting_player");
                            if let Some(p) = perf_panels.get_mut(spotify_panel) {
                                p.library.note = Some(n);
                            }
                        }
                        Reply::Played => {
                            let _ = writeln!(devices.log, "spotify played");
                            if let Some(p) = perf_panels.get_mut(spotify_panel) {
                                p.library.note = None;
                            }
                        }
                        // AWL_145: album pictures beside the results.
                        Reply::Arts(arts) => {
                            for p in &mut perf_panels {
                                for (uri, art) in &arts {
                                    p.library.set_art(uri, art);
                                }
                            }
                        }
                    }
                    quick_activity = true;
                }
                // AWL_141: Spotify mode shows the Spotify app's session.
                if let Some(w) = &media_watcher {
                    w.prefer_spotify(
                        spotify.signed_in()
                            && perf_panels.iter().any(|p| {
                                p.library.provider == awl_core::music_library::Provider::Spotify
                            }),
                    );
                }
                if lyrics_cache.take() {
                    let _ = writeln!(devices.log, "lyrics answer");
                    quick_activity = true;
                }
                {
                    let tick = awl_platform::media::now().tick_ms;
                    if media_alarm_at.is_some_and(|at| tick >= at) {
                        quick_activity = true;
                    }
                    // AWL_138: the island follows the music and the clock.
                    island.blocked = perf_panels.get(island_monitor).is_some_and(|p| p.open);
                    if island.update(media_now.as_ref(), tick) {
                        quick_activity = true;
                    }
                    // AWL_153: a tap (or two) on the art, once the series ends.
                    if island.take_open_media() {
                        if let Some(o) = overlays.get(island_monitor) {
                            let fb = o.frame_bounds();
                            let scale = f64::from(o.dpi) / 96.;
                            perf_panels[island_monitor].open_media(fb.width as f64 / scale);
                        }
                        quick_activity = true;
                    }
                    // AWL_138: lyrics on the desktop (timed lyrics only).
                    let desk = if desktop_lyrics_on {
                        lyrics_cache.lyrics(media_now.as_ref(), true)
                    } else {
                        awl_core::media_tab::Lyrics::Unknown
                    };
                    let lines = awl_core::desktop_lyrics::showing(
                        desktop_lyrics_on,
                        media_now.as_ref(),
                        &desk,
                    )
                    .map(<[_]>::to_vec);
                    if lines != desktop_lines {
                        desktop_lines = lines;
                        desktop_dirty = true;
                    }
                    let current = match (media_now.as_ref(), desktop_lines.as_ref()) {
                        (Some(m), Some(l)) => awl_core::desktop_lyrics::current(m, l, tick),
                        _ => None,
                    };
                    if desktop_drum.follow(current) {
                        desktop_dirty = true;
                        quick_activity = true;
                    }
                    // AWL_139: drag the desktop lyrics up/down; the wheel seeks.
                    for e in awl_platform::desktop_layer::take_events() {
                        use awl_platform::desktop_layer::LayerEvent;
                        match e {
                            LayerEvent::Down(y) => desktop_drag = Some((y, desktop_at)),
                            LayerEvent::Drag(y) => {
                                if let Some((y0, at0)) = desktop_drag {
                                    let h_px = f64::from(overlays[island_monitor].monitor.bounds.height);
                                    desktop_at = awl_core::desktop_lyrics::dragged(
                                        at0,
                                        f64::from(y - y0),
                                        h_px,
                                    );
                                    desktop_dirty = true;
                                    quick_activity = true;
                                }
                            }
                            LayerEvent::Up => {
                                if desktop_drag.take().is_some() {
                                    let at = desktop_at;
                                    if !app_search.change_settings(|s| s.desktop_lyrics_at = Some(at)) {
                                        let _ = writeln!(devices.log, "desktop_lyrics_at_save=failed");
                                    }
                                }
                            }
                            LayerEvent::Wheel(notches) => {
                                if let (Some(m), Some(w)) = (
                                    media_now.as_ref().filter(|m| m.can_seek && m.duration_ms > 0),
                                    media_watcher.as_ref(),
                                ) {
                                    // Quick notches build on the last target, since
                                    // the app's new position arrives later.
                                    let from = match wheel_seek {
                                        Some((target, at)) if tick.saturating_sub(at) < 1_500 => target,
                                        _ => awl_core::media_tab::position_ms(m, tick),
                                    };
                                    let to = awl_core::desktop_lyrics::wheel_target(from, notches, m.duration_ms);
                                    w.seek_ms(to);
                                    wheel_seek = Some((to, tick));
                                }
                            }
                        }
                    }
                    // AWL_139: Awl's own loop seeks back just before the end.
                    let loop_next = media_now
                        .as_ref()
                        .and_then(|m| awl_core::media_tab::loop_due(m, awl_loop, tick));
                    if let (Some(due), Some(w)) = (loop_next, media_watcher.as_ref()) {
                        if tick >= due && loop_fired.is_none_or(|t| tick.saturating_sub(t) > 2_000) {
                            w.seek_ms(0);
                            loop_fired = Some(tick);
                            let _ = writeln!(devices.log, "media loop");
                        }
                    }
                    let loop_next = loop_next.filter(|due| *due > tick);
                    let desk_next = awl_core::desktop_lyrics::next_tick(
                        media_now.as_ref(),
                        desktop_lines.as_deref(),
                        false,
                        tick,
                    );
                    let next = perf_panels
                        .iter()
                        .filter_map(|p| {
                            awl_core::media_tab::next_tick(
                                media_now.as_ref(),
                                &p.lyrics,
                                p.media_open(),
                                tick,
                            )
                        })
                        .chain(island.next_change(tick))
                        .chain(desk_next)
                        .chain(loop_next)
                        .min();
                    if next != media_alarm_at {
                        media_alarm_at = next;
                        media_alarm.set(
                            next.map(|at| std::time::Duration::from_millis(at.saturating_sub(tick))),
                        );
                    }
                }
                if perf_panels.iter().any(|p| p.dashboard_open()) && weathers.wanted() {
                    let _ = writeln!(devices.log, "weather fetch");
                    quick_activity = true;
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
                    // AWL_138: a new notification shows on the island
                    // (the first load only learns what is already there).
                    if let Ok(l) = &result {
                        let ids: std::collections::HashSet<u32> =
                            l.entries.iter().map(|e| e.id).collect();
                        if let Some(seen) = seen_notifications.as_mut() {
                            if let Some(e) = l.entries.iter().find(|e| !seen.contains(&e.id)) {
                                let logo = l
                                    .logos
                                    .get(&e.app)
                                    .or_else(|| drawer_shared.logos.get(&e.app))
                                    .cloned();
                                island.notify(
                                    awl_core::island::Notice {
                                        app: e.app.chars().take(48).collect(),
                                        logo,
                                    },
                                    awl_platform::media::now().tick_ms,
                                );
                                let _ = writeln!(devices.log, "island notification");
                            }
                            seen.extend(ids);
                        } else {
                            seen_notifications = Some(ids);
                        }
                    }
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
            for (i, state) in backgrounds.iter_mut().enumerate() {
                home_changed |= state.ready();
                if let Some(closed) = state.take_closed() {
                    let _ = writeln!(log, "background_closed result={closed:?}");
                    home_changed = true;
                    awl_platform::background::show_close_error(overlays[i].hwnd.0 as usize, closed);
                }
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
                    quick_activity |= status_panels[i].outside_press(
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
            if config.home_dock && !capture_frozen {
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
                        if i == 0 {
                            device_volume = levels.values[0];
                        }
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
            // AWL_145: the wheel scrolls the Media library's results and queue.
            for (hwnd, x, y, notches) in awl_platform::pointer::take_wheels() {
                // AWL_153: the wheel while moving the island turns it.
                if island.dragging() {
                    island_spin += notches;
                    let whole = island_spin.trunc();
                    island_spin -= whole;
                    if let Some(o) = overlays.get(island_monitor).filter(|_| whole != 0.) {
                        let fb = o.frame_bounds();
                        let scale = f64::from(o.dpi) / 96.;
                        if island.wheel(whole as i32, fb.width as f64 / scale, fb.height as f64 / scale) {
                            let _ = writeln!(log, "island turn={}", island.turn);
                            quick_activity = true;
                        }
                    }
                    continue;
                }
                if app_search.any_open() {
                    continue;
                }
                if let Some(i) = overlays.iter().position(|o| o.hwnd.0 as usize == hwnd) {
                    let scale = f64::from(overlays[i].dpi) / 96.;
                    let b = overlays[i].frame_bounds();
                    let (w, h) = (b.width as f64 / scale, b.height as f64 / scale);
                    quick_activity |= perf_panels[i].library_wheel(
                        f64::from(x) / scale,
                        f64::from(y) / scale,
                        f64::from(notches),
                        w,
                        h,
                    );
                    quick_activity |= perf_panels[i].extensions_wheel(f64::from(notches), w, h);
                    // AWL_157: the Terminal's output scrolls.
                    quick_activity |= perf_panels[i].terminal_wheel(f64::from(notches));
                    // AWL_152: extension tabs, drawer pages and border sections.
                    if perf_panels[i].ext_open().is_some() {
                        quick_activity |= perf_panels[i].ext_wheel(f64::from(notches), w, h);
                    }
                    quick_activity |=
                        drawer_monitors[i].ext_wheel(&drawer_shared, f64::from(notches), w, h);
                    let p = [f64::from(x) / scale, f64::from(y) / scale];
                    for (st, a) in border_states[i].iter_mut().zip(&border_areas[i]) {
                        if p[0] >= a[0] && p[0] < a[2] && p[1] >= a[1] && p[1] < a[3] {
                            quick_activity |= st.wheel(*a, f64::from(notches));
                        }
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
                        if let Some((kind, path)) = step.send {
                            capture_send = Some((i, kind, path));
                            capture_close = true;
                        }
                    }
                    if own {
                        continue;
                    }
                }
                // 1.16.1: picking freezes every monitor's Awl UI.
                if capture_frozen {
                    continue;
                }
                // AWL_138: the island: its buttons, and dragging it.
                if i == island_monitor && (island.visible() || island.dragging()) {
                    use awl_core::island::{Button, Pointer as P, Step};
                    let kind = match event.kind {
                        Kind::Down => P::Down,
                        Kind::Move | Kind::Hover => P::Move,
                        Kind::Up => P::Up,
                        Kind::Leave | Kind::Cancel => P::Leave,
                    };
                    let fb = overlays[i].frame_bounds();
                    let (w, h) = (fb.width as f64 / scale, fb.height as f64 / scale);
                    let was = island.dragging();
                    // AWL_145: hold Ctrl while dragging to snap to the grid.
                    island.snap = was && awl_platform::ctrl_down();
                    let step = island.pointer(kind, point[0], point[1], w, h);
                    match (was, island.dragging()) {
                        (false, true) => {
                            awl_platform::pointer::capture(event.hwnd, false);
                        }
                        (true, false) => awl_platform::pointer::release(event.hwnd),
                        _ => {}
                    }
                    match step {
                        Step::Pass => {}
                        Step::Taken => {
                            quick_activity = true;
                            continue;
                        }
                        Step::Press(b) => {
                            if let Some(m) = &media_watcher {
                                m.control(match b {
                                    Button::Previous => -1,
                                    Button::PlayPause => 0,
                                    Button::Next => 1,
                                });
                            }
                            quick_activity = true;
                            continue;
                        }
                        Step::OpenMedia => {
                            // AWL_140: the art opens the Media tab here.
                            perf_panels[i].open_media(w);
                            quick_activity = true;
                            continue;
                        }
                        Step::Hidden => {
                            // AWL_153: hidden for this song (never logged).
                            let _ = writeln!(log, "island hidden_for_song");
                            quick_activity = true;
                            continue;
                        }
                        Step::Moved(place) => {
                            let turn = island.turn;
                            if !app_search.change_settings(|s| {
                                s.island_place = Some(place);
                                s.island_turn = Some(turn);
                            }) {
                                let _ = writeln!(log, "island_place_save=failed");
                            }
                            quick_activity = true;
                            continue;
                        }
                    }
                }
                // AWL_152: extensions' border sections take presses and hover.
                if !border_states[i].is_empty() && !app_search.any_open() {
                    let mut inside = false;
                    for (st, a) in border_states[i].iter_mut().zip(&border_areas[i]) {
                        let here = point[0] >= a[0] && point[0] < a[2] && point[1] >= a[1] && point[1] < a[3];
                        match event.kind {
                            Kind::Down if here => {
                                st.press(*a, point[0], point[1]);
                                inside = true;
                            }
                            Kind::Down => {
                                // A press elsewhere leaves its input.
                                if st.focus.is_some() {
                                    st.key(awl_core::core_extension::KeyIn::Escape);
                                    quick_activity = true;
                                }
                            }
                            Kind::Up if here => inside = true,
                            Kind::Move | Kind::Hover => quick_activity |= st.hover_at(*a, point[0], point[1]),
                            Kind::Leave | Kind::Cancel => quick_activity |= st.hover_at(*a, -1e6, -1e6),
                            _ => {}
                        }
                    }
                    if inside {
                        quick_activity = true;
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
                            use awl_core::{dashboard::Press, performance::Hit};
                            if let Some(hit) = panel.press(point[0], point[1], w, h, perf_border) {
                                // AWL_140: the volume follows the pointer.
                                if let Hit::Media(awl_core::media_tab::Press::Volume(_)) = hit {
                                    awl_platform::pointer::capture(event.hwnd, false);
                                    if let (Some(v), Some((id, name))) =
                                        (panel.volume, volume_target(&media_now, &awl_web_handle))
                                    {
                                        app_volume.set(&id, &name, f32::from(v) / 100.);
                                    }
                                }
                                // AWL_140: library effects run on the next pass.
                                if matches!(hit, Hit::Library(_) | Hit::Extensions)
                                    || !panel.effects.is_empty()
                                {
                                    awl_platform::wake_thread(awl_platform::current_thread());
                                }
                                if let (Hit::Media(p), Some(m)) = (hit, &media_watcher) {
                                    use awl_core::media_tab::Press as M;
                                    let app_repeat =
                                        media_now.as_ref().is_some_and(|m| m.repeat.is_some());
                                    match p {
                                        // AWL_139: a timeline drag; seeks on release.
                                        M::Seek(_) => {
                                            awl_platform::pointer::capture(event.hwnd, false);
                                        }
                                        // AWL_153: song → queue once → queue looped.
                                        M::Repeat => {
                                            if let Some(now) = media_now.as_ref() {
                                                use awl_core::media_tab as mt;
                                                let on_spotify = spotify.signed_in() && mt::is_spotify(now);
                                                let mode = mt::loop_mode(now, awl_loop, panel.library.loop_mode, on_spotify);
                                                let next = mt::next_loop(mode, now, on_spotify);
                                                panel.library.loop_mode = next;
                                                if on_spotify {
                                                    spotify.repeat(next);
                                                } else if app_repeat {
                                                    m.press(M::RepeatTo(repeat_code(next)));
                                                } else {
                                                    awl_loop = next == awl_core::music_library::LoopMode::Track;
                                                    loop_fired = None;
                                                }
                                                let _ = writeln!(log, "media loop={next:?}");
                                            }
                                        }
                                        // AWL_156: stop the app (Awl's own
                                        // player goes blank); the song
                                        // leaves until it plays again.
                                        M::Stop => {
                                            let own = media_now
                                                .as_ref()
                                                .is_none_or(|n| awl_platform::app_volume::is_own(&n.app_id, &n.source));
                                            if own && let Some(w) = &awl_web_handle {
                                                w.send(awl_platform::awl_web::Command::Stop);
                                            }
                                            m.press(M::Stop);
                                            awl_loop = false;
                                            loop_fired = None;
                                            media_stopped = media_now.as_ref().map(awl_core::media_tab::Stopped::of);
                                            media_now = None;
                                            volume_app.clear();
                                            let _ = writeln!(log, "media stop own={own}");
                                        }
                                        _ => m.press(p),
                                    }
                                }
                                // AWL_138: lyrics on the desktop on/off (saved).
                                if hit == Hit::Media(awl_core::media_tab::Press::DesktopLyrics) {
                                    desktop_lyrics_on = !desktop_lyrics_on;
                                    let on = desktop_lyrics_on;
                                    if !app_search.change_settings(|s| s.desktop_lyrics = Some(on)) {
                                        let _ = writeln!(log, "desktop_lyrics_save=failed");
                                    }
                                    desktop_failed = false;
                                    let _ = writeln!(log, "desktop_lyrics={on}");
                                }
                                if let (Hit::Dashboard(p), Some(m)) = (hit, &media_watcher) {
                                    match p {
                                        Press::MediaPrevious => m.control(-1),
                                        Press::MediaPlayPause => m.control(0),
                                        Press::MediaNext => m.control(1),
                                        _ => {}
                                    }
                                }
                                quick_activity = true;
                                continue;
                            }
                        }
                        // AWL_140: dragging the volume. AWL_145: also when
                        // the capture did not take (a quick or touchpad
                        // press), so its moves arrive as hovers.
                        Kind::Move | Kind::Hover
                            if panel.volume_drag
                                && (event.kind == Kind::Move || awl_platform::primary_button_down()) =>
                        {
                            if let (Some(v), Some(m)) = (panel.volume_to(point[0], w, h), volume_target(&media_now, &awl_web_handle)) {
                                app_volume.set(&m.0, &m.1, f32::from(v) / 100.);
                                quick_activity = true;
                            }
                            continue;
                        }
                        Kind::Up | Kind::Cancel | Kind::Hover if panel.volume_drag => {
                            if let (Some(v), Some(m)) = (panel.volume_to(point[0], w, h), volume_target(&media_now, &awl_web_handle)) {
                                app_volume.set(&m.0, &m.1, f32::from(v) / 100.);
                            }
                            panel.volume_end();
                            awl_platform::pointer::release(event.hwnd);
                            quick_activity = true;
                            continue;
                        }
                        // AWL_139: dragging the Media tab's timeline.
                        Kind::Move | Kind::Hover
                            if panel.scrubbing()
                                && (event.kind == Kind::Move || awl_platform::primary_button_down()) =>
                        {
                            quick_activity |= panel.scrub_to(point[0], w, h);
                            continue;
                        }
                        Kind::Up | Kind::Cancel | Kind::Hover if panel.scrubbing() => {
                            panel.scrub_to(point[0], w, h);
                            if let (Some(f), Some(m)) = (panel.scrub_end(), &media_watcher) {
                                if matches!(event.kind, Kind::Up | Kind::Hover) {
                                    m.press(awl_core::media_tab::Press::Seek(f));
                                }
                            }
                            awl_platform::pointer::release(event.hwnd);
                            quick_activity = true;
                            continue;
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
                    // AWL_133.md: the status window is dragged up out of the
                    // bottom border near the bottom-right corner.
                    let b = overlays[i].frame_bounds();
                    let (w, h) = (b.width as f64 / scale, b.height as f64 / scale);
                    let border = config
                        .frame
                        .border_bottom_thickness
                        .unwrap_or(config.frame.border_thickness);
                    let panel = &mut status_panels[i];
                    match event.kind {
                        Kind::Down => {
                            if panel.press(point[0], point[1], w, h, border) {
                                awl_platform::pointer::capture(event.hwnd, true);
                                quick_activity = true;
                                continue;
                            }
                        }
                        Kind::Move if panel.holding() => {
                            quick_activity |= panel.drag(point[1], w, h);
                            continue;
                        }
                        Kind::Up if panel.holding() => {
                            let was_awake = panel.keep_awake;
                            let action = panel.release(point[0], point[1], w, h, &mut keep_awake);
                            awl_platform::pointer::release(event.hwnd);
                            quick_activity = true;
                            if panel.keep_awake != was_awake || panel.power_error {
                                let _ = writeln!(
                                    log,
                                    "status keep_awake={} error={}",
                                    panel.keep_awake, panel.power_error
                                );
                            }
                            if let Some(action) = action {
                                let _ = writeln!(log, "status action={action:?}");
                                use awl_core::status_window::Action;
                                match action {
                                    Action::SetGaming(on) => {
                                        awl_platform::set_game_mode(on);
                                        // Hide now, not at the next input.
                                        awl_platform::wake_thread(awl_platform::current_thread());
                                    }
                                    Action::PauseRecording => {
                                        if let Some(c) = capture.as_mut().filter(|c| c.recording())
                                        {
                                            c.toggle_pause(&mut *log);
                                            capture_activity = true;
                                        }
                                    }
                                    Action::StopRecording => capture_stop = true,
                                }
                            }
                            continue;
                        }
                        Kind::Cancel if panel.holding() => {
                            panel.cancel();
                            awl_platform::pointer::release(event.hwnd);
                            quick_activity = true;
                            continue;
                        }
                        Kind::Hover => {
                            quick_activity |= panel.set_hover(Some((point[0], point[1])), w, h);
                        }
                        Kind::Leave => quick_activity |= panel.set_hover(None, w, h),
                        _ => {}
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
                                        awl_platform::background::show_open_error(overlays[i].hwnd.0 as usize);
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
                                renderer.theme = awl_core::extensions::colored(theme_motions[monitor].current, ext_visual.as_ref());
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
                                backgrounds[i].close(index);
                                let _ = writeln!(log, "background_close physical_hold_seconds=2");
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
            if app_search.take_island_change() {
                let saved = app_search.saved();
                island.always_on = saved.island_always_on.unwrap_or(false);
                island.above_fullscreen = saved.island_above_fullscreen.unwrap_or(false);
                let _ = writeln!(
                    log,
                    "island always_on={} above_fullscreen={}",
                    island.always_on, island.above_fullscreen
                );
                quick_activity = true;
            }
            // AWL_160: the lights follow the date and their switch; the
            // colours move with the clock's own minute redraw.
            let mut festive_changed = false;
            if app_search.take_christmas_change() || clock_update.is_some() {
                let next = festive_now(app_search.christmas_on());
                if next.is_some() != renderer.festive.is_some() {
                    festive_changed = true;
                    home_changed = true;
                    let _ = writeln!(log, "festive={}", next.is_some());
                }
                renderer.festive = next;
            }
            if let Some(on) = app_search.take_recent_change() {
                if let Some(dock) = dock.as_mut() {
                    dock.set_recent(on, recent_list(on));
                    home_changed = true;
                }
                let _ = writeln!(log, "recent_apps={on}");
            }
            if let Some(dock) = dock.as_mut() {
                if let Some(pins) = dock.take_taskbar_pins() {
                    app_search.set_taskbar_pins(pins);
                }
                if let Some((apps, unpinned)) = app_search.take_dock_pins() {
                    dock.set_pins(apps, unpinned);
                    home_changed = true;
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
                    || app_search.any_open()
                    || awl_core::status_window::wants_presses(&status_panels),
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
            let mut theme_paint_changed = vec![festive_changed; overlays.len()];
            motion_active = opening.active() || shape_reveals.iter().any(Option::is_some);
            // AWL_138: the island's motion and the desktop lyrics' drum.
            motion_active |= island.advance(dt) | island.moving();
            let rolled = desktop_drum.advance(dt);
            motion_active |= rolled | desktop_drum.rolling();
            match desktop_lines.as_ref() {
                Some(lines) if (desktop_dirty || rolled) && !desktop_failed => {
                    desktop_dirty = false;
                    let o = &overlays[island_monitor];
                    let ds = f64::from(o.dpi) / 96.;
                    let mb = o.monitor.bounds;
                    let (dw, dh) = (mb.width as f64 / ds, mb.height as f64 / ds);
                    let v = awl_core::desktop_lyrics::view_styled(
                        lines,
                        f64::from(desktop_drum.roll.value),
                        dw,
                        dh,
                        ds,
                        &desktop_style,
                    );
                    let band = awl_core::desktop_lyrics::band_styled(dw, dh, desktop_at, &desktop_style);
                    let bounds = awl_core::Rect {
                        x: mb.x,
                        y: mb.y + (band[1] * ds).round() as i32,
                        width: v.width as i32,
                        height: v.height as i32,
                    };
                    // A move (the drag) keeps the window; a new size remakes it.
                    if let Some(l) = desktop_layer.as_mut().filter(|l| {
                        (l.bounds.width, l.bounds.height) == (bounds.width, bounds.height)
                    }) {
                        l.bounds = bounds;
                    }
                    if desktop_layer.as_ref().is_none_or(|l| l.bounds != bounds) {
                        desktop_layer = None;
                        match awl_platform::desktop_layer::DesktopLayer::new(bounds) {
                            Ok(l) => desktop_layer = Some(l),
                            Err(e) => {
                                desktop_failed = true;
                                let _ = writeln!(log, "desktop_lyrics layer_failed error={e}");
                            }
                        }
                    }
                    if let Some(layer) = desktop_layer.as_mut() {
                        let shown = renderer
                            .paint_desktop_lyrics(&v)
                            .and_then(|pixels| layer.present(&pixels));
                        if let Err(e) = shown {
                            desktop_failed = true;
                            let _ = writeln!(log, "desktop_lyrics paint_failed error={e}");
                        }
                    }
                }
                Some(_) => {}
                None => {
                    if let Some(layer) = desktop_layer.as_mut() {
                        layer.hide();
                    }
                }
            }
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
            if let Some(list) = dock.as_mut().and_then(|d| d.take_recent_change())
                && let Some(path) = recent::Recent::path()
                && list.save(&path).is_err()
            {
                let _ = writeln!(log, "recent_apps_save=failed");
            }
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
            let mut outset_changed = false;
            if let Some(user) = app_search.take_appearance_change() {
                user_appearance = user;
                let a = awl_core::extensions::appearance(user, ext_visual.as_ref());
                // AWL_120 D4: a new outset rebuilds every monitor's border.
                if set_outset(&mut config, a.outset) {
                    outset_changed = true;
                    perf_border = f64::from(a.outset);
                    let _ = writeln!(log, "border_outset={}", a.outset);
                }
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
            // AWL_149: extensions enabled or disabled: reshape, recolour,
            // and swap fonts and icons.
            if let Some(active) = app_search.take_extension_change() {
                let style = active.lyrics.as_ref().map(|(_, s)| s.clone()).unwrap_or_default();
                if style != desktop_style {
                    let _ = writeln!(log, "desktop_lyrics style={}", active.lyrics.as_ref().map_or("default", |(id, _)| id.as_str()));
                    desktop_style = style;
                    desktop_dirty = true;
                    motion_active = true;
                }
                let visual = active.visual.as_ref().map(|(_, v)| v.clone());
                set_shape(&mut config, ext_base, visual.as_ref());
                let fits = overlays.iter().all(|o| {
                    let b = o.frame_bounds();
                    let scale = o.dpi as f64 / 96.;
                    config
                        .border_spec(b.width as f64 / scale, b.height as f64 / scale)
                        .is_ok()
                });
                if !fits {
                    set_shape(&mut config, ext_base, None);
                    app_search.extension_note("This extension's shape doesn't fit this screen".into());
                }
                ext_visual = visual;
                // AWL_150: game extensions get buttons on the drawer's idle
                // scene, with their pace and look.
                drawer_shared.games = active
                    .games
                    .iter()
                    .map(|(id, g)| system_drawer::GameExt {
                        id: id.clone(),
                        template: g.template,
                        pace: g.pace,
                        custom: g.custom.clone(),
                        skin: std::sync::Arc::new(
                            app_search
                                .extension_folder(id)
                                .map(|dir| extensions::skin(&dir, g))
                                .unwrap_or_default(),
                        ),
                    })
                    .collect();
                let labels: Vec<String> =
                    active.games.iter().map(|(id, _)| app_search.extension_name(id)).collect();
                for m in &mut drawer_monitors {
                    m.runner.extras = labels.clone();
                }
                // AWL_151: schedules that are on.
                schedules = active.schedules.clone();
                // AWL_152: core extensions' scripts, and their sections in
                // the top panel, the drawer and on the border.
                let synced = cores.sync(
                    &active.cores,
                    |id| app_search.extension_granted(id),
                    |id| app_search.extension_folder(id),
                    awl_platform::current_thread(),
                    &mut *log,
                );
                if synced {
                    use awl_core::core_extension::{self as ce, Place};
                    for p in &mut perf_panels {
                        p.set_ext_tabs(cores.states(|pl| *pl == Place::Tab, ce::MAX_TABS));
                    }
                    for m in &mut drawer_monitors {
                        m.drawer.set_ext_pages(cores.states(|pl| *pl == Place::Drawer, ce::MAX_PAGES));
                    }
                    for b in &mut border_states {
                        *b = cores.states(|pl| matches!(pl, Place::Border { .. }), ce::MAX_SECTIONS);
                    }
                    border_defs = cores
                        .sections()
                        .into_iter()
                        .filter(|(_, d, _)| matches!(d.place, Place::Border { .. }))
                        .take(ce::MAX_SECTIONS)
                        .map(|(id, d, _)| (id, d))
                        .collect();
                    renderer.ext_images = cores.images.clone();
                    script_typing = None;
                }
                let a = awl_core::extensions::appearance(user_appearance, ext_visual.as_ref());
                if set_outset(&mut config, a.outset) {
                    perf_border = f64::from(a.outset);
                }
                outset_changed = true;
                apply_appearance(&mut renderer, &a, &config);
                let pack = active.pack.as_ref().and_then(|(id, p)| {
                    app_search.extension_folder(id).map(|dir| pack_fonts(&dir, p))
                });
                if let Err(why) = renderer.set_pack(pack) {
                    app_search.extension_note(format!("Some of the pack couldn't be used: {why}"));
                }
                for changed in theme_paint_changed.iter_mut() {
                    *changed = true;
                }
                for p in pointer_changed.iter_mut() {
                    *p = true;
                }
                renderer.invalidate_dock();
                motion_active = true;
                let _ = writeln!(
                    log,
                    "extensions visual={} pack={} fits={fits}",
                    active.visual.as_ref().map_or("none", |v| v.0.as_str()),
                    active.pack.as_ref().map_or("none", |p| p.0.as_str()),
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
                renderer.theme =
                    awl_core::extensions::colored(theme_motions[i].current, ext_visual.as_ref());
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
                status_panels[i].set_recording(capture.as_ref().filter(|c| c.recording()).map(
                    |c| awl_core::status_window::Recording {
                        elapsed: c.model.pill.elapsed,
                        paused: c.model.pill.paused,
                    },
                ));
                motion_active |= status_panels[i].advance(dt);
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
                    // AWL_150: a run that beats the saved best is saved.
                    let best_before = (m.runner.best, m.snake.best, m.custom.best);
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
                    // AWL_146: Awl Snake: its keys, steps and eat blip.
                    if m.snake.open() {
                        use awl_core::snake::Key;
                        for key in awl_platform::app_search::take_snake_keys() {
                            match key {
                                Key::Turn(d) => m.snake.turn(d),
                                Key::Start => m.snake.start(),
                            }
                            motion_active = true;
                        }
                        m.snake.advance(dt);
                        motion_active |= m.snake.running();
                        if let Some(sound) = m.snake.take_sound() {
                            awl_platform::sound::play(snake_sound(sound));
                        }
                    }
                    // AWL_155: a game-maker game: its keys, frames and sounds.
                    if m.custom.open() {
                        let (presses, held) = awl_platform::app_search::take_custom_keys();
                        m.custom.set_held(held);
                        for k in presses {
                            m.custom.press(k);
                            motion_active = true;
                        }
                        m.custom.advance(dt);
                        motion_active |= m.custom.running();
                        while let Some(sound) = m.custom.take_sound() {
                            awl_platform::sound::play(custom_sound(sound));
                        }
                    }
                    if m.custom.best > best_before.2 {
                        drawer_shared.scores.raise(&m.score_key(false), m.custom.best);
                    }
                    if m.runner.best > best_before.0 {
                        drawer_shared.scores.raise(&m.score_key(false), m.runner.best);
                    }
                    if m.snake.best > best_before.1 {
                        drawer_shared.scores.raise(&m.score_key(true), m.snake.best);
                    }
                    awl_platform::app_search::set_game_keys(
                        drawer_monitors.iter().any(|m| m.runner.open()),
                    );
                    awl_platform::app_search::set_snake_keys(
                        drawer_monitors.iter().any(|m| m.snake.open()),
                    );
                    awl_platform::app_search::set_custom_keys(
                        drawer_monitors.iter().map(|m| m.custom.keys()).fold(0, |a, k| a | k),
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
                        v.snake =
                            drawer_monitors[i].snake_view(&drawer_shared, dw, dh, panel_scale);
                        v.custom =
                            drawer_monitors[i].custom_view(&drawer_shared, dw, dh, panel_scale);
                        v.page = drawer_monitors[i].page_view(&drawer_shared, dw, dh, panel_scale);
                    }
                    view
                };
                perf_panels[i].desktop_lyrics = desktop_lyrics_on;
                perf_panels[i].awl_loop = awl_loop;
                if perf_panels[i].visible() {
                    perf_panels[i].data = awl_core::dashboard::Data {
                        now: awl_platform::media::now(),
                        weather: weathers.state.clone(),
                        media: media_now.clone(),
                    };
                    perf_panels[i].lyrics = lyrics_cache
                        .lyrics(media_now.as_ref(), perf_panels[i].media_open());
                    let playing = media_now.as_ref().is_some_and(|m| m.playing);
                    if perf_panels[i].media_open() && playing {
                        if media_meter.is_none() {
                            media_meter = awl_platform::meter::Meter::new();
                        }
                        let peak = media_meter.as_ref().and_then(|m| m.peak());
                        if peak.is_none() {
                            media_meter = None;
                        }
                        let tick = perf_panels[i].data.now.tick_ms;
                        perf_panels[i].pulse.update(peak.unwrap_or(0.), tick);
                    } else if !perf_panels.iter().any(|p| p.media_open()) {
                        // Released when no Media tab shows; a reopen picks
                        // up a changed default device.
                        media_meter = None;
                    }
                }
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
                let new_status = status_panels[i].view(
                    b.width as f64 / f64::from(panel_scale),
                    b.height as f64 / f64::from(panel_scale),
                    panel_scale,
                );
                quick_changed |= status_views[i] != new_status;
                status_views[i] = new_status;
                renderer.status_window = status_views[i].clone();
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
                            perf_panels[i].current_span(dw),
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
                // AWL_152: extensions' border sections' contents.
                {
                    let (dw, dh) = (
                        b.width as f64 / f64::from(panel_scale),
                        b.height as f64 / f64::from(panel_scale),
                    );
                    let thick = |e: awl_core::Edge| {
                        let f = &config.frame;
                        match e {
                            awl_core::Edge::Left => f.border_left_thickness,
                            awl_core::Edge::Right => f.border_right_thickness,
                            awl_core::Edge::Top => f.border_top_thickness,
                            awl_core::Edge::Bottom => f.border_bottom_thickness,
                        }
                        .unwrap_or(f.border_thickness)
                    };
                    border_areas[i] = ext_border_shapes(&border_defs, dw, dh)
                        .iter()
                        .map(|s| awl_core::core_extension::border_content(s, dw, dh, thick(s.edge)))
                        .collect();
                    let views: Vec<_> = border_states[i]
                        .iter()
                        .zip(&border_areas[i])
                        .map(|(st, a)| st.view(*a, panel_scale))
                        .collect();
                    quick_changed |= border_views[i] != views;
                    border_views[i] = views;
                    renderer.ext_sections = border_views[i].clone();
                }
                // AWL_138: the island, on the main monitor only.
                if i == island_monitor {
                    let (dw, dh) = (
                        b.width as f64 / f64::from(panel_scale),
                        b.height as f64 / f64::from(panel_scale),
                    );
                    let new_island = island.view(dw, dh, f64::from(panel_scale));
                    quick_changed |= island_view != new_island;
                    island_view = new_island;
                    renderer.island = island_view.clone();
                    let rect = island.rect(dw, dh);
                    if island_rect != rect {
                        island_rect = rect;
                        pointer_changed[i] = true;
                    }
                } else {
                    renderer.island = None;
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

                // 1.16.1: edges hold still while Awl Capture picks.
                let edge_changed_now = !capture_frozen
                    && edge_reveals[i].update(
                        contacts,
                        awl_platform::pointer::owns_capture(overlays[i].hwnd.0 as usize),
                        dt,
                    );
                motion_active |= !capture_frozen && edge_reveals[i].active();
                let mut edge_values = if shape_reveals[i].is_some() {
                    [1.; 4]
                } else {
                    // AWL_131.md: the spring's overshoot exposes nothing more
                    // (the rail is fully uncovered at 1), so geometry gets ≤ 1.
                    edge_reveals[i].values().map(|v| v.min(1.))
                };
                // 1.6.2: the bottom edge stays out while the status window
                // shows, so it eases shut instead of hiding with the edge.
                if app_search.visible(i) || status_panels[i].visible() {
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
                // AWL_138: over a fullscreen app the island alone stays up
                // when "Island over fullscreen apps" is on: everything else
                // is cut away as if a window covered it.
                let island_over = i == island_monitor
                    && !game
                    && awl_core::island::over_fullscreen(&island)
                    && tracker.fullscreen(overlays[i].monitor.bounds);
                let fullscreen = yields(
                    game,
                    tracker.fullscreen(overlays[i].monitor.bounds)
                        && !app_search.visible(i)
                        && !edge_reveals[i].visible()
                        && shape_reveals[i].is_none(),
                    capture.as_ref().is_some_and(|c| c.monitor == i),
                ) && !island_over;
                if island_over {
                    opaque.push(awl_core::Rect {
                        x: 0,
                        y: 0,
                        width: b.width,
                        height: b.height,
                    });
                }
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
                    // AWL_121: the panel's width follows the open tab.
                    awl_core::performance::reserve_span(
                        &mut nominal,
                        perf_panels[i].current_span(b.width as f64 / scale),
                        b.height as f64 / scale,
                    );
                    awl_core::capture::reserve(&mut nominal);
                    awl_core::status_window::reserve(
                        &mut nominal,
                        b.width as f64 / scale,
                        b.height as f64 / scale,
                    );
                    awl_core::island::reserve(&mut nominal, island.radius());
                }
                // AWL_152: extensions' border sections fill their slots; the
                // motion superset grows to hold them when they change.
                let ext_borders = ext_border_shapes(&border_defs, b.width as f64 / scale, b.height as f64 / scale);
                awl_core::core_extension::reserve(&mut nominal, &ext_borders);
                if ext_motion[i] != ext_borders {
                    let mut superset = motion_bases[i].clone();
                    awl_core::core_extension::reserve(&mut superset, &ext_borders);
                    let region = BorderField::new(
                        b.width as f64 / scale,
                        b.height as f64 / scale,
                        config
                            .border_spec(b.width as f64 / scale, b.height as f64 / scale)
                            .map_err(|e| windows_error(e.to_string()))?,
                    )
                    .and_then(|f| f.with_sections(superset, config.frame.merge_blend_radius))
                    .map_err(|e| windows_error(e.to_string()))
                    .and_then(|f| {
                        FrameGeometry::from_field(b, overlays[i].dpi, &f)
                            .map_err(|e| windows_error(e.to_string()))
                    })
                    .and_then(|frame| awl_platform::Region::for_frame(&frame));
                    match region {
                        Ok(r) => motion_regions[i] = r,
                        Err(_) => {
                            let _ = writeln!(log, "extension border superset failed monitor={i}");
                        }
                    }
                    ext_motion[i] = ext_borders;
                    pointer_changed[i] = true;
                }
                if let Some(section) = nominal
                    .iter_mut()
                    .find(|s| s.id == awl_core::app_search::ID)
                {
                    (section.from, section.to) =
                        app_search.span(i, b.width as f64 / scale, b.height as f64 / scale);
                }
                let search_span = nominal
                    .iter()
                    .find(|s| s.id == awl_core::app_search::ID)
                    .map(|s| (s.from, s.to));
                let search_widened = search_spans[i].is_some_and(|old| Some(old) != search_span);
                search_spans[i] = search_span;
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
                let mut section_moving =
                    returning || edge_reveals[i].active() || detail_was_active || search_widened;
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
                    if section.id == awl_core::status_window::ID {
                        *depth = status_panels[i]
                            .depth(b.width as f64 / scale, b.height as f64 / scale)
                            .min(section.depth);
                        section_moving |= old_depths[section_index] != *depth;
                        continue;
                    }
                    if section.id.starts_with(awl_core::core_extension::SLOT_PREFIX) {
                        *depth = section.depth;
                        section_moving |= old_depths[section_index] != *depth;
                        drags[i].reset(section_index);
                        continue;
                    }
                    if section.id == awl_core::capture::SECTION_ID
                        || section.id == awl_core::island::ID
                    {
                        // Shaped by Awl Capture (or the island) as a placed
                        // section below.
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
                if i == island_monitor {
                    shell_geometry::protect_detail(
                        &config,
                        &tracker,
                        &mut windows,
                        &mut opaque,
                        overlays[i].dpi,
                        island_rect,
                    );
                }
                motion_active |= section_moving;
                let reshaping = perf_panels[i].reshaping() || perf_was_reshaping[i];
                perf_was_reshaping[i] = perf_panels[i].reshaping();
                let content_only = (dock_changed || ui_changed)
                    && !outset_changed
                    && !reshaping
                    && !pointer_changed[i]
                    && !section_moving
                    && old_depths == section_depths[i]
                    && signatures[i] == (windows.clone(), opaque.clone(), fullscreen)
                    && !region_conservative[i];
                if !pointer_changed[i]
                    && !outset_changed
                    && !reshaping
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
                let island_index = nominal.iter().position(|s| s.id == awl_core::island::ID);
                let island_here = island_rect.filter(|_| i == island_monitor);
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
                .and_then(|f| match (island_index, island_here) {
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
                // AWL_123: a tab swap reshapes the panel like opening it does.
                let geometry_moving = section_moving
                    || perf_panels[i].reshaping()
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
                        cpu_renderer.festive = renderer.festive;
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
                            renderer.theme = awl_core::extensions::colored(theme_motions[j].current, ext_visual.as_ref());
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
                                gpu_renderer.festive = renderer.festive;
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
                                    renderer.theme = awl_core::extensions::colored(theme_motions[j].current, ext_visual.as_ref());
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
                if let Some((i, kind, path)) = capture_send.take() {
                    app_search.open_tool(i, &overlays, kind, path);
                    motion_active = true;
                    let _ = writeln!(log, "capture sent tool={kind:?}");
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

/// Startup finished: a later error is a crash in use, not a failed start.
static STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn failure_title(started: bool) -> &'static str {
    if started {
        "Awl Flow stopped working"
    } else {
        "Awl Flow couldn't start"
    }
}
/// The next start empties the log, so a fatal error also goes to crash.log
/// (added to) and the whole log is copied to last-crash.log. Returns the file
/// to name to the user.
fn keep_failure(log: &Path, error: &str, started: bool) -> PathBuf {
    let folder = log.parent().unwrap_or(Path::new(""));
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(folder.join("crash.log"))
    {
        let _ = writeln!(
            file,
            "v{} {} FAILED started={started} {error}",
            env!("CARGO_PKG_VERSION"),
            awl_platform::capture::local_stamp()
        );
    }
    let copy = folder.join("last-crash.log");
    match std::fs::copy(log, &copy) {
        Ok(_) => copy,
        Err(_) => log.to_path_buf(),
    }
}
#[cfg(test)]
mod failure_tests {
    use super::*;
    /// 2026-12-14: restarting after a crash emptied the only log of it.
    #[test]
    fn a_crash_reason_survives_the_next_start() {
        let dir = std::env::temp_dir().join(format!("awl-failure-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("b2.log");
        std::fs::write(&log, "capture recorded\nFAILED first\n").unwrap();
        assert_eq!(keep_failure(&log, "first", true), dir.join("last-crash.log"));
        File::create(&log).unwrap(); // the next start
        let kept = std::fs::read_to_string(dir.join("last-crash.log")).unwrap();
        assert!(kept.contains("capture recorded") && kept.contains("FAILED first"));
        keep_failure(&log, "second", false);
        let crashes = std::fs::read_to_string(dir.join("crash.log")).unwrap();
        assert!(crashes.contains("started=true first"), "{crashes}");
        assert!(crashes.contains("started=false second"), "{crashes}");
        assert_ne!(failure_title(true), failure_title(false));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

fn main() {
    // Never include potentially sensitive text in a panic report. Release the
    // transient hook even for the release profile's aborting panic path.
    // AWL_101 B2: leave the panic's source location (never its message) in
    // the log, so a crash at start isn't silent.
    std::panic::set_hook(Box::new(|info| {
        awl_platform::app_search::emergency_unhook();
        if let (Some(dir), Some(at)) = (std::env::var_os("LOCALAPPDATA"), info.location()) {
            let path = PathBuf::from(dir)
                .join(awl_core::product::DATA_DIR)
                .join("logs/crash.log");
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                let _ = writeln!(
                    file,
                    "v{} PANIC at {}:{}",
                    env!("CARGO_PKG_VERSION"),
                    at.file(),
                    at.line()
                );
            }
        }
    }));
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
    // A normal start (not a test or export run) tells the user when it fails.
    let interactive = options.export.is_none()
        && options.switch_wallpaper.is_none()
        && !options.prepare_wallpaper;
    let log_path = options.log.clone();
    // AWL_144: Awl runs at High priority (a normal start only).
    if interactive {
        let _ = writeln!(log, "priority=high ok={}", awl_platform::raise_priority());
    }
    if let Err(error) = run(options, &mut log) {
        let _ = writeln!(log, "FAILED {error}");
        let _ = log.flush();
        if interactive {
            let started = STARTED.load(std::sync::atomic::Ordering::SeqCst);
            let kept = keep_failure(&log_path, &error.to_string(), started);
            awl_platform::dialog::tell(
                "Awl Flow",
                failure_title(started),
                &format!("{error}\n\nDetails are in {}", kept.display()),
                true,
            );
        }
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

#[cfg(test)]
mod extension_apply_tests {
    use awl_core::extensions::{self as ext, Visual};
    /// AWL_149 X5: a visual extension changes the colours, corners,
    /// thickness, frost and contrast; disabling gives back the exact
    /// values from before.
    #[test]
    fn x5_visual_applies_and_restores() {
        let mut c = awl_config::Config::load(None).unwrap();
        let base = (
            c.frame.inner_corner_radius,
            c.frame.border_box_corner_radius,
            c.frame.window_corner_radius,
            c.frame.merge_blend_radius,
        );
        let before = awl_config::Config::load(None).unwrap().frame;
        let v = Visual {
            border: ext::color("#0b0f1a"),
            text: ext::color("#e8ecf5"),
            thickness: Some(20.),
            corner_radius: Some(36.),
            box_radius: Some(10.),
            window_radius: Some(12.),
            blend: Some(50.),
            frost: Some(0.7),
            contrast: Some(1.2),
            ..Default::default()
        };
        super::set_shape(&mut c, base, Some(&v));
        assert_eq!(
            (c.frame.inner_corner_radius, c.frame.border_box_corner_radius, c.frame.window_corner_radius, c.frame.merge_blend_radius),
            (36., 10., 12., 50.)
        );
        assert!(c.border_spec(1600., 900.).is_ok(), "the shape fits");
        let user = awl_core::appearance::Appearance::defaults(0.6);
        let a = ext::appearance(user, Some(&v));
        assert_eq!((a.frost, a.contrast, a.outset), (0.7, 1.2, 20.));
        assert_eq!(a.speed, user.speed, "untouched fields stay");
        assert!(super::set_outset(&mut c, a.outset));
        let theme = awl_core::theme::Theme::default();
        let t = ext::colored(theme, Some(&v));
        assert_eq!(t.border, ext::color("#0b0f1a").unwrap());
        assert_eq!(t.hover, theme.hover, "no hover colour: the wallpaper's stays");
        // Disabled: everything as before.
        super::set_shape(&mut c, base, None);
        super::set_outset(&mut c, ext::appearance(user, None).outset);
        assert_eq!(ext::appearance(user, None), user);
        assert_eq!(ext::colored(theme, None), theme);
        assert_eq!(c.frame.inner_corner_radius, before.inner_corner_radius);
        assert_eq!(c.frame.merge_blend_radius, before.merge_blend_radius);
        assert_eq!(c.frame.window_corner_radius, before.window_corner_radius);
        assert_eq!(c.frame.border_box_corner_radius, before.border_box_corner_radius);
    }
}

#[cfg(test)]
mod outset_tests {
    /// AWL_120 D4: the outset moves top/right/bottom; the left (dock) stays.
    #[test]
    fn d4_outset_moves_the_regular_border_only() {
        let mut c = awl_config::Config::load(None).unwrap();
        c.frame.border_left_thickness = Some(46.8);
        c.frame.border_top_thickness = Some(12.);
        c.frame.border_right_thickness = Some(12.);
        c.frame.border_bottom_thickness = Some(12.);
        assert!(!super::set_outset(&mut c, 12.), "same value: no rebuild");
        assert!(super::set_outset(&mut c, 30.));
        assert_eq!(c.frame.border_left_thickness, Some(46.8));
        assert_eq!(
            (
                c.frame.border_top_thickness,
                c.frame.border_right_thickness,
                c.frame.border_bottom_thickness
            ),
            (Some(30.), Some(30.), Some(30.))
        );
        assert!(c.border_spec(1600., 900.).is_ok(), "valid geometry");
    }
}

#[cfg(test)]
mod game_mode_tests {
    #[test]
    fn g3_hide_rule() {
        // Game mode hides whatever the foreground app is.
        assert!(super::yields(true, false, false));
        assert!(super::yields(true, true, false));
        // The fullscreen yield is unchanged when game mode is off.
        assert!(super::yields(false, true, false));
        assert!(!super::yields(false, false, false));
        // A capture on the monitor always shows.
        assert!(!super::yields(true, true, true));
        assert!(!super::yields(true, false, true));
        assert!(!super::yields(false, true, true));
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
        // refused in an exe manifest), version 2.2.0.0; common controls 6
        // for the update task dialog.
        assert_eq!(attr(package, "Identity", "Publisher"), "CN=Awl-Flow");
        assert_eq!(attr(package, "Identity", "Version"), "2.2.0.0");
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

/// AWL_120 D4: the border outset sets the regular border (top, right and
/// bottom; the left edge is the dock column and keeps its config width).
/// True when it changed.
fn set_outset(config: &mut awl_config::Config, outset: f32) -> bool {
    let v = Some(f64::from(outset));
    let f = &mut config.frame;
    let changed = f.border_top_thickness != v
        || f.border_right_thickness != v
        || f.border_bottom_thickness != v;
    f.border_top_thickness = v;
    f.border_right_thickness = v;
    f.border_bottom_thickness = v;
    changed
}

/// AWL_149: a visual extension's corners over the config's own (`base`:
/// inner, box, window and blend radii); None gives the config's back.
fn set_shape(
    config: &mut awl_config::Config,
    (inner, boxed, window, blend): (f64, f64, f64, f64),
    v: Option<&awl_core::extensions::Visual>,
) {
    let f = &mut config.frame;
    f.inner_corner_radius = v.and_then(|v| v.corner_radius).unwrap_or(inner);
    f.border_box_corner_radius = v.and_then(|v| v.box_radius).unwrap_or(boxed);
    f.window_corner_radius = v.and_then(|v| v.window_radius).unwrap_or(window);
    f.merge_blend_radius = v.and_then(|v| v.blend).unwrap_or(blend);
}
/// AWL_149: a pack's fonts and icon pictures, read from its folder.
fn pack_fonts(dir: &std::path::Path, p: &awl_core::extensions::Pack) -> awl_render::PackFonts {
    let file = |f: &Option<String>| f.as_ref().map(|f| dir.join(f)).filter(|p| p.is_file());
    let images = p
        .icons
        .iter()
        .filter_map(|(code, path)| {
            let bytes = std::fs::read(dir.join(path)).ok()?;
            if bytes.len() > awl_core::extensions::ICON_BYTES {
                return None;
            }
            let (pixels, w, h) = awl_platform::image::fit_bytes(&bytes, 96).ok()?;
            Some((*code, pixels, w, h))
        })
        .collect();
    awl_render::PackFonts {
        ui: p.font.clone(),
        ui_file: file(&p.font_file),
        icons: p.icon_font.clone(),
        icon_file: file(&p.icon_font_file),
        images,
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

/// AWL_152: extensions' border sections on a `w`×`h` (DIP) monitor.
fn ext_border_shapes(
    defs: &[(String, awl_core::core_extension::SectionDef)],
    w: f64,
    h: f64,
) -> Vec<awl_core::Section> {
    defs.iter()
        .filter_map(|(id, d)| awl_core::core_extension::border_section(id, d, w, h))
        .collect()
}

/// AWL_153: Windows' repeat mode for a loop mode (0 none, 1 track, 2 list).
/// AWL_157: what a Terminal command waits for.
enum TermWait {
    /// Run this line again once the extensions list is read.
    Rerun(String),
    /// Print the install's result when it ends.
    Install,
}
fn repeat_code(mode: awl_core::music_library::LoopMode) -> u8 {
    use awl_core::music_library::LoopMode as L;
    match mode {
        L::Track => 1,
        L::Queue => 0,
        L::QueueLoop => 2,
    }
}
