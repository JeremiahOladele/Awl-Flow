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

// Shared DIP reveal islands. A reservation never clears another edge's rail.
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
            0 => [guard[3], 0., width - guard[1], depth.min(height - guard[2])],
            1 => [
                (width - depth).max(guard[3]),
                guard[0],
                width,
                height - guard[2],
            ],
            2 => [
                guard[3],
                (height - depth).max(guard[0]),
                width - guard[1],
                height,
            ],
            _ => [0., guard[0], depth.min(width - guard[1]), height - guard[2]],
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
    let reserves = reserves(c, width, height, reveal, search);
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
                                    isolated,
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
