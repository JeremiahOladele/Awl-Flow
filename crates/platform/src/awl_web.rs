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
    /// AWL_156: stop the player: pause the page's media, then go to a
    /// blank page (the media session ends; sign-ins stay).
    Stop,
    /// AWL_147 Quick Browse: look `query` up in the hidden search pages
    /// (Google and Bing Images). Replies arrive through `take_found`.
    Search(String),
    /// AWL_147: show the Google search page in the Awl Web window so the
    /// owner can pass Google's check; once the results load, their reply
    /// arrives as usual and the window hides again (if it was hidden).
    Check,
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
    /// AWL_147: Quick Browse replies (JSON text), oldest first.
    found: Arc<Mutex<Vec<String>>>,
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
    /// AWL_147: Quick Browse replies since the last call: JSON objects with
    /// `kind` ("web" or "images"), `q` (the query) and either the results or
    /// an `error`.
    pub fn take_found(&self) -> Vec<String> {
        self.found.lock().map(|mut f| std::mem::take(&mut *f)).unwrap_or_default()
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
        let found = Arc::new(Mutex::new(Vec::new()));
        let (id_tx, id_rx) = mpsc::channel();
        let shared = status.clone();
        let shared_page = page.clone();
        let shared_found = found.clone();
        let thread = std::thread::Builder::new().name("awl-web".into()).spawn(move || {
            let _ = id_tx.send(unsafe { windows::Win32::System::Threading::GetCurrentThreadId() });
            run(profile, rx, shared, shared_page, shared_found, wake);
        })?;
        let thread_id = id_rx.recv().map_err(|_| std::io::Error::other("awl-web thread"))?;
        Ok(Self {
            handle: Handle {
                tx,
                thread: thread_id,
                status,
                page,
                found,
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
    /// One WebView2 environment for the player and the search pages.
    static ENV: std::cell::RefCell<Option<ICoreWebView2Environment>> = const { std::cell::RefCell::new(None) };
    /// AWL_147: the hidden search pages: [Google, Bing Images].
    static SEARCH: std::cell::RefCell<Option<[Browser; 2]>> = const { std::cell::RefCell::new(None) };
    /// The query each search page is running.
    static ASKED: std::cell::RefCell<[String; 2]> = const { std::cell::RefCell::new([String::new(), String::new()]) };
    /// AWL_147: Google's check is showing; Some(the window was shown before).
    static CHECKING: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
    /// Where replies go and whom to wake (for the window procedure).
    static REPLIES: std::cell::RefCell<Option<(Arc<Mutex<Vec<String>>>, u32)>> = const { std::cell::RefCell::new(None) };
}
pub const CHECK_UNFINISHED: &str = "Google's check wasn't finished";
/// Show the Google page over the player for the check.
fn begin_check(hwnd: HWND) -> bool {
    let q = ASKED.with(|a| a.borrow()[0].clone());
    let ok = SEARCH.with(|s| {
        let s = s.borrow();
        let Some(pages) = s.as_ref().filter(|_| !q.is_empty()) else {
            return false;
        };
        let was = unsafe { IsWindowVisible(hwnd).as_bool() };
        CHECKING.with(|c| c.set(Some(was)));
        BROWSER.with(|b| {
            if let Some(b) = b.borrow().as_ref() {
                let _ = unsafe { b.controller.SetIsVisible(false) };
            }
        });
        let mut r = RECT::default();
        unsafe {
            let _ = GetClientRect(hwnd, &mut r);
            let _ = pages[0].controller.SetBounds(r);
            let _ = pages[0].controller.SetIsVisible(true);
            let _ = pages[0].webview.Navigate(&HSTRING::from(awl_core::browse::google_url(&q)));
        }
        true
    });
    if ok {
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
            let _ = SetForegroundWindow(hwnd);
        }
    }
    ok
}
/// The check is over: the Google page hides, the player comes back, and the
/// window hides again if it was hidden. `finished` false reports that the
/// check wasn't passed.
fn end_check(hwnd: HWND, finished: bool) {
    let Some(was) = CHECKING.with(|c| c.take()) else {
        return;
    };
    SEARCH.with(|s| {
        if let Some(pages) = s.borrow().as_ref() {
            unsafe {
                let _ = pages[0].controller.SetIsVisible(false);
                let _ = pages[0].controller.SetBounds(RECT { left: 0, top: 0, right: 1280, bottom: 1000 });
            }
        }
    });
    BROWSER.with(|b| {
        if let Some(b) = b.borrow().as_ref() {
            let _ = unsafe { b.controller.SetIsVisible(true) };
        }
    });
    if !was {
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
    if !finished {
        let q = ASKED.with(|a| a.borrow()[0].clone());
        REPLIES.with(|r| {
            if let Some((found, wake)) = r.borrow().as_ref() {
                if let Ok(mut f) = found.lock() {
                    f.push(failed_reply(PARTS[0], &q, CHECK_UNFINISHED));
                }
                crate::wake_thread(*wake);
            }
        });
    }
}
/// The script the search pages run after each load (AWL_147).
pub const SEARCH_SCRIPT: &str = include_str!("quick_browse.js");
const PARTS: [&str; 2] = ["web", "images"];
/// Biggest reply kept from a search page.
const REPLY_CAP: usize = 256 * 1024;
/// A JSON string literal for `s`.
pub fn json_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
/// The reply for a search page that failed.
pub fn failed_reply(part: &str, q: &str, error: &str) -> String {
    format!(
        "{{\"kind\":{},\"q\":{},\"error\":{}}}",
        json_string(part),
        json_string(q),
        json_string(error)
    )
}
fn fit(hwnd: HWND) {
    if CHECKING.with(|c| c.get()).is_some() {
        SEARCH.with(|s| {
            if let Some(pages) = s.borrow().as_ref() {
                let mut r = RECT::default();
                unsafe {
                    let _ = GetClientRect(hwnd, &mut r);
                    let _ = pages[0].controller.SetBounds(r);
                }
            }
        });
    }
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
                // AWL_147: closing during Google's check gives it up.
                end_check(hwnd, false);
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
fn environment(profile: &PathBuf) -> Result<ICoreWebView2Environment, String> {
    if let Some(env) = ENV.with(|e| e.borrow().clone()) {
        return Ok(env);
    }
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
    let env: ICoreWebView2Environment =
        rx.recv().ok().flatten().ok_or("no environment (is the WebView2 runtime installed?)")?;
    ENV.with(|e| *e.borrow_mut() = Some(env.clone()));
    Ok(env)
}
fn controller(hwnd: HWND, profile: &PathBuf) -> Result<Browser, String> {
    let env = environment(profile)?;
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
    }
    Ok(Browser { controller, webview })
}
fn create_browser(hwnd: HWND, profile: &PathBuf) -> Result<Browser, String> {
    let b = controller(hwnd, profile)?;
    unsafe {
        let _ = b.controller.SetIsVisible(true);
    }
    Ok(b)
}
/// AWL_147: the two hidden, muted search pages. Each runs the search script
/// after every load; its message becomes a reply, and the page then goes
/// blank so nothing keeps running.
fn create_search(hwnd: HWND, profile: &PathBuf, found: &Arc<Mutex<Vec<String>>>, wake: u32) -> Result<[Browser; 2], String> {
    use webview2_com::{NavigationCompletedEventHandler, WebMessageReceivedEventHandler};
    let make = |k: usize| -> Result<Browser, String> {
        let b = controller(hwnd, profile)?;
        unsafe {
            let _ = b.controller.SetIsVisible(false);
            let _ = b.controller.SetBounds(RECT { left: 0, top: 0, right: 1280, bottom: 1000 });
            if let Ok(settings) = b.webview.Settings() {
                let _ = settings.SetAreDefaultScriptDialogsEnabled(false);
                let _ = settings.SetAreDefaultContextMenusEnabled(false);
            }
            if let Ok(w8) = windows::core::Interface::cast::<ICoreWebView2_8>(&b.webview) {
                let _ = w8.SetIsMuted(true);
            }
        }
        let shared = found.clone();
        let completed = NavigationCompletedEventHandler::create(Box::new(move |sender, args| {
            let (Some(sender), Some(args)) = (sender, args) else {
                return Ok(());
            };
            let mut ok = windows::core::BOOL::default();
            unsafe { args.IsSuccess(&mut ok)? };
            let blank = source(&sender).is_none_or(|s| !s.starts_with("https://"));
            if blank {
                return Ok(());
            }
            if ok.as_bool() {
                let script = HSTRING::from(SEARCH_SCRIPT);
                unsafe { sender.ExecuteScript(&script, None)? };
            } else {
                // Only a page that can't be reached ends the search; other
                // failures (an aborted first load that reloads) wait for the
                // script or the app's timeout.
                let checking = source(&sender).is_some_and(|s| s.contains("/sorry/"));
                let mut status = COREWEBVIEW2_WEB_ERROR_STATUS::default();
                unsafe { args.WebErrorStatus(&mut status)? };
                let error = if checking {
                    Some(awl_core::browse::GOOGLE_CHECK)
                } else if offline(status) {
                    Some("The search page didn't load (are you online?)")
                } else {
                    None
                };
                let q = ASKED.with(|a| a.borrow()[k].clone());
                let checking = k == 0 && CHECKING.with(|c| c.get()).is_some();
                if let Some(error) = error.filter(|_| !q.is_empty() && !checking) {
                    if let Ok(mut f) = shared.lock() {
                        f.push(failed_reply(PARTS[k], &q, error));
                    }
                    crate::wake_thread(wake);
                }
            }
            Ok(())
        }));
        let shared = found.clone();
        let message = WebMessageReceivedEventHandler::create(Box::new(move |sender, args| {
            let (Some(sender), Some(args)) = (sender, args) else {
                return Ok(());
            };
            let mut p = windows::core::PWSTR::null();
            if unsafe { args.TryGetWebMessageAsString(&mut p) }.is_ok() && !p.is_null() {
                let text = unsafe { p.to_string() }.unwrap_or_default();
                unsafe { windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const _)) };
                // During Google's check, the check page's own "wants a
                // check" reply is not news: wait for the results.
                let checking = k == 0 && CHECKING.with(|c| c.get()).is_some();
                if checking && text.contains("\"error\"") {
                    return Ok(());
                }
                if text.len() <= REPLY_CAP {
                    if let Ok(mut f) = shared.lock() {
                        f.push(text);
                    }
                    crate::wake_thread(wake);
                }
                if checking {
                    end_check(hwnd, true);
                }
                // Done with the page: stop its scripts and media.
                unsafe {
                    let _ = sender.Navigate(windows::core::w!("about:blank"));
                }
            }
            Ok(())
        }));
        let mut token = Default::default();
        unsafe {
            b.webview.add_NavigationCompleted(&completed, &mut token).map_err(|e| e.to_string())?;
            b.webview.add_WebMessageReceived(&message, &mut token).map_err(|e| e.to_string())?;
        }
        Ok(b)
    };
    Ok([make(0)?, make(1)?])
}
/// Navigation failures that mean the page can't be reached.
fn offline(status: COREWEBVIEW2_WEB_ERROR_STATUS) -> bool {
    [
        COREWEBVIEW2_WEB_ERROR_STATUS_SERVER_UNREACHABLE,
        COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT,
        COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED,
        COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT,
        COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED,
    ]
    .contains(&status)
}
fn source(webview: &ICoreWebView2) -> Option<String> {
    let mut p = windows::core::PWSTR::null();
    unsafe { webview.Source(&mut p) }.ok()?;
    let s = unsafe { p.to_string() }.ok();
    unsafe { windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const _)) };
    s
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
    found: Arc<Mutex<Vec<String>>>,
    wake: u32,
) {
    REPLIES.with(|r| *r.borrow_mut() = Some((found.clone(), wake)));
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
                Command::Stop => {
                    BROWSER.with(|b| {
                        if let Some(b) = b.borrow().as_ref() {
                            let pause = HSTRING::from("document.querySelectorAll('video,audio').forEach(m=>{try{m.pause()}catch(e){}})");
                            let _ = unsafe { b.webview.ExecuteScript(&pause, None) };
                            let _ = unsafe { b.webview.Navigate(&HSTRING::from("about:blank")) };
                        }
                    });
                    if let Ok(mut p) = page.lock() {
                        p.clear();
                    }
                    unsafe {
                        let _ = ShowWindow(hwnd, SW_HIDE);
                    }
                }
                Command::Check => {
                    if !begin_check(hwnd) {
                        let q = ASKED.with(|a| a.borrow()[0].clone());
                        if let Ok(mut f) = found.lock() {
                            f.push(failed_reply(PARTS[0], &q, CHECK_UNFINISHED));
                        }
                        crate::wake_thread(wake);
                    }
                }
                Command::Search(query) => {
                    let query = query.trim().to_owned();
                    if query.is_empty() {
                        continue;
                    }
                    end_check(hwnd, false);
                    let have = SEARCH.with(|s| s.borrow().is_some());
                    if !have {
                        match create_search(hwnd, &profile, &found, wake) {
                            Ok(pages) => SEARCH.with(|s| *s.borrow_mut() = Some(pages)),
                            Err(e) => {
                                let error = format!("Awl Web couldn't start ({e})");
                                if let Ok(mut f) = found.lock() {
                                    for part in PARTS {
                                        f.push(failed_reply(part, &query, &error));
                                    }
                                }
                                crate::wake_thread(wake);
                                continue;
                            }
                        }
                    }
                    ASKED.with(|a| *a.borrow_mut() = [query.clone(), query.clone()]);
                    let urls = [
                        awl_core::browse::google_url(&query),
                        awl_core::browse::images_url(&query),
                    ];
                    SEARCH.with(|s| {
                        if let Some(pages) = s.borrow().as_ref() {
                            for (page, url) in pages.iter().zip(urls) {
                                let _ = unsafe { page.webview.Navigate(&HSTRING::from(url)) };
                            }
                        }
                    });
                }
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
    SEARCH.with(|s| {
        if let Some(pages) = s.borrow_mut().take() {
            for p in pages {
                let _ = unsafe { p.controller.Close() };
            }
        }
    });
    ENV.with(|e| e.borrow_mut().take());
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
    /// AWL_147: failure replies are valid JSON with the query and error.
    #[test]
    fn q2_failed_reply_is_json() {
        let r = failed_reply("web", "say \"hi\" \\ there\n", "no");
        let v: serde_json::Value = serde_json::from_str(&r).unwrap();
        assert_eq!(v["kind"], "web");
        assert_eq!(v["q"], "say \"hi\" \\ there\n");
        assert_eq!(v["error"], "no");
        assert!(SEARCH_SCRIPT.contains("chrome.webview.postMessage"));
        assert!(SEARCH_SCRIPT.contains(awl_core::browse::GOOGLE_CHECK), "one check message");
    }
    /// AWL_147 Q8 (OWNER-RUN: needs a person at the screen): search; if
    /// Google asks for its check, the Awl Web window shows Google's page;
    /// pass the check there and the web results arrive (3 minutes at most).
    #[test]
    #[ignore]
    fn q8_owner_passes_google_check() {
        let profile = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/awl-web-q6-profile");
        let web = AwlWeb::start(profile, 0).unwrap();
        let h = web.handle();
        h.send(Command::Search("weather in lagos".into()));
        let until = std::time::Instant::now() + std::time::Duration::from_secs(180);
        let mut checked = false;
        let mut result = None;
        while result.is_none() && std::time::Instant::now() < until {
            for r in h.take_found() {
                let v: serde_json::Value = serde_json::from_str(&r).unwrap();
                if v["kind"] != "web" {
                    continue;
                }
                if v["error"] == awl_core::browse::GOOGLE_CHECK && !checked {
                    println!("q8 Google asked for its check: pass it in the Awl Web window");
                    checked = true;
                    h.send(Command::Check);
                } else {
                    result = Some(v);
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        drop(web);
        let v = result.expect("a web reply");
        println!(
            "q8 checked={checked} results={} overview={} error={}",
            v["results"].as_array().map_or(0, |a| a.len()),
            !v["overview"].is_null(),
            v["error"]
        );
        assert!(v["results"].as_array().is_some_and(|a| !a.is_empty()), "web results: {v}");
    }
    /// AWL_147 Q6 (run on demand: starts WebView2 and searches the web):
    /// Google results and Bing images come back for a plain query.
    #[test]
    #[ignore]
    fn q6_quick_browse_searches() {
        // A kept profile (cookies), like Awl Web's own: fresh profiles get
        // Google's check page more often.
        let profile = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/awl-web-q6-profile");
        let web = AwlWeb::start(profile.clone(), 0).unwrap();
        let h = web.handle();
        let query = std::env::var("AWL_Q6_QUERY").unwrap_or_else(|_| "rust programming language".into());
        h.send(Command::Search(query.clone()));
        let until = std::time::Instant::now() + std::time::Duration::from_secs(40);
        let mut got: Vec<serde_json::Value> = Vec::new();
        let both = |g: &Vec<serde_json::Value>| {
            g.iter().any(|v| v["kind"] == "web") && g.iter().any(|v| v["kind"] == "images")
        };
        while !both(&got) && std::time::Instant::now() < until {
            for r in h.take_found() {
                got.push(serde_json::from_str(&r).unwrap());
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        drop(web);
        for g in &got {
            println!("q6 got {}", g.to_string().chars().take(2500).collect::<String>());
        }
        let web = got.iter().find(|v| v["kind"] == "web").expect("a web reply");
        let images = got.iter().find(|v| v["kind"] == "images").expect("an images reply");
        assert_eq!(web["q"], query.as_str());
        println!(
            "q6 web results={} overview={} error={} images={} error={}",
            web["results"].as_array().map_or(0, |a| a.len()),
            !web["overview"].is_null(),
            web["error"],
            images["images"].as_array().map_or(0, |a| a.len()),
            images["error"]
        );
        assert!(web["results"].as_array().is_some_and(|a| !a.is_empty()), "web results: {web}");
        assert!(images["images"].as_array().is_some_and(|a| !a.is_empty()), "images");
    }
}
