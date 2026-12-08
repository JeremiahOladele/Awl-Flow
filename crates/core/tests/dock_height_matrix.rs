use awl_core::{
    home_dock::{Category as C, Groups, Hit, Layout},
    ui_motion::DockMotion,
};

fn categories() -> Vec<C> {
    C::ALL
        .into_iter()
        .flat_map(|category| {
            let count = match category {
                C::Music => 48,
                C::Pinned => 24,
                _ => 8,
            };
            std::iter::repeat_n(category, count)
        })
        .collect()
}
fn settled(s: &Groups, h: f32, scale: f32, cats: &[C]) -> Layout {
    let mut motion = DockMotion::default();
    let (l, active) = motion.update(s.layout(58.5, h, scale, cats).unwrap(), 0.5);
    assert!(!active);
    l
}
fn overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[2] && a[2] > b[0] && a[1] < b[3] && a[3] > b[1]
}
fn check(l: &Layout, h: f32, scale: f32) {
    let screen = [0., 0., 640. * scale, h * scale];
    let inside = |r: [f32; 4]| {
        assert!(
            r[0] >= screen[0] && r[1] >= screen[1] && r[2] <= screen[2] && r[3] <= screen[3],
            "off-screen {r:?} at height={h} scale={scale}"
        );
    };
    inside(l.outer);
    inside(l.power);
    if let Some(clock) = l.clock {
        inside(clock);
        assert!(!overlaps(clock, l.outer) && !overlaps(clock, l.power));
        for row in l.status.unwrap() {
            assert!(!overlaps(clock, row));
        }
        if l.power_progress > 0. {
            for action in l.power_actions {
                assert!(!overlaps(clock, action));
            }
        }
    }
    let mut dock = vec![l.outer];
    for t in &l.tabs {
        dock.extend([t.bounds, t.header]);
        dock.extend(t.panel);
        dock.extend(t.items.iter().copied());
        if let Some(r) = t.navigation {
            dock.push(r);
        }
    }
    for r in dock {
        inside(r);
        if let Some(rows) = l.status {
            for status in rows {
                assert!(!overlaps(r, status));
            }
        }
        assert!(
            !overlaps(r, l.power),
            "dock {r:?} overlaps power {:?}, height={h}",
            l.power
        );
        if l.power_progress > 0. {
            for action in l.power_actions {
                assert!(
                    !overlaps(r, action),
                    "dock {r:?} overlaps power action {action:?}, height={h}"
                );
            }
        }
    }
    if l.power_progress > 0. {
        for (i, r) in l.power_actions.into_iter().enumerate() {
            inside(r);
            assert!(!overlaps(r, l.power));
            for other in &l.power_actions[i + 1..] {
                assert!(!overlaps(r, *other));
            }
        }
    }
}
fn visit(s: &mut Groups, category: C, h: f32, scale: f32, cats: &[C]) -> Vec<usize> {
    let l = settled(s, h, scale, cats);
    let category = if l.tabs.iter().any(|t| t.category == category) {
        category
    } else {
        C::Home
    };
    if s.selected != Some(category) {
        let t = l.tabs.iter().find(|t| t.category == category).unwrap();
        let hit = l
            .hit(
                (t.header[0] + t.header[2]) / 2.,
                (t.header[1] + t.header[3]) / 2.,
            )
            .unwrap();
        assert!(s.act(hit, &l));
    }
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..=cats.len() {
        let l = settled(s, h, scale, cats);
        check(&l, h, scale);
        let t = l.tabs.iter().find(|t| t.category == category).unwrap();
        assert!(
            !t.items.is_empty() || t.total == 0,
            "paging has no usable row at height={h}"
        );
        for (row, slot) in t.slots.iter().enumerate() {
            let r = t.items[row];
            let expected = if category == C::Home {
                Hit::App(*slot)
            } else {
                Hit::CategoryApp(category, *slot)
            };
            assert_eq!(
                l.hit((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.),
                Some(expected)
            );
            seen.insert(*slot);
        }
        let next = if category == C::Home {
            Hit::Next
        } else {
            Hit::Page(category, true)
        };
        if let Some(r) = t.navigation {
            let p = [(r[0] + 3. * r[2]) / 4., (r[1] + r[3]) / 2.];
            assert_eq!(l.hit(p[0], p[1]), Some(next));
        }
        if !s.act(next, &l) {
            return seen.into_iter().collect();
        }
    }
    panic!("paging failed to terminate")
}

#[test]
fn requested_height_matrix_keeps_controls_clear_and_every_entry_reachable() {
    let cats = categories();
    for h in [300., 360., 480., 600., 768., 900., 1080.] {
        let mut modes = Vec::new();
        for selected in [Some(C::Pinned), Some(C::Favorites), Some(C::Music), None] {
            for open in [false, true] {
                for scale in [1., 1.25, 1.5, 2.] {
                    let mut state = Groups::default();
                    state.selected = selected;
                    state.power_open = open;
                    let l = settled(&state, h, scale, &cats);
                    check(&l, h, scale);
                    let compact = l.tabs.len()
                        < cats
                            .iter()
                            .copied()
                            .collect::<std::collections::BTreeSet<_>>()
                            .len();
                    assert_eq!(compact, h < 480.);
                    if !open && scale == 1. {
                        modes.push(if compact { "compact" } else { "full" });
                    }
                    let running = visit(&mut state, C::Home, h, scale, &cats);
                    let pins = visit(&mut state, C::Pinned, h, scale, &cats);
                    let favorites = visit(&mut state, C::Favorites, h, scale, &cats);
                    // AWL_110.md: Recent's own tab; without one (compact) its
                    // apps are in Home, visited above.
                    let recent = if settled(&state, h, scale, &cats)
                        .tabs
                        .iter()
                        .any(|t| t.category == C::Recent)
                    {
                        visit(&mut state, C::Recent, h, scale, &cats)
                    } else {
                        Vec::new()
                    };
                    let all: std::collections::BTreeSet<_> = running
                        .into_iter()
                        .chain(pins)
                        .chain(favorites)
                        .chain(recent)
                        .collect();
                    assert_eq!(
                        all,
                        (0..cats.len()).collect(),
                        "unreachable entries height={h} selected={selected:?}"
                    );
                    let music = visit(&mut state, C::Music, h, scale, &cats);
                    assert!(
                        (0..cats.len())
                            .filter(|i| cats[*i] == C::Music)
                            .all(|i| music.contains(&i))
                    );
                }
            }
        }
        println!(
            "HEIGHT_MODE height_dip={h} pinned={} long={} collapsed={}",
            modes[0], modes[2], modes[3]
        );
    }
}

#[test]
fn status_pill_reserves_space_and_all_entries_remain_reachable() {
    let cats = categories();
    for h in [300., 360., 480., 600., 768., 900., 1080.] {
        for selected in [Some(C::Pinned), Some(C::Favorites), Some(C::Music), None] {
            for open in [false, true] {
                for scale in [1., 1.25, 1.5, 2.] {
                    let mut state = Groups::default();
                    state.status_enabled = true;
                    state.selected = selected;
                    state.power_open = open;
                    let l = settled(&state, h, scale, &cats);
                    check(&l, h, scale);
                    assert_eq!(l.clock.is_some(), h >= 560.);
                    for (i, r) in l.status.unwrap().into_iter().enumerate() {
                        let rows = l.status.unwrap();
                        assert_eq!(r[0], rows[0][0]);
                        assert_eq!(r[2], rows[0][2]);
                        assert_eq!(r[3] - r[1], 35. * scale);
                        assert_eq!(r[2] - r[0], 35. * scale);
                        if i > 0 {
                            assert_eq!(r[1], rows[i - 1][3]);
                        }
                        assert!(r[0] >= 0. && r[1] >= 0. && r[3] <= h * scale);
                        assert!(!overlaps(r, l.outer) && !overlaps(r, l.power));
                        if open {
                            for action in l.power_actions {
                                assert!(!overlaps(r, action));
                            }
                        }
                        assert_eq!(
                            l.hit((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.),
                            Some(Hit::Status(i))
                        );
                    }
                    let running = visit(&mut state, C::Home, h, scale, &cats);
                    let pins = visit(&mut state, C::Pinned, h, scale, &cats);
                    let favorites = visit(&mut state, C::Favorites, h, scale, &cats);
                    // AWL_110.md: Recent's own tab; without one (compact) its
                    // apps are in Home, visited above.
                    let recent = if settled(&state, h, scale, &cats)
                        .tabs
                        .iter()
                        .any(|t| t.category == C::Recent)
                    {
                        visit(&mut state, C::Recent, h, scale, &cats)
                    } else {
                        Vec::new()
                    };
                    let all: std::collections::BTreeSet<_> = running
                        .into_iter()
                        .chain(pins)
                        .chain(favorites)
                        .chain(recent)
                        .collect();
                    assert_eq!(all, (0..cats.len()).collect());
                }
            }
        }
    }
}

#[test]
fn compact_fit_reserves_a_usable_row_not_just_overflow_arrows() {
    let cats = [C::Music, C::Pinned, C::Social, C::Pinned];
    for h in [300., 360.] {
        for selected in [C::Pinned, C::Music] {
            let mut s = Groups::default();
            s.selected = Some(selected);
            let l = settled(&s, h, 1., &cats);
            check(&l, h, 1.);
            let running = visit(&mut s, C::Home, h, 1., &cats);
            let pins = visit(&mut s, C::Pinned, h, 1., &cats);
            assert_eq!(
                running
                    .into_iter()
                    .chain(pins)
                    .collect::<std::collections::BTreeSet<_>>(),
                (0..cats.len()).collect()
            );
        }
    }
}

#[test]
fn enum_universe_favorites_empty_populated_expanded_and_stack_modes() {
    for populated in [false, true] {
        let cats = categories()
            .into_iter()
            .filter(|c| populated || *c != C::Favorites)
            .collect::<Vec<_>>();
        let full = cats
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        for h in [300., 360., 480., 600., 768., 900., 1080.] {
            for stack in [false, true] {
                let mut reported = None;
                for selected in [None, Some(C::Favorites), Some(C::Pinned)] {
                    for open in [false, true] {
                        for scale in [1., 1.25, 1.5, 2.] {
                            let mut state = Groups::default();
                            state.selected = selected;
                            state.status_enabled = stack;
                            state.power_open = open;
                            state.sync(&cats);
                            let view = settled(&state, h, scale, &cats);
                            check(&view, h, scale);
                            assert_eq!(
                                view.tabs.iter().any(|t| t.category == C::Favorites),
                                populated
                            );
                            let compact = view.tabs.len() < full;
                            assert_eq!(compact, if stack { h < 768. } else { h < 480. });
                            if let Some(mode) = reported {
                                assert_eq!(mode, compact);
                            }
                            reported = Some(compact);
                            let mut all = std::collections::BTreeSet::new();
                            for category in [C::Home, C::Favorites, C::Pinned, C::Recent] {
                                all.extend(visit(&mut state, category, h, scale, &cats));
                            }
                            assert_eq!(all, (0..cats.len()).collect());
                        }
                    }
                }
                println!(
                    "ENUM_HEIGHT height_dip={h} stack={stack} favorites_populated={populated} categories={full} compact={}",
                    reported.unwrap()
                );
            }
        }
    }
}
