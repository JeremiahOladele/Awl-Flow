//! Hooks enqueue identities; the pumping UI thread resolves actual state. No timer/polling.
use awl_core::{Rect, WindowBite};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering},
    },
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Dwm::*,
        System::{Com::*, Threading::*},
        UI::{Accessibility::*, Shell::*, WindowsAndMessaging::*},
    },
    core::*,
};

pub const TRACK_WAKE: u32 = WM_APP + 41;
/// Explorer leaves an auto-hidden taskbar as a thin edge window.  It must not
/// become a margin-inflated bite; a revealed/normal taskbar is materially wider.
const COLLAPSED_TASKBAR_MAX_THICKNESS_PX: i32 = 8;
static WAKE_PENDING: AtomicBool = AtomicBool::new(false);
static TARGET: AtomicUsize = AtomicUsize::new(0);
static SHELL_MESSAGE: AtomicU32 = AtomicU32::new(0);
static EVENTS: Mutex<EventQueue> = Mutex::new(EventQueue::new());
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowEvent {
    pub hwnd: usize,
    pub event: u32,
    pub time: u32,
}
pub struct EventQueue {
    events: VecDeque<WindowEvent>,
    pub lost: bool,
}
impl Default for EventQueue {
    fn default() -> Self {
        Self::new()
    }
}
impl EventQueue {
    pub const fn new() -> Self {
        Self {
            events: VecDeque::new(),
            lost: false,
        }
    }
    pub fn push(&mut self, event: WindowEvent) {
        if self.events.len() >= 4096 {
            self.lost = true;
            return;
        }
        // Lifecycle order stays intact; only consecutive location reports can be superseded.
        if event.event == EVENT_OBJECT_LOCATIONCHANGE
            && self
                .events
                .back()
                .is_some_and(|v| v.hwnd == event.hwnd && v.event == event.event)
        {
            self.events.pop_back();
        }
        self.events.push_back(event);
    }
    pub fn take(&mut self) -> (Vec<WindowEvent>, bool) {
        (
            self.events.drain(..).collect(),
            std::mem::take(&mut self.lost),
        )
    }
}
fn enqueue(event: WindowEvent) {
    if let Ok(mut q) = EVENTS.lock() {
        q.push(event);
        if !WAKE_PENDING.load(Ordering::Relaxed) {
            let target = TARGET.load(Ordering::Relaxed);
            if target != 0 {
                if unsafe {
                    PostMessageW(
                        Some(HWND(target as *mut _)),
                        TRACK_WAKE,
                        WPARAM(0),
                        LPARAM(0),
                    )
                }
                .is_ok()
                {
                    WAKE_PENDING.store(true, Ordering::Relaxed);
                } else {
                    q.lost = true;
                }
            }
        }
    }
}
unsafe extern "system" fn callback(
    _: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    object: i32,
    child: i32,
    _: u32,
    time: u32,
) {
    if event >= EVENT_OBJECT_CREATE && (object != OBJID_WINDOW.0 || child != 0) {
        return;
    }
    if hwnd.0.is_null() && event != EVENT_SYSTEM_DESKTOPSWITCH {
        return;
    }
    enqueue(WindowEvent {
        hwnd: hwnd.0 as usize,
        event,
        time,
    });
}
pub fn shell_message(message: u32, wparam: WPARAM, lparam: LPARAM) -> bool {
    if message != SHELL_MESSAGE.load(Ordering::Relaxed) || message == 0 {
        return false;
    }
    let event = match (wparam.0 as u32) & 0x7fff {
        HSHELL_WINDOWCREATED => EVENT_OBJECT_CREATE,
        HSHELL_WINDOWDESTROYED => EVENT_OBJECT_DESTROY,
        HSHELL_WINDOWACTIVATED => EVENT_SYSTEM_FOREGROUND,
        HSHELL_REDRAW => EVENT_OBJECT_STATECHANGE,
        _ => return true,
    };
    enqueue(WindowEvent {
        hwnd: lparam.0 as usize,
        event,
        time: 0,
    });
    true
}
pub struct Hooks {
    target: HWND,
    hooks: Vec<HWINEVENTHOOK>,
}
impl Hooks {
    pub fn subscribe(target: HWND) -> Result<Self> {
        if TARGET
            .compare_exchange(0, target.0 as usize, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err(Error::new(E_FAIL, "tracking hooks already active"));
        }
        if let Ok(mut q) = EVENTS.lock() {
            let _ = q.take();
        }
        WAKE_PENDING.store(false, Ordering::Relaxed);
        let mut result = Self {
            target,
            hooks: Vec::new(),
        };
        let msg = unsafe { RegisterWindowMessageW(w!("SHELLHOOK")) };
        if msg == 0 {
            return Err(Error::from_thread());
        }
        SHELL_MESSAGE.store(msg, Ordering::Relaxed);
        if !unsafe { RegisterShellHookWindow(target) }.as_bool() {
            let error = Error::from_thread();
            return Err(Error::new(error.code(), "RegisterShellHookWindow"));
        }
        for event in [
            EVENT_OBJECT_CREATE,
            EVENT_OBJECT_DESTROY,
            EVENT_OBJECT_SHOW,
            EVENT_OBJECT_HIDE,
            EVENT_OBJECT_LOCATIONCHANGE,
            EVENT_OBJECT_STATECHANGE,
            EVENT_OBJECT_CLOAKED,
            EVENT_OBJECT_UNCLOAKED,
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_MINIMIZESTART,
            EVENT_SYSTEM_MINIMIZEEND,
            EVENT_SYSTEM_MOVESIZESTART,
            EVENT_SYSTEM_MOVESIZEEND,
            EVENT_SYSTEM_DESKTOPSWITCH,
        ] {
            let hook = unsafe {
                SetWinEventHook(
                    event,
                    event,
                    None,
                    Some(callback),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                )
            };
            if hook.0.is_null() {
                let error = Error::from_thread();
                return Err(Error::new(
                    error.code(),
                    format!("SetWinEventHook event={event}"),
                ));
            }
            result.hooks.push(hook);
        }
        Ok(result)
    }
    pub fn take(&self) -> (Vec<WindowEvent>, bool) {
        WAKE_PENDING.store(false, Ordering::Relaxed);
        EVENTS
            .lock()
            .map(|mut q| q.take())
            .unwrap_or((Vec::new(), true))
    }
    pub fn update_target(&mut self, new_target: HWND) {
        unsafe {
            let _ = DeregisterShellHookWindow(self.target);
            let _ = RegisterShellHookWindow(new_target);
        }
        TARGET.store(new_target.0 as usize, Ordering::SeqCst);
        self.target = new_target;
    }
}
impl Drop for Hooks {
    fn drop(&mut self) {
        for hook in &self.hooks {
            unsafe {
                let _ = UnhookWinEvent(*hook);
            }
        }
        unsafe {
            let _ = DeregisterShellHookWindow(self.target);
        }
        TARGET.store(0, Ordering::Relaxed);
        SHELL_MESSAGE.store(0, Ordering::Relaxed);
        WAKE_PENDING.store(false, Ordering::Relaxed);
        if let Ok(mut q) = EVENTS.lock() {
            let _ = q.take();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lifecycle {
    pub pid: u32,
    pub tid: u32,
    pub process_created: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackedWindow {
    pub hwnd: usize,
    pub identity: Lifecycle,
    pub order: u64,
    pub bounds: Rect,
    pub visible: bool,
    pub minimized: bool,
    pub cloaked: bool,
    pub tool: bool,
    pub shell: bool,
    pub taskbar: bool,
    pub maximized: bool,
    pub borderless: bool,
}
impl TrackedWindow {
    pub fn eligible(&self, yield_to_taskbar: bool) -> bool {
        self.visible
            && !self.minimized
            && !self.cloaked
            && self.bounds.width > 0
            && self.bounds.height > 0
            && if self.taskbar {
                yield_to_taskbar
            } else {
                !self.tool && !self.shell
            }
    }
    pub fn covers(&self, monitor: Rect) -> bool {
        self.bounds.x <= monitor.x
            && self.bounds.y <= monitor.y
            && self.bounds.right() >= monitor.right()
            && self.bounds.bottom() >= monitor.bottom()
    }
}
/// The current foreground window handle (0 when none).
pub fn foreground() -> usize {
    unsafe { GetForegroundWindow() }.0 as usize
}
pub struct Tracker {
    pub records: HashMap<usize, TrackedWindow>,
    pub enumerations: u64,
    next_order: u64,
    taskbar_pid: Option<u32>,
    created: HashSet<usize>,
    pending_destroy: HashSet<usize>,
    active_moves: HashSet<usize>,
    pub unavailable: Vec<String>,
    desktop_manager: Option<IVirtualDesktopManager>,
}
impl Default for Tracker {
    fn default() -> Self {
        Self::new()
    }
}
impl Tracker {
    pub fn new() -> Self {
        let desktop_manager =
            unsafe { CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_INPROC_SERVER) }.ok();
        let capability = format!(
            "current_desktop_api_available={} dwm_cloak_filter=true",
            desktop_manager.is_some()
        );
        Self {
            records: HashMap::new(),
            enumerations: 0,
            next_order: 1,
            taskbar_pid: None,
            created: HashSet::new(),
            pending_destroy: HashSet::new(),
            active_moves: HashSet::new(),
            unavailable: vec![capability],
            desktop_manager,
        }
    }
    pub fn observe(&mut self, mut window: TrackedWindow) -> Result<bool> {
        if let Some(old) = self.records.get(&window.hwnd)
            && old.identity == window.identity
        {
            window.order = old.order;
        }
        if window.order == 0 {
            window.order = self.next_order;
            self.next_order += 1;
        }
        if self.records.len() >= 1024 && !self.records.contains_key(&window.hwnd) {
            return Err(Error::new(E_OUTOFMEMORY, "tracking record budget exceeded"));
        }
        if window.taskbar {
            self.taskbar_pid = Some(window.identity.pid);
        }
        let changed = self.records.get(&window.hwnd) != Some(&window);
        self.records.insert(window.hwnd, window);
        Ok(changed)
    }
    /// Preserve an ordered destroy tombstone until a following CREATE, even if
    /// the numeric HWND already refers to a same-process replacement when queried.
    pub fn note_destroy(&mut self, hwnd: usize, still_alive: bool) {
        if still_alive {
            self.pending_destroy.insert(hwnd);
        } else {
            self.pending_destroy.remove(&hwnd);
            self.created.remove(&hwnd);
            self.active_moves.remove(&hwnd);
            if self.records.remove(&hwnd).is_some_and(|w| w.taskbar) {
                self.taskbar_pid = None;
            }
        }
    }
    pub fn note_create(&mut self, hwnd: usize) {
        let replacement = self.pending_destroy.remove(&hwnd);
        let first = self.created.insert(hwnd);
        if replacement || first {
            self.records.remove(&hwnd);
        }
    }
    pub fn current_dock_window(&self, expected: &TrackedWindow) -> Option<TrackedWindow> {
        let hwnd = HWND(expected.hwnd as *mut _);
        let current = query(hwnd).ok().flatten()?;
        let on_desktop = unsafe {
            self.desktop_manager
                .as_ref()?
                .IsWindowOnCurrentVirtualDesktop(hwnd)
        }
        .ok()?
        .as_bool();
        (on_desktop && current.identity == expected.identity && crate::dock::running(&current))
            .then_some(current)
    }

    fn resolve(&mut self, hwnd: HWND) -> Option<TrackedWindow> {
        match query(hwnd) {
            Ok(Some(mut w)) => {
                if !w.taskbar
                    && !w.shell
                    && let Some(manager) = &self.desktop_manager
                {
                    match unsafe { manager.IsWindowOnCurrentVirtualDesktop(hwnd) } {
                        Ok(current) => w.cloaked |= !current.as_bool(),
                        Err(_) => {
                            if self.unavailable.len() < 128 {
                                self.unavailable.push(format!("virtual_desktop_query_unavailable hwnd={:x} cloak_filter_retained=true",hwnd.0 as usize));
                            }
                        }
                    }
                }
                Some(w)
            }
            Ok(None) => None,
            Err(e) => {
                if self.unavailable.len() < 128 {
                    self.unavailable.push(format!(
                        "window_query_unavailable hwnd={:x} error={:x}",
                        hwnd.0 as usize,
                        e.code().0
                    ));
                }
                None
            }
        }
    }
    pub fn enumerate(&mut self, reset: bool) -> Result<()> {
        if reset {
            self.records.clear();
            self.taskbar_pid = None;
            self.created.clear();
            self.pending_destroy.clear();
            self.active_moves.clear();
        }
        self.enumerations += 1;
        unsafe extern "system" fn collect(hwnd: HWND, data: LPARAM) -> BOOL {
            unsafe {
                (*(data.0 as *mut Vec<HWND>)).push(hwnd);
            }
            BOOL(1)
        }
        let mut handles: Vec<HWND> = Vec::new();
        unsafe {
            EnumWindows(Some(collect), LPARAM(&mut handles as *mut _ as isize))?;
        }
        let present: HashSet<_> = handles.iter().map(|h| h.0 as usize).collect();
        self.records.retain(|h, _| present.contains(h));
        self.created.retain(|h| present.contains(h));
        self.pending_destroy.retain(|h| present.contains(h));
        self.active_moves.retain(|h| present.contains(h));
        for hwnd in handles {
            if let Some(window) = self.resolve(hwnd) {
                self.observe(window)?;
            }
        }
        Ok(())
    }
    pub fn update(&mut self, events: &[WindowEvent], lost: bool) -> Result<Vec<String>> {
        let mut notes = Vec::new();
        if lost {
            self.enumerate(true)?;
            notes.push("reconcile=event-loss lifecycle_order_reset=true".into());
            return Ok(notes);
        }
        let mut recheck_all = false;
        let mut explorer_restart = false;
        for e in events {
            if matches!(
                e.event,
                EVENT_SYSTEM_FOREGROUND
                    | EVENT_SYSTEM_DESKTOPSWITCH
                    | EVENT_OBJECT_CLOAKED
                    | EVENT_OBJECT_UNCLOAKED
            ) {
                recheck_all = true;
            }
            if e.hwnd == 0 {
                continue;
            }
            if e.event == EVENT_SYSTEM_MOVESIZESTART {
                self.active_moves.insert(e.hwnd);
            } else if e.event == EVENT_SYSTEM_MOVESIZEEND {
                self.active_moves.remove(&e.hwnd);
            }
            let hwnd = HWND(e.hwnd as *mut _);
            if e.event == EVENT_OBJECT_DESTROY {
                let still_alive = unsafe { IsWindow(Some(hwnd)) }.as_bool();
                self.note_destroy(e.hwnd, still_alive);
                if !still_alive {
                    continue;
                }
            }
            if let Some(mut window) = self.resolve(hwnd) {
                if window.taskbar
                    && self
                        .taskbar_pid
                        .is_none_or(|pid| pid != window.identity.pid)
                    && self.enumerations > 0
                {
                    explorer_restart = true;
                }
                if e.event == EVENT_OBJECT_CREATE {
                    self.note_create(e.hwnd);
                    window.order = 0;
                }
                self.observe(window)?;
            } else {
                self.records.remove(&e.hwnd);
                self.created.remove(&e.hwnd);
                self.pending_destroy.remove(&e.hwnd);
                self.active_moves.remove(&e.hwnd);
            }
        }
        if explorer_restart {
            self.enumerate(false)?;
            notes.push("reconcile=explorer-restart".into());
        } else if recheck_all {
            let handles: Vec<_> = self.records.keys().copied().collect();
            for h in handles {
                if let Some(w) = self.resolve(HWND(h as *mut _)) {
                    self.observe(w)?;
                } else {
                    self.records.remove(&h);
                    self.created.remove(&h);
                    self.pending_destroy.remove(&h);
                }
            }
            notes.push("known-window-eligibility-refresh=true enumeration=false".into());
        }
        Ok(notes)
    }
    pub fn move_size_active(&self) -> bool {
        !self.active_moves.is_empty()
    }
    pub fn influences(
        &self,
        monitor: Rect,
        dpi: u32,
        yield_to_taskbar: bool,
        margin: f64,
    ) -> Vec<WindowBite> {
        let scale = dpi as f64 / 96.;
        let pad = (margin * scale).ceil() as i32;
        let mut windows: Vec<_> = self
            .records
            .values()
            .filter(|w| {
                w.eligible(yield_to_taskbar)
                    && !(w.taskbar && taskbar_collapsed_on_monitor(w.bounds, monitor))
                    && w.bounds.right().saturating_add(pad) > monitor.x
                    && w.bounds.bottom().saturating_add(pad) > monitor.y
                    && w.bounds.x.saturating_sub(pad) < monitor.right()
                    && w.bounds.y.saturating_sub(pad) < monitor.bottom()
                    && (w.bounds.x.saturating_sub(pad) < monitor.x
                        || w.bounds.y.saturating_sub(pad) < monitor.y
                        || w.bounds.right().saturating_add(pad) > monitor.right()
                        || w.bounds.bottom().saturating_add(pad) > monitor.bottom())
            })
            .collect();
        windows.sort_by_key(|w| w.order);
        windows
            .into_iter()
            .map(|w| WindowBite {
                creation_id: w.order,
                piece_index: 0,
                x0: (w.bounds.x - monitor.x) as f64 / scale,
                y0: (w.bounds.y - monitor.y) as f64 / scale,
                x1: (w.bounds.right() - monitor.x) as f64 / scale,
                y1: (w.bounds.bottom() - monitor.y) as f64 / scale,
            })
            .collect()
    }
    /// Exact physical edge ownership, with D075's collapsed-taskbar exception.
    /// Independent of yield_to_taskbar: revealed Explorer always wins input.
    /// Only a revealed Explorer taskbar at `point` blocks the bottom-edge
    /// search trigger; app windows, maximized or not, never do
    /// (SEARCH_EDGE_TRIGGER.md, owner 2026-12-02). Fullscreen is checked by
    /// the caller with [`Tracker::fullscreen`].
    pub fn search_edge_blocked(&self, monitor: Rect, point: [i32; 2]) -> bool {
        self.records.values().any(|w| {
            w.visible
                && !w.minimized
                && !w.cloaked
                && w.taskbar
                && !taskbar_collapsed_on_monitor(w.bounds, monitor)
                && point[0] >= w.bounds.x
                && point[0] < w.bounds.right()
                && point[1] >= w.bounds.y
                && point[1] < w.bounds.bottom()
        })
    }
    pub fn fullscreen(&self, monitor: Rect) -> bool {
        let foreground = unsafe { GetForegroundWindow() }.0 as usize;
        self.records.get(&foreground).is_some_and(|w| {
            if !w.eligible(false) || w.taskbar {
                return false;
            }
            if !w.maximized && w.borderless && w.covers(monitor) {
                return true;
            }
            if unsafe { SHQueryUserNotificationState() }.ok() != Some(QUNS_RUNNING_D3D_FULL_SCREEN)
            {
                return false;
            }
            let mut r = RECT::default();
            unsafe { GetWindowRect(HWND(w.hwnd as *mut _), &mut r) }.is_ok()
                && r.left <= monitor.x
                && r.top <= monitor.y
                && r.right >= monitor.right()
                && r.bottom >= monitor.bottom()
        })
    }
    pub fn opaque_rects(&self, monitor: Rect) -> Vec<Rect> {
        self.records
            .values()
            .filter(|w| w.eligible(false) && w.maximized)
            .map(|w| Rect {
                x: w.bounds.x - monitor.x,
                y: w.bounds.y - monitor.y,
                width: w.bounds.width,
                height: w.bounds.height,
            })
            .collect()
    }
}
fn taskbar_collapsed_on_monitor(bounds: Rect, monitor: Rect) -> bool {
    let left = bounds.x.max(monitor.x);
    let top = bounds.y.max(monitor.y);
    let right = bounds.right().min(monitor.right());
    let bottom = bounds.bottom().min(monitor.bottom());
    let visible_width = right.saturating_sub(left);
    let visible_height = bottom.saturating_sub(top);
    visible_width > 0
        && visible_height > 0
        && visible_width.min(visible_height) <= COLLAPSED_TASKBAR_MAX_THICKNESS_PX
}
#[cfg(test)]
mod search_edge_tests {
    use super::*;
    #[test]
    fn collapsed_taskbar_yields_revealed_and_covering_windows_block() {
        let monitor = Rect {
            x: -800,
            y: 0,
            width: 800,
            height: 600,
        };
        let mut tracker = Tracker::new();
        let mut w = TrackedWindow {
            hwnd: 1,
            identity: Lifecycle {
                pid: 1,
                tid: 1,
                process_created: 1,
            },
            order: 1,
            bounds: Rect {
                x: -800,
                y: 598,
                width: 800,
                height: 40,
            },
            visible: true,
            minimized: false,
            cloaked: false,
            tool: false,
            shell: false,
            taskbar: true,
            maximized: false,
            borderless: false,
        };
        tracker.records.insert(1, w.clone());
        assert!(!tracker.search_edge_blocked(monitor, [-400, 599]));
        w.bounds.y = 592;
        tracker.records.insert(1, w.clone());
        assert!(!tracker.search_edge_blocked(monitor, [-400, 599]));
        w.bounds.y = 591;
        tracker.records.insert(1, w.clone());
        assert!(tracker.search_edge_blocked(monitor, [-400, 599]));
        // A revealed taskbar elsewhere on the edge does not block this point.
        assert!(!tracker.search_edge_blocked(monitor, [-900, 599]));
        // Covering app windows no longer block (gate E1 replaces the old
        // assertions, owner decision 2026-12-02).
        w.minimized = true;
        tracker.records.insert(1, w.clone());
        assert!(!tracker.search_edge_blocked(monitor, [-400, 599]));
        w.minimized = false;
        w.cloaked = true;
        tracker.records.insert(1, w);
        assert!(!tracker.search_edge_blocked(monitor, [-400, 599]));
    }
    /// SEARCH_EDGE_TRIGGER.md gate E1 (owner decision 2026-12-02): app
    /// windows, maximized or not, never block the bottom-edge trigger.
    #[test]
    fn maximized_and_normal_windows_do_not_block_the_bottom_trigger() {
        let monitor = Rect {
            x: 0,
            y: 0,
            width: 1600,
            height: 900,
        };
        let mut tracker = Tracker::new();
        let maximized = TrackedWindow {
            hwnd: 7,
            identity: Lifecycle {
                pid: 7,
                tid: 7,
                process_created: 7,
            },
            order: 1,
            bounds: monitor,
            visible: true,
            minimized: false,
            cloaked: false,
            tool: false,
            shell: false,
            taskbar: false,
            maximized: true,
            borderless: false,
        };
        tracker.records.insert(7, maximized.clone());
        assert!(
            !tracker.search_edge_blocked(monitor, [800, 899]),
            "maximized"
        );
        let normal = TrackedWindow {
            hwnd: 8,
            maximized: false,
            bounds: Rect {
                x: 500,
                y: 600,
                width: 600,
                height: 300,
            },
            ..maximized
        };
        tracker.records.clear();
        tracker.records.insert(8, normal);
        assert!(!tracker.search_edge_blocked(monitor, [800, 899]), "normal");
    }
}
fn query(hwnd: HWND) -> Result<Option<TrackedWindow>> {
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() || GetAncestor(hwnd, GA_ROOT) != hwnd {
            return Ok(None);
        }
        let mut pid = 0;
        let tid = GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == std::process::id() || pid == 0 {
            return Ok(None);
        }
        let mut class = [0u16; 256];
        let n = GetClassNameW(hwnd, &mut class);
        let class = String::from_utf16_lossy(&class[..n.max(0) as usize]);
        let taskbar = matches!(class.as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd");
        let shell = matches!(
            class.as_str(),
            "Progman"
                | "WorkerW"
                | "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "DV2ControlHost"
                | "MsgrIMEWindowClass"
                | "IME"
                | "ApplicationManager_DesktopShellWindow"
        );
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)?;
        let mut created = FILETIME::default();
        let mut exit = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        let times = GetProcessTimes(process, &mut created, &mut exit, &mut kernel, &mut user);
        let _ = CloseHandle(process);
        times?;
        let mut bounds = RECT::default();
        if taskbar {
            GetWindowRect(hwnd, &mut bounds)?;
        } else {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                &mut bounds as *mut _ as *mut _,
                std::mem::size_of::<RECT>() as u32,
            )?;
        }
        let mut cloak = 0u32;
        DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, &mut cloak as *mut _ as *mut _, 4)?;
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let mut verified_pid = 0;
        if GetWindowThreadProcessId(hwnd, Some(&mut verified_pid)) != tid
            || verified_pid != pid
            || !IsWindow(Some(hwnd)).as_bool()
        {
            return Err(Error::new(
                E_FAIL,
                "window identity changed during state query",
            ));
        }
        Ok(Some(TrackedWindow {
            hwnd: hwnd.0 as usize,
            identity: Lifecycle {
                pid,
                tid,
                process_created: ((created.dwHighDateTime as u64) << 32)
                    | created.dwLowDateTime as u64,
            },
            order: 0,
            bounds: Rect {
                x: bounds.left,
                y: bounds.top,
                width: bounds.right - bounds.left,
                height: bounds.bottom - bounds.top,
            },
            visible: IsWindowVisible(hwnd).as_bool(),
            minimized: IsIconic(hwnd).as_bool(),
            cloaked: cloak != 0,
            tool: ex & WS_EX_TOOLWINDOW.0 != 0,
            shell,
            taskbar,
            maximized: IsZoomed(hwnd).as_bool(),
            borderless: style & WS_CAPTION.0 == 0,
        }))
    }
}

