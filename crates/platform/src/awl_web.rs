//! AWL_143: Awl Web, Awl's own web player. One window ("Awl Web") on its
//! own thread with its own message loop, hosting WebView2 (owner,
//! 2026-12-08: embedded browser allowed for this window only). It starts
//! with nothing loaded; WebView2 is created the first time a page is
//! opened. The window stays hidden unless it is shown (to sign in, or from
//! the Media library); closing it only hides it, so music keeps playing.
//! Its profile lives in Awl's data folder, apart from any browser, and
//! media may start without a click (autoplay allowed) so Awl can control it.
use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{
    CoreWebView2EnvironmentOptions, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler,
};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

/// What the main thread (or a worker) asks of Awl Web.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Create the browser if needed and load `url` unless a page on the
    /// same site is already loaded.
    Open(String),
    /// Create the browser if needed and load `url` now.
    Navigate(String),
    Show,
    Hide,
    Quit,
}
/// Where Awl Web stands.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Status {
    /// Nothing opened yet (no browser process).
    #[default]
    Idle,
    Starting,
    Ready,
    /// WebView2 could not start (runtime missing, profile locked, …).
    Failed(String),
}
/// A cloneable way to talk to Awl Web from any thread.
#[derive(Clone)]
pub struct Handle {
    tx: mpsc::Sender<Command>,
    thread: u32,
    status: Arc<Mutex<Status>>,
    /// AWL_144: the site last opened ("open.spotify.com"), empty before.
    page: Arc<Mutex<String>>,
}
impl Handle {
    pub fn send(&self, command: Command) {
        if self.tx.send(command).is_ok() {
            unsafe {
                let _ = PostThreadMessageW(self.thread, WM_APP, WPARAM(0), LPARAM(0));
            }
        }
    }
    pub fn status(&self) -> Status {
        self.status.lock().map(|s| s.clone()).unwrap_or_default()
    }
    /// The site last opened, empty before any page.
    pub fn site(&self) -> String {
        self.page.lock().map(|s| s.clone()).unwrap_or_default()
    }
    /// Wait (on a worker thread) until Awl Web is ready or failed.
    pub fn wait_ready(&self, timeout: std::time::Duration) -> Result<(), String> {
        let until = std::time::Instant::now() + timeout;
        loop {
            match self.status() {
                Status::Ready => return Ok(()),
                Status::Failed(e) => return Err(e),
                _ if std::time::Instant::now() >= until => return Err("Awl Web did not start".into()),
                _ => std::thread::sleep(std::time::Duration::from_millis(200)),
            }
        }
    }
}
pub struct AwlWeb {
    handle: Handle,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl AwlWeb {
    /// Start the thread (cheap: no browser until a page is opened).
    /// `wake` is woken when the status changes.
    pub fn start(profile: PathBuf, wake: u32) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::channel();
        let status = Arc::new(Mutex::new(Status::Idle));
        let page = Arc::new(Mutex::new(String::new()));
        let (id_tx, id_rx) = mpsc::channel();
        let shared = status.clone();
        let shared_page = page.clone();
        let thread = std::thread::Builder::new().name("awl-web".into()).spawn(move || {
            let _ = id_tx.send(unsafe { windows::Win32::System::Threading::GetCurrentThreadId() });
            run(profile, rx, shared, shared_page, wake);
        })?;
        let thread_id = id_rx.recv().map_err(|_| std::io::Error::other("awl-web thread"))?;
        Ok(Self {
            handle: Handle {
                tx,
                thread: thread_id,
                status,
                page,
            },
            thread: Some(thread),
        })
    }
    pub fn handle(&self) -> Handle {
        self.handle.clone()
    }
}
impl Drop for AwlWeb {
    fn drop(&mut self) {
        self.handle.send(Command::Quit);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// The site part of an address ("open.spotify.com").
pub fn site(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    rest.split(['/', '?', '#']).next().unwrap_or("")
}
/// Only https pages are opened.
pub fn allowed(url: &str) -> bool {
    url.starts_with("https://") && !site(url).is_empty()
}
/// The browser's extra arguments: media may play without a click.
pub const ARGUMENTS: &str = "--autoplay-policy=no-user-gesture-required";

enum Kind {
    Navigate,
    Other,
}
struct Browser {
    controller: ICoreWebView2Controller,
    webview: ICoreWebView2,
}
thread_local! {
    static BROWSER: std::cell::RefCell<Option<Browser>> = const { std::cell::RefCell::new(None) };
}
fn fit(hwnd: HWND) {
    BROWSER.with(|b| {
        if let Some(b) = b.borrow().as_ref() {
            let mut r = RECT::default();
            unsafe {
                let _ = GetClientRect(hwnd, &mut r);
                let _ = b.controller.SetBounds(r);
            }
        }
    });
}
unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_SIZE => {
                fit(hwnd);
                LRESULT(0)
            }
            // Closing only hides it: the music keeps playing.
            WM_CLOSE => {
                let _ = ShowWindow(hwnd, SW_HIDE);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}
fn set(status: &Arc<Mutex<Status>>, s: Status, wake: u32) {
    if let Ok(mut g) = status.lock() {
        *g = s;
    }
    crate::wake_thread(wake);
}
fn create_browser(hwnd: HWND, profile: &PathBuf) -> Result<Browser, String> {
    let _ = std::fs::create_dir_all(profile);
    let options = CoreWebView2EnvironmentOptions::default();
    unsafe { options.set_additional_browser_arguments(ARGUMENTS.into()) };
    let options: ICoreWebView2EnvironmentOptions = options.into();
    let folder = HSTRING::from(profile.as_os_str());
    let (tx, rx) = mpsc::channel();
    CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &folder, &options, &handler)
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |result, env| {
            result?;
            let _ = tx.send(env);
            Ok(())
        }),
    )
    .map_err(|e| format!("environment: {e}"))?;
    let env = rx.recv().ok().flatten().ok_or("no environment (is the WebView2 runtime installed?)")?;
    let (tx, rx) = mpsc::channel();
    CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            env.CreateCoreWebView2Controller(hwnd, &handler)
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |result, controller| {
            result?;
            let _ = tx.send(controller);
            Ok(())
        }),
    )
    .map_err(|e| format!("controller: {e}"))?;
    let controller = rx.recv().ok().flatten().ok_or("no controller")?;
    let webview = unsafe { controller.CoreWebView2() }.map_err(|e| format!("webview: {e}"))?;
    unsafe {
        if let Ok(settings) = webview.Settings() {
            let _ = settings.SetAreDevToolsEnabled(false);
            let _ = settings.SetIsStatusBarEnabled(false);
        }
        let _ = controller.SetIsVisible(true);
    }
    Ok(Browser { controller, webview })
}
fn navigate(url: &str) {
    if !allowed(url) {
        return;
    }
    BROWSER.with(|b| {
        if let Some(b) = b.borrow().as_ref() {
            let _ = unsafe { b.webview.Navigate(&HSTRING::from(url)) };
        }
    });
}
/// The address loaded now, if any.
fn current() -> Option<String> {
    BROWSER.with(|b| {
        let b = b.borrow();
        let b = b.as_ref()?;
        let mut p = windows::core::PWSTR::null();
        unsafe { b.webview.Source(&mut p) }.ok()?;
        let s = unsafe { p.to_string() }.ok();
        unsafe { windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const _)) };
        s
    })
}
fn run(
    profile: PathBuf,
    rx: mpsc::Receiver<Command>,
    status: Arc<Mutex<Status>>,
    page: Arc<Mutex<String>>,
    wake: u32,
) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let class = w!("AwlWebWindow");
    let hwnd = unsafe {
        let instance = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance.into(),
            lpszClassName: class,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hIcon: LoadIconW(Some(instance.into()), PCWSTR(1 as _)).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&wc);
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            class,
            w!("Awl Web"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            480,
            760,
            None,
            None,
            Some(instance.into()),
            None,
        )
    };
    let Ok(hwnd) = hwnd else {
        set(&status, Status::Failed("window".into()), wake);
        return;
    };
    let mut msg = MSG::default();
    'outer: loop {
        // Commands first (each WM_APP is only a nudge).
        while let Ok(command) = rx.try_recv() {
            let command_kind = match command {
                Command::Navigate(_) => Kind::Navigate,
                _ => Kind::Other,
            };
            match command {
                Command::Quit => break 'outer,
                Command::Open(url) | Command::Navigate(url) if !allowed(&url) => {}
                Command::Open(url) | Command::Navigate(url) => {
                    let always = matches!(command_kind, Kind::Navigate);
                    let have = BROWSER.with(|b| b.borrow().is_some());
                    if !have {
                        if matches!(*status.lock().unwrap_or_else(|e| e.into_inner()), Status::Failed(_)) {
                            continue;
                        }
                        set(&status, Status::Starting, wake);
                        match create_browser(hwnd, &profile) {
                            Ok(b) => {
                                BROWSER.with(|slot| *slot.borrow_mut() = Some(b));
                                fit(hwnd);
                                set(&status, Status::Ready, wake);
                            }
                            Err(e) => {
                                set(&status, Status::Failed(e), wake);
                                continue;
                            }
                        }
                    }
                    if always || current().is_none_or(|c| site(&c) != site(&url)) {
                        navigate(&url);
                    }
                    if let Ok(mut p) = page.lock() {
                        *p = site(&url).to_string();
                    }
                }
                Command::Show => unsafe {
                    let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
                    let _ = SetForegroundWindow(hwnd);
                },
                Command::Hide => unsafe {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                },
            }
        }
        unsafe {
            if !GetMessageW(&mut msg, None, 0, 0).as_bool() {
                break;
            }
            if msg.hwnd.is_invalid() && msg.message == WM_APP {
                continue;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    BROWSER.with(|b| {
        if let Some(b) = b.borrow_mut().take() {
            let _ = unsafe { b.controller.Close() };
        }
    });
    unsafe {
        let _ = DestroyWindow(hwnd);
        CoUninitialize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AWL_143 B1: addresses: the site part; only https opens.
    #[test]
    fn b1_addresses() {
        assert_eq!(site("https://open.spotify.com/track/1?si=2"), "open.spotify.com");
        assert_eq!(site("https://music.youtube.com#x"), "music.youtube.com");
        assert!(allowed("https://open.spotify.com/"));
        assert!(!allowed("http://open.spotify.com/"));
        assert!(!allowed("file:///C:/Windows"));
        assert!(!allowed("https://"));
        assert!(ARGUMENTS.contains("no-user-gesture-required"));
    }
    /// AWL_143 B2 (run on demand: starts WebView2 and loads a public page):
    /// Awl Web starts hidden, becomes Ready, and quits cleanly.
    #[test]
    #[ignore]
    fn b2_starts() {
        let profile = std::env::temp_dir().join(format!("awl-web-b2-{}", std::process::id()));
        let web = AwlWeb::start(profile.clone(), 0).unwrap();
        let h = web.handle();
        assert_eq!(h.status(), Status::Idle, "no browser before a page opens");
        h.send(Command::Open("https://example.com/".into()));
        assert_eq!(h.wait_ready(std::time::Duration::from_secs(30)), Ok(()));
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert_eq!(h.site(), "example.com");
        h.send(Command::Navigate("http://example.com/".into()));
        std::thread::sleep(std::time::Duration::from_secs(2));
        drop(web);
        let _ = std::fs::remove_dir_all(&profile);
    }
}
