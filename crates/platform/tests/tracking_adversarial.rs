//! Independent B2 tests call the shipped tracker and bounded event queue, without OS mutation.
use awl_core::Rect;
use awl_platform::tracking::{EventQueue, Lifecycle, TrackedWindow, Tracker, WindowEvent};
use windows::Win32::UI::WindowsAndMessaging::*;

fn window(hwnd: usize) -> TrackedWindow {
    TrackedWindow {
        hwnd,
        identity: Lifecycle {
            pid: 100,
            tid: 200,
            process_created: 300,
        },
        order: 0,
        bounds: Rect {
            x: 10,
            y: 20,
            width: 100,
            height: 80,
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
fn event(hwnd: usize, event: u32, time: u32) -> WindowEvent {
    WindowEvent { hwnd, event, time }
}

#[test]
fn observed_order_is_stable_across_geometry_and_eligibility_changes() {
    let mut tracker = Tracker::new();
    assert!(tracker.observe(window(10)).unwrap());
    assert!(tracker.observe(window(20)).unwrap());
    let first = tracker.records[&10].order;
    let second = tracker.records[&20].order;
    assert!(first < second);
    assert!(!tracker.observe(window(10)).unwrap());
    let mut moved = window(10);
    moved.bounds.x = 30;
    assert!(tracker.observe(moved.clone()).unwrap());
    assert_eq!(tracker.records[&10].order, first);
    moved.minimized = true;
    tracker.observe(moved.clone()).unwrap();
    assert_eq!(tracker.records[&10].order, first);
    moved.minimized = false;
    moved.cloaked = true;
    tracker.observe(moved.clone()).unwrap();
    assert_eq!(tracker.records[&10].order, first);
    moved.cloaked = false;
    tracker.observe(moved).unwrap();
    assert_eq!(tracker.records[&10].order, first);
    assert_eq!(tracker.records[&20].order, second);
}

#[test]
fn reused_handle_pid_thread_or_process_birth_gets_new_order() {
    for change in 0..3 {
        let mut tracker = Tracker::new();
        tracker.observe(window(10)).unwrap();
        let original = tracker.records[&10].order;
        let mut reused = window(10);
        match change {
            0 => reused.identity.pid += 1,
            1 => reused.identity.tid += 1,
            _ => reused.identity.process_created += 1,
        }
        tracker.observe(reused).unwrap();
        assert!(tracker.records[&10].order > original);
        assert_eq!(tracker.records.len(), 1);
    }
}

#[test]
fn taskbar_exception_and_every_visibility_exclusion_are_explicit() {
    let ordinary = window(10);
    assert!(ordinary.eligible(false));
    for change in 0..7 {
        let mut rejected = ordinary.clone();
        match change {
            0 => rejected.visible = false,
            1 => rejected.minimized = true,
            2 => rejected.cloaked = true,
            3 => rejected.tool = true,
            4 => rejected.shell = true,
            5 => rejected.bounds.width = 0,
            _ => rejected.bounds.height = -1,
        }
        assert!(!rejected.eligible(true), "accepted exclusion {change}");
    }
    let mut taskbar = ordinary;
    taskbar.taskbar = true;
    taskbar.tool = true;
    taskbar.shell = true;
    assert!(taskbar.eligible(true));
    assert!(!taskbar.eligible(false));
    taskbar.cloaked = true;
    assert!(!taskbar.eligible(true));
    taskbar.cloaked = false;
    taskbar.minimized = true;
    assert!(!taskbar.eligible(true));
}

#[test]
fn collapsed_auto_hidden_taskbar_never_carves_but_revealed_taskbar_obeys_policy() {
    let monitor = Rect {
        x: 0,
        y: 0,
        width: 1600,
        height: 900,
    };
    let mut tracker = Tracker::new();
    let mut taskbar = window(30);
    taskbar.taskbar = true;
    taskbar.tool = true;
    taskbar.shell = true;
    taskbar.bounds = Rect {
        x: 0,
        y: 898,
        width: 1600,
        // Explorer's raw collapsed window may remain 48px high beyond the
        // monitor edge; only its 2px intersection is actually visible.
        height: 48,
    };
    tracker.observe(taskbar.clone()).unwrap();
    assert!(tracker.influences(monitor, 96, true, 14.).is_empty());
    assert!(tracker.influences(monitor, 96, false, 14.).is_empty());

    // EVENT_OBJECT_LOCATIONCHANGE refreshes the same record when Explorer reveals it.
    taskbar.bounds = Rect {
        x: 0,
        y: 852,
        width: 1600,
        height: 48,
    };
    tracker.observe(taskbar).unwrap();
    assert_eq!(tracker.influences(monitor, 96, true, 14.).len(), 1);
    assert!(tracker.influences(monitor, 96, false, 14.).is_empty());
}

#[test]
fn influence_order_dpi_conversion_and_monitor_exclusion_use_real_snapshot() {
    let mut tracker = Tracker::new();
    let monitor = Rect {
        x: -1600,
        y: -100,
        width: 1600,
        height: 900,
    };
    let mut first = window(10);
    first.bounds = Rect {
        x: -1590,
        y: -90,
        width: 200,
        height: 100,
    };
    tracker.observe(first).unwrap();
    let mut outside = window(20);
    outside.bounds.x = 1000;
    tracker.observe(outside).unwrap();
    let mut taskbar = window(30);
    taskbar.bounds = Rect {
        x: -1600,
        y: 760,
        width: 1600,
        height: 40,
    };
    taskbar.taskbar = true;
    taskbar.tool = true;
    taskbar.shell = true;
    tracker.observe(taskbar).unwrap();
    let bites = tracker.influences(monitor, 120, true, 14.);
    assert_eq!(bites.len(), 2);
    assert!(bites[0].creation_id < bites[1].creation_id);
    assert_eq!(
        (bites[0].x0, bites[0].y0, bites[0].x1, bites[0].y1),
        (8., 8., 168., 88.)
    );
    assert_eq!(tracker.influences(monitor, 120, false, 14.).len(), 1);
    assert_eq!(
        tracker.enumerations, 0,
        "pure snapshots unexpectedly enumerate the OS"
    );
}

#[test]
fn event_coalescing_never_crosses_lifecycle_or_other_window() {
    let mut queue = EventQueue::new();
    queue.push(event(10, EVENT_OBJECT_LOCATIONCHANGE, 1));
    queue.push(event(10, EVENT_OBJECT_LOCATIONCHANGE, 2));
    queue.push(event(10, EVENT_OBJECT_DESTROY, 3));
    queue.push(event(10, EVENT_OBJECT_CREATE, 4));
    queue.push(event(10, EVENT_OBJECT_LOCATIONCHANGE, 5));
    queue.push(event(20, EVENT_OBJECT_LOCATIONCHANGE, 6));
    queue.push(event(10, EVENT_OBJECT_LOCATIONCHANGE, 7));
    let (events, lost) = queue.take();
    assert!(!lost);
    assert_eq!(
        events.iter().map(|e| e.time).collect::<Vec<_>>(),
        vec![2, 3, 4, 5, 6, 7]
    );
    assert!(queue.take().0.is_empty());
}

#[test]
fn overflow_is_bounded_signaled_and_cleared_by_take() {
    let mut queue = EventQueue::new();
    for time in 0..5000 {
        queue.push(event(10, EVENT_OBJECT_CREATE, time));
    }
    let (events, lost) = queue.take();
    assert!(lost);
    assert_eq!(events.len(), 4096);
    assert_eq!(events.first().unwrap().time, 0);
    assert_eq!(events.last().unwrap().time, 4095);
    assert!(!queue.take().1);
    queue.push(event(20, EVENT_OBJECT_HIDE, 6000));
    assert_eq!(
        queue.take(),
        (vec![event(20, EVENT_OBJECT_HIDE, 6000)], false)
    );
}

#[test]
fn tracking_record_budget_rejects_new_and_allows_existing_updates() {
    let mut tracker = Tracker::new();
    for hwnd in 1..=1024 {
        tracker.observe(window(hwnd)).unwrap();
    }
    assert!(tracker.observe(window(1025)).is_err());
    assert_eq!(tracker.records.len(), 1024);
    let mut existing = window(1);
    existing.visible = false;
    assert!(tracker.observe(existing).unwrap());
    assert_eq!(tracker.records.len(), 1024);
}

#[test]
fn covers_requires_full_monitor_bounds_and_opaque_snapshots_filter_state() {
    let monitor = Rect {
        x: -1600,
        y: -100,
        width: 1600,
        height: 900,
    };
    let mut full = window(10);
    full.bounds = monitor;
    assert!(full.covers(monitor));
    full.bounds.height -= 1;
    assert!(!full.covers(monitor));
    full.bounds = monitor;
    full.maximized = true;
    let mut tracker = Tracker::new();
    tracker.observe(full).unwrap();
    assert_eq!(
        tracker.opaque_rects(monitor),
        vec![Rect {
            x: 0,
            y: 0,
            width: 1600,
            height: 900
        }]
    );
    let mut hidden = window(20);
    hidden.maximized = true;
    hidden.cloaked = true;
    tracker.observe(hidden).unwrap();
    assert_eq!(tracker.opaque_rects(monitor).len(), 1);
}

#[test]
#[ignore = "read-only native foreground check; root supplies expected real app PID after GUI scenario"]
fn real_foreground_pid_matches_owner_scenario() {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let expected: u32 = std::env::var("AWL_EXPECT_FOREGROUND_PID")
        .expect("AWL_EXPECT_FOREGROUND_PID must identify the real scenario app")
        .parse()
        .expect("expected PID must be an unsigned integer");
    let hwnd = unsafe { GetForegroundWindow() };
    let mut actual = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut actual));
    }
    println!("foreground_pid={actual} expected_pid={expected}");
    assert_ne!(actual, 0, "native foreground query returned no PID");
    assert_eq!(actual, expected, "the actual foreground process changed");
}

