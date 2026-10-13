#![windows_subsystem = "windows"]

use awl_config::Config;
use awl_core::{BorderField, FrameGeometry, Rect};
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
}
fn options() -> Result<Options, Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let mut result = Options {
        config: None,
        log: PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is unavailable")?)
            .join("Awl-Rust-Dev/logs/b1.log"),
        diagnose: false,
        quit: false,
        export: None,
        width: 960,
        height: 540,
        dpi: 96,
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
        "Awl-Rust-Dev v0.0.0 checkpoint=B1 pid={} config={:?} settings={config:?}",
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
    let mut overlays = Vec::new();
    let mut scenes = Vec::new();
    let mut frames = Vec::new();
    for monitor in monitors {
        let overlay = Overlay::new(monitor)?;
        let scale = overlay.dpi as f64 / 96.;
        let bounds = overlay.frame_bounds();
        let field = BorderField::new(
            bounds.width as f64 / scale,
            bounds.height as f64 / scale,
            config.border_spec(bounds.width as f64 / scale, bounds.height as f64 / scale)?,
        )?;
        let frame = FrameGeometry::from_field(bounds, overlay.dpi, &field)?;
        writeln!(
            log,
            "monitor={:?} hwnd={:?} dpi={} bounds={:?} contour_us={} vertices={} intervals={:?} fillet_cap={} yield_to_taskbar={} behavior_pending_B2=true",
            overlay.monitor,
            overlay.hwnd,
            overlay.dpi,
            bounds,
            frame.contour_micros,
            frame.vertex_count,
            field.intervals(),
            field.fillet_cap(),
            config.frame.yield_to_taskbar
        )?;
        let (build, install) = overlay.apply_region(&frame)?;
        writeln!(
            log,
            "region_build_us={build} region_install_us={install} aa_fringe_physical_px=2"
        )?;
        let scene = renderer.attach(overlay.hwnd, &frame, config.color()?)?;
        writeln!(
            log,
            "double_buffer_pixel_bytes={} strips={:?}",
            scene.pixel_buffer_bytes, frame.strips
        )?;
        overlay.show();
        scenes.push(scene);
        frames.push((frame, field));
        overlays.push(overlay);
    }
    for (overlay, (frame, field)) in overlays.iter().zip(&frames) {
        for row in overlay.probe(frame, field)? {
            writeln!(log, "{row}")?;
        }
    }
    writeln!(
        log,
        "startup_region_probes=PASS manual_input=NOT_TESTED presents={} commits={} idle_trace=NOT_TESTED",
        renderer.presents, renderer.commits
    )?;
    log.flush()?;
    if !options.diagnose {
        awl_platform::message_loop()?;
    }
    writeln!(
        log,
        "captured_native_border_clicks={:?}",
        awl_platform::captured_clicks()
    )?;
    writeln!(
        log,
        "exit presents={} commits={} reason={}",
        renderer.presents,
        renderer.commits,
        if options.diagnose {
            "diagnose-complete"
        } else {
            "shutdown"
        }
    )?;
    // Drop composition content before its target HWNDs, while COM apartment is live.
    drop(scenes);
    drop(overlays);
    Ok(())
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
