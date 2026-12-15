//! Temporary edge reveal changes only Awl geometry, never Windows work areas.
use awl_config::Config;
use awl_core::{Rect, WindowBite};

/// Pointer retention is rail depth, not the maximum possible detached tooltip.
pub fn retention(c: &Config) -> [f64; 4] {
    let f = &c.frame;
    [
        f.border_top_thickness.unwrap_or(f.border_thickness),
        f.border_right_thickness.unwrap_or(f.border_thickness),
        f.border_bottom_thickness.unwrap_or(f.border_thickness),
        f.border_left_thickness.unwrap_or(f.border_thickness),
    ]
    .map(|depth| depth + 10.)
}

pub fn reach(c: &Config) -> [f64; 4] {
    let f = &c.frame;
    let depth = c.sections.iter().map(|s| s.depth).fold(0., f64::max);
    let extra = depth + f.merge_blend_radius + 4.;
    let mut result = [
        f.border_top_thickness.unwrap_or(f.border_thickness),
        f.border_right_thickness.unwrap_or(f.border_thickness),
        f.border_bottom_thickness.unwrap_or(f.border_thickness),
        f.border_left_thickness.unwrap_or(f.border_thickness),
    ]
    .map(|v| v + extra);
    if c.home_dock {
        result[1] =
            result[1].max(awl_core::quick_controls::WIDTH as f64 + f.merge_blend_radius + 4.);
        result[3] = result[3].max(super::hover_detail::DEPTH + f.merge_blend_radius + 4.);
    }
    result
}

/// All eligible window coverage clips content, including normally sized windows.
/// What the frost snapshot depends on: the visible, unminimized windows on
/// this monitor (handle and bounds) and the foreground window.
pub type FrostKey = (Vec<(usize, Rect)>, usize);
pub fn frost_key(tracker: &awl_platform::tracking::Tracker, monitor: Rect) -> FrostKey {
    let mut windows: Vec<_> = tracker
        .records
        .values()
        .filter(|w| {
            w.visible
                && !w.minimized
                && !w.cloaked
                && w.bounds.x < monitor.right()
                && w.bounds.right() > monitor.x
                && w.bounds.y < monitor.bottom()
                && w.bounds.bottom() > monitor.y
        })
        .map(|w| (w.hwnd, w.bounds))
        .collect();
    windows.sort_by_key(|w| w.0);
    let foreground = awl_platform::tracking::foreground();
    let foreground = if tracker.records.contains_key(&foreground) {
        foreground
    } else {
        0
    };
    (windows, foreground)
}
pub fn covered(tracker: &awl_platform::tracking::Tracker, monitor: Rect) -> Vec<Rect> {
    let mut windows: Vec<_> = tracker
        .records
        .values()
        .filter(|w| {
            w.eligible(false)
                && w.bounds.x < monitor.right()
                && w.bounds.right() > monitor.x
                && w.bounds.y < monitor.bottom()
                && w.bounds.bottom() > monitor.y
        })
        .collect();
    windows.sort_by_key(|w| w.order);
    windows
        .into_iter()
        .map(|w| Rect {
            x: w.bounds.x - monitor.x,
            y: w.bounds.y - monitor.y,
            width: w.bounds.width,
            height: w.bounds.height,
        })
        .collect()
}

