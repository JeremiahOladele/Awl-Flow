//! Independent owner-scoped guard checks; no numeric image gate is modified here.
use awl_core::{
    BorderField, BorderSpec, ContourCache, FrameGeometry, Rect, WindowBite, WindowSpec,
};

fn window(id: u64, x0: f64, y0: f64, x1: f64, y1: f64) -> WindowBite {
    WindowBite {
        creation_id: id,
        piece_index: 0,
        x0,
        y0,
        x1,
        y1,
    }
}
fn field(windows: Vec<WindowBite>, guard: bool) -> BorderField {
    let f = BorderField::new(320., 180., BorderSpec::default())
        .unwrap()
        .with_windows(windows, WindowSpec::default())
        .unwrap();
    if guard {
        f.with_straight_edge_guard()
    } else {
        f
    }
}

#[test]
fn guard_never_adds_paint_and_interior_only_window_leaves_original_bits() {
    let cases = [
        vec![window(1, 80., 0., 240., 100.)],
        vec![window(1, 0., 40., 100., 140.)],
        vec![window(1, 220., 40., 320., 140.)],
        vec![window(1, 80., 80., 240., 180.)],
        vec![
            window(1, -20., -20., 140., 100.),
            window(2, 100., -10., 250., 110.),
        ],
        vec![window(1, 40., 30., 280., 150.)],
    ];
    for windows in cases {
        let interior_only = windows.len() == 1 && windows[0].x0 == 40.;
        let before = field(windows.clone(), false);
        let after = field(windows, true);
        for iy in 0..=90 {
            for ix in 0..=160 {
                let (x, y) = (ix as f64 * 2., iy as f64 * 2.);
                let a = before.sample(x, y);
                let b = after.sample(x, y);
                assert!(b >= a, "guard added paint at ({x},{y}): {a} -> {b}");
                if interior_only {
                    assert_eq!(a.to_bits(), b.to_bits());
                }
            }
        }
    }
}

#[test]
fn protected_corner_zones_and_cap_zero_keep_original_bits() {
    let w = window(1, 80., 0., 240., 100.);
    let before = field(vec![w], false);
    let after = field(vec![w], true);
    // Configured raw-window radius 18: the straight projection starts at98/ends222.
    for x in [79., 80., 85., 97.999, 98., 222., 222.001, 235., 240., 241.] {
        for y in [0., 0.001, 1., 5., 17., 30., 100., 179.] {
            assert_eq!(before.sample(x, y).to_bits(), after.sample(x, y).to_bits());
        }
    }
    let spec = BorderSpec {
        end_fillet: 0.,
        ..Default::default()
    };
    let base = BorderField::new(320., 180., spec.clone())
        .unwrap()
        .with_windows(vec![w], WindowSpec::default())
        .unwrap();
    let guarded = BorderField::new(320., 180., spec)
        .unwrap()
        .with_windows(vec![w], WindowSpec::default())
        .unwrap()
        .with_straight_edge_guard();
    for x in 0..=320 {
        assert_eq!(
            base.sample(x as f64, 0.25).to_bits(),
            guarded.sample(x as f64, 0.25).to_bits()
        );
    }
}

#[test]
fn guard_obeys_creation_ids_and_builder_order_rebuilds_spans() {
    let a = window(7, 40., -10., 200., 90.);
    let b = window(2, 100., -20., 280., 100.);
    let canonical = field(vec![a, b], true);
    let reversed = field(vec![b, a], true);
    let enabled_first = BorderField::new(320., 180., BorderSpec::default())
        .unwrap()
        .with_straight_edge_guard()
        .with_windows(vec![a, b], WindowSpec::default())
        .unwrap();
    for x in 0..=320 {
        for y in [0., 0.25, 1., 10., 30., 80., 179.] {
            let value = canonical.sample(x as f64, y).to_bits();
            assert_eq!(value, reversed.sample(x as f64, y).to_bits());
            assert_eq!(value, enabled_first.sample(x as f64, y).to_bits());
        }
    }
}

#[test]
fn guard_cache_toggle_move_removal_equals_fresh_contours() {
    let outer = Rect {
        x: -30,
        y: 50,
        width: 320,
        height: 180,
    };
    let mut cache = ContourCache::default();
    let scenarios = [
        (false, vec![window(1, 50., -5., 180., 90.)]),
        (true, vec![window(1, 50., -5., 180., 90.)]),
        (true, vec![window(1, 120., -5., 260., 90.)]),
        (true, vec![window(1, 10., 20., 110., 160.)]),
        (true, vec![]),
        (false, vec![]),
    ];
    for (guard, windows) in scenarios {
        let f = field(windows, guard);
        let reused = FrameGeometry::from_field_cached(outer, 96, &f, &mut cache).unwrap();
        let fresh = FrameGeometry::from_field(outer, 96, &f).unwrap();
        assert_eq!(reused.polygons, fresh.polygons, "stale guarded contour");
        let repeat = FrameGeometry::from_field_cached(outer, 96, &f, &mut cache).unwrap();
        assert_eq!(repeat.polygons, fresh.polygons);
        assert_eq!(cache.rebuilt_tiles, 0);
    }
}
