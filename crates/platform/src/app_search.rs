//! Process-lifetime Windows-key interception and focused native text input.
use awl_core::app_search::{BareWin, TapRoute};
use std::cell::Cell;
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
pub enum Event {
    Toggle,
    Shortcut,
    Char(usize, u16),
    Key(usize, u16, bool),
    Close(usize),
    Focused(usize, usize, bool),
    FocusLost(usize, usize),
    Scroll(usize, i32, i32, i16),
    /// Print Screen opens Awl Capture (AWL_CAPTURE_SCREENSHOTS.md).
    Capture,
}
static EVENTS: Mutex<Vec<Event>> = Mutex::new(Vec::new());
thread_local! { static ROUTER: Cell<Option<BareWin>> = const { Cell::new(None) }; }
static HOOK: AtomicUsize = AtomicUsize::new(0);
// One atomic snapshot: bit 0 toggles, bit 1 first closes. A chord cancels
// older taps; a later tap after a chord opens from the closed state.
static CONTROL: AtomicU32 = AtomicU32::new(0);
static FORWARDED_WIN: AtomicU32 = AtomicU32::new(0);
static OWNER: AtomicU32 = AtomicU32::new(0);
static ACTIVE: AtomicUsize = AtomicUsize::new(0);
static PREVIOUS: AtomicUsize = AtomicUsize::new(0);
static SESSION: AtomicUsize = AtomicUsize::new(0);
static VERIFY_PENDING: AtomicBool = AtomicBool::new(false);
static ARMED: AtomicBool = AtomicBool::new(false);
/// Print Screen opens Awl Capture while set (the Config switch).
static PRINT_SCREEN: AtomicBool = AtomicBool::new(false);
/// Turn the Print Screen takeover on or off (needs the hook to be running).
pub fn set_print_screen(on: bool) {
    PRINT_SCREEN.store(on, Ordering::Release);
}
/// Awl Runner has Space, Up and Down while set (AWL_RUNNER.md G6).
static GAME: AtomicBool = AtomicBool::new(false);
static GAME_JUMPS: AtomicU32 = AtomicU32::new(0);
static GAME_JUMP_HELD: AtomicBool = AtomicBool::new(false);
static GAME_DUCK: AtomicBool = AtomicBool::new(false);
/// Give the game its keys, or hand them back (then nothing is held).
pub fn set_game_keys(on: bool) {
    if GAME.swap(on, Ordering::AcqRel) && !on {
        GAME_JUMPS.store(0, Ordering::Release);
        GAME_JUMP_HELD.store(false, Ordering::Release);
        GAME_DUCK.store(false, Ordering::Release);
    }
}
/// Jump presses since the last call, and whether Down is held.
pub fn take_game_keys() -> (u32, bool) {
    (
        GAME_JUMPS.swap(0, Ordering::AcqRel),
        GAME_DUCK.load(Ordering::Acquire),
    )
}
/// AWL_146: Awl Snake has the plain arrows and Space while set; its key
/// presses (in order) since the last take.
static SNAKE: AtomicBool = AtomicBool::new(false);
static SNAKE_KEYS: std::sync::Mutex<Vec<awl_core::snake::Key>> = std::sync::Mutex::new(Vec::new());
pub fn set_snake_keys(on: bool) {
    if SNAKE.swap(on, Ordering::AcqRel) && !on {
        if let Ok(mut k) = SNAKE_KEYS.lock() {
            k.clear();
        }
    }
}
pub fn take_snake_keys() -> Vec<awl_core::snake::Key> {
    SNAKE_KEYS.lock().map(|mut k| std::mem::take(&mut *k)).unwrap_or_default()
}
/// AWL_155: a game-maker game takes the keys its rules use (a bit per
/// `game_maker::KEYS` index): presses in order, and the keys held.
static CUSTOM: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static CUSTOM_HELD: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static CUSTOM_PRESSES: std::sync::Mutex<Vec<u8>> = std::sync::Mutex::new(Vec::new());
/// The open game's key mask (0: none open; nothing is held then).
pub fn set_custom_keys(mask: u64) {
    if CUSTOM.swap(mask, Ordering::AcqRel) != mask {
        CUSTOM_HELD.store(0, Ordering::Release);
        if let Ok(mut k) = CUSTOM_PRESSES.lock() {
            k.clear();
        }
    }
}
/// Key presses since the last call, and the keys held now.
pub fn take_custom_keys() -> (Vec<u8>, u64) {
    (
        CUSTOM_PRESSES.lock().map(|mut k| std::mem::take(&mut *k)).unwrap_or_default(),
        CUSTOM_HELD.load(Ordering::Acquire),
    )
}
const FOCUS_REQUEST: u32 = WM_APP + 63;
const EDGE_DEADLINE: usize = 0x4159;
/// Dedicated one-shot search deadline, separate from hover/status dwell.
pub fn edge_deadline(hwnd: HWND, milliseconds: Option<u32>) -> bool {
    unsafe extern "system" fn elapsed(hwnd: HWND, _: u32, _: usize, _: u32) {
        unsafe {
            let _ = KillTimer(Some(hwnd), EDGE_DEADLINE);
            let _ = PostMessageW(Some(hwnd), crate::pointer::WAKE, WPARAM(0), LPARAM(0));
        }
    }
    unsafe {
        let _ = KillTimer(Some(hwnd), EDGE_DEADLINE);
        milliseconds
            .is_none_or(|ms| SetTimer(Some(hwnd), EDGE_DEADLINE, ms.max(1), Some(elapsed)) != 0)
    }
}
fn queue(event: Event) {
    let mut q = EVENTS.lock().unwrap_or_else(|e| e.into_inner());
    if q.len() < 1024 || matches!(&event, Event::Close(..)) {
        q.push(event);
    }
    drop(q);
    crate::wallpaper::wake(OWNER.load(Ordering::Relaxed));
}
pub fn take() -> Vec<Event> {
    let mut events = std::mem::take(&mut *EVENTS.lock().unwrap_or_else(|e| e.into_inner()));
    let control = CONTROL.swap(0, Ordering::AcqRel);
    if control & 2 != 0 {
        events.push(Event::Shortcut);
    }
    if control & 4 != 0 {
        events.push(Event::Capture);
    }
    if control & 1 != 0 {
        events.push(Event::Toggle);
    }
    events
}
pub fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed) != 0
}
/// The overlay (hwnd as usize) holding native typing, 0 when none.
pub fn active_id() -> usize {
    ACTIVE.load(Ordering::Relaxed)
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
        // Owner decision 2026-12-01: search always takes the keyboard. When
        // another process owns the foreground, Windows refuses the request
        // above; briefly share that thread's input state, take foreground and
        // focus, then detach. Closing returns foreground to that app.
        let foreground = GetForegroundWindow();
        if foreground != hwnd && !foreground.0.is_null() {
            let theirs = GetWindowThreadProcessId(foreground, None);
            let ours = GetCurrentThreadId();
            if theirs != 0 && theirs != ours {
                let attached =
                    windows::Win32::System::Threading::AttachThreadInput(ours, theirs, true)
                        .as_bool();
                let _ = BringWindowToTop(hwnd);
                let _ = SetForegroundWindow(hwnd);
                if attached {
                    let _ =
                        windows::Win32::System::Threading::AttachThreadInput(ours, theirs, false);
                }
            }
        }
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
    if msg == WM_ENDSESSION && w.0 != 0 {
        emergency_unhook();
        end();
    }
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
            if w.0 == VK_ESCAPE.0 as usize {
                // Release native typing/capture immediately, even before the
                // controller processes its queued close and animation update.
                end();
            }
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
fn key_input(vk: u16, up: bool, extended: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                dwFlags: (if up {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS(0)
                }) | (if extended {
                    KEYEVENTF_EXTENDEDKEY
                } else {
                    KEYBD_EVENT_FLAGS(0)
                }),
                ..Default::default()
            },
        },
    }
}
/// Lock-free best effort for shutdown/panic. Never prints panic/key/query data.
pub fn emergency_unhook() {
    ARMED.store(false, Ordering::Release);
    let hook = HOOK.swap(0, Ordering::AcqRel);
    if hook != 0 {
        unsafe {
            let _ = UnhookWindowsHookEx(HHOOK(hook as *mut _));
        }
    }
}
fn release_forwarded_win() {
    let mask = FORWARDED_WIN.swap(0, Ordering::AcqRel);
    for (bit, vk) in [(1, 0x5b), (2, 0x5c)] {
        if mask & bit != 0 {
            unsafe {
                SendInput(
                    &[key_input(vk, true, true)],
                    std::mem::size_of::<INPUT>() as i32,
                );
            }
        }
    }
}
fn control_wake() {
    crate::wallpaper::wake(OWNER.load(Ordering::Relaxed));
}
unsafe extern "system" fn keyboard(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    let custom = CUSTOM.load(Ordering::Acquire);
    if code == HC_ACTION as i32 && custom != 0 {
        let event = unsafe { &*(l.0 as *const KBDLLHOOKSTRUCT) };
        let down = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        let vk = event.vkCode as u16;
        if down {
            let modified = unsafe {
                [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
                    .iter()
                    .any(|k| GetAsyncKeyState(k.0 as i32) < 0)
            };
            let injected = event.flags.contains(LLKHF_INJECTED);
            if let Some(k) = awl_core::game_maker::key_route(vk, custom, injected, modified) {
                let bit = 1u64 << k;
                // One press per press (key repeat is not another).
                if CUSTOM_HELD.fetch_or(bit, Ordering::AcqRel) & bit == 0 {
                    if let Ok(mut q) = CUSTOM_PRESSES.try_lock() {
                        if q.len() < 16 {
                            q.push(k);
                        }
                    }
                }
                control_wake();
                return LRESULT(1);
            }
        } else if let Some(k) = awl_core::game_maker::key_route(vk, custom, false, false) {
            // A release always lets go, even with a modifier down.
            let bit = 1u64 << k;
            if CUSTOM_HELD.fetch_and(!bit, Ordering::AcqRel) & bit != 0 {
                control_wake();
                return LRESULT(1);
            }
        }
    }
    if code == HC_ACTION as i32 && SNAKE.load(Ordering::Acquire) {
        let event = unsafe { &*(l.0 as *const KBDLLHOOKSTRUCT) };
        let down = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        let modified = unsafe {
            [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
                .iter()
                .any(|k| GetAsyncKeyState(k.0 as i32) < 0)
        };
        if let Some(key) = awl_core::snake::key_route(
            event.vkCode as u16,
            true,
            event.flags.contains(LLKHF_INJECTED),
            modified,
        ) {
            if down {
                if let Ok(mut k) = SNAKE_KEYS.try_lock() {
                    if k.len() < 16 {
                        k.push(key);
                    }
                }
                control_wake();
            }
            return LRESULT(1);
        }
    }
    if code == HC_ACTION as i32 && GAME.load(Ordering::Acquire) {
        let event = unsafe { &*(l.0 as *const KBDLLHOOKSTRUCT) };
        let down = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        let modified = unsafe {
            [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
                .iter()
                .any(|k| GetAsyncKeyState(k.0 as i32) < 0)
        };
        if let Some(key) = awl_core::runner::key_route(
            event.vkCode as u16,
            true,
            event.flags.contains(LLKHF_INJECTED),
            modified,
        ) {
            match key {
                awl_core::runner::Key::Jump => {
                    // One jump per press (key repeat does not jump again).
                    if down && !GAME_JUMP_HELD.swap(true, Ordering::AcqRel) {
                        GAME_JUMPS.fetch_add(1, Ordering::AcqRel);
                    } else if !down {
                        GAME_JUMP_HELD.store(false, Ordering::Release);
                    }
                }
                awl_core::runner::Key::Duck => GAME_DUCK.store(down, Ordering::Release),
            }
            control_wake();
            return LRESULT(1);
        }
    }
    if code == HC_ACTION as i32 {
        let event = unsafe { &*(l.0 as *const KBDLLHOOKSTRUCT) };
        let down = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        let modified = || unsafe {
            [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
                .iter()
                .any(|k| GetAsyncKeyState(k.0 as i32) < 0)
        };
        match awl_core::capture::print_screen_route(
            event.vkCode as u16,
            down,
            event.flags.contains(LLKHF_INJECTED),
            PRINT_SCREEN.load(Ordering::Acquire),
            modified,
        ) {
            awl_core::capture::KeyRoute::Pass => {}
            awl_core::capture::KeyRoute::Block => return LRESULT(1),
            awl_core::capture::KeyRoute::Open => {
                CONTROL.fetch_or(4, Ordering::Release);
                control_wake();
                return LRESULT(1);
            }
        }
    }
    if code == HC_ACTION as i32 && ARMED.load(Ordering::Acquire) {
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
                let route = ROUTER.with(|slot| {
                    let Some(mut router) = slot.get() else {
                        return TapRoute::Pass;
                    };
                    let route = router.event(event.vkCode as u16, down, modified);
                    slot.set(Some(router));
                    route
                });
                if up {
                    let bit = match event.vkCode {
                        0x5b => 1,
                        0x5c => 2,
                        _ => 0,
                    };
                    FORWARDED_WIN.fetch_and(!bit, Ordering::Relaxed);
                }
                match route {
                    TapRoute::Pass => {}
                    TapRoute::Block => return LRESULT(1),
                    TapRoute::Toggle => {
                        CONTROL.fetch_xor(1, Ordering::Release);
                        control_wake();
                        return LRESULT(1);
                    }
                    TapRoute::Forward(win, first) => {
                        // Owner-approved sole forwarding exception: fixed stack batch.
                        // Subsequent repeats, releases and all other keys pass natively.
                        CONTROL.store(2, Ordering::Release);
                        control_wake();
                        let inputs = [
                            key_input(win, false, true),
                            key_input(first, false, event.flags.contains(LLKHF_EXTENDED)),
                        ];
                        let inserted =
                            unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
                        if inserted == 2 {
                            let mask = (if win == 0x5b { 1 } else { 2 })
                                | match first {
                                    0x5b => 1,
                                    0x5c => 2,
                                    _ => 0,
                                };
                            FORWARDED_WIN.fetch_or(mask, Ordering::Relaxed);
                            return LRESULT(1);
                        }
                        // UIPI/partial insertion: fail through; never swallow ordinary
                        // typing or keep replaying. Release only the inserted Win-down.
                        if inserted == 1 {
                            unsafe {
                                SendInput(
                                    &[key_input(win, true, true)],
                                    std::mem::size_of::<INPUT>() as i32,
                                );
                            }
                        }
                        ARMED.store(false, Ordering::Release);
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
        ARMED.store(armed, Ordering::Relaxed);
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        let thread = std::thread::spawn(move || unsafe {
            ROUTER.with(|slot| slot.set(Some(BareWin::default())));
            let hook = GetModuleHandleW(None)
                .and_then(|m| SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), Some(m.into()), 0));
            match hook {
                Ok(hook) => {
                    HOOK.store(hook.0 as usize, Ordering::Release);
                    let mut queued = MSG::default();
                    let _ = PeekMessageW(&mut queued, None, 0, 0, PM_NOREMOVE);
                    let _ = tx.send(Ok(GetCurrentThreadId()));
                    let mut msg = MSG::default();
                    while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                    emergency_unhook();
                    ROUTER.with(|slot| slot.set(None));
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
                ROUTER.with(|slot| slot.set(None));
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
    #[ignore = "native cross-process focus: generated fixture process owns foreground; set AWL_CLOSE_FIXTURE"]
    fn native_search_takes_focus_from_another_process() {
        let _a = crate::Apartment::new().unwrap();
        crate::register_class().unwrap();
        let _input = Input::new(false).unwrap();
        let exe = std::env::var_os("AWL_CLOSE_FIXTURE").expect("generated fixture required");
        struct Child(std::process::Child);
        impl Drop for Child {
            fn drop(&mut self) {
                let _ = self.0.kill();
            }
        }
        let child = Child(
            std::process::Command::new(exe)
                .arg("normal")
                .spawn()
                .unwrap(),
        );
        let pid = child.0.id();
        let owner = || unsafe {
            let mut p = 0u32;
            GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut p));
            p
        };
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while owner() != pid {
            assert!(
                std::time::Instant::now() < deadline,
                "fixture never became foreground"
            );
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let fixture = unsafe { GetForegroundWindow() };
        let b = awl_core::Rect {
            x: 0,
            y: 0,
            width: 640,
            height: 480,
        };
        let overlay = crate::Overlay::new(crate::Monitor {
            name: "Awl synthetic cross-process focus".into(),
            bounds: b,
            work: b,
        })
        .unwrap();
        for round in 0..3 {
            let ready = begin(overlay.hwnd);
            assert!(
                ready && focused(overlay.hwnd.0 as usize),
                "round {round}: search did not take keyboard focus from another process"
            );
            end();
            assert_eq!(
                unsafe { GetForegroundWindow() },
                fixture,
                "round {round}: closing returns focus to the previous app"
            );
        }
        println!("CROSS_PROCESS_FOCUS rounds=3 focused=true restored=true");
    }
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
            assert_ne!(HOOK.load(Ordering::Acquire), 0);
            assert!(!ARMED.load(Ordering::Relaxed));
            drop(input);
            assert_eq!(OWNER.load(Ordering::SeqCst), 0);
            assert_eq!(ACTIVE.load(Ordering::SeqCst), 0);
            assert!(ROUTER.with(|slot| slot.get().is_none()));
            assert_eq!(FORWARDED_WIN.load(Ordering::SeqCst), 0);
            assert_eq!(HOOK.load(Ordering::SeqCst), 0);
        }
        println!("search_hook cycles=3 interception=false clean_teardown=true");
    }
    #[test]
    #[ignore = "armed native hook lifecycle only; no hardware keys generated"]
    fn search_hook_armed_teardown() {
        for _ in 0..3 {
            let input = Input::new(true).unwrap();
            assert_ne!(input.id, 0);
            assert_ne!(HOOK.load(Ordering::Acquire), 0);
            assert!(ARMED.load(Ordering::Acquire));
            drop(input);
            assert_eq!(HOOK.load(Ordering::Acquire), 0);
            assert_eq!(OWNER.load(Ordering::Acquire), 0);
            assert_eq!(FORWARDED_WIN.load(Ordering::Acquire), 0);
            assert_eq!(ACTIVE.load(Ordering::Acquire), 0);
            assert!(!ARMED.load(Ordering::Acquire));
        }
        println!(
            "search_hook cycles=3 armed_install=true hardware_keys_generated=false clean_teardown=true"
        );
    }
    #[test]
    #[ignore = "native quit/shutdown dispatch with synthetic open state; hook unarmed"]
    fn search_quit_shutdown_and_emergency_teardown_unarmed() {
        crate::register_class().unwrap();
        let b = awl_core::Rect {
            x: 0,
            y: 0,
            width: 640,
            height: 480,
        };
        let overlay = crate::Overlay::new(crate::Monitor {
            name: "Awl synthetic shutdown fixture".into(),
            bounds: b,
            work: b,
        })
        .unwrap();
        for scenario in 0..4 {
            let input = Input::new(false).unwrap();
            ACTIVE.store(overlay.hwnd.0 as usize, Ordering::Release);
            assert!(active());
            assert_ne!(HOOK.load(Ordering::Acquire), 0);
            if scenario == 0 {
                unsafe {
                    PostThreadMessageW(
                        GetCurrentThreadId(),
                        WM_HOTKEY,
                        WPARAM(crate::QUIT_ID as usize),
                        LPARAM(0),
                    )
                    .unwrap();
                }
                crate::message_loop_motion(|| panic!("quit must bypass search update")).unwrap();
            } else if scenario == 1 {
                message(overlay.hwnd, WM_ENDSESSION, WPARAM(1), LPARAM(0));
                assert!(!active());
                assert_eq!(HOOK.load(Ordering::Acquire), 0);
            } else if scenario == 2 {
                emergency_unhook(); // Same lock-free cleanup used by main's panic hook.
                assert_eq!(HOOK.load(Ordering::Acquire), 0);
            } else {
                assert!(message(
                    overlay.hwnd,
                    WM_KEYDOWN,
                    WPARAM(VK_ESCAPE.0 as usize),
                    LPARAM(0)
                ));
                assert!(!active());
                assert!(!crate::pointer::owns_capture(overlay.hwnd.0 as usize));
                assert!(take().iter().any(|event| matches!(event, Event::Key(hwnd, key, _) if *hwnd == overlay.hwnd.0 as usize && *key == VK_ESCAPE.0)));
                // Closed search no longer consumes ordinary typing messages.
                assert!(!message(overlay.hwnd, WM_CHAR, WPARAM(0x78), LPARAM(0)));
            }
            drop(input);
            assert_eq!(HOOK.load(Ordering::Acquire), 0);
            assert_eq!(OWNER.load(Ordering::Acquire), 0);
            assert!(!active());
            assert!(!ARMED.load(Ordering::Acquire));
        }
        println!(
            "search_shutdown scenarios=4 interception=false hook_removed=true reinstall=true escape_releases_input=true"
        );
    }
}
impl Drop for Input {
    fn drop(&mut self) {
        emergency_unhook();
        end();
        unsafe {
            let _ = PostThreadMessageW(self.id, WM_QUIT, WPARAM(0), LPARAM(0));
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        release_forwarded_win();
        OWNER.store(0, Ordering::SeqCst);
        ROUTER.with(|slot| slot.set(None));
        CONTROL.store(0, Ordering::Release);
        EVENTS.lock().unwrap().clear();
    }
}

/// Classify the window that now holds the foreground (class name and
/// executable path are read, compared and dropped; nothing is logged).
pub fn foreground() -> awl_core::app_search::Foreground {
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
    };
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return awl_core::app_search::classify_foreground(None);
        }
        let mut class = [0u16; 128];
        let len = GetClassNameW(hwnd, &mut class).max(0) as usize;
        let class = String::from_utf16_lossy(&class[..len]);
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let mut exe = String::new();
        if let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            let mut buffer = vec![0u16; 32768];
            let mut length = buffer.len() as u32;
            if QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_WIN32,
                PWSTR(buffer.as_mut_ptr()),
                &mut length,
            )
            .is_ok()
            {
                exe = String::from_utf16_lossy(&buffer[..length as usize]);
            }
            let _ = CloseHandle(process);
        }
        awl_core::app_search::classify_foreground(Some((&class, &exe)))
    }
}

/// While locked, other processes cannot take the foreground (only works when
/// this process holds it; failures are ignored). Used around a picker-run
/// local wallpaper switch so search keeps the keyboard.
pub fn lock_foreground(lock: bool) {
    unsafe {
        let _ = LockSetForegroundWindow(if lock { LSFW_LOCK } else { LSFW_UNLOCK });
    }
}