// Shared DIP reveal islands. The active rail owns its end corners; wider
// panels stay inset so unopened edge interiors remain covered.
fn reserves(c: &Config, width: f64, height: f64, reveal: [f32; 4], search: f32) -> Vec<[f64; 4]> {
    let band = retention(c).map(|v| v - 10.);
    let guard = band.map(|v| v + c.frame.merge_blend_radius + 4.);
    let mut result = Vec::new();
    for edge in 0..4 {
        if reveal[edge] <= 0. {
            continue;
        }
        let depth = (band[edge] + c.frame.window_margin + c.frame.window_smoothing + 4.)
            * f64::from(reveal[edge]);
        result.push(match edge {
            0 => [0., 0., width, depth.min(height - guard[2])],
            1 => [(width - depth).max(guard[3]), 0., width, height],
            2 => [0., (height - depth).max(guard[0]), width, height],
            _ => [0., 0., depth.min(width - guard[1]), height],
        });
        if c.home_dock && (edge == 1 || edge == 3) {
            let d = if edge == 1 {
                awl_core::quick_controls::WIDTH as f64
            } else {
                400.
            };
            let d = (d + c.frame.merge_blend_radius + 4.) * f64::from(reveal[edge]);
            result.push(if edge == 1 {
                [
                    (width - d).max(guard[3]),
                    guard[0],
                    width,
                    height - guard[2],
                ]
            } else {
                [0., guard[0], d.min(width - guard[1]), height - guard[2]]
            });
        }
        for s in c.sections_for(width, height).unwrap_or_default() {
            let own = match s.edge {
                awl_core::Edge::Top => 0,
                awl_core::Edge::Right => 1,
                awl_core::Edge::Bottom => 2,
                awl_core::Edge::Left => 3,
            };
            if own != edge {
                continue;
            }
            let d =
                (band[edge] + s.depth + c.frame.merge_blend_radius + 4.) * f64::from(reveal[edge]);
            result.push(match edge {
                0 => [
                    s.from.max(guard[3]),
                    0.,
                    s.to.min(width - guard[1]),
                    d.min(height - guard[2]),
                ],
                1 => [
                    (width - d).max(guard[3]),
                    s.from.max(guard[0]),
                    width,
                    s.to.min(height - guard[2]),
                ],
                2 => [
                    s.from.max(guard[3]),
                    (height - d).max(guard[0]),
                    s.to.min(width - guard[1]),
                    height,
                ],
                _ => [
                    0.,
                    s.from.max(guard[0]),
                    d.min(width - guard[1]),
                    s.to.min(height - guard[2]),
                ],
            });
        }
    }
    if c.home_dock && search > 0. {
        let [w, h] = awl_core::app_search::dimensions(width as f32, height as f32);
        result.push([
            ((width - f64::from(w)) / 2.).max(band[3].max(band[1])),
            (height - f64::from(h) * f64::from(search)).max(band[0]),
            ((width + f64::from(w)) / 2.).min(width - band[3].max(band[1])),
            height,
        ]);
    }
    result.retain(|r| r[0] < r[2] && r[1] < r[3]);
    result
}
fn subtract(r: [f64; 4], cut: [f64; 4]) -> Vec<[f64; 4]> {
    let [l, t, rr, b] = [
        r[0].max(cut[0]),
        r[1].max(cut[1]),
        r[2].min(cut[2]),
        r[3].min(cut[3]),
    ];
    if l >= rr || t >= b {
        return vec![r];
    }
    [
        [r[0], r[1], r[2], t],
        [r[0], b, r[2], r[3]],
        [r[0], t, l, b],
        [rr, t, r[2], b],
    ]
    .into_iter()
    .filter(|r| r[0] < r[2] && r[1] < r[3])
    .collect()
}
pub fn windows(
    c: &Config,
    windows: Vec<WindowBite>,
    width: f64,
    height: f64,
    reveal: [f32; 4],
) -> Vec<WindowBite> {
    windows_search(c, windows, width, height, reveal, 0.)
}
pub fn windows_search(
    c: &Config,
    windows: Vec<WindowBite>,
    width: f64,
    height: f64,
    reveal: [f32; 4],
    search: f32,
) -> Vec<WindowBite> {
    let outside = c.frame.window_margin + c.frame.window_smoothing + 4.;
    let reserves: Vec<_> = reserves(c, width, height, reveal, search)
        .into_iter()
        .map(|mut r| {
            // Raw DWM/window bounds may overhang this monitor. Off-screen
            // pieces still gain window margin/smoothing in the shared field;
            // extend cuts only at viewport exits so they cannot bleed back.
            if r[0] <= 0. {
                r[0] = -outside;
            }
            if r[1] <= 0. {
                r[1] = -outside;
            }
            if r[2] >= width {
                r[2] = width + outside;
            }
            if r[3] >= height {
                r[3] = height + outside;
            }
            r
        })
        .collect();
    windows
        .into_iter()
        .flat_map(|w| {
            let mut pieces = vec![[w.x0, w.y0, w.x1, w.y1]];
            for r in &reserves {
                pieces = pieces.into_iter().flat_map(|p| subtract(p, *r)).collect();
            }
            pieces
                .into_iter()
                .enumerate()
                .map(move |(piece_index, r)| WindowBite {
                    creation_id: w.creation_id,
                    piece_index: piece_index as u32,
                    x0: r[0],
                    y0: r[1],
                    x1: r[2],
                    y1: r[3],
                })
        })
        .collect()
}
/// Native taskbars keep their original influence even while an adjacent rail
/// is revealed. Tracker already applies yield_to_taskbar and D075 collapse rules.
pub fn tracked_windows_search(
    c: &Config,
    tracker: &awl_platform::tracking::Tracker,
    windows: Vec<WindowBite>,
    size: [f64; 2],
    reveal: [f32; 4],
    search: f32,
) -> Vec<WindowBite> {
    let taskbar_orders: Vec<_> = tracker
        .records
        .values()
        .filter(|w| w.taskbar)
        .map(|w| w.order)
        .collect();
    let (protected, normal): (Vec<_>, Vec<_>) = windows
        .into_iter()
        .partition(|w| taskbar_orders.contains(&w.creation_id));
    let mut result = windows_search(c, normal, size[0], size[1], reveal, search);
    result.extend(protected);
    result
}
/// Keep the live detail body clear of ordinary windows. Native taskbars keep
/// their existing influence. The same padded reservation cuts opaque input masks.
pub fn protect_detail(
    c: &Config,
    tracker: &awl_platform::tracking::Tracker,
    windows: &mut Vec<WindowBite>,
    opaque: &mut Vec<Rect>,
    dpi: u32,
    bounds: Option<[f64; 4]>,
) {
    let Some([x0, y0, x1, y1]) = bounds else {
        return;
    };
    let pad = c.frame.merge_blend_radius + c.frame.window_margin + c.frame.window_smoothing + 4.;
    let cut = [x0 - pad, y0 - pad, x1 + pad, y1 + pad];
    let taskbar_orders: Vec<_> = tracker
        .records
        .values()
        .filter(|w| w.taskbar)
        .map(|w| w.order)
        .collect();
    *windows = std::mem::take(windows)
        .into_iter()
        .flat_map(|w| {
            if taskbar_orders.contains(&w.creation_id) {
                return vec![w];
            }
            subtract([w.x0, w.y0, w.x1, w.y1], cut)
                .into_iter()
                .enumerate()
                .map(|(i, r)| WindowBite {
                    creation_id: w.creation_id,
                    piece_index: w.piece_index * 4 + i as u32,
                    x0: r[0],
                    y0: r[1],
                    x1: r[2],
                    y1: r[3],
                })
                .collect()
        })
        .collect();
    let scale = dpi as f64 / 96.;
    let cut = [
        (cut[0] * scale).ceil(),
        (cut[1] * scale).ceil(),
        (cut[2] * scale).floor(),
        (cut[3] * scale).floor(),
    ];
    *opaque = std::mem::take(opaque)
        .into_iter()
        .flat_map(|r| {
            subtract(
                [r.x as f64, r.y as f64, r.right() as f64, r.bottom() as f64],
                cut,
            )
            .into_iter()
            .map(|p| Rect {
                x: p[0] as i32,
                y: p[1] as i32,
                width: (p[2] - p[0]) as i32,
                height: (p[3] - p[1]) as i32,
            })
        })
        .collect();
}
/// Every open runtime panel (drawer/slim controls, app search, background,
/// power, topdash and status window) keeps its current extent clear of ordinary windows and opaque
/// cuts, exactly like the detail/overflow panels; otherwise a covering window
/// slices it off at the fixed reveal reserve with a hard straight edge.
#[allow(clippy::too_many_arguments)]
pub fn protect_runtime_panels(
    c: &Config,
    tracker: &awl_platform::tracking::Tracker,
    windows: &mut Vec<WindowBite>,
    opaque: &mut Vec<Rect>,
    dpi: u32,
    sections: &[awl_core::Section],
    depths: &[f64],
    detached: impl Fn(usize) -> bool,
    [w, h]: [f64; 2],
) {
    for (index, section) in sections.iter().enumerate() {
        let runtime = [
            awl_core::quick_controls::ID,
            awl_core::quick_controls::DRAWER_ID,
            awl_core::app_search::ID,
            super::background::ID,
            super::power_section::ID,
            awl_core::performance::ID,
            awl_core::status_window::ID,
        ]
        .contains(&section.id.as_str());
        let depth = depths.get(index).copied().unwrap_or(0.);
        if !runtime || depth <= 0. || detached(index) {
            continue;
        }
        let bounds = match section.edge {
            awl_core::Edge::Right => [w - depth, section.from, w, section.to],
            awl_core::Edge::Left => [0., section.from, depth, section.to],
            awl_core::Edge::Top => [section.from, 0., section.to, depth],
            awl_core::Edge::Bottom => [section.from, h - depth, section.to, h],
        };
        protect_detail(c, tracker, windows, opaque, dpi, Some(bounds));
    }
}
pub fn opaque(
    c: &Config,
    rects: Vec<Rect>,
    dpi: u32,
    width: i32,
    height: i32,
    reveal: [f32; 4],
) -> Vec<Rect> {
    opaque_search(c, rects, dpi, width, height, reveal, 0.)
}
pub fn opaque_search(
    c: &Config,
    rects: Vec<Rect>,
    dpi: u32,
    width: i32,
    height: i32,
    reveal: [f32; 4],
    search: f32,
) -> Vec<Rect> {
    let scale = f64::from(dpi) / 96.;
    let reserves = reserves(
        c,
        f64::from(width) / scale,
        f64::from(height) / scale,
        reveal,
        search,
    );
    rects
        .into_iter()
        .flat_map(|r| {
            let mut pieces = vec![[
                f64::from(r.x),
                f64::from(r.y),
                f64::from(r.right()),
                f64::from(r.bottom()),
            ]];
            for cut in &reserves {
                let cut = [
                    (cut[0] * scale).ceil(),
                    (cut[1] * scale).ceil(),
                    (cut[2] * scale).floor(),
                    (cut[3] * scale).floor(),
                ];
                pieces = pieces.into_iter().flat_map(|p| subtract(p, cut)).collect();
            }
            pieces.into_iter().map(|r| Rect {
                x: r[0] as i32,
                y: r[1] as i32,
                width: (r[2] - r[0]) as i32,
                height: (r[3] - r[1]) as i32,
            })
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    use awl_core::{BorderField, WindowSpec};
    fn fixture_config() -> Config {
        let mut c = Config::load(None).unwrap();
        c.home_dock = true;
        c.frame.border_left_thickness = Some(46.8);
        c.frame.border_top_thickness = Some(12.);
        c.frame.border_right_thickness = Some(12.);
        c.frame.border_bottom_thickness = Some(12.);
        c
    }
    fn fixture_field(
        c: &Config,
        width: f64,
        height: f64,
        dpi: u32,
        reveal: [f32; 4],
    ) -> BorderField {
        fixture_field_overhang(c, width, height, dpi, reveal, 0.)
    }
    fn fixture_field_overhang(
        c: &Config,
        width: f64,
        height: f64,
        dpi: u32,
        reveal: [f32; 4],
        overhang: f64,
    ) -> BorderField {
        let scale = f64::from(dpi) / 96.;
        let rect = Rect {
            x: 0,
            y: 0,
            width: (width * scale) as i32,
            height: (height * scale) as i32,
        };
        let ws = windows(
            c,
            vec![WindowBite {
                creation_id: 1,
                piece_index: 0,
                x0: -overhang,
                y0: -overhang,
                x1: width + overhang,
                y1: height + overhang,
            }],
            width,
            height,
            reveal,
        );
        let cuts = opaque(c, vec![rect], dpi, rect.width, rect.height, reveal);
        BorderField::new(width, height, c.border_spec(width, height).unwrap())
            .unwrap()
            .with_windows(
                ws,
                WindowSpec {
                    margin: c.frame.window_margin,
                    smoothing: c.frame.window_smoothing,
                    corner_radius: c.frame.window_corner_radius,
                },
            )
            .unwrap()
            .with_straight_edge_guard()
            .without_rects(
                cuts.into_iter()
                    .map(|r| WindowBite {
                        creation_id: 1,
                        piece_index: 0,
                        x0: f64::from(r.x) / scale,
                        y0: f64::from(r.y) / scale,
                        x1: f64::from(r.right()) / scale,
                        y1: f64::from(r.bottom()) / scale,
                    })
                    .collect(),
            )
            .unwrap()
    }
    #[test]
    fn closed_detail_does_not_change_coverage() {
        let c = fixture_config();
        let section =
            crate::hover_detail::sections(&c, 640., 480., &crate::hover_detail::Detail::default())
                .unwrap()
                .into_iter()
                .find(|s| s.id == crate::hover_detail::ID)
                .unwrap();
        let mut ws = vec![WindowBite {
            creation_id: 1,
            piece_index: 0,
            x0: 0.,
            y0: 0.,
            x1: 640.,
            y1: 480.,
        }];
        let mut cuts = vec![Rect {
            x: 0,
            y: 0,
            width: 640,
            height: 480,
        }];
        let before = (ws.clone(), cuts.clone());
        protect_detail(
            &c,
            &awl_platform::tracking::Tracker::new(),
            &mut ws,
            &mut cuts,
            96,
            crate::hover_detail::coverage(&section, 0., None),
        );
        assert_eq!((ws, cuts), before);
    }
    #[test]
    fn active_detail_survives_covering_window() {
        let c = fixture_config();
        for dpi in [96, 120, 144, 192] {
            let scale = dpi as f64 / 96.;
            for y in [30., 240., 450.] {
                for growth in [0.25, 0.5, 1.] {
                    for overhang in [8., 64.] {
                        for detached in [false, true] {
                            let mut d = crate::hover_detail::Detail::default();
                            d.y = y;
                            let sections =
                                crate::hover_detail::sections(&c, 640., 480., &d).unwrap();
                            let section = sections
                                .into_iter()
                                .find(|s| s.id == crate::hover_detail::ID)
                                .unwrap();
                            let depth = 180. * growth;
                            let pose = detached.then_some(awl_core::drag::FreeSection {
                                center: [220., y.clamp(40., 440.)],
                                size: [120. * growth, 44.],
                            });
                            let mut drag = awl_core::drag::SectionDrag::new(1);
                            drag.free[0] = pose;
                            let base = drag
                                .apply(
                                    BorderField::new(
                                        640.,
                                        480.,
                                        c.border_spec(640., 480.).unwrap(),
                                    )
                                    .unwrap()
                                    .with_sections(
                                        vec![section.clone()],
                                        c.frame.merge_blend_radius,
                                    )
                                    .unwrap()
                                    .with_section_depths(&[depth])
                                    .unwrap(),
                                )
                                .unwrap();
                            let mut ws = windows(
                                &c,
                                vec![WindowBite {
                                    creation_id: 1,
                                    piece_index: 0,
                                    x0: -overhang,
                                    y0: -overhang,
                                    x1: 640. + overhang,
                                    y1: 480. + overhang,
                                }],
                                640.,
                                480.,
                                [0., 0., 0., 1.],
                            );
                            let mut cuts = opaque(
                                &c,
                                vec![Rect {
                                    x: 0,
                                    y: 0,
                                    width: (640. * scale) as i32,
                                    height: (480. * scale) as i32,
                                }],
                                dpi,
                                (640. * scale) as i32,
                                (480. * scale) as i32,
                                [0., 0., 0., 1.],
                            );
                            let bounds = if let Some(p) = pose {
                                [
                                    p.center[0] - p.size[0] / 2.,
                                    p.center[1] - p.size[1] / 2.,
                                    p.center[0] + p.size[0] / 2.,
                                    p.center[1] + p.size[1] / 2.,
                                ]
                            } else {
                                [0., section.from, depth, section.to]
                            };
                            let actual_bounds =
                                crate::hover_detail::coverage(&section, depth, pose);
                            assert_eq!(actual_bounds, Some(bounds));
                            protect_detail(
                                &c,
                                &awl_platform::tracking::Tracker::new(),
                                &mut ws,
                                &mut cuts,
                                dpi,
                                actual_bounds,
                            );
                            let covered = base
                                .clone()
                                .with_windows(
                                    ws,
                                    WindowSpec {
                                        margin: c.frame.window_margin,
                                        smoothing: c.frame.window_smoothing,
                                        corner_radius: c.frame.window_corner_radius,
                                    },
                                )
                                .unwrap()
                                .with_straight_edge_guard()
                                .without_rects(
                                    cuts.into_iter()
                                        .map(|r| WindowBite {
                                            creation_id: 1,
                                            piece_index: 0,
                                            x0: r.x as f64 / scale,
                                            y0: r.y as f64 / scale,
                                            x1: r.right() as f64 / scale,
                                            y1: r.bottom() as f64 / scale,
                                        })
                                        .collect(),
                                )
                                .unwrap();
                            for py in (bounds[1] * scale).ceil() as i32
                                ..(bounds[3] * scale).floor() as i32
                            {
                                for px in (bounds[0] * scale).ceil() as i32
                                    ..(bounds[2] * scale).floor() as i32
                                {
                                    let (x, y) =
                                        ((px as f64 + 0.5) / scale, (py as f64 + 0.5) / scale);
                                    assert_eq!(
                                        covered.sample(x, y) < 0.,
                                        base.sample(x, y) < 0.,
                                        "detail clipped dpi={dpi} growth={growth} detached={detached}"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn full_revealed_rails_match_uncovered_field_to_both_ends() {
        let c = fixture_config();
        let band = retention(&c).map(|v| v - 10.);
        for dpi in [96, 120, 144, 192] {
            let scale = f64::from(dpi) / 96.;
            for (width, height) in [(640., 300.), (960., 540.), (1600., 900.), (1920., 1080.)] {
                let base =
                    BorderField::new(width, height, c.border_spec(width, height).unwrap()).unwrap();
                for edge in 0..4 {
                    let mut reveal = [0.; 4];
                    reveal[edge] = 1.;
                    let field = fixture_field(&c, width, height, dpi, reveal);
                    let length = if edge % 2 == 0 { width } else { height };
                    for along in 0..(length * scale) as i32 {
                        let p = (f64::from(along) + 0.5) / scale;
                        for depth in [0.5 / scale, band[edge] / 2., band[edge] - 0.5 / scale] {
                            let (x, y) = match edge {
                                0 => (p, depth),
                                1 => (width - depth, p),
                                2 => (p, height - depth),
                                _ => (depth, p),
                            };
                            assert_eq!(
                                field.sample(x, y) < 0.,
                                base.sample(x, y) < 0.,
                                "full rail edge={edge} dpi={dpi} size={width}x{height} x={x} y={y}"
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn overhanging_window_cannot_clip_revealed_rail_ends() {
        let c = fixture_config();
        for dpi in [96, 120, 144, 192] {
            for overhang in [8., 64.] {
                let base =
                    BorderField::new(1600., 900., c.border_spec(1600., 900.).unwrap()).unwrap();
                for edge in 0..4 {
                    let mut reveal = [0.; 4];
                    reveal[edge] = 1.;
                    let f = fixture_field_overhang(&c, 1600., 900., dpi, reveal, overhang);
                    for along in [0.5, 5., 15., 450., 885., 895., 899.5] {
                        let (x, y) = match edge {
                            0 => (along / 900. * 1600., 6.),
                            1 => (1594., along),
                            2 => (along / 900. * 1600., 894.),
                            _ => (23., along),
                        };
                        assert_eq!(
                            f.sample(x, y) < 0.,
                            base.sample(x, y) < 0.,
                            "overhanging window edge={edge} dpi={dpi} overhang={overhang} x={x} y={y}"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn adjacent_reveal_keeps_native_taskbar_priority_and_d075_collapse() {
        use awl_platform::tracking::{Lifecycle, TrackedWindow, Tracker};
        let mut c = fixture_config();
        let b = Rect {
            x: 0,
            y: 0,
            width: 1600,
            height: 900,
        };
        for visible in [2, 48] {
            for yield_to_taskbar in [false, true] {
                c.frame.yield_to_taskbar = yield_to_taskbar;
                let mut tracker = Tracker::new();
                let normal = TrackedWindow {
                    hwnd: 1,
                    identity: Lifecycle {
                        pid: 1,
                        tid: 1,
                        process_created: 1,
                    },
                    order: 1,
                    bounds: b,
                    visible: true,
                    minimized: false,
                    cloaked: false,
                    tool: false,
                    shell: false,
                    taskbar: false,
                    maximized: true,
                    borderless: false,
                };
                tracker.records.insert(1, normal.clone());
                tracker.records.insert(
                    2,
                    TrackedWindow {
                        hwnd: 2,
                        order: 2,
                        taskbar: true,
                        shell: true,
                        bounds: Rect {
                            x: 0,
                            y: 900 - visible,
                            width: 1600,
                            height: 48,
                        },
                        ..normal
                    },
                );
                let mut ws = tracked_windows_search(
                    &c,
                    &tracker,
                    tracker.influences(b, 96, yield_to_taskbar, 40.),
                    [1600., 900.],
                    [0., 0., 0., 1.],
                    0.,
                );
                assert_eq!(
                    ws.iter().filter(|w| w.creation_id == 2).count(),
                    usize::from(yield_to_taskbar && visible == 48)
                );
                let mut cuts = opaque(&c, vec![b], 96, 1600, 900, [0., 0., 0., 1.]);
                let taskbars_before: Vec<_> =
                    ws.iter().filter(|w| w.creation_id == 2).cloned().collect();
                protect_detail(
                    &c,
                    &tracker,
                    &mut ws,
                    &mut cuts,
                    96,
                    Some([0., 850., 180., 894.]),
                );
                assert_eq!(
                    ws.iter()
                        .filter(|w| w.creation_id == 2)
                        .cloned()
                        .collect::<Vec<_>>(),
                    taskbars_before
                );
                let f = BorderField::new(1600., 900., c.border_spec(1600., 900.).unwrap())
                    .unwrap()
                    .with_windows(
                        ws,
                        WindowSpec {
                            margin: c.frame.window_margin,
                            smoothing: c.frame.window_smoothing,
                            corner_radius: c.frame.window_corner_radius,
                        },
                    )
                    .unwrap()
                    .with_straight_edge_guard()
                    .without_rects(
                        cuts.into_iter()
                            .map(|r| WindowBite {
                                creation_id: 1,
                                piece_index: 0,
                                x0: r.x as f64,
                                y0: r.y as f64,
                                x1: r.right() as f64,
                                y1: r.bottom() as f64,
                            })
                            .collect(),
                    )
                    .unwrap();
                assert!(f.sample(23., 450.) < 0.);
                assert_eq!(f.sample(23., 880.) < 0., !yield_to_taskbar || visible == 2);
            }
        }
    }
    #[test]
    fn left_reveal_preserves_production_dock_status_and_power_bounds() {
        use awl_core::home_dock::{Category, Groups};
        let c = fixture_config();
        for dpi in [96, 120, 144, 192] {
            let scale = f64::from(dpi) / 96.;
            for (width, height) in [(640., 300.), (960., 540.), (1600., 900.), (1920., 1080.)] {
                let bounds = Rect {
                    x: 0,
                    y: 0,
                    width: (width * scale) as i32,
                    height: (height * scale) as i32,
                };
                let mut state = Groups::default();
                state.selected = Some(Category::Home);
                let view =
                    crate::home_layout(&c, &state, bounds, dpi, &vec![Category::Home; 20]).unwrap();
                let mut rects = vec![view.power];
                rects.extend(view.logo);
                rects.extend(view.clock);
                if let Some(status) = view.status {
                    rects.extend(status);
                }
                for tab in &view.tabs {
                    rects.push(tab.header);
                    rects.extend(tab.items.iter().copied());
                }
                let base =
                    BorderField::new(width, height, c.border_spec(width, height).unwrap()).unwrap();
                let field = fixture_field(&c, width, height, dpi, [0., 0., 0., 1.]);
                for r in rects {
                    for x in [r[0] + 0.5, (r[0] + r[2]) / 2., r[2] - 0.5] {
                        for y in [r[1] + 0.5, (r[1] + r[3]) / 2., r[3] - 0.5] {
                            let (x, y) = (f64::from(x) / scale, f64::from(y) / scale);
                            assert_eq!(
                                field.sample(x, y) < 0.,
                                base.sample(x, y) < 0.,
                                "control coverage dpi={dpi} height={height} x={x} y={y}"
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn every_edge_pair_is_isolated_with_search_open_and_closed() {
        let c = Config::load(None).unwrap();
        for dpi in [96, 120, 144, 192] {
            let scale = f64::from(dpi) / 96.;
            for (width, height) in [(640., 300.), (960., 540.), (1920., 1080.), (3840., 2160.)] {
                let b = Rect {
                    x: 0,
                    y: 0,
                    width: (width * scale) as i32,
                    height: (height * scale) as i32,
                };
                for search in [0., 0.5, 1.] {
                    for edge in 0..4 {
                        let mut reveal = [0.; 4];
                        reveal[edge] = 1.;
                        let rs = reserves(&c, width, height, reveal, search);
                        let guard = retention(&c).map(|v| v - 10.);
                        let depth =
                            guard[edge] + c.frame.window_margin + c.frame.window_smoothing + 4.;
                        let full_rail = match edge {
                            0 => [0., 0., width, depth],
                            1 => [width - depth, 0., width, height],
                            2 => [0., height - depth, width, height],
                            _ => [0., 0., depth, height],
                        };
                        for other in 0..4 {
                            if other == edge || (other == 2 && search > 0.) {
                                continue;
                            }
                            for r in &rs {
                                let isolated = match other {
                                    0 => r[1] >= guard[0],
                                    1 => r[2] <= width - guard[1],
                                    2 => r[3] <= height - guard[2],
                                    _ => r[0] >= guard[3],
                                };
                                assert!(
                                    isolated || (*r == full_rail && other != (edge + 2) % 4),
                                    "dpi={dpi} size={width}x{height} edge={edge} other={other} search={search}"
                                );
                            }
                        }
                        let cuts =
                            opaque_search(&c, vec![b], dpi, b.width, b.height, reveal, search);
                        let ws = windows_search(
                            &c,
                            vec![WindowBite {
                                creation_id: 1,
                                piece_index: 0,
                                x0: 0.,
                                y0: 0.,
                                x1: width,
                                y1: height,
                            }],
                            width,
                            height,
                            reveal,
                            search,
                        );
                        let f =
                            BorderField::new(width, height, c.border_spec(width, height).unwrap())
                                .unwrap()
                                .with_windows(
                                    ws,
                                    WindowSpec {
                                        margin: c.frame.window_margin,
                                        smoothing: c.frame.window_smoothing,
                                        corner_radius: c.frame.window_corner_radius,
                                    },
                                )
                                .unwrap()
                                .with_straight_edge_guard()
                                .without_rects(
                                    cuts.into_iter()
                                        .map(|r| WindowBite {
                                            creation_id: 1,
                                            piece_index: 0,
                                            x0: f64::from(r.x) / scale,
                                            y0: f64::from(r.y) / scale,
                                            x1: f64::from(r.right()) / scale,
                                            y1: f64::from(r.bottom()) / scale,
                                        })
                                        .collect(),
                                )
                                .unwrap();
                        for (other, (x, y)) in [
                            (width / 2., 2.),
                            (width - 2., height / 2.),
                            (width / 2., height - 2.),
                            (2., height / 2.),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            if other != edge && !(other == 2 && search > 0.) {
                                assert!(
                                    f.sample(x, y) >= 0.,
                                    "edge={edge} other={other} search={search} dpi={dpi}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn search_reserve_matches_centered_span_and_actual_growth() {
        let c = Config::load(None).unwrap();
        for (w, h) in [(640., 300.), (960., 540.), (1920., 1080.)] {
            let [width, height] = awl_core::app_search::dimensions(w as f32, h as f32);
            for growth in [0.25, 0.5, 1.] {
                let rs = reserves(&c, w, h, [0.; 4], growth);
                println!(
                    "search_span width={w} height={h} growth={growth} left={} right={} left_inset={} right_inset={}",
                    rs[0][0],
                    rs[0][2],
                    rs[0][0],
                    w - rs[0][2]
                );
                assert_eq!(rs.len(), 1);
                assert_eq!(
                    rs[0],
                    [
                        (w - f64::from(width)) / 2.,
                        h - f64::from(height) * f64::from(growth),
                        (w + f64::from(width)) / 2.,
                        h
                    ]
                );
            }
            assert!(reserves(&c, w, h, [0.; 4], 0.).is_empty());
        }
    }
    #[test]
    fn hidden_and_revealed_edges_share_field_and_coverage() {
        let c = Config::load(None).unwrap();
        let r = Rect {
            x: 0,
            y: 0,
            width: 960,
            height: 540,
        };
        let w = WindowBite {
            creation_id: 1,
            piece_index: 0,
            x0: 0.,
            y0: 0.,
            x1: 960.,
            y1: 540.,
        };
        for edge in 0..4 {
            for open in [false, true] {
                let mut v = [0.; 4];
                if open {
                    v[edge] = 1.;
                }
                let ws = windows(&c, vec![w], 960., 540., v);
                let cuts = opaque(&c, vec![r], 96, 960, 540, v);
                let f = BorderField::new(960., 540., c.border_spec(960., 540.).unwrap())
                    .unwrap()
                    .with_windows(
                        ws,
                        WindowSpec {
                            margin: c.frame.window_margin,
                            smoothing: c.frame.window_smoothing,
                            corner_radius: c.frame.window_corner_radius,
                        },
                    )
                    .unwrap()
                    .with_straight_edge_guard()
                    .without_rects(
                        cuts.into_iter()
                            .map(|r| WindowBite {
                                creation_id: 1,
                                piece_index: 0,
                                x0: r.x as f64,
                                y0: r.y as f64,
                                x1: r.right() as f64,
                                y1: r.bottom() as f64,
                            })
                            .collect(),
                    )
                    .unwrap();
                let points = [(480., 5.), (955., 270.), (480., 535.), (29.25, 82.)];
                for (i, p) in points.iter().enumerate() {
                    assert_eq!(
                        f.sample(p.0, p.1) < 0.,
                        open && edge == i,
                        "edge={edge} open={open} sample={i}"
                    );
                }
                assert!(f.sample(480., 270.) > 0.);
            }
        }
    }
    #[test]
    fn no_reveal_preserves_raw_coverage() {
        let c = Config::load(None).unwrap();
        let r = Rect {
            x: -8,
            y: -8,
            width: 976,
            height: 556,
        };
        assert_eq!(opaque(&c, vec![r], 120, 1200, 675, [0.; 4]), vec![r]);
    }
}
