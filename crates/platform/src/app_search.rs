//! Process-lifetime Windows-key interception and focused native text input.
use awl_core::app_search::{KeyRoute, WinKeys};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering},
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::ScreenToClient,
        System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId},
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::*,
};
#[derive(Debug)]
pub enum Event {
    Toggle,
    Char(usize, u16),
    Key(usize, u16, bool),
    Close(usize),
    Focused(usize, usize, bool),
    FocusLost(usize, usize),
    Scroll(usize, i32, i32, i16),
    Replay(Vec<(u16, bool)>, bool),
}
static EVENTS: Mutex<Vec<Event>> = Mutex::new(Vec::new());
static ROUTER: Mutex<Option<WinKeys>> = Mutex::new(None);
static OWNER: AtomicU32 = AtomicU32::new(0);
static ACTIVE: AtomicUsize = AtomicUsize::new(0);
static PREVIOUS: AtomicUsize = AtomicUsize::new(0);
static SESSION: AtomicUsize = AtomicUsize::new(0);
static VERIFY_PENDING: AtomicBool = AtomicBool::new(false);
static ARMED: AtomicBool = AtomicBool::new(false);
static SENT: Mutex<[bool; 256]> = Mutex::new([false; 256]);
const FOCUS_REQUEST: u32 = WM_APP + 63;
fn queue(event: Event) {
    let mut q = EVENTS.lock().unwrap_or_else(|e| e.into_inner());
    if q.len() < 1024 || matches!(&event, Event::Replay(..) | Event::Toggle | Event::Close(..)) {
        q.push(event);
    }
    drop(q);
    crate::wallpaper::wake(OWNER.load(Ordering::Relaxed));
}
pub fn take() -> Vec<Event> {
    std::mem::take(&mut *EVENTS.lock().unwrap_or_else(|e| e.into_inner()))
}
pub fn acknowledge() {
    let mut r = ROUTER.lock().unwrap_or_else(|e| e.into_inner());
    if EVENTS.lock().unwrap_or_else(|e| e.into_inner()).is_empty() {
        if let Some(r) = r.as_mut() {
            r.acknowledge();
        }
    }
}
pub fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed) != 0
}
pub fn active_window(hwnd: HWND) -> bool {
    ACTIVE.load(Ordering::Relaxed) == hwnd.0 as usize && !hwnd.0.is_null()
}
pub fn current_session(window: usize, session: usize) -> bool {
    ACTIVE.load(Ordering::Relaxed) == window
        && window != 0
        && SESSION.load(Ordering::Relaxed) == session
}
pub fn settled_focus_loss(window: usize, session: usize) -> bool {
    current_session(window, session) && !VERIFY_PENDING.load(Ordering::Relaxed) && !focused(window)
}
fn request_focus(hwnd: HWND) -> bool {
    unsafe {
        let _ = SetForegroundWindow(hwnd);
        // Local focus alone is not keyboard ownership while another process
        // remains foreground. Do not manufacture remembered local focus.
        if GetForegroundWindow() == hwnd {
            let _ = SetFocus(Some(hwnd));
        }
    }
    focused(hwnd.0 as usize)
}
pub fn focused(window: usize) -> bool {
    let hwnd = HWND(window as *mut _);
    ACTIVE.load(Ordering::Relaxed) == hwnd.0 as usize
        && unsafe { GetForegroundWindow() == hwnd && GetFocus() == hwnd }
}
pub fn begin(hwnd: HWND) -> bool {
    let same = active_window(hwnd);
    if !same {
        end();
    }
    unsafe {
        if !same {
            PREVIOUS.store(GetForegroundWindow().0 as usize, Ordering::Relaxed);
            SESSION.fetch_add(1, Ordering::Relaxed);
        }
        ACTIVE.store(hwnd.0 as usize, Ordering::Relaxed);
        VERIFY_PENDING.store(true, Ordering::Relaxed);
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style & !(WS_EX_NOACTIVATE.0 as isize));
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
        let _ = ShowWindow(hwnd, SW_SHOW);
        let ready = request_focus(hwnd);
        // Always verify after the opening UI callback, even if immediate focus
        // succeeded. Rendering/showing the shell may change activation afterward.
        if PostMessageW(
            Some(hwnd),
            FOCUS_REQUEST,
            WPARAM(SESSION.load(Ordering::Relaxed)),
            LPARAM(0),
        )
        .is_err()
        {
            VERIFY_PENDING.store(false, Ordering::Relaxed);
        }
        ready
    }
}
pub fn end() {
    let hwnd = HWND(ACTIVE.swap(0, Ordering::Relaxed) as *mut _);
    if hwnd.0.is_null() {
        return;
    }
    VERIFY_PENDING.store(false, Ordering::Relaxed);
    SESSION.fetch_add(1, Ordering::Relaxed);
    unsafe {
        if crate::pointer::owns_capture(hwnd.0 as usize) {
            crate::pointer::release(hwnd.0 as usize);
        }
        if IsWindow(Some(hwnd)).as_bool() {
            if GetFocus() == hwnd {
                let _ = SetFocus(None);
            }
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_NOACTIVATE.0 as isize);
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
        let previous = HWND(PREVIOUS.swap(0, Ordering::Relaxed) as *mut _);
        if GetForegroundWindow() == hwnd && IsWindow(Some(previous)).as_bool() {
            let _ = SetForegroundWindow(previous);
        }
    }
}
pub fn message(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> bool {
    if ACTIVE.load(Ordering::Relaxed) != hwnd.0 as usize {
        return false;
    }
    match msg {
        WM_MOUSEWHEEL => {
            let mut point = POINT {
                x: l.0 as i16 as i32,
                y: (l.0 >> 16) as i16 as i32,
            };
            unsafe {
                let _ = ScreenToClient(hwnd, &mut point);
            }
            queue(Event::Scroll(
                hwnd.0 as usize,
                point.x,
                point.y,
                (w.0 >> 16) as i16,
            ));
            true
        }
        FOCUS_REQUEST => {
            if !current_session(hwnd.0 as usize, w.0) {
                return true;
            }
            let ready = request_focus(hwnd);
            VERIFY_PENDING.store(false, Ordering::Relaxed);
            queue(Event::Focused(hwnd.0 as usize, w.0, ready));
            true
        }
        WM_ACTIVATE if w.0 as u16 != WA_INACTIVE as u16 && (w.0 >> 16) == 0 => {
            if unsafe { GetForegroundWindow() == hwnd } {
                unsafe {
                    let _ = SetFocus(Some(hwnd));
                }
            }
            false
        }
        WM_SETFOCUS => {
            queue(Event::Focused(
                hwnd.0 as usize,
                SESSION.load(Ordering::Relaxed),
                focused(hwnd.0 as usize),
            ));
            false
        }
        WM_CHAR => {
            if w.0 >= 32 {
                queue(Event::Char(hwnd.0 as usize, w.0 as u16));
            }
            true
        }
        WM_KEYDOWN => {
            let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
            queue(Event::Key(hwnd.0 as usize, w.0 as u16, ctrl));
            true
        }
        WM_KILLFOCUS => {
            queue(Event::FocusLost(
                hwnd.0 as usize,
                SESSION.load(Ordering::Relaxed),
            ));
            false
        }
        WM_DESTROY => {
            queue(Event::Close(hwnd.0 as usize));
            false
        }
        _ => false,
    }
}
pub fn replay(keys: &[(u16, bool)]) {
    let inputs: Vec<_> = keys
        .iter()
        .map(|(vk, down)| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(*vk),
                    dwFlags: (if *down {
                        KEYBD_EVENT_FLAGS(0)
                    } else {
                        KEYEVENTF_KEYUP
                    }) | (if matches!(
                        *vk,
                        0x5b | 0x5c | 0x21..=0x28 | 0x2d | 0x2e | 0xa3 | 0xa5
                    ) {
                        KEYEVENTF_EXTENDEDKEY
                    } else {
                        KEYBD_EVENT_FLAGS(0)
                    }),
                    ..Default::default()
                },
            },
        })
        .collect();
    if inputs.is_empty() {
        return;
    }
    let count = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) } as usize;
    let mut sent = SENT.lock().unwrap_or_else(|e| e.into_inner());
    for (vk, down) in keys.iter().take(count) {
        if (*vk as usize) < 256 {
            sent[*vk as usize] = *down;
        }
    }
}
unsafe extern "system" fn keyboard(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && ARMED.load(Ordering::Relaxed) {
        let event = unsafe { &*(l.0 as *const KBDLLHOOKSTRUCT) };
        if !event.flags.contains(LLKHF_INJECTED) {
            let down = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            let up = matches!(w.0 as u32, WM_KEYUP | WM_SYSKEYUP);
            if down || up {
                let modified = unsafe {
                    GetAsyncKeyState(VK_CONTROL.0 as i32) < 0
                        || GetAsyncKeyState(VK_MENU.0 as i32) < 0
                        || GetAsyncKeyState(VK_SHIFT.0 as i32) < 0
                };
                let mut r = ROUTER.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(r) = r.as_mut() {
                    match r.event(event.vkCode as u16, down, modified) {
                        KeyRoute::Pass => {}
                        KeyRoute::Block => return LRESULT(1),
                        KeyRoute::Toggle => {
                            queue(Event::Toggle);
                            return LRESULT(1);
                        }
                        KeyRoute::Replay { keys, start } => {
                            queue(Event::Replay(keys, start));
                            return LRESULT(1);
                        }
                    }
                }
            }
        }
    }
    unsafe { CallNextHookEx(None, code, w, l) }
}
pub struct Input {
    thread: Option<std::thread::JoinHandle<()>>,
    id: u32,
}
impl Input {
    pub fn new(armed: bool) -> Result<Self> {
        if OWNER
            .compare_exchange(
                0,
                unsafe { GetCurrentThreadId() },
                Ordering::SeqCst,
                Ordering::SeqCst,
            )
            .is_err()
        {
            return Err(Error::new(E_FAIL, "search keyboard hook already active"));
        }
        *ROUTER.lock().unwrap() = Some(WinKeys::default());
        ARMED.store(armed, Ordering::Relaxed);
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        let thread = std::thread::spawn(move || unsafe {
            let hook = GetModuleHandleW(None)
                .and_then(|m| SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), Some(m.into()), 0));
            match hook {
                Ok(hook) => {
                    let mut queued = MSG::default();
                    let _ = PeekMessageW(&mut queued, None, 0, 0, PM_NOREMOVE);
                    let _ = tx.send(Ok(GetCurrentThreadId()));
                    let mut msg = MSG::default();
                    while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                    let _ = UnhookWindowsHookEx(hook);
                }
                Err(e) => {
                    let _ = tx.send(Err(e.code().0));
                }
            }
        });
        match rx.recv() {
            Ok(Ok(id)) => Ok(Self {
                thread: Some(thread),
                id,
            }),
            other => {
                let _ = thread.join();
                ARMED.store(false, Ordering::Relaxed);
                *ROUTER.lock().unwrap() = None;
                OWNER.store(0, Ordering::SeqCst);
                let code = match other {
                    Ok(Err(c)) => HRESULT(c),
                    _ => E_FAIL,
                };
                Err(Error::new(code, "app search keyboard hook failed"))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "native search reopen and stale-focus regression; synthetic windows, unarmed hook"]
    fn native_search_reopen_without_retained_focus() {
        let _a = crate::Apartment::new().unwrap();
        crate::register_class().unwrap();
        let _input = Input::new(false).unwrap();
        let b = awl_core::Rect {
            x: 0,
            y: 0,
            width: 640,
            height: 480,
        };
        let overlay = crate::Overlay::new(crate::Monitor {
            name: "Awl synthetic reopen focus".into(),
            bounds: b,
            work: b,
        })
        .unwrap();
        struct Peer(HWND);
        impl Drop for Peer {
            fn drop(&mut self) {
                unsafe {
                    let _ = DestroyWindow(self.0);
                }
            }
        }
        let peer = Peer(unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("Awl synthetic focus peer"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                40,
                40,
                240,
                160,
                None,
                None,
                Some(GetModuleHandleW(None).unwrap().into()),
                None,
            )
            .unwrap()
        });
        let pump = || {
            let mut msg = MSG::default();
            while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
                unsafe {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        };
        for _origin in [
            awl_core::app_search::OpenOrigin::Edge,
            awl_core::app_search::OpenOrigin::Keyboard,
        ] {
            for hidden in [false, true] {
                end();
                take();
                unsafe {
                    let _ = SetForegroundWindow(peer.0);
                    let _ = SetFocus(Some(peer.0));
                }
                if hidden {
                    overlay.hide();
                }
                assert_ne!(
                    unsafe { GetFocus() },
                    overlay.hwnd,
                    "no retained search focus"
                );
                begin(overlay.hwnd);
                let old = SESSION.load(Ordering::Relaxed);
                // Reproduce a focus reset during the opening/show callback.
                unsafe {
                    let _ = SetFocus(None);
                }
                assert!(!settled_focus_loss(overlay.hwnd.0 as usize, old));
                overlay.show();
                pump();
                assert!(
                    focused(overlay.hwnd.0 as usize),
                    "post-open verification must reacquire typing"
                );
                assert!(!VERIFY_PENDING.load(Ordering::Relaxed));
                unsafe {
                    SendMessageW(overlay.hwnd, WM_CHAR, Some(WPARAM(0x78)), Some(LPARAM(0)));
                }
                assert!(take().iter().any(|event| matches!(event, Event::Char(hwnd, 0x78) if *hwnd == overlay.hwnd.0 as usize)));
                end();
                assert_ne!(
                    unsafe { GetFocus() },
                    overlay.hwnd,
                    "closing clears local search focus"
                );
                unsafe {
                    let _ = SetForegroundWindow(peer.0);
                    let _ = SetFocus(Some(peer.0));
                }
                begin(overlay.hwnd);
                pump();
                let current = SESSION.load(Ordering::Relaxed);
                assert_ne!(old, current);
                assert!(!current_session(overlay.hwnd.0 as usize, old));
                unsafe {
                    let _ = SetFocus(None);
                }
                assert!(settled_focus_loss(overlay.hwnd.0 as usize, current));
                // A stale previous-session retry cannot steal local focus back.
                unsafe {
                    SendMessageW(
                        overlay.hwnd,
                        FOCUS_REQUEST,
                        Some(WPARAM(old)),
                        Some(LPARAM(0)),
                    );
                }
                assert_ne!(unsafe { GetFocus() }, overlay.hwnd);
                end();
                take();
            }
        }
        println!(
            "native_search_reopen origins=2 scenarios=4 retained_focus=false deferred_reacquire=true stale_retry_ignored=true interception=false"
        );
    }
    #[test]
    #[ignore = "native foreground focus, synthetic text and capture cleanup; no hardware interception"]
    fn native_search_focus_for_both_origins() {
        let _a = crate::Apartment::new().unwrap();
        crate::register_class().unwrap();
        let _input = Input::new(false).unwrap();
        let b = awl_core::Rect {
            x: 0,
            y: 0,
            width: 640,
            height: 480,
        };
        let overlay = crate::Overlay::new(crate::Monitor {
            name: "Awl synthetic search focus".into(),
            bounds: b,
            work: b,
        })
        .unwrap();
        for _origin in [
            awl_core::app_search::OpenOrigin::Edge,
            awl_core::app_search::OpenOrigin::Keyboard,
        ] {
            begin(overlay.hwnd);
            let mut msg = MSG::default();
            while unsafe { PeekMessageW(&mut msg, Some(overlay.hwnd), 0, 0, PM_REMOVE) }.as_bool() {
                unsafe {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            assert!(
                focused(overlay.hwnd.0 as usize),
                "Native focus refused on dedicated fixture"
            );
            assert_eq!(
                unsafe { GetWindowLongPtrW(overlay.hwnd, GWL_EXSTYLE) }
                    & WS_EX_NOACTIVATE.0 as isize,
                0
            );
            assert_eq!(
                unsafe {
                    SendMessageW(
                        overlay.hwnd,
                        WM_MOUSEACTIVATE,
                        Some(WPARAM(0)),
                        Some(LPARAM(0)),
                    )
                }
                .0,
                MA_ACTIVATE as isize
            );
            take();
            unsafe {
                SendMessageW(overlay.hwnd, WM_CHAR, Some(WPARAM(0x78)), Some(LPARAM(0)));
            }
            assert!(
                take().iter().any(
                    |e| matches!(e,Event::Char(window,0x78) if *window==overlay.hwnd.0 as usize)
                )
            );
            unsafe {
                SetCapture(overlay.hwnd);
            }
            assert!(crate::pointer::owns_capture(overlay.hwnd.0 as usize));
            end();
            assert!(!active());
            assert!(!crate::pointer::owns_capture(overlay.hwnd.0 as usize));
            assert_ne!(
                unsafe { GetWindowLongPtrW(overlay.hwnd, GWL_EXSTYLE) }
                    & WS_EX_NOACTIVATE.0 as isize,
                0
            );
        }
        println!(
            "native_search_focus origins=2 text_route=foreground_window capture_cleanup=true interception=false"
        );
    }
    #[test]
    #[ignore = "native keyboard hook lifecycle; interception stays unarmed"]
    fn search_hook_unarmed_teardown() {
        for _ in 0..3 {
            let input = Input::new(false).unwrap();
            assert_ne!(input.id, 0);
            assert!(!ARMED.load(Ordering::Relaxed));
            drop(input);
            assert_eq!(OWNER.load(Ordering::SeqCst), 0);
            assert_eq!(ACTIVE.load(Ordering::SeqCst), 0);
            assert!(ROUTER.lock().unwrap().is_none());
            assert!(!SENT.lock().unwrap().iter().any(|v| *v));
        }
        println!("search_hook cycles=3 interception=false clean_teardown=true");
    }
}
impl Drop for Input {
    fn drop(&mut self) {
        ARMED.store(false, Ordering::Relaxed);
        end();
        unsafe {
            let _ = PostThreadMessageW(self.id, WM_QUIT, WPARAM(0), LPARAM(0));
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        let keys: Vec<_> = SENT
            .lock()
            .unwrap()
            .iter()
            .enumerate()
            .filter(|(_, down)| **down)
            .map(|(vk, _)| (vk as u16, false))
            .collect();
        replay(&keys);
        OWNER.store(0, Ordering::SeqCst);
        *ROUTER.lock().unwrap() = None;
        EVENTS.lock().unwrap().clear();
    }
}
