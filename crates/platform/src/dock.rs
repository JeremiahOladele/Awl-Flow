pub use crate::dock_property::window_aumid;
use crate::tracking::TrackedWindow;
use std::{
    collections::VecDeque,
    sync::{Arc, Condvar, Mutex},
    thread::JoinHandle,
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        Storage::Packaging::Appx::{GetApplicationUserModelId, GetPackageFullName},
        System::{Com::*, Threading::*},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::PCWSTR,
};

pub const READY: u32 = WM_APP + 43;
pub const LIMIT: usize = 128;
/// Windows Shell display name, read only on demand; never written to logs.
pub fn display_name(path: &str) -> Option<String> {
    unsafe {
        let path: Vec<_> = path.encode_utf16().chain([0]).collect();
        let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(path.as_ptr()), None).ok()?;
        let name = item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
        let text = name.to_string().ok();
        CoTaskMemFree(Some(name.0.cast()));
        text.filter(|s| !s.is_empty())
    }
}
pub type Pixels = Arc<[u8]>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub window: usize,
    pub pinned_path: Option<String>,
    pub minimized: bool,
    pub pid: u32,
    pub born: u64,
    pub size: u32,
    pub theme: u32,
}
pub fn running(window: &TrackedWindow) -> bool {
    window.visible
        && !window.cloaked
        && !window.tool
        && !window.shell
        && !window.taskbar
        && window.identity.pid != std::process::id()
}
pub fn foreground() -> usize {
    unsafe { GetForegroundWindow().0 as usize }
}

pub fn activate(window: &TrackedWindow) -> bool {
    let hwnd = HWND(window.hwnd as *mut _);
    unsafe {
        if GetForegroundWindow() == hwnd && !IsIconic(hwnd).as_bool() {
            ShowWindowAsync(hwnd, SW_MINIMIZE).as_bool()
        } else {
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            SetForegroundWindow(hwnd).as_bool()
        }
    }
}

pub fn launch_packaged(aumid: &str) -> windows::core::Result<()> {
    let wide: Vec<_> = aumid.encode_utf16().chain([0]).collect();
    unsafe {
        let manager: IApplicationActivationManager = CoCreateInstance(
            &ApplicationActivationManager,
            None,
            CLSCTX_INPROC_SERVER | CLSCTX_LOCAL_SERVER,
        )?;
        manager.ActivateApplication(PCWSTR(wide.as_ptr()), PCWSTR::null(), AO_NONE)?;
    }
    Ok(())
}

#[derive(Clone, PartialEq, Eq)]
pub struct ResolvedIcon {
    pub path: Option<String>,
    pub pixels: Pixels,
}

#[derive(Default)]
struct Mailbox {
    stop: bool,
    revision: u64,
    pending: Option<Vec<Request>>,
    ready: Option<(u64, Vec<ResolvedIcon>)>,
}

pub struct Icons {
    shared: Arc<(Mutex<Mailbox>, Condvar)>,
    thread: Option<JoinHandle<()>>,
}

impl Icons {
    pub fn new() -> std::io::Result<Self> {
        let wake = unsafe { GetCurrentThreadId() };
        let shared = Arc::new((Mutex::new(Mailbox::default()), Condvar::new()));
        let mailbox = shared.clone();
        let thread = std::thread::Builder::new()
            .name("awl-dock-icons".into())
            .spawn(move || {
                let apartment = crate::Apartment::new().ok();
                let mut cache = Cache::default();
                let (lock, changed) = &*mailbox;
                loop {
                    let (revision, requests) = {
                        let state = lock.lock().unwrap();
                        let mut state = changed
                            .wait_while(state, |s| !s.stop && s.pending.is_none())
                            .unwrap();
                        if state.stop {
                            return;
                        }
                        (state.revision, state.pending.take().unwrap())
                    };
                    let mut result = Vec::with_capacity(requests.len());
                    for request in requests {
                        if lock.lock().unwrap().revision != revision {
                            break;
                        }
                        let path = request
                            .pinned_path
                            .clone()
                            .or_else(|| window_icon_path(&request, apartment.is_some()));
                        let pixels = cache.get(&request, path.as_deref(), apartment.is_some());
                        result.push(ResolvedIcon { path, pixels });
                    }
                    let mut state = lock.lock().unwrap();
                    if state.revision == revision {
                        state.ready = Some((revision, result));
                        let _ = unsafe { PostThreadMessageW(wake, READY, WPARAM(0), LPARAM(0)) };
                    }
                }
            })?;
        Ok(Self {
            shared,
            thread: Some(thread),
        })
    }

