//! Hardware mouse notifications only; no polling, input interception or extra HWND.
use awl_core::auto_hide::EdgeContact;
use std::sync::{
    Mutex,
    atomic::{AtomicU32, Ordering},
};
use windows::{
    Win32::{
        Foundation::*,
        System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId},
        UI::WindowsAndMessaging::*,
    },
    core::*,
};

static CONTACTS: Mutex<Vec<EdgeContact>> = Mutex::new(Vec::new());
static PRESSES: Mutex<Vec<[i32; 2]>> = Mutex::new(Vec::new());
static WATCH_PRESSES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn watch_presses(enabled: bool) {
    WATCH_PRESSES.store(enabled, Ordering::Relaxed);
}
pub fn take_presses() -> Vec<[i32; 2]> {
    std::mem::take(&mut *PRESSES.lock().unwrap_or_else(|p| p.into_inner()))
}
static THREAD: AtomicU32 = AtomicU32::new(0);
static CHANGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static REGIONS: Mutex<Vec<Vec<awl_core::Rect>>> = Mutex::new(Vec::new());
static TRIGGERS: Mutex<Vec<awl_core::Rect>> = Mutex::new(Vec::new());
static TRIGGERED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static ENTERED: AtomicU32 = AtomicU32::new(0);
static SEARCH_REGIONS: Mutex<Vec<awl_core::Rect>> = Mutex::new(Vec::new());
static SEARCH_AT: AtomicU32 = AtomicU32::new(0);
static SEARCH_ENTERED: AtomicU32 = AtomicU32::new(0);
static SEARCH_EPOCH: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn search_contact() -> (u32, u64) {
    (
        SEARCH_AT.load(Ordering::Acquire),
        SEARCH_EPOCH.load(Ordering::Acquire) as u64,
    )
}
pub fn set_search_regions(regions: Vec<awl_core::Rect>) {
    *SEARCH_REGIONS.lock().unwrap() = regions;
    SEARCH_AT.store(0, Ordering::Relaxed);
    SEARCH_ENTERED.store(0, Ordering::Relaxed);
    SEARCH_EPOCH.fetch_add(1, Ordering::Release);
}
pub fn take_search_entries() -> u32 {
    SEARCH_ENTERED.swap(0, Ordering::Relaxed)
}
fn update_contacts(contacts: &mut [EdgeContact], x: i32, y: i32) -> bool {
    update_contacts_in(contacts, x, y, crate::game_mode())
}
/// AWL_110.md game mode: edges, hover triggers and search contacts do nothing
/// (any held reveal lets go), so touching a screen edge in a game shows no Awl.
fn update_contacts_in(contacts: &mut [EdgeContact], x: i32, y: i32, game: bool) -> bool {
    if game {
        let mut changed = false;
        for c in contacts.iter_mut() {
            changed |= c.revealed != [false; 4];
            c.revealed = [false; 4];
        }
        if SEARCH_AT.swap(0, Ordering::AcqRel) != 0 {
            SEARCH_EPOCH.fetch_add(1, Ordering::Release);
            changed = true;
        }
        changed |= TRIGGERED.swap(false, Ordering::Relaxed);
        return changed;
    }
    let mut search = 0;
    for (i, r) in SEARCH_REGIONS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .enumerate()
    {
        if x >= r.x && x < r.right() && y >= r.y && y < r.bottom() {
            search |= 1u32.checked_shl(i as u32).unwrap_or(0);
        }
    }
    let old_search = SEARCH_AT.swap(search, Ordering::AcqRel);
    let entered = search & !old_search;
    if old_search != search {
        SEARCH_EPOCH.fetch_add(1, Ordering::Release);
    }
    SEARCH_ENTERED.fetch_or(entered, Ordering::Relaxed);
    let regions = REGIONS.lock().unwrap_or_else(|p| p.into_inner());
    let mut changed = false;
    for (index, c) in contacts.iter_mut().enumerate() {
        let old = c.revealed;
        c.move_to(x, y);
        if old[3]
            && regions.get(index).is_some_and(|list| {
                list.iter()
                    .any(|r| x >= r.x && x < r.right() && y >= r.y && y < r.bottom())
            })
        {
            c.revealed[3] = true;
        }
        if old[1]
            && regions.get(index).is_some_and(|list| {
                list.iter().any(|r| {
                    r.x >= c.bounds.x + c.bounds.width / 2
                        && x >= r.x
                        && x < r.right()
                        && y >= r.y
                        && y < r.bottom()
                })
            })
        {
            c.revealed[1] = true;
        }
        changed |= old != c.revealed;
    }
    let trigger = TRIGGERS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .any(|r| x >= r.x && x < r.right() && y >= r.y && y < r.bottom());
    let old_trigger = TRIGGERED.swap(trigger, Ordering::Relaxed);
    if trigger && !old_trigger {
        for (i, r) in TRIGGERS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .enumerate()
        {
            if x >= r.x && x < r.right() && y >= r.y && y < r.bottom() {
                ENTERED.fetch_or(1u32.checked_shl(i as u32).unwrap_or(0), Ordering::Relaxed);
            }
        }
    }
    changed | (old_trigger != trigger) | (old_search != search)
}

