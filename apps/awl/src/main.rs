#![windows_subsystem = "windows"]

use awl_config::Config;
use awl_core::FrameGeometry;
use awl_platform::{Apartment, Overlay, QuitHotkey};
use awl_render::Renderer;
use std::{error::Error, fs::File, io::Write, path::PathBuf};

struct Options {
    config: Option<PathBuf>,
    log: PathBuf,
    diagnose: bool,
    quit: bool,
}
fn options() -> Result<Options, Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let mut result = Options {
        config: None,
        log: PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is unavailable")?)
            .join("Awl/logs/phase1a.log"),
        diagnose: false,
        quit: false,
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--config" => result.config = Some(args.next().ok_or("--config needs a path")?.into()),
            "--log" => result.log = args.next().ok_or("--log needs a path")?.into(),
            "--diagnose" => result.diagnose = true,
            "--quit" => result.quit = true,
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    Ok(result)
}

fn run(options: Options, log: &mut File) -> Result<(), Box<dyn Error>> {
    let config = Config::load(options.config.as_deref())?;
    writeln!(
        log,
        "Awl v0.0.0 checkpoint=1a pid={} config={:?} settings={config:?}",
        std::process::id(),
        options.config
    )?;
    let _apartment = Apartment::new()?;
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
        let f = &config.frame;
        let frame = FrameGeometry::new(
            overlay.frame_bounds(),
            overlay.dpi,
            f.bar_edge.into(),
            f.thickness,
            f.bar_thickness,
            f.radius,
        )?;
        writeln!(
            log,
            "monitor={:?} hwnd={:?} dpi={} scale={:.2} outer={:?} inner={:?} radius={} polygon_points={}",
            overlay.monitor,
            overlay.hwnd,
            overlay.dpi,
            overlay.dpi as f32 / 96.0,
            frame.outer,
            frame.inner,
            frame.radius,
            frame.hole.len()
        )?;
        overlay.apply_region(&frame)?;
        let scene = renderer.attach(overlay.hwnd, &frame, config.color()?)?;
        writeln!(
            log,
            "double_buffer_pixel_bytes={} strips={:?}",
            scene.pixel_buffer_bytes, frame.strips
        )?;
        overlay.show();
        scenes.push(scene);
        frames.push(frame);
        overlays.push(overlay);
    }
    for (overlay, frame) in overlays.iter().zip(&frames) {
        for row in overlay.probe(frame)? {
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
