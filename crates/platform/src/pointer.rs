use std::sync::Mutex;
use windows::Win32::{
    Foundation::*,
    System::Threading::GetCurrentThreadId,
    UI::{
        Input::{
            GetCurrentInputMessageSource, IMDT_MOUSE, IMO_HARDWARE, INPUT_MESSAGE_SOURCE,
            KeyboardAndMouse::*,
        },
        WindowsAndMessaging::*,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Down,
    Move,
    Hover,
    Leave,
    Up,
    Cancel,
}

#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub hwnd: usize,
    pub x: i32,
    pub y: i32,
    pub kind: Kind,
}

static EVENTS: Mutex<Vec<Event>> = Mutex::new(Vec::new());
static PREVIOUS: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());
pub const WAKE: u32 = WM_APP + 44;
const ESCAPE_ID: i32 = 0x4158;
const DWELL_ID: usize = 0x4157;

/// A single native wake at the dwell deadline; never schedules animation frames.
pub fn dwell(hwnd: HWND, milliseconds: Option<u32>) {
    unsafe extern "system" fn elapsed(hwnd: HWND, _: u32, _: usize, _: u32) {
        unsafe {
            let _ = KillTimer(Some(hwnd), DWELL_ID);
            let _ = PostMessageW(Some(hwnd), WAKE, WPARAM(0), LPARAM(0));
        }
    }
    unsafe {
        let _ = KillTimer(Some(hwnd), DWELL_ID);
        if let Some(ms) = milliseconds {
            SetTimer(Some(hwnd), DWELL_ID, ms.max(1), Some(elapsed));
        }
    }
}
// WM_MOUSELEAVE, verified against the installed Windows SDK WinUser.h.
// The windows crate exports this constant under a feature we do not enable.
const MOUSE_LEAVE_MESSAGE: u32 = 0x02A3;

fn message_kind(message: u32, wparam: WPARAM, captured: bool) -> Option<Kind> {
    Some(match message {
        WM_LBUTTONDOWN => Kind::Down,
        WM_MOUSEMOVE if captured => Kind::Move,
        WM_MOUSEMOVE => Kind::Hover,
        MOUSE_LEAVE_MESSAGE => Kind::Leave,
        WM_LBUTTONUP => Kind::Up,
        WM_CAPTURECHANGED | WM_CANCELMODE => Kind::Cancel,
        WM_KEYDOWN if wparam.0 == VK_ESCAPE.0 as usize => Kind::Cancel,
        WM_HOTKEY if wparam.0 == ESCAPE_ID as usize => Kind::Cancel,
        _ => return None,
    })
}

/// AWL_145: a wheel turn over an overlay: (window, client x, client y,
/// notches; up is positive).
pub type Wheel = (usize, i32, i32, f32);
static WHEELS: Mutex<Vec<Wheel>> = Mutex::new(Vec::new());
/// Record a WM_MOUSEWHEEL (its point is on the screen).
pub fn wheel(hwnd: HWND, wparam: WPARAM, lparam: LPARAM) {
    let mut p = POINT {
        x: lparam.0 as i16 as i32,
        y: (lparam.0 >> 16) as i16 as i32,
    };
    unsafe {
        let _ = windows::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut p);
    }
    let notches = f32::from((wparam.0 >> 16) as u16 as i16) / 120.;
    if let Ok(mut w) = WHEELS.lock() {
        if w.len() < 64 {
            w.push((hwnd.0 as usize, p.x, p.y, notches));
        }
    }
    unsafe {
        let _ = PostThreadMessageW(GetCurrentThreadId(), WAKE, WPARAM(0), LPARAM(0));
    }
}
pub fn take_wheels() -> Vec<Wheel> {
    WHEELS.lock().map(|mut w| std::mem::take(&mut *w)).unwrap_or_default()
}
pub fn take() -> Vec<Event> {
    EVENTS
        .lock()
        .map(|mut events| std::mem::take(&mut *events))
        .unwrap_or_default()
}
pub fn position() -> Option<[i32; 2]> {
    let mut p = POINT::default();
    unsafe {
        GetCursorPos(&mut p).ok()?;
    }
    Some([p.x, p.y])
}

