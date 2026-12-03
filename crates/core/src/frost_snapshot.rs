//! When to retake the screen snapshot behind the frost (owner, 2026-12-02).
//! Only window changes (open, close, move, minimize, focus) or a wallpaper
//! change make a snapshot stale, and a stale snapshot is retaken only while
//! the border is visible. Nothing here runs on a clock.

/// Quiet period after the last window change before capturing, so a window
/// drag or an open animation captures once, after it settles.
pub const SETTLE_MS: u32 = 300;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capture {
    /// Capture once the windows have been quiet for `SETTLE_MS`.
    Settle,
    /// Capture now: the border just became visible over a stale snapshot.
    Now,
}
impl Capture {
    pub fn delay_ms(self) -> u32 {
        match self {
            Capture::Settle => SETTLE_MS,
            Capture::Now => 0,
        }
    }
}

/// Per-monitor planner. `K` is whatever describes the windows on screen.
#[derive(Debug)]
pub struct Planner<K> {
    key: Option<K>,
    stale: bool,
    /// Windows changed since the last capture taken at a reveal (or at
    /// startup). A settle capture can land mid-animation, so the next panel
    /// opening still captures once (owner report 2026-12-02).
    unseen: bool,
    visible: bool,
}
impl<K> Default for Planner<K> {
    fn default() -> Self {
        Self {
            key: None,
            stale: true,
            unseen: true,
            visible: false,
        }
    }
}
impl<K: PartialEq> Planner<K> {
    /// Observe the current window description and border visibility.
    pub fn observe(&mut self, key: K, visible: bool) -> Option<Capture> {
        if self.key.as_ref() != Some(&key) {
            self.key = Some(key);
            self.stale = true;
            self.unseen = true;
        }
        let was_visible = std::mem::replace(&mut self.visible, visible);
        self.take(was_visible)
    }
    /// The wallpaper changed: the snapshot is stale regardless of windows.
    pub fn invalidate(&mut self) -> Option<Capture> {
        self.stale = true;
        self.unseen = true;
        self.take(self.visible)
    }
    /// A panel or section starts opening (edge reveal, drawer, strip, app
    /// search): capture now if windows changed since the last such capture.
    pub fn reveal(&mut self) -> Option<Capture> {
        if !self.unseen {
            return None;
        }
        self.stale = false;
        self.unseen = false;
        Some(Capture::Now)
    }
    fn take(&mut self, was_visible: bool) -> Option<Capture> {
        if !self.visible || !self.stale {
            return None;
        }
        self.stale = false;
        Some(if was_visible {
            Capture::Settle
        } else {
            self.unseen = false;
            Capture::Now
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn captures_only_for_window_changes_while_visible() {
        let mut p = Planner::default();
        // Startup, visible: one capture at once.
        assert_eq!(p.observe(1, true), Some(Capture::Now));
        // Unchanged windows: never again, however often it is asked.
        for _ in 0..100 {
            assert_eq!(p.observe(1, true), None);
        }
        // A window change while visible: one capture after the settle delay.
        assert_eq!(p.observe(2, true), Some(Capture::Settle));
        assert_eq!(Capture::Settle.delay_ms(), SETTLE_MS);
        assert_eq!(p.observe(2, true), None);
        // Hidden: changes only mark it stale.
        assert_eq!(p.observe(2, false), None);
        assert_eq!(p.observe(3, false), None);
        assert_eq!(p.observe(4, false), None);
        // Shown again over a stale snapshot: exactly one capture, at once.
        assert_eq!(p.observe(4, true), Some(Capture::Now));
        assert_eq!(Capture::Now.delay_ms(), 0);
        assert_eq!(p.observe(4, true), None);
        // Hidden and shown with nothing changed: no capture.
        assert_eq!(p.observe(4, false), None);
        assert_eq!(p.observe(4, true), None);
        // Wallpaper change: visible captures after settling; hidden waits.
        assert_eq!(p.invalidate(), Some(Capture::Settle));
        assert_eq!(p.observe(4, true), None);
        assert_eq!(p.observe(4, false), None);
        assert_eq!(p.invalidate(), None);
        assert_eq!(p.observe(4, true), Some(Capture::Now));
        assert_eq!(p.observe(4, true), None);
    }
    #[test]
    fn first_panel_opening_after_a_change_captures_once() {
        let mut p = Planner::default();
        // Startup capture: nothing unseen, so opening a panel does nothing.
        assert_eq!(p.observe(1, true), Some(Capture::Now));
        assert_eq!(p.reveal(), None);
        // A window change settles and captures, possibly mid-animation...
        assert_eq!(p.observe(2, true), Some(Capture::Settle));
        // ...so the first panel opening retakes it once, at once.
        assert_eq!(p.reveal(), Some(Capture::Now));
        assert_eq!(p.reveal(), None);
        assert_eq!(p.observe(2, true), None);
        // A change whose settle capture has not fired yet: the reveal covers it.
        assert_eq!(p.observe(3, true), Some(Capture::Settle));
        assert_eq!(p.reveal(), Some(Capture::Now));
        // Hidden changes: shown again captures Now and leaves nothing unseen.
        assert_eq!(p.observe(4, false), None);
        assert_eq!(p.observe(4, true), Some(Capture::Now));
        assert_eq!(p.reveal(), None);
        // A wallpaper change is unseen too.
        assert_eq!(p.invalidate(), Some(Capture::Settle));
        assert_eq!(p.reveal(), Some(Capture::Now));
        assert_eq!(p.reveal(), None);
    }
    #[test]
    fn startup_while_hidden_waits_for_the_first_reveal() {
        let mut p = Planner::default();
        assert_eq!(p.observe("a", false), None);
        assert_eq!(p.observe("a", false), None);
        assert_eq!(p.observe("a", true), Some(Capture::Now));
        assert_eq!(p.observe("a", true), None);
    }
}
