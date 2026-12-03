use awl_core::{
    home_dock::{Category as C, Groups, Hit},
    ui_motion::DockMotion,
};
#[test]
fn icons_grow_when_revealed_and_hover_travels_continuously() {
    let cats = [C::Music, C::Music, C::Social];
    let mut state = Groups::default();
    let mut m = DockMotion::default();
    let a = m.update(state.layout(58.5, 900., 1., &cats).unwrap(), 0.).0;
    state.act(Hit::Section(C::Music), &a);
    let opened = m.update(state.layout(58.5, 900., 1., &cats).unwrap(), 0.).0;
    assert!(opened.tabs[1].item_scale.iter().all(|v| *v == 0.));
    let mid = m
        .update(state.layout(58.5, 900., 1., &cats).unwrap(), 0.05)
        .0;
    // Spring envelope (SPRING_MOTION.md gate 2): past the start, at most 12% beyond the target.
    assert!(mid.tabs[1].item_scale.iter().any(|v| *v > 0. && *v <= 1.12));
    let full = m
        .update(state.layout(58.5, 900., 1., &cats).unwrap(), 0.5)
        .0;
    assert!(full.tabs[1].item_scale.iter().all(|v| *v == 1.));
    state.hovered = Some(Hit::Home);
    let home = m
        .update(state.layout(58.5, 900., 1., &cats).unwrap(), 0.2)
        .0
        .hover_mark
        .unwrap();
    state.hovered = Some(Hit::Section(C::Social));
    let start = m.update(state.layout(58.5, 900., 1., &cats).unwrap(), 0.).0;
    assert_eq!(start.hover_mark.unwrap().rect, home.rect);
    let mid = m
        .update(state.layout(58.5, 900., 1., &cats).unwrap(), 0.05)
        .0;
    let destination = mid.tabs[2].header;
    let rect = mid.hover_mark.unwrap().rect;
    assert!(rect[1] > home.rect[1] && rect[1] < destination[1]);
    state.hovered = Some(Hit::Home);
    let reverse = m.update(state.layout(58.5, 900., 1., &cats).unwrap(), 0.).0;
    assert_eq!(reverse.hover_mark.unwrap().rect, rect);
    assert!(
        !m.update(state.layout(58.5, 900., 1., &cats).unwrap(), 0.5)
            .1
    );
    state.hovered = None;
    let (gone, active) = m.update(state.layout(58.5, 900., 1., &cats).unwrap(), 0.5);
    assert!(!active);
    assert!(gone.hover_mark.is_none());
}
