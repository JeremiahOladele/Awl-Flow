//! Wallpaper-only acquisition. Never samples the composed desktop or app windows.
use std::sync::atomic::{AtomicBool, Ordering};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{Com::*, Threading::*},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::*,
};
static DIRTY: AtomicBool = AtomicBool::new(false);
pub fn thread_id() -> u32 {
    unsafe { GetCurrentThreadId() }
}
pub fn wake(thread: u32) {
    unsafe {
        let _ = PostThreadMessageW(thread, crate::pointer::WAKE, WPARAM(0), LPARAM(0));
    }
}
pub fn changed(message: u32) {
    if matches!(
        message,
        WM_SETTINGCHANGE | WM_THEMECHANGED | WM_DISPLAYCHANGE
    ) {
        if !DIRTY.swap(true, Ordering::AcqRel) {
            wake(thread_id());
        }
    }
}
pub fn take_changed() -> bool {
    DIRTY.swap(false, Ordering::AcqRel)
}
#[link(name = "kernel32")]
unsafe extern "system" {
    #[link_name = "CreateEventW"]
    fn create_event(
        attributes: *const std::ffi::c_void,
        manual: BOOL,
        initial: BOOL,
        name: PCWSTR,
    ) -> HANDLE;
    fn FindFirstChangeNotificationW(path: PCWSTR, subtree: BOOL, filter: u32) -> HANDLE;
    fn FindNextChangeNotification(change: HANDLE) -> BOOL;
    fn FindCloseChangeNotification(change: HANDLE) -> BOOL;
}
pub struct Notifications {
    stop: HANDLE,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Notifications {
    pub fn new(paths: Vec<std::path::PathBuf>) -> std::io::Result<Self> {
        let stop = unsafe { create_event(std::ptr::null(), BOOL(1), BOOL(0), PCWSTR::null()) };
        if stop.is_invalid() {
            return Err(std::io::Error::last_os_error());
        }
        let value = stop.0 as usize;
        let wake = unsafe { GetCurrentThreadId() };
        let (ready, wait_ready) = std::sync::mpsc::sync_channel(1);
        let thread = std::thread::Builder::new()
            .name("awl-wallpaper-notifications".into())
            .spawn(move || {
                let mut handles = vec![HANDLE(value as *mut _)];
                let stamp = |p: &std::path::Path| {
                    std::fs::metadata(p)
                        .ok()
                        .and_then(|m| m.modified().ok().map(|t| (m.len(), t)))
                };
                let mut watched = Vec::new();
                for path in paths {
                    let file = (!path.is_dir()).then_some(path.clone());
                    let directory = if file.is_some() {
                        path.parent().unwrap_or(&path)
                    } else {
                        &path
                    };
                    let p: Vec<u16> = directory
                        .to_string_lossy()
                        .encode_utf16()
                        .chain(Some(0))
                        .collect();
                    let change = unsafe {
                        FindFirstChangeNotificationW(PCWSTR(p.as_ptr()), BOOL(0), 1 | 2 | 16)
                    };
                    if !change.is_invalid() {
                        let initial = file.as_ref().and_then(|p| stamp(p));
                        watched.push((file, initial));
                        handles.push(change)
                    }
                }
                let _ = ready.send(());
                loop {
                    let result = unsafe { WaitForMultipleObjects(&handles, false, INFINITE) };
                    let index = result.0.wrapping_sub(WAIT_OBJECT_0.0) as usize;
                    if index == 0 || index >= handles.len() {
                        break;
                    }
                    let (file, previous) = &mut watched[index - 1];
                    let current = file.as_ref().and_then(|p| stamp(p));
                    let changed = file.is_none() || current != *previous;
                    *previous = current;
                    if changed {
                        DIRTY.store(true, Ordering::Release);
                    }
                    unsafe {
                        if changed {
                            let _ = PostThreadMessageW(
                                wake,
                                crate::pointer::WAKE,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        }
                        if !FindNextChangeNotification(handles[index]).as_bool() {
                            break;
                        }
                    }
                }
                for h in handles.into_iter().skip(1) {
                    unsafe {
                        let _ = FindCloseChangeNotification(h);
                    }
                }
            });
        match thread {
            Ok(thread) => {
                let _ = wait_ready.recv();
                Ok(Self {
                    stop,
                    thread: Some(thread),
                })
            }
            Err(e) => {
                unsafe {
                    let _ = CloseHandle(stop);
                }
                Err(e)
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore]
    fn native_config_change_wakes_without_unrelated_file_updates() {
        let folder =
            std::env::temp_dir().join(format!("awl-wallpaper-watch-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let config = folder.join("config.json");
        std::fs::write(&config, b"{}").unwrap();
        let watcher = Notifications::new(vec![config.clone()]).unwrap();
        take_changed();
        std::fs::write(folder.join("unrelated.log"), b"unrelated").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(!take_changed());
        std::fs::write(&config, b"{\"scene\":\"changed\"}").unwrap();
        let start = std::time::Instant::now();
        while !take_changed() {
            assert!(start.elapsed() < std::time::Duration::from_secs(3));
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        drop(watcher);
        std::fs::remove_file(config).unwrap();
        std::fs::remove_file(folder.join("unrelated.log")).unwrap();
        std::fs::remove_dir(folder).unwrap();
        println!("wallpaper_config_notify=true unrelated_log_ignored=true teardown=true");
    }
}
impl Drop for Notifications {
    fn drop(&mut self) {
        unsafe {
            let _ = SetEvent(self.stop);
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        unsafe {
            let _ = CloseHandle(self.stop);
        }
    }
}
pub fn static_path(
    bounds: awl_core::Rect,
    allow_primary_fallback: bool,
) -> Option<std::path::PathBuf> {
    desktop_path(bounds)
        .or_else(|| {
            if !allow_primary_fallback {
                return None;
            }
            let mut buffer = [0u16; 32768];
            unsafe {
                SystemParametersInfoW(
                    SPI_GETDESKWALLPAPER,
                    buffer.len() as u32,
                    Some(buffer.as_mut_ptr().cast()),
                    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
                )
            }
            .ok()?;
            let end = buffer.iter().position(|c| *c == 0)?;
            let path = std::path::PathBuf::from(String::from_utf16_lossy(&buffer[..end]));
            path.is_file().then_some(path)
        })
        .or_else(|| {
            if !allow_primary_fallback {
                return None;
            }
            let path = std::path::PathBuf::from(std::env::var_os("APPDATA")?)
                .join("Microsoft/Windows/Themes/TranscodedWallpaper");
            path.is_file().then_some(path)
        })
}
fn desktop_path(bounds: awl_core::Rect) -> Option<std::path::PathBuf> {
    unsafe {
        let desktop: IDesktopWallpaper =
            CoCreateInstance(&DesktopWallpaper, None, CLSCTX_LOCAL_SERVER).ok()?;
        for i in 0..desktop.GetMonitorDevicePathCount().ok()? {
            let id = desktop.GetMonitorDevicePathAt(i).ok()?;
            let rect = desktop.GetMonitorRECT(PCWSTR(id.0));
            let matches = rect.is_ok_and(|r| {
                r.left == bounds.x
                    && r.top == bounds.y
                    && r.right == bounds.right()
                    && r.bottom == bounds.bottom()
            });
            let path = if matches {
                desktop.GetWallpaper(PCWSTR(id.0)).ok()
            } else {
                None
            };
            CoTaskMemFree(Some(id.0.cast()));
            if let Some(path) = path {
                let text = path.to_string().ok();
                CoTaskMemFree(Some(path.0.cast()));
                return text.filter(|s| !s.is_empty()).map(Into::into);
            }
        }
        None
    }
}
pub(super) fn class(hwnd: HWND) -> String {
    let mut buffer = [0u16; 256];
    let n = unsafe { GetClassNameW(hwnd, &mut buffer) };
    String::from_utf16_lossy(&buffer[..n as usize])
}
struct Search {
    bounds: awl_core::Rect,
    found: Option<HWND>,
    area: i64,
}
pub(super) fn wallpaper_process(hwnd: HWND) -> bool {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    let Ok(process) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) })
    else {
        return false;
    };
    let mut buffer = [0u16; 32768];
    let mut len = buffer.len() as u32;
    let queried = unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut len,
        )
    };
    unsafe {
        let _ = CloseHandle(process);
    }
    if queried.is_err() {
        return false;
    }
    let path = String::from_utf16_lossy(&buffer[..len as usize]).to_lowercase();
    let exe = path.rsplit('\\').next().unwrap_or("");
    [
        "wallpaper32.exe",
        "wallpaper64.exe",
        "webwallpaper32.exe",
        "webwallpaper64.exe",
        "lively.exe",
        "livelywpf.exe",
        "lively.playerwebview2.exe",
        "lively.playercefsharp.exe",
        "mpv.exe",
    ]
    .contains(&exe)
}
unsafe extern "system" fn candidate(hwnd: HWND, data: LPARAM) -> BOOL {
    let search = unsafe { &mut *(data.0 as *mut Search) };
    if desktop_host(hwnd).is_none() {
        return BOOL(1);
    }
    if !wallpaper_process(hwnd) {
        return BOOL(1);
    }
    let mut r = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut r) }.is_ok() {
        let b = search.bounds;
        let area = (r.right.min(b.right()) - r.left.max(b.x)).max(0) as i64
            * (r.bottom.min(b.bottom()) - r.top.max(b.y)).max(0) as i64;
        if area > search.area
            || (area == search.area
                && area > 0
                && unsafe { IsWindowVisible(hwnd) }.as_bool()
                && !search
                    .found
                    .is_some_and(|old| unsafe { IsWindowVisible(old) }.as_bool()))
        {
            search.area = area;
            search.found = Some(hwnd)
        }
    }
    BOOL(1)
}
pub(super) fn desktop_host(mut hwnd: HWND) -> Option<HWND> {
    for _ in 0..16 {
        if ["WorkerW", "Progman"].contains(&class(hwnd).as_str()) {
            return Some(hwnd);
        }
        hwnd = unsafe { GetParent(hwnd) }.ok()?;
    }
    None
}
pub fn live_pixels(bounds: awl_core::Rect) -> Option<Vec<u8>> {
    capture_pixels(bounds, 128, 128).map(|(_, p)| p)
}
/// Locates only a recognized wallpaper process under the Windows desktop host.
pub fn source_window(bounds: awl_core::Rect, full: bool) -> Result<HWND> {
    let mut search = Search {
        bounds,
        found: None,
        area: 0,
    };
    unsafe {
        let _ = EnumChildWindows(
            Some(GetDesktopWindow()),
            Some(candidate),
            LPARAM(&mut search as *mut _ as isize),
        );
    }
    let hwnd = search.found.ok_or_else(|| {
        Error::new(
            E_FAIL,
            "No wallpaper-owned render window found under WorkerW/Progman",
        )
    })?;
    if full && search.area < bounds.width as i64 * bounds.height as i64 {
        return Err(Error::new(
            E_FAIL,
            format!(
                "Wallpaper window covers {} pixels; monitor requires {}",
                search.area,
                bounds.width as i64 * bounds.height as i64
            ),
        ));
    }
    Ok(hwnd)
}
/// Reads only a recognized wallpaper-owned render window; never the desktop DC.
pub fn capture_pixels(bounds: awl_core::Rect, width: i32, height: i32) -> Option<(HWND, Vec<u8>)> {
    let hwnd = source_window(bounds, width == bounds.width && height == bounds.height).ok()?;
    gdi_pixels(hwnd, bounds, width, height).map(|p| (hwnd, p))
}
pub(super) fn gdi_pixels(
    hwnd: HWND,
    bounds: awl_core::Rect,
    width: i32,
    height: i32,
) -> Option<Vec<u8>> {
    if width <= 0 || height <= 0 || width as u64 * height as u64 > 16_777_216 {
        return None;
    }
    unsafe {
        let mut window = RECT::default();
        GetWindowRect(hwnd, &mut window).ok()?;
        let source = GetDC(Some(hwnd));
        if source.is_invalid() {
            return None;
        }
        let dest = CreateCompatibleDC(Some(source));
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut data = std::ptr::null_mut();
        let bitmap = CreateDIBSection(Some(dest), &info, DIB_RGB_COLORS, &mut data, None, 0);
        let result = if let Ok(bitmap) = bitmap {
            let old = SelectObject(dest, bitmap.into());
            let _ = SetStretchBltMode(dest, HALFTONE);
            let copied = StretchBlt(
                dest,
                0,
                0,
                width,
                height,
                Some(source),
                bounds.x - window.left,
                bounds.y - window.top,
                bounds.width,
                bounds.height,
                SRCCOPY,
            )
            .as_bool();
            let pixels = if copied && !data.is_null() {
                let mut p = std::slice::from_raw_parts(
                    data as *const u8,
                    width as usize * height as usize * 4,
                )
                .to_vec();
                for c in p.chunks_exact_mut(4) {
                    c[3] = 255;
                }
                Some(p)
            } else {
                None
            };
            SelectObject(dest, old);
            let _ = DeleteObject(bitmap.into());
            pixels
        } else {
            None
        };
        let _ = DeleteDC(dest);
        ReleaseDC(Some(hwnd), source);
        result.filter(|p| p.chunks_exact(4).any(|c| c[..3].iter().any(|v| *v > 3)))
    }
}
/// Full-size, event-scoped GPU capture with GDI fallback. Never captures a monitor.
pub fn transition_pixels(bounds: awl_core::Rect) -> Result<(HWND, Vec<u8>, &'static str)> {
    if bounds.width <= 0
        || bounds.height <= 0
        || bounds.width as u64 * bounds.height as u64 > 16_777_216
    {
        return Err(Error::new(
            E_BOUNDS,
            "Wallpaper capture exceeds pixel budget",
        ));
    }
    let source = source_window(bounds, true)?;
    match super::wallpaper_capture::capture(source, bounds) {
        Ok(p) => Ok((source, p, "windows-graphics-capture")),
        Err(gpu_error) => {
            if let Some(p) = gdi_pixels(source, bounds, bounds.width, bounds.height) {
                return Ok((source, p, "gdi"));
            }
            Err(Error::new(
                E_FAIL,
                format!(
                    "Wallpaper window found, but GPU capture failed: {gpu_error}; GDI returned no rendered pixels; wallpaper was not changed"
                ),
            ))
        }
    }
}

#[cfg(test)]
mod capture_tests {
    use super::*;
    #[test]
    #[ignore = "native own synthetic GDI window; regression for full-frame versus 128px blit"]
    fn native_gdi_full_capture_is_not_thumbnail_sized() {
        let _apartment = crate::Apartment::new().unwrap();
        unsafe {
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("STATIC"),
                w!("Awl synthetic GDI capture fixture"),
                WS_POPUP,
                80,
                80,
                320,
                240,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            let _ = UpdateWindow(hwnd);
            let dc = GetDC(Some(hwnd));
            let brush = CreateSolidBrush(COLORREF(0x00a07850));
            FillRect(
                dc,
                &RECT {
                    left: 0,
                    top: 0,
                    right: 320,
                    bottom: 240,
                },
                brush,
            );
            let _ = DeleteObject(brush.into());
            ReleaseDC(Some(hwnd), dc);
            let result = gdi_pixels(
                hwnd,
                awl_core::Rect {
                    x: 80,
                    y: 80,
                    width: 320,
                    height: 240,
                },
                320,
                240,
            );
            let _ = DestroyWindow(hwnd);
            let pixels = result.unwrap();
            assert_eq!(pixels.len(), 320 * 240 * 4);
            for (x, y) in [(20, 20), (160, 120), (300, 220)] {
                assert_eq!(
                    &pixels[(y * 320 + x) * 4..(y * 320 + x) * 4 + 4],
                    &[160, 120, 80, 255]
                );
            }
        }
    }
}