    pub fn submit(&self, requests: Vec<Request>) -> u64 {
        let (lock, changed) = &*self.shared;
        let mut state = lock.lock().unwrap();
        state.revision += 1;
        state.pending = Some(requests);
        state.ready = None;
        changed.notify_one();
        state.revision
    }

    pub fn has_completion(&self) -> bool {
        self.shared.0.lock().unwrap().ready.is_some()
    }

    pub fn take(&self) -> Option<(u64, Vec<ResolvedIcon>)> {
        self.shared.0.lock().unwrap().ready.take()
    }
}

impl Drop for Icons {
    fn drop(&mut self) {
        let (lock, changed) = &*self.shared;
        {
            let mut state = lock.lock().unwrap();
            state.stop = true;
            state.revision += 1;
            changed.notify_one();
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

type Key = (Option<String>, u32, u32);
#[derive(Default)]
struct Cache(VecDeque<(Key, Pixels)>);

impl Cache {
    fn get(&mut self, request: &Request, path: Option<&str>, shell_available: bool) -> Pixels {
        let size = request.size.clamp(1, 64);
        let key = (path.map(str::to_lowercase), size, request.theme);
        if let Some(index) = self.0.iter().position(|(existing, _)| *existing == key) {
            let item = self.0.remove(index).unwrap();
            let pixels = item.1.clone();
            self.0.push_back(item);
            return pixels;
        }
        let pixels = path
            .filter(|_| shell_available)
            .and_then(|path| extract(path, size))
            .unwrap_or_else(|| generic(size, request.theme));
        if self.0.len() == LIMIT {
            self.0.pop_front();
        }
        self.0.push_back((key, pixels.clone()));
        pixels
    }
}

pub fn same_exe(a: &str, b: &str) -> bool {
    fn dos_path(path: &str) -> String {
        let path = path.replace('/', "\\").to_lowercase();
        if let Some(unc) = path.strip_prefix(r"\\?\unc\") {
            format!(r"\\{unc}")
        } else {
            path.strip_prefix(r"\\?\").unwrap_or(&path).to_owned()
        }
    }
    dos_path(a) == dos_path(b)
}

pub fn is_exe(window: &TrackedWindow, exe: &str) -> bool {
    classic_path(&Request {
        window: window.hwnd,
        pinned_path: None,
        minimized: window.minimized,
        pid: window.identity.pid,
        born: window.identity.process_created,
        size: 0,
        theme: 0,
    })
    .is_some_and(|path| same_exe(&path, exe))
}

pub fn packaged_path(aumid: &str) -> String {
    format!(r"shell:AppsFolder\{aumid}")
}
/// True when the window declares its own app ID and it is not `id`. Shared
/// launcher hosts (Android apps via one subsystem executable) must then not
/// match by executable path.
pub fn window_declares_other_aumid(window: usize, id: &str) -> bool {
    window_aumid(HWND(window as *mut _))
        .ok()
        .flatten()
        .is_some_and(|value| !value.eq_ignore_ascii_case(id))
}
pub fn matches_window_aumid(window: usize, id: &str) -> bool {
    window_aumid(HWND(window as *mut _))
        .ok()
        .flatten()
        .is_some_and(|value| value.eq_ignore_ascii_case(id))
}

fn pid(hwnd: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    pid
}

fn is_class(hwnd: HWND, expected: &str) -> bool {
    let mut class = [0u16; 128];
    let len = unsafe { GetClassNameW(hwnd, &mut class) } as usize;
    class[..len].iter().copied().eq(expected.encode_utf16())
}

fn executable(process: HANDLE) -> Option<String> {
    let mut buffer = vec![0; 32768];
    let mut length = buffer.len() as u32;
    unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buffer.as_mut_ptr()),
            &mut length,
        )
        .ok()?;
    }
    Some(String::from_utf16_lossy(&buffer[..length as usize]))
}

fn process_aumid(process: HANDLE) -> Option<String> {
    let mut buffer = [0u16; 256];
    let mut length = buffer.len() as u32;
    let result = unsafe {
        GetApplicationUserModelId(
            process,
            &mut length,
            Some(windows::core::PWSTR(buffer.as_mut_ptr())),
        )
    };
    if result != ERROR_SUCCESS || !(2..=buffer.len() as u32).contains(&length) {
        return None;
    }
    Some(String::from_utf16_lossy(&buffer[..length as usize - 1]))
}

fn verified_process(request: &Request) -> Option<std::os::windows::io::OwnedHandle> {
    use std::os::windows::io::FromRawHandle;
    let hwnd = HWND(request.window as *mut _);
    if pid(hwnd) != request.pid || request.pid == 0 {
        return None;
    }
    let raw = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, request.pid) }.ok()?;
    let process = unsafe { std::os::windows::io::OwnedHandle::from_raw_handle(raw.0) };
    let (mut created, mut exit, mut kernel, mut user) = Default::default();
    unsafe { GetProcessTimes(raw, &mut created, &mut exit, &mut kernel, &mut user) }.ok()?;
    let born = u64::from(created.dwHighDateTime) << 32 | u64::from(created.dwLowDateTime);
    (born == request.born && pid(hwnd) == request.pid).then_some(process)
}

