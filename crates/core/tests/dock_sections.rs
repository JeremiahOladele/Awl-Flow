use awl_core::{
    home_dock::{Category as C, Groups, Hit},
    ui_motion::DockMotion,
};

#[test]
fn exclusive_sections_filter_global_slots_and_keep_icon_padding() {
    let categories = [C::Home, C::Media, C::Music, C::Games, C::Social, C::Social];
    let mut state = Groups::default();
    let closed = state.layout(58.5, 900., 1., &categories).unwrap();
    assert_eq!(closed.tabs.len(), 5);
    assert_eq!(closed.tabs[0].total, 6);
    assert_eq!(closed.tabs[4].total, 2);
    for tab in &closed.tabs {
        assert_eq!(tab.bounds[2] - tab.bounds[0], 35.);
    }
    state.act(Hit::Section(C::Music), &closed);
    let music = state.layout(58.5, 900., 1., &categories).unwrap();
    assert_eq!(music.tabs.iter().filter(|t| t.selection == 1.).count(), 1);
    assert_eq!(music.tabs[2].slots, vec![2]);
    let row = music.tabs[2].items[0];
    assert_eq!(
        music.hit((row[0] + row[2]) / 2., (row[1] + row[3]) / 2.),
        Some(Hit::CategoryApp(C::Music, 2))
    );
    state.act(Hit::Section(C::Social), &music);
    let social = state.layout(58.5, 900., 1., &categories).unwrap();
    assert_eq!(social.tabs[4].slots, vec![4, 5]);
    assert!(social.tabs[2].slots.is_empty());
    assert_eq!(social.tabs.iter().filter(|t| t.selection == 1.).count(), 1);
    state.act(Hit::Home, &social);
    assert_eq!(
        state.layout(58.5, 900., 1., &categories).unwrap().tabs[0].slots,
        vec![0, 1, 2, 3, 4, 5]
    );
    state.sync(&[]);
    assert_eq!(state.layout(58.5, 900., 1., &[]).unwrap().tabs.len(), 1);
    state.selected = Some(C::Social);
    state.sync(&[]);
    assert_eq!(state.selected, None);
}

#[test]
fn filtered_pages_reach_all_entries_at_multiple_dpis() {
    let categories: Vec<C> = (0..128)
        .map(|i| if i % 2 == 0 { C::Music } else { C::Social })
        .collect();
    for scale in [1., 1.25, 1.5, 2.] {
        let mut state = Groups::default();
        state.selected = Some(C::Social);
        let mut seen = vec![false; 128];
        loop {
            let l = state.layout(58.5, 480., scale, &categories).unwrap();
            let tab = l.tabs.iter().find(|t| t.category == C::Social).unwrap();
            assert!(l.outer[3] < l.power[1]);
            for slot in &tab.slots {
                assert_eq!(slot % 2, 1);
                seen[*slot] = true;
            }
            if !state.act(Hit::Page(C::Social, true), &l) {
                break;
            }
        }
        assert!((0..128).all(|i| seen[i] == (i % 2 == 1)));
    }
}

#[test]
fn switching_reflows_continuously_hover_eases_and_removed_tabs_settle() {
    let categories = [C::Home, C::Music, C::Music, C::Social];
    let mut state = Groups::default();
    let mut m = DockMotion::default();
    let a = m
        .update(state.layout(58.5, 900., 1., &categories).unwrap(), 0.)
        .0;
    state.act(Hit::Section(C::Music), &a);
    let (start, active) = m.update(state.layout(58.5, 900., 1., &categories).unwrap(), 0.);
    assert!(active);
    assert_eq!(a.outer, start.outer);
    let music = m
        .update(state.layout(58.5, 900., 1., &categories).unwrap(), 0.2)
        .0;
    state.act(Hit::Section(C::Social), &music);
    let switch = m
        .update(state.layout(58.5, 900., 1., &categories).unwrap(), 0.)
        .0;
    for (a, b) in music.tabs.iter().zip(&switch.tabs) {
        assert_eq!(a.bounds, b.bounds);
    }
    let halfway = m
        .update(state.layout(58.5, 900., 1., &categories).unwrap(), 0.05)
        .0;
    assert!(
        halfway.tabs[1].bounds[3] - halfway.tabs[1].bounds[1]
            < music.tabs[1].bounds[3] - music.tabs[1].bounds[1]
    );
    assert!(halfway.tabs[2].selection > 0. && halfway.tabs[2].selection < 1.);
    // Hit tests use the actual moving header, never its destination.
    for tab in &halfway.tabs {
        let x = (tab.header[0] + tab.header[2]) / 2.;
        let y = (tab.header[1] + tab.header[3]) / 2.;
        assert_eq!(
            halfway.hit(x, y),
            Some(if tab.category == C::Home {
                Hit::Home
            } else {
                Hit::Section(tab.category)
            })
        );
    }
    state.hovered = Some(Hit::Section(C::Social));
    m.update(state.layout(58.5, 900., 1., &categories).unwrap(), 0.);
    let hover = m
        .update(state.layout(58.5, 900., 1., &categories).unwrap(), 0.06)
        .0;
    assert!(hover.tabs[2].hover > 0. && hover.tabs[2].hover < 1.);
    let (end, active) = m.update(state.layout(58.5, 900., 1., &categories).unwrap(), 0.2);
    assert!(!active);
    assert_eq!(end.tabs[2].hover, 1.);
    assert_eq!(end.tabs[1].bounds[3] - end.tabs[1].bounds[1], 35.);
    assert!(
        !m.update(state.layout(58.5, 900., 1., &categories).unwrap(), 1.)
            .1
    );
    state.sync(&[C::Home]);
    state.hovered = None;
    let disappearing = m
        .update(state.layout(58.5, 900., 1., &[C::Home]).unwrap(), 0.05)
        .0;
    assert!(
        disappearing
            .tabs
            .iter()
            .filter(|t| t.category != C::Home)
            .all(|t| t.slots.is_empty())
    );
    let (gone, active) = m.update(state.layout(58.5, 900., 1., &[C::Home]).unwrap(), 0.2);
    assert!(!active);
    assert_eq!(gone.tabs.len(), 1);
}