#[test]
fn same_process_reused_handle_and_duplicate_create_preserve_lifecycle_order() {
    let mut tracker = Tracker::new();
    tracker.observe(window(10)).unwrap();
    tracker.note_create(10);
    tracker.observe(window(10)).unwrap();
    let old = tracker.records[&10].order;
    tracker.note_create(10);
    tracker.observe(window(10)).unwrap();
    assert_eq!(
        tracker.records[&10].order, old,
        "duplicate shell/WinEvent CREATE is not a new lifecycle"
    );
    tracker.note_destroy(10, true);
    assert_eq!(
        tracker.records[&10].order, old,
        "late destroy must not immediately remove reused current HWND"
    );
    tracker.note_create(10);
    tracker.observe(window(10)).unwrap();
    assert!(
        tracker.records[&10].order > old,
        "same PID/thread/process birth still gets a new lifetime after destroy/create"
    );
    tracker.note_destroy(10, false);
    assert!(!tracker.records.contains_key(&10));
    tracker.note_create(10);
    tracker.observe(window(10)).unwrap();
    assert!(tracker.records[&10].order > old);
}

#[test]
fn same_process_handle_reuse_after_queued_destroy_resets_order_once() {
    let mut tracker = Tracker::new();
    tracker.note_create(10);
    tracker.observe(window(10)).unwrap();
    let original = tracker.records[&10].order;
    // The old DESTROY is processed after the numeric HWND is already reused.
    tracker.note_destroy(10, true);
    assert_eq!(
        tracker.records[&10].order, original,
        "stale destroy must not delete live replacement blindly"
    );
    tracker.note_create(10);
    tracker.observe(window(10)).unwrap();
    let replacement = tracker.records[&10].order;
    assert!(
        replacement > original,
        "same PID/TID/birth reuse still needs a new lifetime order"
    );
    tracker.note_create(10);
    tracker.observe(window(10)).unwrap();
    assert_eq!(
        tracker.records[&10].order, replacement,
        "duplicate shell/WinEvent CREATE must not churn order"
    );
    tracker.note_destroy(10, false);
    assert!(!tracker.records.contains_key(&10));
    tracker.note_create(10);
    tracker.observe(window(10)).unwrap();
    assert!(tracker.records[&10].order > replacement);
}