fn classic_path(request: &Request) -> Option<String> {
    use std::os::windows::io::AsRawHandle;
    let owner = verified_process(request)?;
    let process = HANDLE(owner.as_raw_handle());
    let mut length = 0;
    (unsafe { GetPackageFullName(process, &mut length, None) }.0 == 15700)
        .then(|| executable(process))
        .flatten()
        .filter(|path| !frame_host(path))
}

fn frame_host(path: &str) -> bool {
    path.rsplit('\\')
        .next()
        .is_some_and(|exe| exe.eq_ignore_ascii_case("ApplicationFrameHost.exe"))
}

fn frame_aumid(child: Option<String>, property: impl FnOnce() -> Option<String>) -> Option<String> {
    child.or_else(|| {
        property().filter(|value| {
            value.split_once('!').is_some_and(|(family, app)| {
                !family.is_empty()
                    && !app.is_empty()
                    && !app.contains(['!', '\\', '/', '\0'])
                    && !family.contains(['\\', '/', '\0'])
            })
        })
    })
}

fn core_child_aumid(frame: HWND, host_pid: u32) -> Option<String> {
    unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> windows::core::BOOL {
        let (frame, host_pid, result) =
            unsafe { &mut *(data.0 as *mut (HWND, u32, Option<String>)) };
        let child_pid = pid(hwnd);
        if child_pid == 0 || child_pid == *host_pid || !is_class(hwnd, "Windows.UI.Core.CoreWindow")
        {
            return windows::core::BOOL(1);
        }
        if let Ok(process) =
            unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, child_pid) }
        {
            let identity = process_aumid(process);
            let _ = unsafe { CloseHandle(process) };
            if pid(hwnd) == child_pid
                && unsafe { GetAncestor(hwnd, GA_ROOT) } == *frame
                && identity.is_some()
            {
                *result = identity;
                return windows::core::BOOL(0);
            }
        }
        windows::core::BOOL(1)
    }
    let mut state = (frame, host_pid, None);
    let _ = unsafe {
        EnumChildWindows(
            Some(frame),
            Some(visit),
            LPARAM((&mut state as *mut _) as isize),
        )
    };
    state.2
}

