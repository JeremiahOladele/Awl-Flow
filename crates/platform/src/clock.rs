//! Local minute-boundary clock, rebound to the existing recovery HWND.
use awl_core::system_status::Clock;
use std::sync::{
    Mutex,
    atomic::{AtomicUsize, Ordering},
};
use windows::{
    Win32::{Foundation::*, UI::WindowsAndMessaging::*},
    core::*,
};
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetLocalTime(time: *mut SYSTEMTIME);
}
const ID: usize = 0x4156;
static OWNER: AtomicUsize = AtomicUsize::new(0);
static LATEST: Mutex<Option<ClockUpdate>> = Mutex::new(None);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Initial,
    Minute,
    TimeChange,
    Settings,
    Recovery,
    Refresh,
}
impl Cause {
    pub fn label(self) -> &'static str {
        match self {
            Self::Initial => "initial",
            Self::Minute => "minute",
            Self::TimeChange => "time_change",
            Self::Settings => "settings",
            Self::Recovery => "recovery",
            Self::Refresh => "refresh",
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct ClockUpdate {
    pub clock: Clock,
    pub cause: Cause,
    pub epoch_minute: u64,
    pub delay_ms: u32,
    pub sampled_subminute_ms: u32,
}
fn next_minute_ms(second: u16, millis: u16) -> u32 {
    60000 - (u32::from(second) * 1000 + u32::from(millis)).min(59999)
}
fn sample(cause: Cause) -> ClockUpdate {
    let mut time = SYSTEMTIME::default();
    unsafe {
        GetLocalTime(&mut time);
    }
    ClockUpdate {
        clock: Clock {
            weekday: time.wDayOfWeek,
            day: time.wDay,
            hour: time.wHour,
            minute: time.wMinute,
        },
        cause,
        epoch_minute: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            / 60,
        delay_ms: next_minute_ms(time.wSecond, time.wMilliseconds),
        sampled_subminute_ms: u32::from(time.wSecond) * 1000 + u32::from(time.wMilliseconds),
    }
}
unsafe extern "system" fn elapsed(hwnd: HWND, _: u32, _: usize, _: u32) {
    unsafe {
        let _ = KillTimer(Some(hwnd), ID);
    }
    if OWNER.load(Ordering::Acquire) == hwnd.0 as usize {
        let _ = refresh(hwnd, Cause::Minute);
    }
}
fn refresh(hwnd: HWND, cause: Cause) -> Result<()> {
    let update = sample(cause);
    *LATEST.lock().unwrap_or_else(|p| p.into_inner()) = Some(update);
    unsafe {
        let _ = KillTimer(Some(hwnd), ID);
        if SetTimer(Some(hwnd), ID, update.delay_ms, Some(elapsed)) == 0 {
            return Err(Error::from_thread());
        }
        PostMessageW(Some(hwnd), crate::pointer::WAKE, WPARAM(0), LPARAM(0))?;
    }
    Ok(())
}
pub struct ClockTimer(HWND);
impl ClockTimer {
    pub fn start(hwnd: HWND) -> Result<Self> {
        OWNER.store(hwnd.0 as usize, Ordering::Release);
        if let Err(error) = refresh(hwnd, Cause::Initial) {
            OWNER.store(0, Ordering::Release);
            return Err(error);
        }
        Ok(Self(hwnd))
    }
    pub fn set_window(&mut self, hwnd: HWND) -> Result<()> {
        unsafe {
            let _ = KillTimer(Some(self.0), ID);
        }
        self.0 = hwnd;
        OWNER.store(hwnd.0 as usize, Ordering::Release);
        refresh(hwnd, Cause::Recovery)
    }
}
impl Drop for ClockTimer {
    fn drop(&mut self) {
        let _ = OWNER.compare_exchange(self.0.0 as usize, 0, Ordering::AcqRel, Ordering::Acquire);
        unsafe {
            let _ = KillTimer(Some(self.0), ID);
        }
    }
}
/// AWL_151/152: the local date and time now: (year, month, day, hour,
/// minute, second, millisecond, weekday 0 = Sunday).
pub fn local_now() -> (u16, u16, u16, u16, u16, u16, u16, u16) {
    let mut t = SYSTEMTIME::default();
    unsafe {
        GetLocalTime(&mut t);
    }
    (t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds, t.wDayOfWeek)
}
pub fn take_update() -> Option<ClockUpdate> {
    LATEST.lock().unwrap_or_else(|p| p.into_inner()).take()
}
pub fn take() -> Option<Clock> {
    take_update().map(|u| u.clock)
}
pub fn message(hwnd: HWND, message: u32) {
    if OWNER.load(Ordering::Acquire) == hwnd.0 as usize {
        let cause = match message {
            WM_TIMECHANGE => Cause::TimeChange,
            WM_SETTINGCHANGE => Cause::Settings,
            _ => return,
        };
        let _ = refresh(hwnd, cause);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn minute_deadline_is_aligned_not_a_second_poll() {
        assert_eq!(next_minute_ms(0, 0), 60000);
        assert_eq!(next_minute_ms(11, 250), 48750);
        assert_eq!(next_minute_ms(59, 999), 1);
    }
    #[test]
    #[ignore = "native local clock initial sample and timer teardown on a dedicated hidden HWND"]
    fn native_clock_timer_shutdown() {
        let _apartment = crate::Apartment::new().unwrap();
        crate::register_class().unwrap();
        let bounds = awl_core::Rect {
            x: 0,
            y: 0,
            width: 640,
            height: 900,
        };
        let overlay = crate::Overlay::new(crate::Monitor {
            name: "Awl synthetic clock lifetime".into(),
            bounds,
            work: bounds,
        })
        .unwrap();
        let timer = ClockTimer::start(overlay.hwnd).unwrap();
        let value = take().unwrap();
        assert!(
            value.hour < 24
                && value.minute < 60
                && value.weekday < 7
                && (1..=31).contains(&value.day)
        );
        drop(timer);
        assert_eq!(OWNER.load(Ordering::Acquire), 0);
        println!("clock_initial_sample=true timer_owner_released=true local_values_logged=false");
    }
    #[test]
    #[ignore = "native injected GPU loss, replacement HWND and next real minute; synthetic content only"]
    fn native_clock_recovers_and_rearms_at_real_minute() {
        use awl_core::{
            BorderField, BorderSpec, FrameGeometry, Rect,
            home_dock::{Category, Groups},
        };
        use awl_render::Renderer;
        let _apartment = crate::Apartment::new().unwrap();
        crate::register_class().unwrap();
        let b = Rect {
            x: 0,
            y: 0,
            width: 640,
            height: 900,
        };
        let make_overlay = || {
            crate::Overlay::new(crate::Monitor {
                name: "Awl synthetic minute recovery".into(),
                bounds: b,
                work: b,
            })
            .unwrap()
        };
        let overlay = make_overlay();
        let mut timer = ClockTimer::start(overlay.hwnd).unwrap();
        let initial = take_update().unwrap();
        let field = BorderField::new(
            640.,
            900.,
            BorderSpec {
                thickness: 39.,
                edge_thickness: Some([12., 12., 12., 58.5]),
                ..Default::default()
            },
        )
        .unwrap();
        let frame = FrameGeometry::from_field(b, 96, &field).unwrap();
        let shader = field.shader_snapshot(b, 96).unwrap();
        let color = [8. / 255., 8. / 255., 8. / 255., 1.];
        let mut state = Groups::default();
        state.status_enabled = true;
        let mut view = state.layout(58.5, 900., 1., &[Category::Home]).unwrap();
        view.clock_time = Some(initial.clock);
        let mut renderer = Renderer::new().unwrap();
        assert!(renderer.gpu_active());
        renderer.home_dock = Some(view.clone());
        renderer.frame_underlay = true;
        let mut scene = renderer
            .attach_field(overlay.hwnd, &frame, &shader, color)
            .unwrap();
        let mut cost = None;
        for offset in 1..=3 {
            let mut clock = initial.clock;
            clock.minute = (clock.minute + offset) % 60;
            view.clock_time = Some(clock);
            renderer.home_dock = Some(view.clone());
            renderer.invalidate_dock();
            let before = (renderer.presents, renderer.commits);
            renderer
                .update_scene(&mut scene, &frame, &shader, color)
                .unwrap();
            let measured = (renderer.presents - before.0, renderer.commits - before.1);
            assert!(measured.0 > 0 && measured.1 > 0);
            if let Some(expected) = cost {
                assert_eq!(measured, expected);
            } else {
                cost = Some(measured);
            }
        }
        renderer.invalidate_dock();
        Renderer::set_injected_device_loss_trials(1);
        let error = renderer
            .update_scene(&mut scene, &frame, &shader, color)
            .unwrap_err();
        assert!(Renderer::is_device_loss(&error));
        renderer.release_scene(scene);
        drop(renderer);
        let replacement = make_overlay();
        assert_ne!(overlay.hwnd, replacement.hwnd);
        timer.set_window(replacement.hwnd).unwrap();
        drop(overlay);
        let rebound = take_update().unwrap();
        assert_eq!(rebound.cause, Cause::Recovery);
        for (message, cause) in [
            (WM_TIMECHANGE, Cause::TimeChange),
            (WM_SETTINGCHANGE, Cause::Settings),
        ] {
            unsafe {
                SendMessageW(replacement.hwnd, message, Some(WPARAM(0)), Some(LPARAM(0)));
            }
            let update = take_update().unwrap();
            assert_eq!(update.cause, cause);
            assert_eq!(update.delay_ms + update.sampled_subminute_ms, 60000);
        }
        let baseline = sample(Cause::Recovery);
        view.clock_time = Some(baseline.clock);
        renderer = Renderer::new().unwrap();
        renderer.frame_underlay = true;
        renderer.home_dock = Some(view.clone());
        scene = renderer
            .attach_field(replacement.hwnd, &frame, &shader, color)
            .unwrap();
        println!("clock_recovery_wait_next_real_minute=true");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(75);
        let mut received = None;
        while std::time::Instant::now() < deadline && received.is_none() {
            unsafe {
                let _ = MsgWaitForMultipleObjectsEx(None, 1000, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            }
            let mut msg = MSG::default();
            while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
                unsafe {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                if let Some(update) = take_update() {
                    if update.cause == Cause::Minute && update.epoch_minute > baseline.epoch_minute
                    {
                        received = Some(update);
                        break;
                    }
                }
            }
        }
        let update = received
            .expect("next real minute not received after injected loss and HWND replacement");
        assert_eq!(update.epoch_minute, baseline.epoch_minute + 1);
        assert_ne!(update.clock, baseline.clock);
        view.clock_time = Some(update.clock);
        renderer.home_dock = Some(view);
        renderer.invalidate_dock();
        let before = (renderer.presents, renderer.commits);
        renderer
            .update_scene(&mut scene, &frame, &shader, color)
            .unwrap();
        let measured = (renderer.presents - before.0, renderer.commits - before.1);
        assert_eq!(Some(measured), cost);
        println!(
            "clock_minute_cost presents={} commits={} replacement_hwnd=true injected_loss=true next_real_minute=true time_settings_resampled=true",
            measured.0, measured.1
        );
        renderer.release_scene(scene);
        drop(timer);
        assert_eq!(OWNER.load(Ordering::Acquire), 0);
        Renderer::set_injected_device_loss_trials(0);
    }
}

pub fn refresh_current() {
    let owner = OWNER.load(Ordering::Acquire);
    if owner != 0 {
        let _ = refresh(HWND(owner as *mut _), Cause::Refresh);
    }
}
