use awl_core::drag::{FreeSection, Phase, SectionDrag};
fn home() -> FreeSection {
    FreeSection {
        center: [100., 35.],
        size: [100., 70.],
    }
}
fn moved(dx: f64, dy: f64) -> SectionDrag {
    let mut d = SectionDrag::new(1);
    d.press(0, home().center, home());
    assert!(d.move_to([100. + dx, 35. + dy], 6.));
    d
}
fn settle(d: &mut SectionDrag) {
    for _ in 0..180 {
        d.advance(1. / 60.);
    }
    assert_eq!(d.phase(), Phase::Idle);
    assert_eq!(d.free[0], None);
    assert!(!d.ignores_push(0));
    assert!(!d.advance(1.));
}
#[test]
fn near_home_including_threshold_eases_and_reattaches() {
    let mut d = moved(90., 0.);
    assert!(d.release(90.));
    assert_eq!(d.phase(), Phase::Returning);
    assert!(d.ignores_push(0));
    d.advance(1. / 60.);
    assert!((d.free[0].unwrap().center[0] - 170.2).abs() < 1e-9);
    settle(&mut d);
}
#[test]
fn far_release_and_border_contact_away_from_home_stay_free() {
    // Same top-edge y: visually touching the border is not a snap criterion.
    for offset in [[300., 0.], [0., 300.]] {
        let mut d = moved(offset[0], offset[1]);
        d.release(90.);
        assert_eq!(d.phase(), Phase::Idle);
        assert!(d.ignores_push(0));
        let pose = d.free[0];
        assert!(!d.advance(10.));
        assert_eq!(d.free[0], pose);
    }
}
#[test]
fn escape_and_capture_loss_cancel_use_same_ease() {
    let mut d = moved(300., 200.);
    assert!(d.cancel());
    assert_eq!(d.phase(), Phase::Returning);
    assert_ne!(d.free[0], None);
    assert!(!d.cancel()); // queued capture-loss after release must not restart it
    settle(&mut d);
}
#[test]
fn redrag_from_dropped_or_returning_pose_and_reattach() {
    let mut d = moved(300., 0.);
    d.release(90.);
    let dropped = d.free[0].unwrap();
    d.press(0, dropped.center, dropped);
    d.move_to([120., 35.], 6.);
    assert_eq!(d.free[0].unwrap().center, [120., 35.]);
    d.release(90.);
    d.advance(1. / 60.);
    let returning = d.free[0].unwrap();
    d.press(0, returning.center, returning);
    assert!(!d.is_returning());
    d.release(90.); // plain click on a near-home blob resumes return
    settle(&mut d);
    assert_eq!(SectionDrag::new(1).free[0], None); // runtime-only state
}
#[test]
fn decay_is_frame_time_invariant() {
    let mut a = moved(80., 20.);
    let mut b = moved(80., 20.);
    a.release(90.);
    b.release(90.);
    a.advance(0.15);
    for _ in 0..18 {
        b.advance(1. / 120.);
    }
    for axis in 0..2 {
        assert!((a.free[0].unwrap().center[axis] - b.free[0].unwrap().center[axis]).abs() < 1e-9);
    }
    assert!((a.free[0].unwrap().center[0] - 100.) < 9.);
}
