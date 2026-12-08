//! Keep awake for the status window (AWL_133.md): the PC does not sleep and
//! the display stays on while it is on. Reversible: `SetThreadExecutionState`
//! on the overlay thread; turning it off (or the thread ending) restores
//! normal power management. Automated tests use a fake `Power`, never this.
use awl_core::status_window::Power;
use windows::Win32::System::Power::{
    ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
};

/// The real backend. Must be used from the overlay (UI) thread, which lives
/// as long as Awl runs. Dropping it turns keep awake off.
#[derive(Default)]
pub struct Windows {
    on: bool,
}
impl Power for Windows {
    fn keep_awake(&mut self, on: bool) -> bool {
        let flags = if on {
            ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED
        } else {
            ES_CONTINUOUS
        };
        // Returns the previous state, or 0 on failure.
        let ok = unsafe { SetThreadExecutionState(flags) }.0 != 0;
        if ok {
            self.on = on;
        }
        ok
    }
}
impl Drop for Windows {
    fn drop(&mut self) {
        if self.on {
            unsafe {
                SetThreadExecutionState(ES_CONTINUOUS);
            }
        }
    }
}