fn window_icon_path(request: &Request, shell_available: bool) -> Option<String> {
    use std::os::windows::io::AsRawHandle;
    let owner = verified_process(request)?;
    let process = HANDLE(owner.as_raw_handle());
    let hwnd = HWND(request.window as *mut _);
    let result = if is_class(hwnd, "ApplicationFrameWindow") {
        let path = executable(process)?;
        if !frame_host(&path) {
            return classic_path(request);
        }
        frame_aumid(core_child_aumid(hwnd, request.pid), || {
            if shell_available {
                window_aumid(hwnd).ok().flatten()
            } else {
                None
            }
        })
        .map(|id| packaged_path(&id))
    } else {
        process_aumid(process)
            .map(|id| packaged_path(&id))
            .or_else(|| classic_path(request))
    };
    (pid(hwnd) == request.pid).then_some(result).flatten()
}
pub(crate) fn extract(path: &str, size: u32) -> Option<Pixels> {
    extract_item(path, size).or_else(|| {
        if !path.to_ascii_lowercase().ends_with(".lnk") {
            return None;
        }
        // A link is still the launch target. Resolve only its artwork here;
        // some shell link items do not expose IShellItemImageFactory.
        unsafe {
            use windows::core::Interface;
            let link: IShellLinkW =
                CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
            let persist: IPersistFile = link.cast().ok()?;
            let name: Vec<_> = path.encode_utf16().chain([0]).collect();
            persist.Load(PCWSTR(name.as_ptr()), STGM_READ).ok()?;
            if let Some(id) = crate::dock_property::object_aumid(&link.cast().ok()?)
                .ok()
                .flatten()
            {
                if let Some(icon) = extract_item(&packaged_path(&id), size) {
                    return Some(icon);
                }
            }
            extract_item(&crate::taskbar_pins::link_target(&link)?, size)
        }
    })
}
fn extract_item(path: &str, size: u32) -> Option<Pixels> {
    unsafe {
        let path: Vec<_> = path.encode_utf16().chain([0]).collect();
        let factory: IShellItemImageFactory =
            SHCreateItemFromParsingName(PCWSTR(path.as_ptr()), None).ok()?;
        extract_image_factory(&factory, size)
    }
}
/// Keep namespace-specific icon resolution on the original enumerated item.
pub(crate) fn extract_shell_item(item: &IShellItem, size: u32) -> Option<Pixels> {
    use windows::core::Interface;
    let factory: IShellItemImageFactory = item.cast().ok()?;
    extract_image_factory(&factory, size)
}
fn extract_image_factory(factory: &IShellItemImageFactory, size: u32) -> Option<Pixels> {
    unsafe {
        let bitmap = factory
            .GetImage(
                SIZE {
                    cx: size as i32,
                    cy: size as i32,
                },
                SIIGBF_ICONONLY,
            )
            .ok()?;
        let mut header = BITMAP::default();
        let got = GetObjectW(
            bitmap.into(),
            std::mem::size_of::<BITMAP>() as i32,
            Some((&mut header as *mut BITMAP).cast()),
        );
        let result = if got != 0
            && header.bmWidth > 0
            && header.bmHeight > 0
            && header.bmWidth <= size as i32
            && header.bmHeight <= size as i32
        {
            let mut info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: header.bmWidth,
                    biHeight: -header.bmHeight,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let width = header.bmWidth as usize;
            let height = header.bmHeight as usize;
            let size = size as usize;
            let mut source = vec![0u8; width * height * 4];
            let dc = GetDC(None);
            let rows = GetDIBits(
                dc,
                bitmap,
                0,
                height as u32,
                Some(source.as_mut_ptr().cast()),
                &mut info,
                DIB_RGB_COLORS,
            );
            let _ = ReleaseDC(None, dc);
            if rows != height as i32 {
                None
            } else {
                premultiply(&mut source);
                let mut pixels = vec![0; size * size * 4];
                for (y, row) in source.chunks_exact(width * 4).enumerate() {
                    let start = ((y + (size - height) / 2) * size + (size - width) / 2) * 4;
                    pixels[start..start + row.len()].copy_from_slice(row);
                }
                Some(pixels.into())
            }
        } else {
            None
        };
        let _ = DeleteObject(bitmap.into());
        result
    }
}

