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

#[allow(dead_code)]
pub fn request(path: &Path, monitor: usize) -> std::io::Result<Child> {
    Command::new(std::env::current_exe()?)
        .arg("--switch-wallpaper")
        .arg(path)
        .arg("--monitor")
        .arg(monitor.to_string())
        .creation_flags(0x08000000)
        .spawn()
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
/// How the old wallpaper stays on screen during a switch (WALLPAPER_PICKER.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Plan {
    /// Freeze the exact live frame and reveal the new wallpaper over it.
    Reveal,
    /// Replay the current Engine selection offscreen and freeze that.
    Replay,
    /// Nothing to freeze (a still Windows wallpaper): switch without a reveal.
    PlainSwitch,
}
pub(super) fn plan(exact_frame: bool, engine_selection: bool) -> Plan {
    if exact_frame {
        Plan::Reveal
    } else if engine_selection {
        Plan::Replay
    } else {
        Plan::PlainSwitch
    }
}
fn plain_switch(
    engine: &Path,
    path: &Path,
    engine_monitor: usize,
    monitor: usize,
    log: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let mut child = Command::new(engine)
        .arg("-control")
        .arg("openWallpaper")
        .arg("-file")
        .arg(path.to_string_lossy().trim_start_matches(r"\\?\"))
        .arg("-monitor")
        .arg(engine_monitor.to_string())
        .creation_flags(0x08000000)
        .spawn()?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                return Err("Wallpaper Engine rejected switch".into());
            }
            break;
        }
        if start.elapsed() > Duration::from_secs(10) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Wallpaper Engine command timed out".into());
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    writeln!(
        log,
        "wallpaper_switch complete monitor={monitor} continuity=plain_switch"
    )?;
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

pub fn run(path: &Path, monitor: usize, log: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let _apartment = awl_platform::Apartment::new()?;
    let _lock = native::SwitchLock::acquire()?;
    let _awl = native::awl_window()
        .map_err(|_| "Start the new Awl build before requesting a wallpaper switch")?;
    let path = path.canonicalize()?;
    if !path.is_file() || !supported(&path) {
        return Err("Unsupported wallpaper path; no wallpaper changed".into());
    }
    let monitors = awl_platform::monitors()?;
    let display = monitors
        .get(monitor)
        .ok_or("Monitor index is out of range")?;
    let engine =
        super::wallpaper_theme::engine().ok_or("Wallpaper Engine installation not found")?;
    if !super::wallpaper_theme::engine_running() {
        return Err("Wallpaper Engine must already be running".into());
    }
    let preview = super::wallpaper_theme::engine_preview(&path).unwrap_or_else(|| path.clone());
    let theme = awl_platform::image::file(&preview, 128, 128)
        .ok()
        .and_then(|p| Palette::extract(&p))
        .map(|p| p.theme())
        .ok_or("Wallpaper preview unavailable; no wallpaper changed")?;
    let config = engine
        .parent()
        .ok_or("Wallpaper Engine directory unavailable")?
        .join("config.json");
    let engine_monitor = super::wallpaper_theme::engine_monitor(&config, &display.name, monitor)
        .ok_or("Wallpaper Engine monitor mapping unavailable")?;
    let shape = Shape::from_seed(native::ticks() ^ ((std::process::id() as u64) << 32));
    let mut colors = [0.; 12];
    colors[..4].copy_from_slice(&theme.border);
    colors[4..8].copy_from_slice(&theme.hover);
    colors[8..].copy_from_slice(&theme.text);
    let mut event = Reveal {
        monitor: monitor as u32,
        sides: shape.sides,
        rotation: shape.rotation,
        duration_ms: 900,
        started: native::ticks() + 20000,
        colors,
        stage: 0,
        reserved: 0,
    };
    native::announce(&event)?;
    let mut cancellation = Cancellation(event, false);

    // Preserve the exact old frame whenever possible. Replay is the owner-approved
    // fallback, and always uses the currently selected wallpaper, not the target.
    let mut cover = match Cover::capture(display.bounds) {
        Ok(cover) => {
            writeln!(
                log,
                "wallpaper_frame continuity=exact_live_frame method={}",
                cover.capture_method
            )?;
            cover
        }
        Err(error) => {
            let current = super::wallpaper_theme::configured_wallpaper(&config, display, monitor);
            if plan(false, current.is_some()) == Plan::PlainSwitch {
                // A still Windows wallpaper (e.g. set by the picker): no Engine
                // frame to freeze or replay. Cancel the reveal, switch plainly.
                writeln!(
                    log,
                    "wallpaper_frame exact_unavailable={error} fallback=plain_switch"
                )?;
                drop(cancellation);
                return plain_switch(&engine, &path, engine_monitor, monitor, log);
            }
            writeln!(
                log,
                "wallpaper_frame exact_unavailable={error} fallback=animation_restart"
            )?;
            let current =
                current.ok_or("Current wallpaper selection unavailable; replay not started")?;
            let left = monitors
                .iter()
                .map(|m| m.bounds.x)
                .min()
                .unwrap_or(display.bounds.x);
            let offscreen_x = left
                .checked_sub(display.bounds.width)
                .and_then(|x| x.checked_sub(64))
                .ok_or("No safe offscreen replay position")?;
            super::wallpaper_replay::capture(&engine, &current, display.bounds, offscreen_x, log)?
        }
    };
    writeln!(
        log,
        "wallpaper_switch prepared monitor={monitor} sides={} frozen_frame_bytes={} capture={} wallpaper_only=true",
        shape.sides,
        display.bounds.width as u64 * display.bounds.height as u64 * 4,
        cover.capture_method
    )?;
    let mut child = Command::new(&engine)
        .arg("-control")
        .arg("openWallpaper")
        .arg("-file")
        .arg(path.to_string_lossy().trim_start_matches(r"\\?\"))
        .arg("-monitor")
        .arg(engine_monitor.to_string())
        .creation_flags(0x08000000)
        .spawn()?;
    let ready = Instant::now();
    let mut command_done = false;
    loop {
        let _ = cover.refresh_host();
        if !Cover::pump() {
            return Err("Wallpaper switch cancelled".into());
        }
        if !command_done {
            if let Some(status) = child.try_wait()? {
                if !status.success() {
                    return Err("Wallpaper Engine rejected switch".into());
                }
                command_done = true;
            }
        }
        let selected = super::wallpaper_theme::configured_wallpaper(&config, display, monitor);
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
    cover.refresh_host()?;
    let (visible, front) = cover.placement()?;
    writeln!(
        log,
        "wallpaper_cover visible={visible} front={front} stage=reveal_start"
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
    cancellation.1 = true;
    writeln!(
        log,
        "wallpaper_switch complete monitor={monitor} frames={frames} max_frame_us={max_frame_us} duration_ms=900"
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn continuity_plan_falls_back_to_a_plain_switch_from_a_still_wallpaper() {
        assert_eq!(plan(true, true), Plan::Reveal);
        assert_eq!(plan(true, false), Plan::Reveal);
        assert_eq!(plan(false, true), Plan::Replay);
        assert_eq!(plan(false, false), Plan::PlainSwitch);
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
