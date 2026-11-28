//! Independent tests for the owner-approved straight-edge-only fillet policy.
use awl_core::{
    BorderField, BorderSpec, ContourCache, FrameGeometry, Rect, WindowBite, WindowSpec,
};

fn bite(id: u64, x0: f64, y0: f64, x1: f64, y1: f64) -> WindowBite {
    WindowBite {
        creation_id: id,
        piece_index: 0,
        x0,
        y0,
        x1,
        y1,
    }
}
fn field(windows: Vec<WindowBite>, spec: WindowSpec, guarded: bool) -> BorderField {
    let f = BorderField::new(960., 540., BorderSpec::default())
        .unwrap()
        .with_windows(windows, spec)
        .unwrap();
    if guarded {
        f.with_straight_edge_guard()
    } else {
        f
    }
}

#[test]
fn unrelated_windows_and_zero_fillet_leave_original_field_bit_identical() {
    for windows in [vec![], vec![bite(1, 300., 100., 600., 400.)]] {
        let old = field(windows.clone(), WindowSpec::default(), false);
        let new = field(windows, WindowSpec::default(), true);
        for x in (0..=960).step_by(20) {
            for y in (0..=540).step_by(20) {
                assert_eq!(
                    old.sample(x as f64, y as f64).to_bits(),
                    new.sample(x as f64, y as f64).to_bits()
                );
            }
        }
    }
    let make = || {
        BorderField::new(
            960.,
            540.,
            BorderSpec {
                end_fillet: 0.,
                ..BorderSpec::default()
            },
        )
        .unwrap()
        .with_windows(vec![bite(1, 240., 0., 720., 180.)], WindowSpec::default())
        .unwrap()
    };
    let old = make();
    let new = make().with_straight_edge_guard();
    for x in (0..=960).step_by(5) {
        for y in [0., 0.25, 1., 18., 30.] {
            assert_eq!(
                old.sample(x as f64, y).to_bits(),
                new.sample(x as f64, y).to_bits()
            );
        }
    }
}

#[test]
fn all_four_straight_rims_disappear_without_changing_protected_corners() {
    for (w, center, corner) in [
        (bite(1, 240., 0., 720., 180.), (480., 0.), (240., 0.)),
        (bite(1, 800., 140., 960., 400.), (960., 270.), (960., 140.)),
        (bite(1, 240., 400., 720., 540.), (480., 540.), (240., 540.)),
        (bite(1, 0., 140., 180., 400.), (0., 270.), (0., 140.)),
    ] {
        let old = field(vec![w], WindowSpec::default(), false);
        let new = field(vec![w], WindowSpec::default(), true);
        assert!(
            old.sample(center.0, center.1) < 0.,
            "fixture must expose old rim: {center:?}"
        );
        assert!(
            new.sample(center.0, center.1) >= 0.,
            "straight rim persists: {center:?}"
        );
        for delta in [-1., 0., 1., 8., 17., 18.] {
            let p = if center.1 == 0. || center.1 == 540. {
                (corner.0 + delta, corner.1)
            } else {
                (corner.0, corner.1 + delta)
            };
            assert_eq!(
                new.sample(p.0, p.1).to_bits(),
                old.sample(p.0, p.1).to_bits(),
                "corner changed: {p:?}"
            );
        }
    }
}

#[test]
fn monitor_corner_is_preserved_but_square_maximize_exclusion_remains_absolute() {
    let w = bite(1, 0., 0., 480., 270.);
    let old = field(vec![w], WindowSpec::default(), false);
    let new = field(vec![w], WindowSpec::default(), true);
    for x in [0., 0.125, 4., 9., 17., 18.] {
        for y in [0., 0.125, 4., 9., 17., 18.] {
            assert_eq!(old.sample(x, y).to_bits(), new.sample(x, y).to_bits());
        }
    }
    let max = new.without_rects(vec![w]).unwrap();
    for (x, y) in [(0., 0.), (480., 0.), (0., 270.), (480., 270.), (240., 135.)] {
        assert!(max.sample(x, y) > 1e6, "maximize left coverage at {x},{y}");
    }
}

