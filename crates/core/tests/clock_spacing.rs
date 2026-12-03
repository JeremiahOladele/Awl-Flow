use awl_core::{
    home_dock::{Category as C, Groups},
    ui_motion::DockMotion,
};
#[test]
fn settled_motion_equals_fitted_layout_at_every_requested_height_dpi_and_power_state() {
    let cats: Vec<_> = [
        (C::Home, 8),
        (C::Media, 8),
        (C::Music, 48),
        (C::Games, 8),
        (C::Social, 8),
        (C::Pinned, 24),
    ]
    .into_iter()
    .flat_map(|(c, n)| std::iter::repeat_n(c, n))
    .collect();
    for h in [300., 360., 480., 600., 768., 900., 1080.] {
        for dpi in [1., 1.25, 1.5, 2.] {
            for selected in [None, Some(C::Home), Some(C::Music), Some(C::Pinned)] {
                for open in [false, true] {
                    for disabled in [false, true] {
                        let mut state = Groups::default();
                        state.status_enabled = true;
                        state.clock_disabled = disabled;
                        state.selected = if selected.is_none() {
                            Some(C::Home)
                        } else {
                            None
                        };
                        state.power_open = !open;
                        let mut motion = DockMotion::default();
                        motion.update(state.layout(58.5, h, dpi, &cats).unwrap(), 0.5);
                        state.selected = selected;
                        state.power_open = open;
                        let target = state.layout(58.5, h, dpi, &cats).unwrap();
                        motion.update(target.clone(), 0.);
                        let (end, active) = motion.update(target.clone(), 0.5);
                        assert!(
                            !active,
                            "h={h} scale={dpi} selected={selected:?} power={open}"
                        );
                        assert_eq!(
                            end, target,
                            "h={h} scale={dpi} selected={selected:?} power={open} clock_disabled={disabled}"
                        );
                    }
                }
            }
        }
    }
}
