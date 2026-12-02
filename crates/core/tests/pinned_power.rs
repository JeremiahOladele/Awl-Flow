use awl_core::{
    home_dock::{Category as C, Groups, Hit},
    ui_motion::DockMotion,
};
#[test]
fn pinned_is_separate_from_running_views_and_uses_global_slots() {
    let mut s = Groups::default();
    let cats = [C::Music, C::Pinned, C::Social, C::Pinned];
    let l = s.layout(58.5, 900., 1., &cats).unwrap();
    assert_eq!(l.tabs[0].total, 2);
    assert!(s.act(Hit::Section(C::Pinned), &l));
    let l = s.layout(58.5, 900., 1., &cats).unwrap();
    let t = l.tabs.last().unwrap();
    assert_eq!(t.category, C::Pinned);
    assert_eq!(t.slots, vec![1, 3]);
    let r = t.items[1];
    assert_eq!(
        l.hit((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.),
        Some(Hit::CategoryApp(C::Pinned, 3))
    );
    let tiny = s.layout(58.5, 300., 1., &cats).unwrap();
    assert!(tiny.tabs.iter().any(|t| t.category == C::Pinned));
    assert!(tiny.outer[3] < tiny.power[1]);
}
#[test]
fn power_fits_pushes_or_falls_back_without_collapsing_apps() {
    for (count, height, expected) in [(2, 900., 0), (6, 480., 1), (7, 480., 2)] {
        let cats = vec![C::Home; count];
        let mut s = Groups::default();
        s.selected = Some(C::Home);
        let closed = s.layout(58.5, height, 1., &cats).unwrap();
        assert!(s.act(Hit::Power, &closed));
        let open = s.layout(58.5, height, 1., &cats).unwrap();
        assert_eq!(open.tabs[0].items.len(), closed.tabs[0].items.len());
        assert_eq!(open.power_fallback, expected == 2);
        assert_eq!(open.dock_shift < 0., expected == 1);
        let mut m = DockMotion::default();
        m.update(closed, 0.);
        let first = m.update(open.clone(), 0.).0;
        assert_eq!(first.power_progress, 0.);
        assert_eq!(first.power_actions, [first.power; 3]);
        let mid = m.update(open.clone(), 0.05).0;
        // Spring envelope (SPRING_MOTION.md gate 2): past the start, at most 12% beyond the target.
        assert!(mid.power_progress > 0. && mid.power_progress <= 1.12);
        let full = m.update(open.clone(), 0.5).0;
        assert_eq!(full.power_progress, 1.);
        for (i, r) in full.power_actions.iter().enumerate() {
            assert_eq!(
                full.hit((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.),
                Some(Hit::PowerAction(i))
            );
        }
        assert!(s.act(Hit::Power, &full));
        let close = s.layout(58.5, height, 1., &cats).unwrap();
        let reverse = m.update(close.clone(), 0.).0;
        assert_eq!(reverse.power_actions, full.power_actions);
        let (end, active) = m.update(close, 0.5);
        assert!(!active);
        assert_eq!(end.power_progress, 0.);
        assert_eq!(end.panel_progress, 0.);
        assert_eq!(end.power_actions, [end.power; 3]);
    }
}
