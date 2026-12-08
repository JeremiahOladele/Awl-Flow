//! Callable switching backend; a future picker can launch this through `request`.
use awl_core::{theme::Palette, wallpaper_reveal::Shape};
use awl_platform::wallpaper_switch::{self as native, Cover, Reveal};
pub fn apply(
    renderer: &mut awl_render::Renderer,
    event: Option<Reveal>,
    from: awl_core::theme::Theme,
    bounds: awl_core::Rect,
) {
    if let Some(event) = event {
        renderer.theme_wipe = Some(awl_render::ThemeWipe {
            from,
            progress: if event.stage == 0 {
                0.
            } else {
                event.progress().min(1.)
            },
            bounds,
            shape: Some(event.shape()),
        });
    }
}
use std::os::windows::process::CommandExt;
use std::{
    error::Error,
    io::Write,
    path::Path,
    process::{Child, Command},
    time::{Duration, Instant},
};

/// Local images a switch helper was started for, per monitor, so the border
/// can blur the target before the real wallpaper changes (2026-12-02).
static TARGETS: std::sync::Mutex<Vec<(usize, std::path::PathBuf)>> =
    std::sync::Mutex::new(Vec::new());
/// The local image the latest switch on `monitor` is heading to.
pub fn take_target(monitor: usize) -> Option<std::path::PathBuf> {
    let mut targets = TARGETS.lock().ok()?;
    let at = targets.iter().position(|(m, _)| *m == monitor)?;
    Some(targets.remove(at).1)
}
/// Start the switch helper: an Engine project/media (`local` false), or a
/// still image set as the Windows wallpaper (`local` true).
pub fn request(path: &Path, monitor: usize, local: bool) -> std::io::Result<Child> {
    if let Ok(mut targets) = TARGETS.lock() {
        targets.retain(|(m, _)| *m != monitor);
        if local {
            targets.push((monitor, path.to_owned()));
        }
    }
    let mut command = Command::new(std::env::current_exe()?);
    command
        .arg("--switch-wallpaper")
        .arg(path)
        .arg("--monitor")
        .arg(monitor.to_string());
    if local {
        command.arg("--local");
    }
    command.creation_flags(0x08000000).spawn()
}
pub(super) fn supported(path: &Path) -> bool {
    path.extension().and_then(|s| s.to_str()).is_some_and(|s| {
        [
            "json", "pkg", "mp4", "webm", "html", "htm", "avi", "mkv", "wmv", "gif", "png", "jpg",
            "jpeg",
        ]
        .contains(&s.to_ascii_lowercase().as_str())
    })
}
fn matches_project(selected: &Path, target: &Path) -> bool {
    let normalize = |p: &Path| {
        p.to_string_lossy()
            .trim_start_matches(r"\\?\")
            .replace('/', "\\")
            .to_lowercase()
    };
    normalize(selected) == normalize(target)
        || target
            .file_name()
            .is_some_and(|s| s.eq_ignore_ascii_case("project.json"))
            && selected.parent().map(normalize) == target.parent().map(normalize)
}
/// How the old wallpaper stays on screen during a switch (WALLPAPER_PICKER.md,
/// WALLPAPER_SWITCHING.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Plan {
    /// Freeze the exact live frame and reveal the new wallpaper over it.
    Reveal,
    /// A frame of the current Engine selection saved ahead (AWL_131.md).
    Prepared,
    /// Replay the current Engine selection offscreen and freeze that.
    Replay,
    /// A still Windows wallpaper, rendered from its file.
    Still,
    /// Nothing to freeze: switch without a reveal.
    PlainSwitch,
}
pub(super) fn plan(
    exact_frame: bool,
    prepared: bool,
    engine_selection: bool,
    still_frame: bool,
) -> Plan {
    if exact_frame {
        Plan::Reveal
    } else if prepared && engine_selection {
        Plan::Prepared
    } else if engine_selection {
        Plan::Replay
    } else if still_frame {
        Plan::Still
    } else {
        Plan::PlainSwitch
    }
}
fn engine_command(engine: &Path, args: &[&std::ffi::OsStr]) -> Result<(), Box<dyn Error>> {
    let mut child = Command::new(engine)
        .arg("-control")
        .args(args)
        .creation_flags(0x08000000)
        .spawn()?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                return Err("Wallpaper Engine rejected the command".into());
            }
            return Ok(());
        }
        if start.elapsed() > Duration::from_secs(10) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Wallpaper Engine command timed out".into());
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}
fn open_wallpaper(engine: &Path, path: &Path, engine_monitor: usize) -> Result<(), Box<dyn Error>> {
    let file = path.to_string_lossy();
    let monitor = engine_monitor.to_string();
    engine_command(
        engine,
        &[
            "openWallpaper".as_ref(),
            "-file".as_ref(),
            file.trim_start_matches(r"\\?\").as_ref(),
            "-monitor".as_ref(),
            monitor.as_ref(),
        ],
    )
}
fn close_wallpaper(engine: &Path, engine_monitor: usize) -> Result<(), Box<dyn Error>> {
    let monitor = engine_monitor.to_string();
    engine_command(
        engine,
        &[
            "closeWallpaper".as_ref(),
            "-monitor".as_ref(),
            monitor.as_ref(),
        ],
    )
}
/// Set the Windows wallpaper, then close Engine's on that monitor (if it shows one).
fn set_local(
    path: &Path,
    bounds: awl_core::Rect,
    engine: Option<(&Path, usize)>,
) -> Result<(), Box<dyn Error>> {
    awl_platform::wallpaper_set::set_local(path, bounds)?;
    if let Some((engine, index)) = engine {
        close_wallpaper(engine, index)?;
    }
    Ok(())
}
struct Cancellation(Reveal, bool);
impl Drop for Cancellation {
    fn drop(&mut self) {
        if !self.1 {
            let mut event = self.0;
            event.stage = 2;
            event.started = native::ticks();
            let _ = native::announce(&event);
        }
    }
}
/// Keep the cover current and darken it as the dim fades in.
fn hold(cover: &mut Cover, dimming: Instant) -> Result<(), Box<dyn Error>> {
    let _ = cover.refresh_host();
    if !Cover::pump() {
        return Err("Wallpaper switch cancelled".into());
    }
    cover.dim_to(awl_core::wallpaper_reveal::dim(
        dimming.elapsed().as_secs_f32(),
    ))?;
    Ok(())
}
/// The still wallpaper frame for `bounds`, optionally with another image in
/// the same fit mode and background colour.
fn still_frame(bounds: awl_core::Rect, image: Option<&Path>) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut still = awl_platform::wallpaper_still::current(bounds)?;
    if let Some(image) = image {
        still.path = Some(image.to_owned());
    }
    Ok(awl_platform::wallpaper_still::frame(&still)?)
}

