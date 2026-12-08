//! Restart fallback only after exact desktop wallpaper capture has failed.
use awl_platform::wallpaper_switch::{Cover, ReplayWindow, ticks};
use std::os::windows::process::CommandExt;
use std::{
    error::Error,
    ffi::OsString,
    io::Write,
    path::{Path, PathBuf},
    process::{Child, Command},
    time::{Duration, Instant},
};

fn open_args(path: &Path, name: &str, bounds: awl_core::Rect) -> Vec<OsString> {
    [
        "-control".into(),
        "openWallpaper".into(),
        "-file".into(),
        path.to_string_lossy().trim_start_matches(r"\\?\").into(),
        "-playInWindow".into(),
        name.into(),
        "-width".into(),
        bounds.width.to_string().into(),
        "-height".into(),
        bounds.height.to_string().into(),
        "-x".into(),
        bounds.x.to_string().into(),
        "-y".into(),
        bounds.y.to_string().into(),
        "-borderless".into(),
    ]
    .into()
}
fn close_args(name: &str) -> [OsString; 4] {
    [
        "-control".into(),
        "closeWallpaper".into(),
        "-location".into(),
        name.into(),
    ]
}
fn wait_command(child: &mut Child, timeout: Duration) -> Result<(), Box<dyn Error>> {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return if status.success() {
                Ok(())
            } else {
                Err("Wallpaper Engine replay command failed".into())
            };
        }
        if start.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Wallpaper Engine replay command timed out".into());
        }
        if !Cover::pump() {
            return Err("Replay preparation cancelled".into());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
struct Replay {
    engine: PathBuf,
    name: String,
    closed: bool,
}
impl Replay {
    fn close(&mut self) -> Result<(), Box<dyn Error>> {
        if self.closed {
            return Ok(());
        }
        let command = Command::new(&self.engine)
            .args(close_args(&self.name))
            .creation_flags(0x08000000)
            .spawn();
        if let Ok(mut child) = command {
            let _ = wait_command(&mut child, Duration::from_millis(750));
        }
        let start = Instant::now();
        while let Some(window) = ReplayWindow::find(&self.name) {
            window.close()?;
            if start.elapsed() > Duration::from_millis(750) {
                return Err("Temporary replay window did not close".into());
            }
            let _ = Cover::pump();
            std::thread::sleep(Duration::from_millis(20));
        }
        self.closed = true;
        Ok(())
    }
}
impl Drop for Replay {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

pub fn capture(
    engine: &Path,
    current: &Path,
    display: awl_core::Rect,
    offscreen_x: i32,
    log: &mut impl Write,
) -> Result<Cover, Box<dyn Error>> {
    replay(engine, current, display, offscreen_x, log, |window| {
        Ok(Cover::from_replay(display, window)?)
    })
}
/// The replayed frame's pixels only, with no cover window (AWL_131.md:
/// prepared ahead of a switch).
pub fn capture_pixels(
    engine: &Path,
    current: &Path,
    display: awl_core::Rect,
    offscreen_x: i32,
    log: &mut impl Write,
) -> Result<Vec<u8>, Box<dyn Error>> {
    replay(engine, current, display, offscreen_x, log, |window| {
        Ok(Cover::replay_pixels(display, window)?)
    })
}
fn replay<T>(
    engine: &Path,
    current: &Path,
    display: awl_core::Rect,
    offscreen_x: i32,
    log: &mut impl Write,
    mut grab: impl FnMut(&mut ReplayWindow) -> Result<T, Box<dyn Error>>,
) -> Result<T, Box<dyn Error>> {
    if !current.is_file() || !super::wallpaper_switch::supported(current) {
        return Err("Current wallpaper project is unavailable for replay".into());
    }
    let project = if current
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("json"))
    {
        current.to_owned()
    } else {
        current
            .parent()
            .ok_or("Current wallpaper directory unavailable")?
            .join("project.json")
    };
    if project.is_file() {
        let metadata: serde_json::Value = serde_json::from_slice(&std::fs::read(&project)?)?;
        if !safe_project_kind(&metadata) {
            return Err(
                "Current wallpaper is not a supported scene, web or video replay project".into(),
            );
        }
    }
    let name = format!("Awl-Replay-{}-{}", std::process::id(), ticks());
    let mut replay = Replay {
        engine: engine.into(),
        name: name.clone(),
        closed: false,
    };
    let offscreen = awl_core::Rect {
        x: offscreen_x,
        y: display.y,
        ..display
    };
    writeln!(
        log,
        "wallpaper_replay preparing name={name} continuity=animation_restart desktop_switch_sent=false"
    )?;
    let mut child = Command::new(engine)
        .args(open_args(current, &name, offscreen))
        .creation_flags(0x08000000)
        .spawn()?;
    wait_command(&mut child, Duration::from_secs(3))?;
    let started = Instant::now();
    let mut window = loop {
        if let Some(window) = ReplayWindow::find(&name) {
            break window;
        }
        if started.elapsed() > Duration::from_secs(3) {
            return Err("Wallpaper Engine temporary replay window was not found".into());
        }
        if !Cover::pump() {
            return Err("Replay preparation cancelled".into());
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    window.prepare(offscreen.x, offscreen.y, display.width, display.height)?;
    let started = Instant::now();
    let mut last_error = None;
    loop {
        // Wait a short initial render interval rather than freezing the loading frame.
        if started.elapsed() >= Duration::from_millis(250) {
            match grab(&mut window) {
                Ok(cover) => {
                    replay.close()?;
                    writeln!(
                        log,
                        "wallpaper_replay captured name={name} continuity=animation_restart replay_closed=true"
                    )?;
                    return Ok(cover);
                }
                Err(error) => last_error = Some(error),
            }
        }
        if started.elapsed() > Duration::from_secs(5) {
            return Err(format!(
                "Temporary replay could not produce a capturable frame: {}",
                last_error.map(|e| e.to_string()).unwrap_or_default()
            )
            .into());
        }
        if !Cover::pump() {
            return Err("Replay preparation cancelled".into());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
fn safe_project_kind(project: &serde_json::Value) -> bool {
    project
        .get("type")
        .and_then(|v| v.as_str())
        .is_some_and(|kind| ["scene", "web", "video"].contains(&kind.to_ascii_lowercase().as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replay_does_not_start_application_wallpapers() {
        for kind in ["Scene", "web", "VIDEO"] {
            assert!(safe_project_kind(&serde_json::json!({"type":kind})));
        }
        for kind in ["application", "exe", ""] {
            assert!(!safe_project_kind(&serde_json::json!({"type":kind})));
        }
    }
    #[test]
    fn replay_and_cleanup_commands_cannot_target_the_desktop_monitor() {
        let name = "Awl-Replay-123-456";
        let args = open_args(
            Path::new(r"C:\wallpapers\old wallpaper\scene.pkg"),
            name,
            awl_core::Rect {
                x: -2000,
                y: 0,
                width: 1920,
                height: 1080,
            },
        );
        let args: Vec<_> = args.iter().map(|s| s.to_string_lossy()).collect();
        assert_eq!(args[3], r"C:\wallpapers\old wallpaper\scene.pkg");
        assert_eq!(&args[4..6], ["-playInWindow", name]);
        assert!(
            args.iter()
                .all(|s| s != "-monitor" && s != "-location" && s != "-activate")
        );
        let close = close_args(name);
        assert_eq!(
            close,
            ["-control", "closeWallpaper", "-location", name].map(OsString::from)
        );
    }
}
