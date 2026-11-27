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

pub fn windows(
    c: &Config,
    windows: Vec<WindowBite>,
    width: f64,
    height: f64,
    reveal: [f32; 4],
) -> Vec<WindowBite> {
    let mut reach = reach(c);
    if c.home_dock {
        reach[3] = reach[3].max(400. + c.frame.merge_blend_radius + 4.);
    }
    let pad = c.frame.window_margin + c.frame.window_smoothing;
    windows
        .into_iter()
        .filter_map(|mut w| {
            if reveal[0] > 0. {
                w.y0 = w.y0.max((reach[0] + pad) * f64::from(reveal[0]) - pad);
            }
            if reveal[1] > 0. {
                w.x1 =
                    w.x1.min(width - (reach[1] + pad) * f64::from(reveal[1]) + pad);
            }
            if reveal[2] > 0. {
                w.y1 =
                    w.y1.min(height - (reach[2] + pad) * f64::from(reveal[2]) + pad);
            }
            if reveal[3] > 0. {
                w.x0 = w.x0.max((reach[3] + pad) * f64::from(reveal[3]) - pad);
            }
            (w.x0 < w.x1 && w.y0 < w.y1).then_some(w)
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
    let scale = f64::from(dpi) / 96.;
    let mut reach = reach(c);
    if c.home_dock {
        reach[3] = reach[3].max(400. + c.frame.merge_blend_radius + 4.);
    }
    rects
        .into_iter()
        .filter_map(|mut r| {
            let mut right = r.right();
            let mut bottom = r.bottom();
            if reveal[0] > 0. {
                r.y =
                    r.y.max((reach[0] * scale * f64::from(reveal[0])).floor() as i32);
            }
            if reveal[1] > 0. {
                right = right.min(width - (reach[1] * scale * f64::from(reveal[1])).floor() as i32);
            }
            if reveal[2] > 0. {
                bottom =
                    bottom.min(height - (reach[2] * scale * f64::from(reveal[2])).floor() as i32);
            }
            if reveal[3] > 0. {
                r.x =
                    r.x.max((reach[3] * scale * f64::from(reveal[3])).floor() as i32);
            }
            r.width = right - r.x;
            r.height = bottom - r.y;
            (r.width > 0 && r.height > 0).then_some(r)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use awl_core::{BorderField, WindowSpec};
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