#[cfg(test)]
mod identity_side_effect_tests {
    use super::*;
    use windows::core::{GUID, HRESULT};
    #[repr(C)]
    struct BorrowedValue {
        header: [u16; 4],
        data: [usize; 2],
    }
    #[repr(C)]
    struct WriteStore {
        query: usize,
        add: usize,
        release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
        count: usize,
        at: usize,
        get: usize,
        set: unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *const windows::Win32::Foundation::PROPERTYKEY,
            *const BorrowedValue,
        ) -> HRESULT,
    }
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHGetPropertyStoreForWindow(
            hwnd: HWND,
            iid: *const GUID,
            store: *mut *mut core::ffi::c_void,
        ) -> HRESULT;
    }
    fn set_fake_aumid(hwnd: HWND, value: &str) -> windows::core::Result<()> {
        unsafe {
            let iid = GUID::from_u128(0x886d8eeb_8cf2_4446_8d02_cdba1dbdcf99);
            let key = windows::Win32::Foundation::PROPERTYKEY {
                fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
                pid: 5,
            };
            let mut store = std::ptr::null_mut();
            SHGetPropertyStoreForWindow(hwnd, &iid, &mut store).ok()?;
            let vt = &**store.cast::<*const WriteStore>();
            let text: Vec<u16> = value.encode_utf16().chain([0]).collect();
            // VT_LPWSTR points to borrowed memory; SetValue copies it. Do not free
            // this borrowed input using PropVariantClear.
            let value = BorrowedValue {
                header: [31, 0, 0, 0],
                data: [text.as_ptr() as usize, 0],
            };
            let result = (vt.set)(store, &key, &value);
            (vt.release)(store);
            result.ok()
        }
    }
    #[test]
    #[ignore = "dedicated hidden HWND with synthetic AUMID properties; no registration or notifications"]
    fn native_own_window_excluded_across_aumid_properties() {
        let _apartment = crate::Apartment::new().unwrap();
        crate::register_class().unwrap();
        let b = Rect {
            x: 0,
            y: 0,
            width: 320,
            height: 240,
        };
        let overlay = crate::Overlay::new(crate::Monitor {
            name: "Awl synthetic identity fixture".into(),
            bounds: b,
            work: b,
        })
        .unwrap();
        for id in [
            "Fixture.Classic.Explicit",
            "Fixture.Production_family!AwlRustDev",
        ] {
            set_fake_aumid(overlay.hwnd, id).unwrap();
            assert_eq!(
                crate::dock_property::window_aumid(overlay.hwnd)
                    .unwrap()
                    .as_deref(),
                Some(id)
            );
            assert!(query(overlay.hwnd).unwrap().is_none());
        }
        println!(
            "identity_own_window variants=2 property_roundtrip=true excluded=true registration=false"
        );
    }
}