fn premultiply(pixels: &mut [u8]) {
    for pixel in pixels.chunks_exact_mut(4) {
        let alpha = u16::from(pixel[3]);
        for channel in &mut pixel[..3] {
            *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
        }
    }
}

pub fn generic(size: u32, theme: u32) -> Pixels {
    let size = size.clamp(1, 64) as usize;
    let mut pixels = vec![0; size * size * 4];
    let inset = size / 6;
    let shade = if theme & 1 == 0 { 225 } else { 200 };
    for y in inset..size - inset {
        for x in inset..size - inset {
            if x == inset || x + 1 == size - inset || y <= inset + 2 || y + 1 == size - inset {
                let i = (y * size + x) * 4;
                pixels[i..i + 4].copy_from_slice(&[shade, shade, shade, 255]);
            }
        }
    }
    pixels.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "native synthetic shortcut artwork only; no launch or personal pins"]
    fn synthetic_shortcut_resolves_app_artwork() {
        use windows::core::{Interface, w};
        let _apartment = crate::Apartment::new().unwrap();
        let folder = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/dock-polish-icons");
        std::fs::create_dir_all(&folder).unwrap();
        let exe =
            std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("explorer.exe");
        let dest = folder.join("Awl synthetic artwork.lnk");
        let wide = |p: &std::path::Path| {
            p.to_string_lossy()
                .encode_utf16()
                .chain([0])
                .collect::<Vec<_>>()
        };
        unsafe {
            let link: IShellLinkW =
                CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            link.SetPath(PCWSTR(wide(&exe).as_ptr())).unwrap();
            link.SetArguments(w!("--synthetic-no-launch")).unwrap();
            let persist: IPersistFile = link.cast().unwrap();
            persist.Save(PCWSTR(wide(&dest).as_ptr()), true).unwrap();
        }
        for size in [16, 32, 48, 64] {
            let pixels = extract(&dest.to_string_lossy(), size).expect("shortcut artwork");
            assert_ne!(pixels, generic(size, 0));
            assert!(pixels.chunks_exact(4).any(|p| p[3] > 0));
            assert!(
                pixels
                    .chunks_exact(4)
                    .all(|p| p[..3].iter().all(|v| *v <= p[3]))
            );
        }
        println!("synthetic_shortcut_artwork=pass sizes=16,32,48,64 launch_executed=false");
    }

    #[test]
    #[ignore = "native shell extraction from a public executable"]
    fn public_classic_icon_has_premultiplied_pixels() {
        let _apartment = crate::Apartment::new().unwrap();
        let path =
            std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("explorer.exe");
        let pixels = extract(&path.to_string_lossy(), 32).expect("public Explorer icon");
        assert_eq!(pixels.len(), 32 * 32 * 4);
        assert!(pixels.chunks_exact(4).any(|p| p[3] > 0));
        assert!(
            pixels
                .chunks_exact(4)
                .all(|p| p[..3].iter().all(|&color| color <= p[3]))
        );
    }
    #[test]
    fn frame_child_precedes_property_and_missing_child_falls_back() {
        let id = "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App";
        assert_eq!(
            frame_aumid(Some(id.into()), || panic!("child identity takes priority")).as_deref(),
            Some(id)
        );
        assert_eq!(frame_aumid(None, || Some(id.into())).as_deref(), Some(id));
        assert_eq!(
            frame_aumid(None, || Some("explicit.classic.id".into())),
            None
        );
        assert_eq!(frame_aumid(None, || None), None);
    }

    #[test]
    fn two_windows_share_packaged_cache_entry() {
        let request = Request {
            window: 1,
            pinned_path: None,
            minimized: false,
            pid: 10,
            born: 20,
            size: 32,
            theme: 0,
        };
        let mut cache = Cache::default();
        let path = packaged_path("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App");
        let first = cache.get(&request, Some(&path), false);
        let other = Request {
            window: 2,
            minimized: true,
            ..request
        };
        assert!(Arc::ptr_eq(&first, &cache.get(&other, Some(&path), false)));
        assert_eq!(cache.0.len(), 1);
    }

    #[test]
    fn lru_stays_within_capacity_and_promotes_hits() {
        let mut cache = Cache::default();
        let request = |theme| Request {
            window: 0,
            pinned_path: None,
            minimized: false,
            pid: u32::MAX,
            born: 0,
            size: 64,
            theme,
        };
        let first = cache.get(&request(0), None, false);
        for theme in 1..LIMIT as u32 {
            cache.get(&request(theme), None, false);
        }
        assert!(Arc::ptr_eq(&first, &cache.get(&request(0), None, false)));
        cache.get(&request(LIMIT as u32), None, false);
        assert!(cache.0.iter().all(|(key, _)| key.2 != 1));
        assert_eq!(cache.0.len(), LIMIT);
        assert_eq!(
            cache
                .0
                .iter()
                .map(|(_, pixels)| pixels.len())
                .sum::<usize>(),
            2 * 1024 * 1024
        );
    }

    #[test]
    fn always_premultiplies_even_when_channels_already_fit() {
        let mut pixels = [32, 64, 128, 128, 255, 255, 255, 0];
        premultiply(&mut pixels);
        assert_eq!(pixels, [16, 32, 64, 128, 0, 0, 0, 0]);
    }
}

