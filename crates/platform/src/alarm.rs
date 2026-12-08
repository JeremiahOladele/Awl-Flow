//! One-shot wake at a deadline (AWL_135): one thread waits on a condition
//! variable until the deadline, wakes the overlay thread once, then waits
//! with no timeout. No deadline = no wakes and no work.
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

#[derive(Default)]
struct State {
    deadline: Option<Instant>,
    quit: bool,
}
pub struct Alarm {
    shared: Arc<(Mutex<State>, Condvar)>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Alarm {
    pub fn new(wake: u32) -> Self {
        let shared = Arc::new((Mutex::new(State::default()), Condvar::new()));
        let worker = shared.clone();
        let thread = std::thread::spawn(move || {
            let (lock, cv) = &*worker;
            let Ok(mut s) = lock.lock() else {
                return;
            };
            loop {
                if s.quit {
                    return;
                }
                match s.deadline {
                    None => match cv.wait(s) {
                        Ok(g) => s = g,
                        Err(_) => return,
                    },
                    Some(d) => {
                        let now = Instant::now();
                        if now >= d {
                            s.deadline = None;
                            crate::wake_thread(wake);
                            continue;
                        }
                        match cv.wait_timeout(s, d - now) {
                            Ok((g, _)) => s = g,
                            Err(_) => return,
                        }
                    }
                }
            }
        });
        Self {
            shared,
            thread: Some(thread),
        }
    }
    /// Wake once after `after` (None = cancel). Setting the same deadline
    /// again is cheap.
    pub fn set(&self, after: Option<Duration>) {
        let (lock, cv) = &*self.shared;
        if let Ok(mut s) = lock.lock() {
            let deadline = after.map(|a| Instant::now() + a);
            let same = match (s.deadline, deadline) {
                (Some(a), Some(b)) => a.max(b) - a.min(b) < Duration::from_millis(2),
                (None, None) => true,
                _ => false,
            };
            if !same {
                s.deadline = deadline;
                cv.notify_one();
            }
        }
    }
}
impl Drop for Alarm {
    fn drop(&mut self) {
        let (lock, cv) = &*self.shared;
        if let Ok(mut s) = lock.lock() {
            s.quit = true;
            cv.notify_one();
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
