//! Windows notification access for the drawer (NOTIFICATION_ACCESS.md).
//!
//! `status` is read-only. `request` runs only on an explicit click: one
//! `RequestAccessAsync` on a short-lived single-threaded worker that pumps
//! messages while it waits (the context the owner's identity spike proved),
//! then one outcome and one wake. No notification contents are read here.
//! Automated tests never call `request`.
use awl_core::system_panel::NotificationAccess;
use std::sync::Mutex;
use windows::{
    UI::Notifications::Management::{
        UserNotificationListener, UserNotificationListenerAccessStatus as Status,
    },
    Win32::{
        Foundation::{APPMODEL_ERROR_NO_PACKAGE, LPARAM, WPARAM},
        Storage::Packaging::Appx::GetCurrentPackageFullName,
        System::Threading::GetCurrentThreadId,
        UI::WindowsAndMessaging::*,
    },
};
#[link(name = "runtimeobject")]
unsafe extern "system" {
    fn RoInitialize(kind: u32) -> windows::core::HRESULT;
    fn RoUninitialize();
}
const DONE: u32 = WM_APP + 23;
/// Longest wait for the Windows consent prompt before giving up.
const REQUEST_SECONDS: u64 = 120;

static OUTCOME: Mutex<Option<NotificationAccess>> = Mutex::new(None);
/// The completed request, if one finished since the last call.
pub fn take() -> Option<NotificationAccess> {
    OUTCOME.lock().unwrap_or_else(|p| p.into_inner()).take()
}
/// Whether this process runs with a package identity.
pub fn has_identity() -> bool {
    let mut len = 0;
    let rc = unsafe { GetCurrentPackageFullName(&mut len, None) };
    rc != APPMODEL_ERROR_NO_PACKAGE
}
pub fn map(status: Option<Status>) -> NotificationAccess {
    match status {
        Some(Status::Allowed) => NotificationAccess::Allowed,
        Some(Status::Denied) => NotificationAccess::Denied,
        Some(Status::Unspecified) => NotificationAccess::Unspecified,
        _ => NotificationAccess::Unavailable,
    }
}
/// Read-only access state. Never prompts.
pub fn status() -> NotificationAccess {
    if !has_identity() {
        return NotificationAccess::NoIdentity;
    }
    map(UserNotificationListener::Current()
        .and_then(|l| l.GetAccessStatus())
        .ok())
}
/// Explicit click only: ask Windows for access. Windows may show a prompt.
pub fn request() {
    let main = unsafe { GetCurrentThreadId() };
    let deliver = move |access| {
        *OUTCOME.lock().unwrap_or_else(|p| p.into_inner()) = Some(access);
        crate::wallpaper::wake(main);
    };
    let spawned = std::thread::Builder::new()
        .name("Awl notification access".into())
        .spawn(move || {
            // RO_INIT_SINGLETHREADED: the request completes on this pumped thread.
            let initialized = unsafe { RoInitialize(0) }.is_ok();
            let access = if initialized {
                ask()
            } else {
                NotificationAccess::Unavailable
            };
            if initialized {
                unsafe { RoUninitialize() };
            }
            deliver(access);
        });
    if spawned.is_err() {
        deliver(NotificationAccess::Unavailable);
    }
}
fn ask() -> NotificationAccess {
    let tid = unsafe { GetCurrentThreadId() };
    // Create this thread's queue before the completion can post to it.
    unsafe {
        let _ = PeekMessageW(&mut MSG::default(), None, 0, 0, PM_NOREMOVE);
    }
    let Ok(listener) = UserNotificationListener::Current() else {
        return NotificationAccess::Unavailable;
    };
    let Ok(request) = listener.RequestAccessAsync() else {
        return NotificationAccess::Unavailable;
    };
    let (tx, rx) = std::sync::mpsc::channel();
    if request
        .when(move |value| {
            let _ = tx.send(value.ok());
            unsafe {
                let _ = PostThreadMessageW(tid, DONE, WPARAM(0), LPARAM(0));
            }
        })
        .is_err()
    {
        let _ = request.Cancel();
        return NotificationAccess::Unavailable;
    }
    // One-shot deadline; the completion message or the timer wakes the pump.
    let timer = unsafe { SetTimer(None, 0, (REQUEST_SECONDS * 1000) as u32, None) };
    let result = loop {
        let mut msg = MSG::default();
        if unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 <= 0 {
            break None;
        }
        if msg.message == WM_TIMER && timer != 0 && msg.wParam.0 == timer {
            let _ = request.Cancel();
            break None;
        }
        if msg.message == DONE {
            break rx.try_recv().ok().flatten();
        }
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    };
    if timer != 0 {
        unsafe {
            let _ = KillTimer(None, timer);
        }
    }
    match result {
        // Confirm with a fresh read, like the spike did.
        Some(_) => map(listener.GetAccessStatus().ok()),
        None => NotificationAccess::Unavailable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// NOTIFICATION_ACCESS.md gate N3: the test process has no identity, so
    /// status is NoIdentity without asking Windows. `request` is never called.
    #[test]
    fn test_process_has_no_identity() {
        assert!(!has_identity());
        assert_eq!(status(), NotificationAccess::NoIdentity);
        assert_eq!(map(Some(Status::Allowed)), NotificationAccess::Allowed);
        assert_eq!(map(Some(Status::Denied)), NotificationAccess::Denied);
        assert_eq!(
            map(Some(Status::Unspecified)),
            NotificationAccess::Unspecified
        );
        assert_eq!(map(None), NotificationAccess::Unavailable);
    }
}