pub fn record(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) {
    let Some(kind) = message_kind(
        message,
        wparam,
        message == WM_MOUSEMOVE && unsafe { GetCapture() } == hwnd,
    ) else {
        return;
    };
    if matches!(kind, Kind::Down | Kind::Move | Kind::Hover | Kind::Up) {
        let mut source = INPUT_MESSAGE_SOURCE::default();
        if unsafe { GetCurrentInputMessageSource(&mut source) }.is_err()
            || source.originId != IMO_HARDWARE
            || source.deviceType != IMDT_MOUSE
        {
            return;
        }
    }
    if matches!(kind, Kind::Hover | Kind::Down) {
        // One native leave notification, not cursor polling. Re-arming is
        // idempotent while the pointer remains over this window.
        let mut track = TRACKMOUSEEVENT {
            cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_LEAVE,
            hwndTrack: hwnd,
            ..Default::default()
        };
        unsafe {
            let _ = TrackMouseEvent(&mut track);
        }
    }
    if let Ok(mut events) = EVENTS.lock() {
        let event = Event {
            hwnd: hwnd.0 as usize,
            x: lparam.0 as u16 as i16 as i32,
            y: (lparam.0 >> 16) as u16 as i16 as i32,
            kind,
        };
        if events.len() == 128 {
            events.clear();
            events.push(Event {
                kind: Kind::Cancel,
                ..event
            });
        } else if matches!(kind, Kind::Move | Kind::Hover)
            && events.last().is_some_and(|last| {
                last.hwnd == event.hwnd
                    && std::mem::discriminant(&last.kind) == std::mem::discriminant(&kind)
            })
        {
            *events.last_mut().unwrap() = event;
        } else {
            events.push(event);
        }
    }
    // Capture loss can be sent synchronously while rebuilding a scene.
    // Wake the event loop even when no subsequent mouse message can arrive.
    unsafe {
        let _ = PostThreadMessageW(GetCurrentThreadId(), WAKE, WPARAM(0), LPARAM(0));
    }
}

pub fn owns_capture(hwnd: usize) -> bool {
    unsafe { GetCapture().0 as usize == hwnd }
}

#[cfg(test)]
mod routing_tests {
    use super::*;
    #[test]
    fn hover_and_leave_do_not_swallow_release_cancel_or_other_messages() {
        assert_eq!(
            message_kind(WM_MOUSEMOVE, WPARAM(0), false),
            Some(Kind::Hover)
        );
        assert_eq!(
            message_kind(WM_MOUSEMOVE, WPARAM(0), true),
            Some(Kind::Move)
        );
        assert_eq!(
            message_kind(MOUSE_LEAVE_MESSAGE, WPARAM(0), false),
            Some(Kind::Leave)
        );
        assert_eq!(message_kind(WM_LBUTTONUP, WPARAM(0), false), Some(Kind::Up));
        assert_eq!(
            message_kind(WM_CAPTURECHANGED, WPARAM(0), false),
            Some(Kind::Cancel)
        );
        assert_eq!(
            message_kind(WM_KEYDOWN, WPARAM(VK_ESCAPE.0 as usize), false),
            Some(Kind::Cancel)
        );
        assert_eq!(message_kind(WM_PAINT, WPARAM(0), false), None);
        assert_eq!(message_kind(WM_CREATE, WPARAM(0), false), None);
    }
}

pub fn capture(hwnd: usize, foreground: bool) -> bool {
    let hwnd = HWND(hwnd as *mut _);
    unsafe {
        // A queued press may outlive the physical button. Check once on the
        // press event so a fast release cannot leave a stale capture.
        let button = if GetSystemMetrics(SM_SWAPBUTTON) != 0 {
            VK_RBUTTON
        } else {
            VK_LBUTTON
        };
        if GetAsyncKeyState(button.0 as i32) >= 0 {
            return false;
        }
        if foreground {
            let previous = GetForegroundWindow();
            if !SetForegroundWindow(hwnd).as_bool() {
                return false;
            }
            if previous != hwnd {
                if let Ok(mut saved) = PREVIOUS.lock() {
                    saved.retain(|(window, _)| *window != hwnd.0 as usize);
                    saved.push((hwnd.0 as usize, previous.0 as usize));
                }
            }
            let _ = SetFocus(Some(hwnd));
        }
        // The hotkey lets Escape cancel even before the overlay has focus.
        if foreground {
            let _ = UnregisterHotKey(Some(hwnd), ESCAPE_ID);
        }
        if RegisterHotKey(Some(hwnd), ESCAPE_ID, MOD_NOREPEAT, VK_ESCAPE.0 as u32).is_err() {
            return false;
        }
        SetCapture(hwnd);
        GetCapture() == hwnd
    }
}

pub fn release(hwnd: usize) {
    let hwnd = HWND(hwnd as *mut _);
    let previous = PREVIOUS.lock().ok().and_then(|mut saved| {
        saved
            .iter()
            .position(|(window, _)| *window == hwnd.0 as usize)
            .map(|index| saved.remove(index).1)
    });
    unsafe {
        let _ = UnregisterHotKey(Some(hwnd), ESCAPE_ID);
        if GetCapture() == hwnd {
            let _ = ReleaseCapture();
        }
        if GetForegroundWindow() == hwnd {
            if let Some(previous) = previous {
                let previous = HWND(previous as *mut _);
                if IsWindow(Some(previous)).as_bool() {
                    let _ = SetForegroundWindow(previous);
                }
            }
        }
    }
}

pub fn click_interval_seconds() -> f64 {
    unsafe { GetDoubleClickTime() as f64 / 1000. }
}