#[test]
fn radius_margin_and_narrow_span_are_finite_and_taper_is_c1() {
    for radius in [0., 18., 50.] {
        for margin in [0., 14., 35.] {
            let spec = WindowSpec {
                corner_radius: radius,
                margin,
                ..WindowSpec::default()
            };
            let old = field(vec![bite(1, 240., 0., 720., 180.)], spec, false);
            let new = field(vec![bite(1, 240., 0., 720., 180.)], spec, true);
            for x in [240., 241., 248., 257., 258.] {
                if x <= 240. + radius {
                    assert_eq!(old.sample(x, 0.).to_bits(), new.sample(x, 0.).to_bits());
                }
            }
            for x in 200..760 {
                assert!(new.sample(x as f64, 0.).is_finite());
            }
        }
    }
    let new = field(
        vec![bite(1, 240., 0., 720., 180.)],
        WindowSpec::default(),
        true,
    );
    // The default protected endpoint is258; the20-DIP cap reaches full weight at278.
    // One-sided scalar slopes at either join converge to the same zero slope.
    for join in [258., 278.] {
        let h = 0.001;
        let left = (new.sample(join, 0.) - new.sample(join - h, 0.)) / h;
        let right = (new.sample(join + h, 0.) - new.sample(join, 0.)) / h;
        assert!(
            (left - right).abs() < 1e-3,
            "cap derivative jump at {join}: {left}/{right}"
        );
    }
    for width in [1., 35., 36., 37., 40.] {
        let f = field(
            vec![bite(1, 300., 0., 300. + width, 100.)],
            WindowSpec::default(),
            true,
        );
        for i in 0..200 {
            assert!(f.sample(299. + i as f64 * 0.25, 0.).is_finite());
        }
    }
}

#[test]
fn overlapping_guards_preserve_creation_order_semantics() {
    let a = bite(2, 300., 0., 700., 100.);
    let b = bite(1, 301., 2., 701., 100.);
    let c = bite(3, 302., 4., 702., 100.);
    let f = field(vec![a, b, c], WindowSpec::default(), true);
    let shuffled = field(vec![c, a, b], WindowSpec::default(), true);
    let reversed = field(
        vec![
            WindowBite {
                creation_id: 1,
                piece_index: 0,
                ..a
            },
            WindowBite {
                creation_id: 2,
                piece_index: 0,
                ..b
            },
            c,
        ],
        WindowSpec::default(),
        true,
    );
    let mut order_matters = false;
    for x in (250..760).step_by(3) {
        for y in (0..70).step_by(3) {
            let p = (x as f64, y as f64);
            assert_eq!(
                f.sample(p.0, p.1).to_bits(),
                shuffled.sample(p.0, p.1).to_bits()
            );
            order_matters |= (f.sample(p.0, p.1) - reversed.sample(p.0, p.1)).abs() > 1e-10;
        }
    }
    assert!(
        order_matters,
        "guard must not erase original noncommutative overlap semantics"
    );
}

fn segments(f: &FrameGeometry) -> Vec<[(u64, u64); 2]> {
    let mut result = Vec::new();
    for p in &f.polygons {
        for i in 0..p.len() {
            let a = p[i];
            let b = p[(i + 1) % p.len()];
            let mut pair = [
                (a.x.to_bits(), a.y.to_bits()),
                (b.x.to_bits(), b.y.to_bits()),
            ];
            pair.sort();
            result.push(pair);
        }
    }
    result.sort();
    result
}

#[test]
fn enabling_guard_and_window_changes_invalidate_cached_geometry() {
    let bounds = Rect {
        x: 0,
        y: 0,
        width: 240,
        height: 180,
    };
    let mut cache = ContourCache::default();
    for (enabled, x0, x1) in [
        (false, 30., 125.),
        (true, 30., 125.),
        (true, 50., 145.),
        (true, 30., 125.),
    ] {
        let f = BorderField::new(240., 180., BorderSpec::default())
            .unwrap()
            .with_windows(vec![bite(1, x0, 0., x1, 60.)], WindowSpec::default())
            .unwrap();
        let f = if enabled {
            f.with_straight_edge_guard()
        } else {
            f
        };
        let cached = FrameGeometry::from_field_cached(bounds, 96, &f, &mut cache).unwrap();
        let fresh = FrameGeometry::from_field(bounds, 96, &f).unwrap();
        assert_eq!(
            segments(&cached),
            segments(&fresh),
            "cache stale: guard={enabled}, x0={x0}"
        );
    }
}