pub fn run(
    path: &Path,
    monitor: usize,
    local: bool,
    log: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let _apartment = awl_platform::Apartment::new()?;
    let _lock = native::SwitchLock::acquire()?;
    let _awl = native::awl_window()
        .map_err(|_| "Start the new Awl build before requesting a wallpaper switch")?;
    let path = path.canonicalize()?;
    let accepted = if local {
        super::wallpaper_library::classify(&path)
            .is_ok_and(|s| matches!(s, super::wallpaper_library::Source::Local(_)))
    } else {
        supported(&path)
    };
    if !path.is_file() || !accepted {
        return Err("Unsupported wallpaper path; no wallpaper changed".into());
    }
    let begun = Instant::now();
    let monitors = awl_platform::monitors()?;
    let display = monitors
        .get(monitor)
        .ok_or("Monitor index is out of range")?;
    // Decode a local target on its own thread while the old frame is
    // prepared, so the cover (and its dim) appears as early as possible.
    let next = local.then(|| {
        let (bounds, image) = (display.bounds, path.clone());
        std::thread::spawn(move || {
            let _apartment = awl_platform::Apartment::new().map_err(|e| e.to_string())?;
            still_frame(bounds, Some(&image)).map_err(|e| e.to_string())
        })
    });
    let engine = super::wallpaper_theme::engine();
    let engine_running = engine.is_some() && super::wallpaper_theme::engine_running();
    if !local && !engine_running {
        return Err(if engine.is_none() {
            "Wallpaper Engine installation not found".into()
        } else {
            "Wallpaper Engine must already be running".into()
        });
    }
    let preview = if local {
        path.clone()
    } else {
        super::wallpaper_theme::engine_preview(&path).unwrap_or_else(|| path.clone())
    };
    let theme = awl_platform::image::file(&preview, 128, 128)
        .ok()
        .and_then(|p| Palette::extract(&p))
        .map(|p| p.theme())
        .ok_or("Wallpaper preview unavailable; no wallpaper changed")?;
    let config = engine
        .as_ref()
        .and_then(|e| e.parent())
        .map(|d| d.join("config.json"));
    let engine_monitor = config
        .as_ref()
        .and_then(|c| super::wallpaper_theme::engine_monitor(c, &display.name, monitor));
    if !local && engine_monitor.is_none() {
        return Err("Wallpaper Engine monitor mapping unavailable".into());
    }
    // Engine's current wallpaper on this monitor, if it shows one.
    let selection = config
        .as_ref()
        .filter(|_| engine_running)
        .and_then(|c| super::wallpaper_theme::configured_wallpaper(c, display, monitor));
    let engine_shown = engine
        .as_deref()
        .zip(engine_monitor)
        .filter(|_| selection.is_some());
    let shape = Shape::from_seed(native::ticks() ^ ((std::process::id() as u64) << 32));
    let mut colors = [0.; 12];
    colors[..4].copy_from_slice(&theme.border);
    colors[4..8].copy_from_slice(&theme.hover);
    colors[8..].copy_from_slice(&theme.text);
    let mut event = Reveal {
        monitor: monitor as u32,
        sides: shape.sides,
        rotation: shape.rotation,
        duration_ms: awl_core::wallpaper_reveal::DURATION_MS,
        started: native::ticks() + 20000,
        colors,
        stage: 0,
        reserved: 0,
    };
    native::announce(&event)?;
    let mut cancellation = Cancellation(event, false);
    let plain =
        |log: &mut dyn Write, reason: &dyn std::fmt::Display| -> Result<(), Box<dyn Error>> {
            writeln!(
                log,
                "wallpaper_frame unavailable={reason} fallback=plain_switch"
            )?;
            if local {
                set_local(&path, display.bounds, engine_shown)?;
            } else {
                open_wallpaper(
                    engine
                        .as_deref()
                        .ok_or("Wallpaper Engine installation not found")?,
                    &path,
                    engine_monitor.unwrap_or(monitor),
                )?;
            }
            writeln!(
                log,
                "wallpaper_switch complete monitor={monitor} continuity=plain_switch local={local}"
            )?;
            Ok(())
        };

    // Preserve the exact old frame whenever possible. Replay is the owner-approved
    // fallback for Engine; a still Windows wallpaper is rendered from its file.
    let captured = Cover::capture(display.bounds);
    // AWL_131.md: a frame of this wallpaper saved ahead (picker open, or
    // the end of the previous switch) spares the replay.
    let prepared = captured
        .is_err()
        .then(|| selection.as_deref())
        .flatten()
        .and_then(|sel| {
            let file = super::wallpaper_frame::path(monitor)?;
            super::wallpaper_frame::read(&file, sel, display.bounds)
        })
        .and_then(|pixels| Cover::prepared(display.bounds, pixels).ok());
    // Only a still Windows wallpaper (no Engine frame, no Engine selection)
    // is rendered from its file.
    let still = (captured.is_err() && selection.is_none()).then(|| {
        still_frame(display.bounds, None).and_then(|p| Ok(Cover::still(display.bounds, p)?))
    });
    let mut cover = match (
        plan(
            captured.is_ok(),
            prepared.is_some(),
            selection.is_some(),
            matches!(still, Some(Ok(_))),
        ),
        captured,
        still,
    ) {
        (Plan::Reveal, Ok(cover), _) => {
            writeln!(
                log,
                "wallpaper_frame continuity=exact_live_frame method={}",
                cover.capture_method
            )?;
            cover
        }
        (Plan::Prepared, Err(error), _) => {
            writeln!(
                log,
                "wallpaper_frame exact_unavailable={error} fallback=prepared_frame"
            )?;
            prepared.ok_or("prepared frame vanished")?
        }
        (Plan::Replay, Err(error), _) => {
            writeln!(
                log,
                "wallpaper_frame exact_unavailable={error} fallback=animation_restart"
            )?;
            let current = selection
                .clone()
                .ok_or("Current wallpaper selection unavailable; replay not started")?;
            let left = monitors
                .iter()
                .map(|m| m.bounds.x)
                .min()
                .unwrap_or(display.bounds.x);
            let offscreen_x = left
                .checked_sub(display.bounds.width)
                .and_then(|x| x.checked_sub(64))
                .ok_or("No safe offscreen replay position")?;
            super::wallpaper_replay::capture(
                engine
                    .as_deref()
                    .ok_or("Wallpaper Engine installation not found")?,
                &current,
                display.bounds,
                offscreen_x,
                log,
            )?
        }
        (Plan::Still, _, Some(Ok(cover))) => {
            writeln!(log, "wallpaper_frame continuity=still_wallpaper")?;
            cover
        }
        (_, captured, still) => {
            let reason = match (still, captured) {
                (Some(Err(error)), _) => error.to_string(),
                (_, Err(error)) => error.to_string(),
                _ => "no frame".into(),
            };
            drop(cancellation);
            return plain(log, &reason);
        }
    };
    let dimming = Instant::now();
    writeln!(
        log,
        "wallpaper_switch cover_shown ms={} capture={}",
        begun.elapsed().as_millis(),
        cover.capture_method
    )?;
    if let Some(next) = next {
        // The dim fades in while the new image finishes decoding.
        while !next.is_finished() {
            hold(&mut cover, dimming)?;
            std::thread::sleep(Duration::from_millis(8));
        }
        match next
            .join()
            .unwrap_or_else(|_| Err("decode thread panicked".into()))
        {
            Ok(next) => cover.set_next(next)?,
            Err(error) => {
                drop(cover);
                drop(cancellation);
                return plain(log, &error);
            }
        }
    }
    writeln!(
        log,
        "wallpaper_switch prepared monitor={monitor} sides={} frozen_frame_bytes={} capture={} local={local} wallpaper_only=true ms={}",
        shape.sides,
        display.bounds.width as u64 * display.bounds.height as u64 * 4,
        cover.capture_method,
        begun.elapsed().as_millis()
    )?;
    if local {
        while dimming.elapsed().as_secs_f32() < awl_core::wallpaper_reveal::DIM_SECONDS {
            hold(&mut cover, dimming)?;
            std::thread::sleep(Duration::from_millis(8));
        }
    } else {
        let engine = engine
            .as_deref()
            .ok_or("Wallpaper Engine installation not found")?;
        let config = config
            .as_deref()
            .ok_or("Wallpaper Engine directory unavailable")?;
        let mut child = Command::new(engine)
            .arg("-control")
            .arg("openWallpaper")
            .arg("-file")
            .arg(path.to_string_lossy().trim_start_matches(r"\\?\"))
            .arg("-monitor")
            .arg(engine_monitor.unwrap_or(monitor).to_string())
            .creation_flags(0x08000000)
            .spawn()?;
        let ready = Instant::now();
        let mut command_done = false;
        loop {
            hold(&mut cover, dimming)?;
            if !command_done {
                if let Some(status) = child.try_wait()? {
                    if !status.success() {
                        return Err("Wallpaper Engine rejected switch".into());
                    }
                    command_done = true;
                }
            }
            let selected = super::wallpaper_theme::configured_wallpaper(config, display, monitor);
            if command_done
                && ready.elapsed() >= Duration::from_millis(500)
                && selected
                    .as_deref()
                    .is_some_and(|p| matches_project(p, &path))
                && awl_platform::wallpaper::source_window(display.bounds, true).is_ok()
            {
                break;
            }
            if ready.elapsed() > Duration::from_secs(5) {
                if !command_done {
                    let _ = child.kill();
                    let _ = child.wait();
                }
                return Err("Wallpaper readiness timed out; transition layer released".into());
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }
    cover.refresh_host()?;
    let (visible, front) = cover.placement()?;
    writeln!(
        log,
        "wallpaper_cover visible={visible} front={front} stage=reveal_start ms={}",
        begun.elapsed().as_millis()
    )?;
    if !visible || !front {
        return Err(
            "Wallpaper cover is not visibly in front of the new renderer; reveal aborted".into(),
        );
    }
    event.stage = 1;
    event.started = native::ticks() + 80;
    native::announce(&event)?;
    let mut frames = 0u32;
    let mut max_frame_us = 0u128;
    loop {
        if !Cover::pump() {
            return Err("Wallpaper switch cancelled".into());
        }
        let progress = event.progress().min(1.);
        let start = Instant::now();
        cover.update(shape, progress)?;
        max_frame_us = max_frame_us.max(start.elapsed().as_micros());
        frames += 1;
        if progress >= 1. {
            break;
        }
        std::thread::sleep(Duration::from_millis(8));
    }
    if local {
        // The cover now shows the whole new image: put the real wallpaper
        // under it, then let the shell settle before removing the cover.
        cover.finish()?;
        set_local(&path, display.bounds, engine_shown)?;
        let settled = Instant::now();
        while settled.elapsed() < Duration::from_millis(600) {
            let _ = cover.refresh_host();
            if !Cover::pump() {
                break;
            }
            std::thread::sleep(Duration::from_millis(16));
        }
    }
    cancellation.1 = true;
    writeln!(
        log,
        "wallpaper_switch complete monitor={monitor} frames={frames} max_frame_us={max_frame_us} duration_ms={} local={local} continuity={} ms={}",
        event.duration_ms,
        cover.capture_method,
        begun.elapsed().as_millis()
    )?;
    if !local {
        // AWL_131.md: the cover is gone; save a frame of the wallpaper just
        // switched to, so the next switch needs no replay. Failure only logs.
        drop(cover);
        if let (Some(engine), Some(config)) = (engine.as_deref(), config.as_deref()) {
            if let Err(error) = prepare_frame(engine, config, &monitors, monitor, log) {
                writeln!(log, "wallpaper_prepare skipped reason={error}")?;
            }
        }
    }
    Ok(())
}
/// Replay the wallpaper Engine shows on `monitor` offscreen and save its
/// frame (AWL_131.md). Nothing is shown and the desktop is not changed.
fn prepare_frame(
    engine: &Path,
    config: &Path,
    monitors: &[awl_platform::Monitor],
    monitor: usize,
    log: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let display = monitors
        .get(monitor)
        .ok_or("Monitor index is out of range")?;
    let selection = super::wallpaper_theme::configured_wallpaper(config, display, monitor)
        .ok_or("Wallpaper Engine shows no wallpaper on this monitor")?;
    let file = super::wallpaper_frame::path(monitor).ok_or("Data folder unavailable")?;
    if super::wallpaper_frame::read(&file, &selection, display.bounds).is_some() {
        writeln!(log, "wallpaper_prepare already_saved monitor={monitor}")?;
        return Ok(());
    }
    let left = monitors
        .iter()
        .map(|m| m.bounds.x)
        .min()
        .unwrap_or(display.bounds.x);
    let offscreen_x = left
        .checked_sub(display.bounds.width)
        .and_then(|x| x.checked_sub(64))
        .ok_or("No safe offscreen replay position")?;
    let begun = Instant::now();
    let pixels = super::wallpaper_replay::capture_pixels(
        engine,
        &selection,
        display.bounds,
        offscreen_x,
        log,
    )?;
    super::wallpaper_frame::write(&file, &selection, display.bounds, &pixels)?;
    writeln!(
        log,
        "wallpaper_prepare saved monitor={monitor} ms={}",
        begun.elapsed().as_millis()
    )?;
    Ok(())
}
/// `--prepare-wallpaper`: save the current Engine wallpaper's frame for
/// `monitor` ahead of a switch (started when the picker opens).
pub fn prepare(monitor: usize, log: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let _apartment = awl_platform::Apartment::new()?;
    let _lock = native::SwitchLock::acquire()?;
    let engine =
        super::wallpaper_theme::engine().ok_or("Wallpaper Engine installation not found")?;
    if !super::wallpaper_theme::engine_running() {
        writeln!(log, "wallpaper_prepare skipped reason=engine_not_running")?;
        return Ok(());
    }
    let config = engine
        .parent()
        .map(|d| d.join("config.json"))
        .ok_or("Wallpaper Engine directory unavailable")?;
    let monitors = awl_platform::monitors()?;
    prepare_frame(&engine, &config, &monitors, monitor, log)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn continuity_plan_uses_the_still_wallpaper_before_a_plain_switch() {
        // AWL_131.md A3: exact > prepared > replay > still > plain.
        for still in [true, false] {
            for prepared in [true, false] {
                assert_eq!(plan(true, prepared, true, still), Plan::Reveal);
                assert_eq!(plan(true, prepared, false, still), Plan::Reveal);
            }
            assert_eq!(plan(false, true, true, still), Plan::Prepared);
            assert_eq!(plan(false, false, true, still), Plan::Replay);
        }
        assert_eq!(
            plan(false, true, false, true),
            Plan::Still,
            "no Engine wallpaper: a saved frame is unused"
        );
        assert_eq!(plan(false, false, false, true), Plan::Still);
        assert_eq!(plan(false, false, false, false), Plan::PlainSwitch);
    }
    #[test]
    fn paths_accept_projects_and_media_but_not_programs() {
        assert!(matches_project(
            Path::new(r"C:\wallpaper\scene.pkg"),
            Path::new(r"\\?\C:\wallpaper\scene.pkg")
        ));
        assert!(supported(Path::new("C:/wallpaper/scene.pkg")));
        assert!(supported(Path::new("C:/wallpaper/movie.MP4")));
        assert!(!supported(Path::new("C:/wallpaper/run.exe")));
        assert!(matches_project(
            Path::new("C:/wallpaper/scene.pkg"),
            Path::new("c:/wallpaper/project.json")
        ));
        assert!(!matches_project(
            Path::new("C:/other/scene.pkg"),
            Path::new("C:/wallpaper/project.json")
        ));
    }
}