/// Request a normal close only while the captured HWND still owns the same lifecycle.
pub fn request_close(window: &TrackedWindow, tracker: &crate::tracking::Tracker) -> bool {
    if tracker.current_dock_window(window).is_none() {
        return false;
    }
    unsafe {
        PostMessageW(
            Some(HWND(window.hwnd as *mut _)),
            WM_CLOSE,
            WPARAM(0),
            LPARAM(0),
        )
        .is_ok()
    }
}

#[cfg(test)]
mod identity_side_effect_tests {
    use super::*;
    #[test]
    fn own_pid_exclusion_and_identity_cache_separation() {
        let mut window = crate::tracking::TrackedWindow {
            hwnd: 1,
            identity: crate::tracking::Lifecycle {
                pid: std::process::id(),
                tid: 1,
                process_created: 1,
            },
            order: 1,
            bounds: awl_core::Rect {
                x: 0,
                y: 0,
                width: 100,
                height: 100,
            },
            visible: true,
            minimized: false,
            cloaked: false,
            tool: false,
            shell: false,
            taskbar: false,
            maximized: false,
            borderless: false,
        };
        assert!(!running(&window));
        window.identity.pid = if std::process::id() == u32::MAX {
            1
        } else {
            u32::MAX
        };
        assert!(running(&window));
        let request = Request {
            window: 0,
            pinned_path: None,
            minimized: false,
            pid: u32::MAX,
            born: 0,
            size: 32,
            theme: 0,
        };
        let mut cache = Cache::default();
        let plain = cache.get(&request, Some(r"C:\Generated\Awl-Rust-Dev.exe"), false);
        assert!(Arc::ptr_eq(
            &plain,
            &cache.get(
                &request,
                Some(r"c:/generated/awl-rust-dev.exe".replace('/', "\\").as_str()),
                false
            )
        ));
        let packaged = packaged_path("Fixture.Production_family!AwlRustDev");
        let other = packaged_path("Fixture.Spike_family!AwlIdentitySpike");
        let first = cache.get(&request, Some(&packaged), false);
        assert!(Arc::ptr_eq(
            &first,
            &cache.get(&request, Some(&packaged), false)
        ));
        let second = cache.get(&request, Some(&other), false);
        assert!(!Arc::ptr_eq(&first, &second));
        assert_eq!(cache.0.len(), 3);
        assert!(same_exe(
            r"\\?\C:\Generated\Awl-Rust-Dev.exe",
            "c:/generated/awl-rust-dev.exe"
        ));
        assert!(!same_exe(
            r"C:\OldBuild\Awl-Rust-Dev.exe",
            r"C:\Generated\Awl-Rust-Dev.exe"
        ));
    }
}