pub struct Hook {
    thread: Option<std::thread::JoinHandle<()>>,
    worker_id: u32,
}
impl Hook {
    pub fn take_trigger_entries(&self) -> u32 {
        ENTERED.swap(0, Ordering::Relaxed)
    }
    pub fn set_trigger_regions(&self, regions: Vec<awl_core::Rect>) {
        *TRIGGERS.lock().unwrap_or_else(|e| e.into_inner()) = regions;
    }
    pub fn new(contacts: Vec<EdgeContact>) -> Result<Self> {
        let owner = unsafe { GetCurrentThreadId() };
        THREAD
            .compare_exchange(0, owner, Ordering::SeqCst, Ordering::SeqCst)
            .map_err(|_| Error::new(E_FAIL, "edge mouse hook already active"))?;
        *CONTACTS.lock().unwrap_or_else(|p| p.into_inner()) = contacts;
        CHANGED.store(false, Ordering::Relaxed);
        TRIGGERED.store(false, Ordering::Relaxed);
        ENTERED.store(0, Ordering::Relaxed);
        let (send, receive) = std::sync::mpsc::sync_channel(1);
        let worker = std::thread::Builder::new()
            .name("awl-edge-input".into())
            .spawn(move || {
                // Keep the low-level callback responsive even during costly rendering.
                let installed = unsafe {
                    GetModuleHandleW(None).and_then(|m| {
                        SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), Some(m.into()), 0)
                    })
                };
                match installed {
                    Ok(hook) => unsafe {
                        let mut msg = MSG::default();
                        let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
                        let _ = send.send(Ok(GetCurrentThreadId()));
                        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                            let _ = TranslateMessage(&msg);
                            DispatchMessageW(&msg);
                        }
                        let _ = UnhookWindowsHookEx(hook);
                    },
                    Err(e) => {
                        let _ = send.send(Err(e.code().0));
                    }
                }
            })
            .map_err(|e| {
                THREAD.store(0, Ordering::SeqCst);
                Error::new(E_FAIL, e.to_string())
            })?;
        match receive.recv() {
            Ok(Ok(worker_id)) => Ok(Self {
                thread: Some(worker),
                worker_id,
            }),
            result => {
                let _ = worker.join();
                THREAD.store(0, Ordering::SeqCst);
                let code = match result {
                    Ok(Err(code)) => HRESULT(code),
                    _ => E_FAIL,
                };
                Err(Error::new(code, "edge hook startup failed"))
            }
        }
    }
    pub fn take(&self) -> (Vec<[bool; 4]>, bool) {
        let mut contacts = CONTACTS.lock().unwrap_or_else(|p| p.into_inner());
        let mut changed = CHANGED.swap(false, Ordering::Relaxed);
        // Event-driven reconciliation: coalesced hook notifications must never leave
        // a stale retained edge after the pointer has already left it.
        let mut point = POINT::default();
        if unsafe { GetCursorPos(&mut point) }.is_ok() {
            changed |= update_contacts(&mut contacts, point.x, point.y);
        }
        (contacts.iter().map(|c| c.revealed).collect(), changed)
    }
    pub fn set_controls(&self, index: usize, rectangles: Vec<awl_core::Rect>) {
        let mut regions = REGIONS.lock().unwrap_or_else(|p| p.into_inner());
        if regions.len() <= index {
            regions.resize_with(index + 1, Vec::new)
        }
        regions[index] = rectangles;
    }
}
impl Drop for Hook {
    fn drop(&mut self) {
        unsafe {
            let _ = PostThreadMessageW(self.worker_id, WM_QUIT, WPARAM(0), LPARAM(0));
        }
        if let Some(worker) = self.thread.take() {
            let _ = worker.join();
        }
        THREAD.store(0, Ordering::SeqCst);
        CONTACTS.lock().unwrap_or_else(|p| p.into_inner()).clear();
        REGIONS.lock().unwrap_or_else(|p| p.into_inner()).clear();
        TRIGGERS.lock().unwrap_or_else(|p| p.into_inner()).clear();
        TRIGGERED.store(false, Ordering::Relaxed);
        ENTERED.store(0, Ordering::Relaxed);
        CHANGED.store(false, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn controls_retain_only_after_exact_edge_and_release_on_leave() {
        let mut contacts = vec![EdgeContact {
            bounds: awl_core::Rect {
                x: -100,
                y: 0,
                width: 500,
                height: 400,
            },
            retention: [20, 20, 20, 60],
            revealed: [false; 4],
        }];
        *REGIONS.lock().unwrap() = vec![vec![awl_core::Rect {
            x: -45,
            y: 100,
            width: 180,
            height: 80,
        }]];
        assert!(!update_contacts(&mut contacts, 0, 130));
        assert!(!contacts[0].revealed[3]);
        assert!(update_contacts(&mut contacts, -100, 130));
        assert!(contacts[0].revealed[3]);
        assert!(!update_contacts(&mut contacts, 80, 130));
        assert!(contacts[0].revealed[3]);
        assert!(update_contacts(&mut contacts, 160, 130));
        assert!(!contacts[0].revealed[3]);
        assert!(!update_contacts(&mut contacts, 80, 130));
        assert!(!contacts[0].revealed[3]);
        REGIONS.lock().unwrap().clear();
    }
    #[test]
    fn g2_game_mode_edges_do_nothing() {
        let bounds = awl_core::Rect {
            x: 0,
            y: 0,
            width: 800,
            height: 600,
        };
        let mut contacts = vec![EdgeContact {
            bounds,
            retention: [20, 20, 20, 20],
            revealed: [false; 4],
        }];
        // Every edge and corner: nothing reveals, nothing reports a change.
        for (x, y) in [
            (400, 0),
            (0, 300),
            (799, 300),
            (400, 599),
            (0, 0),
            (799, 599),
        ] {
            assert!(!update_contacts_in(&mut contacts, x, y, true));
            assert_eq!(contacts[0].revealed, [false; 4]);
        }
        // A reveal held when game mode turns on lets go.
        contacts[0].revealed = [true, false, false, false];
        assert!(update_contacts_in(&mut contacts, 400, 300, true));
        assert_eq!(contacts[0].revealed, [false; 4]);
        // Off again: the top edge reveals as before.
        assert!(update_contacts_in(&mut contacts, 400, 0, false));
        assert!(contacts[0].revealed.iter().any(|r| *r));
    }
    #[test]
    #[ignore]
    fn native_edge_hook_dedicated_thread_teardown() {
        for _ in 0..3 {
            let hook = Hook::new(Vec::new()).unwrap();
            assert_ne!(hook.worker_id, unsafe { GetCurrentThreadId() });
            assert!(hook.take().0.is_empty());
            drop(hook);
            assert_eq!(THREAD.load(Ordering::SeqCst), 0);
        }
        println!("edge_hook_dedicated_thread=true teardown_cycles=3 no_polling=true");
    }
}

unsafe extern "system" fn mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32
        && WATCH_PRESSES.load(Ordering::Relaxed)
        && [
            WM_LBUTTONDOWN,
            WM_RBUTTONDOWN,
            WM_MBUTTONDOWN,
            WM_XBUTTONDOWN,
        ]
        .contains(&(w.0 as u32))
    {
        let event = unsafe { &*(l.0 as *const MSLLHOOKSTRUCT) };
        if event.flags & 3 == 0 {
            let mut presses = PRESSES.lock().unwrap_or_else(|p| p.into_inner());
            if presses.len() < 32 {
                presses.push([event.pt.x, event.pt.y]);
            }
            unsafe {
                let _ = PostThreadMessageW(
                    THREAD.load(Ordering::Relaxed),
                    crate::pointer::WAKE,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }
    }
    if code == HC_ACTION as i32 && w.0 == WM_MOUSEMOVE as usize {
        // The OS supplies this structure for the duration of this hook call.
        let event = unsafe { &*(l.0 as *const MSLLHOOKSTRUCT) };
        if event.flags & 3 == 0 {
            let changed = CONTACTS
                .lock()
                .map(|mut contacts| update_contacts(&mut contacts, event.pt.x, event.pt.y))
                .unwrap_or(false);
            if changed && !CHANGED.swap(true, Ordering::Relaxed) {
                unsafe {
                    let _ = PostThreadMessageW(
                        THREAD.load(Ordering::Relaxed),
                        crate::pointer::WAKE,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            }
        }
    }
    // Never consume or alter mouse delivery.
    unsafe { CallNextHookEx(None, code, w, l) }
}
