//! Independent B3 candidate filtering tests; synthetic tracker records are unit evidence only.
use awl_core::Rect;
use awl_platform::tracking::{Lifecycle, TrackedWindow, Tracker};

fn candidate(hwnd: usize, y: i32) -> TrackedWindow {
    TrackedWindow {
        hwnd,
        identity: Lifecycle {
            pid: 100,
            tid: 200,
            process_created: 300,
        },
        order: 0,
        bounds: Rect {
            x: 160,
            y,
            width: 220,
            height: 180,
        },
        visible: true,
        minimized: false,
        cloaked: false,
        tool: false,
        shell: false,
        taskbar: false,
        maximized: false,
        borderless: false,
    }
}

#[test]
fn section_depth_must_expand_candidate_influence_beyond_border() {
    let mut tracker = Tracker::new();
    tracker.observe(candidate(1, 140)).unwrap();
    let monitor = Rect {
        x: 0,
        y: 0,
        width: 960,
        height: 540,
    };
    assert!(tracker.influences(monitor, 96, true, 100.).is_empty());
    let eligible = tracker.influences(monitor, 96, true, 164.);
    assert_eq!(eligible.len(), 1);
    assert_eq!(eligible[0].y0, 140.);
    // Configuring only the old border influence would silently miss this window.
}

#[test]
fn eligibility_transitions_restore_then_remove_push_candidates_without_enumeration() {
    let mut tracker = Tracker::new();
    let monitor = Rect {
        x: 0,
        y: 0,
        width: 960,
        height: 540,
    };
    let mut window = candidate(1, 140);
    tracker.observe(window.clone()).unwrap();
    let order = tracker.influences(monitor, 96, true, 164.)[0].creation_id;
    for mode in 0..4 {
        window.minimized = mode == 0;
        window.cloaked = mode == 1;
        window.visible = mode != 2;
        window.tool = mode == 3;
        tracker.observe(window.clone()).unwrap();
        assert!(tracker.influences(monitor, 96, true, 164.).is_empty());
        window.minimized = false;
        window.cloaked = false;
        window.visible = true;
        window.tool = false;
        tracker.observe(window.clone()).unwrap();
        assert_eq!(
            tracker.influences(monitor, 96, true, 164.)[0].creation_id,
            order
        );
    }
    tracker.records.remove(&1);
    assert!(tracker.influences(monitor, 96, true, 164.).is_empty());
    assert_eq!(tracker.enumerations, 0);
}

#[test]
fn dpi_conversion_and_taskbar_switch_apply_to_push_candidates() {
    let mut tracker = Tracker::new();
    let mut bar = candidate(1, 0);
    bar.bounds = Rect {
        x: -1200,
        y: 0,
        width: 1200,
        height: 60,
    };
    bar.taskbar = true;
    bar.shell = true;
    tracker.observe(bar).unwrap();
    let monitor = Rect {
        x: -1200,
        y: 0,
        width: 1200,
        height: 675,
    };
    assert!(tracker.influences(monitor, 120, false, 164.).is_empty());
    let windows = tracker.influences(monitor, 120, true, 164.);
    assert_eq!(windows.len(), 1);
    assert_eq!(
        (windows[0].x0, windows[0].x1, windows[0].y1),
        (0., 960., 48.)
    );
}