#[test]
fn interior_motion_outside_border_influence_is_culled_before_render() {
    let monitor = Rect {
        x: 0,
        y: 0,
        width: 1600,
        height: 900,
    };
    let mut tracker = Tracker::new();
    let mut interior = window(10);
    interior.bounds = Rect {
        x: 500,
        y: 300,
        width: 300,
        height: 200,
    };
    tracker.observe(interior.clone()).unwrap();
    assert!(tracker.influences(monitor, 96, true, 100.).is_empty());
    interior.bounds.x += 20;
    tracker.observe(interior.clone()).unwrap();
    assert!(tracker.influences(monitor, 96, true, 100.).is_empty());
    interior.bounds.x = 50;
    tracker.observe(interior).unwrap();
    assert_eq!(tracker.influences(monitor, 96, true, 100.).len(), 1);
}

/// One-time read-only diagnostic; never used by the running shell's event loop.
#[test]
#[ignore = "requires the owner's live Explorer taskbar; records no personal app metadata"]
fn native_taskbar_policy_snapshot() {
    let mut tracker = Tracker::new();
    tracker.enumerate(false).unwrap();
    // Read-only provenance check after the owner quits the old WPF shell.
    // Never log unrelated process names, paths, window titles, or content.
    let mut other_awl_windows = 0;
    for w in tracker.records.values() {
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::System::Threading::*;
        use windows::core::PWSTR;
        let Ok(process) =
            (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, w.identity.pid) })
        else {
            continue;
        };
        let mut buffer = [0u16; 32768];
        let mut length = buffer.len() as u32;
        let queried = unsafe {
            QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_WIN32,
                PWSTR(buffer.as_mut_ptr()),
                &mut length,
            )
        };
        let _ = unsafe { CloseHandle(process) };
        if queried.is_err() {
            continue;
        }
        let path = String::from_utf16_lossy(&buffer[..length as usize]);
        let leaf = std::path::Path::new(&path)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        if leaf.to_ascii_lowercase().contains("awl")
            && !leaf.eq_ignore_ascii_case("Awl-Flow.exe")
            && !leaf.eq_ignore_ascii_case("Awl-Rust-Dev.exe")
        {
            other_awl_windows += 1;
            println!(
                "other_awl_named_tracked_window pid={} exe={leaf}",
                w.identity.pid
            );
        }
    }
    println!("other_awl_named_tracked_windows={other_awl_windows} titles_logged=false");
    assert_eq!(
        other_awl_windows, 0,
        "old Awl must be closed for isolated taskbar evidence"
    );
    let mut taskbars: Vec<_> = tracker.records.values().filter(|w| w.taskbar).collect();
    taskbars.sort_by_key(|w| w.hwnd);
    println!(
        "taskbar_candidates={} diagnostic_enumerations={}",
        taskbars.len(),
        tracker.enumerations
    );
    for w in taskbars {
        println!(
            "taskbar hwnd={:x} bounds={:?} visible={} minimized={} cloaked={} yield_true_eligible={} yield_false_eligible={}",
            w.hwnd,
            w.bounds,
            w.visible,
            w.minimized,
            w.cloaked,
            w.eligible(true),
            w.eligible(false)
        );
        let monitor = awl_platform::monitors()
            .unwrap()
            .into_iter()
            .find(|m| {
                w.bounds.x < m.bounds.right()
                    && w.bounds.right() > m.bounds.x
                    && w.bounds.y < m.bounds.bottom()
                    && w.bounds.bottom() > m.bounds.y
            })
            .expect("taskbar overlaps a monitor")
            .bounds;
        println!(
            "taskbar final_bites yield_true={} yield_false={}",
            tracker.influences(monitor, 96, true, 14.).len(),
            tracker.influences(monitor, 96, false, 14.).len()
        );
        assert!(!w.eligible(false));
        assert_eq!(w.eligible(true), w.visible && !w.minimized && !w.cloaked);
    }
    for monitor in awl_platform::monitors().unwrap() {
        println!(
            "monitor bounds={:?} work={:?}",
            monitor.bounds, monitor.work
        );
    }
}
