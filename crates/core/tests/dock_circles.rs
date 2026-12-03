use awl_core::{
    home_dock::{Category as C, Groups, Hit, circle_rect},
    ui_motion::DockMotion,
};
#[test]
fn headers_and_settled_highlights_are_circular_and_travel_stretches_at_every_dpi() {
    for scale in [1., 1.25, 1.5, 2.] {
        let mut s = Groups::default();
        let mut motion = DockMotion::default();
        let cats = [C::Home, C::Music, C::Social];
        let closed = s.layout(58.5, 900., scale, &cats).unwrap();
        for t in &closed.tabs {
            assert_eq!(t.header[2] - t.header[0], 35. * scale);
            assert_eq!(t.header[3] - t.header[1], 35. * scale);
        }
        motion.update(closed, 0.);
        s.hovered = Some(Hit::Home);
        motion.update(s.layout(58.5, 900., scale, &cats).unwrap(), 0.2);
        s.hovered = Some(Hit::Section(C::Social));
        let mut stretched = false;
        for _ in 0..12 {
            let (l, _) = motion.update(s.layout(58.5, 900., scale, &cats).unwrap(), 1. / 60.);
            let r = l.hover_mark.unwrap().rect;
            assert!(r[3] >= r[1]);
            assert!(((r[2] - r[0]) - 35. * scale).abs() < 0.001);
            stretched |= r[3] - r[1] > 35. * scale + 0.01;
        }
        assert!(stretched);
        let (l, active) = motion.update(s.layout(58.5, 900., scale, &cats).unwrap(), 0.5);
        assert!(!active);
        let r = l.hover_mark.unwrap().rect;
        assert!(((r[2] - r[0]) - (r[3] - r[1])).abs() < 0.001);
        s.selected = Some(C::Home);
        let l = s.layout(58.5, 900., scale, &cats).unwrap();
        let t = &l.tabs[0];
        let r = circle_rect(t.items[0]);
        assert_eq!(r[2] - r[0], 35. * scale);
        assert_eq!(r[3] - r[1], 35. * scale);
        assert_eq!(t.items[0][3] - t.items[0][1], 40. * scale);
    }
}

#[test]
fn adjacent_hover_has_stronger_stretch_and_reverses_continuously() {
    let mut state = Groups::default();
    let cats = [C::Home, C::Music];
    let mut motion = DockMotion::default();
    state.hovered = Some(Hit::Home);
    motion.update(state.layout(58.5, 900., 1., &cats).unwrap(), 0.5);
    state.hovered = Some(Hit::Section(C::Music));
    let mut peak = 35.0f32;
    let mut previous = None;
    for _ in 0..6 {
        let (view, _) = motion.update(state.layout(58.5, 900., 1., &cats).unwrap(), 1. / 60.);
        let r = view.hover_mark.unwrap().rect;
        peak = peak.max(r[3] - r[1]);
        previous = Some(r);
    }
    assert!(peak > 35. * 1.35);
    state.hovered = Some(Hit::Home);
    let (reversed, _) = motion.update(state.layout(58.5, 900., 1., &cats).unwrap(), 0.);
    assert_eq!(reversed.hover_mark.unwrap().rect, previous.unwrap());
    let (settled, active) = motion.update(state.layout(58.5, 900., 1., &cats).unwrap(), 0.2);
    assert!(!active);
    let r = settled.hover_mark.unwrap().rect;
    assert!(((r[3] - r[1]) - 35.).abs() < 0.001);
}
