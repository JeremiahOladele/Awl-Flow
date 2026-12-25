//! Christmas touches (AWL_160.md): the season and where the border's string
//! lights sit. Pure and static: the lights only change colour when the
//! clock's minute redraw happens anyway.
use crate::ShaderField;

/// What the renderer needs while the season is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Festive {
    /// Moves the colours along the string (the clock's minute).
    pub phase: u32,
    /// 24 to 26 December.
    pub christmas: bool,
}
/// 1 December to 1 January.
pub fn in_season(month: u16, day: u16) -> bool {
    month == 12 || (month == 1 && day == 1)
}
/// The festive state for a local date, None out of season or turned off.
pub fn state(on: bool, month: u16, day: u16, minute: u16) -> Option<Festive> {
    (on && in_season(month, day)).then_some(Festive {
        phase: u32::from(minute),
        christmas: month == 12 && (24..=26).contains(&day),
    })
}

pub const COLOURS: usize = 5;
/// Distance between bulbs (DIP).
pub const SPACING: f32 = 46.;
/// Kept clear at each end of a border piece, for the corners.
const INSET: f32 = 40.;
/// Thinner borders have no room for lights (Border outset's smallest is 6).
pub const MIN_BORDER: f32 = 4.;
/// Thinner borders lay their bulbs along the string, as wide as they fit.
pub const THIN: f32 = 10.;
/// A hanging bulb's half length and half width at size 1 (DIP).
pub const BULB: [f32; 2] = [3., 2.1];

/// One bulb and its half spans of wire. Monitor-local DIP.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub bulb: [f32; 2],
    /// Wire from anchor to anchor, through `sag` (a curve's control point).
    pub from: [f32; 2],
    pub sag: [f32; 2],
    pub to: [f32; 2],
    /// Into the screen (unit).
    pub inward: [f32; 2],
    pub size: f32,
    /// Half extents along the border and across it.
    pub half: [f32; 2],
    pub colour: usize,
}

/// The lights on the top, right and bottom borders of `field`.
pub fn lights(field: &ShaderField, phase: u32) -> Vec<Light> {
    let (w, h) = (field.width, field.height);
    if field.covered {
        return Vec::new();
    }
    let left = field
        .boxes
        .iter()
        .filter(|b| b[0] - b[2] < 0. && b[1] - b[3] >= -0.5 && b[1] + b[3] <= h + 0.5)
        .map(|b| b[0] + b[2])
        .fold(0., f32::max);
    let mut out = Vec::new();
    for b in &field.boxes {
        let (x0, y0, x1, y1) = (b[0] - b[2], b[1] - b[3], b[0] + b[2], b[1] + b[3]);
        // (along start, along end, thickness, edge); border boxes reach
        // past the screen on their own side only.
        let (start, end, t, edge) = if y0 < -1. {
            (x0.max(left), x1, y1, 0)
        } else if x1 > w + 1. {
            (y0, y1, w - x0, 1)
        } else if y1 > h + 1. {
            (x0.max(left), x1, h - y0, 2)
        } else {
            continue;
        };
        if t < MIN_BORDER {
            continue;
        }
        let k = (t / 12.).clamp(0.8, 1.5);
        let (start, end) = (start + INSET, end - INSET);
        let n = ((end - start) / SPACING).floor() as i32;
        if n < 1 {
            continue;
        }
        let first = (start + end) / 2. - n as f32 * SPACING / 2.;
        // `depth` from the screen's edge.
        let at = |along: f32, depth: f32| match edge {
            0 => [along, depth],
            1 => [w - depth, along],
            _ => [along, h - depth],
        };
        let inward = [[0., 1.], [-1., 0.], [0., -1.]][edge];
        for i in 0..n {
            let a = first + i as f32 * SPACING;
            let mid = a + SPACING / 2.;
            let hidden = field.sections.iter().any(|s| {
                let s = s.bounds;
                let (lo, hi, open) = match edge {
                    0 => (s[0] - s[2], s[0] + s[2], s[1] - s[3] <= 2. && s[1] + s[3] > t + 2.),
                    1 => (s[1] - s[3], s[1] + s[3], s[0] + s[2] >= w - 2. && s[0] - s[2] < w - t - 2.),
                    _ => (s[0] - s[2], s[0] + s[2], s[1] + s[3] >= h - 2. && s[1] - s[3] < h - t - 2.),
                };
                open && a + SPACING > lo && a < hi
            });
            if hidden {
                continue;
            }
            // Depths of the bulb, the wire's ends and its sag.
            let (centre, ends, sag, half) = if t < THIN {
                (t / 2., t * 0.25, t * 0.75, [t * 0.7, t * 0.37])
            } else {
                (t - 5. * k, t - 9.5 * k, t - 6.5 * k, [BULB[1] * k, BULB[0] * k])
            };
            out.push(Light {
                bulb: at(mid, centre),
                from: at(a, ends),
                sag: at(mid, sag),
                to: at(a + SPACING, ends),
                half,
                inward,
                size: k,
                colour: (i as usize + phase as usize) % COLOURS,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn c1_season_and_greeting() {
        assert!(in_season(12, 1) && in_season(12, 31) && in_season(1, 1));
        assert!(!in_season(11, 30) && !in_season(1, 2) && !in_season(7, 1));
        assert_eq!(state(false, 12, 25, 7), None);
        assert_eq!(state(true, 11, 30, 7), None);
        for (day, yes) in [(23, false), (24, true), (25, true), (26, true), (27, false)] {
            assert_eq!(state(true, 12, day, 7), Some(Festive { phase: 7, christmas: yes }));
        }
    }
    fn field(w: f64, h: f64, t: f64, sections: Vec<Section>, depths: &[f64]) -> ShaderField {
        BorderField::new(w, h, BorderSpec { thickness: t, ..Default::default() })
            .unwrap()
            .with_sections(sections, 40.)
            .unwrap()
            .with_section_depths(depths)
            .unwrap()
            .shader_snapshot(Rect { x: 0, y: 0, width: w as i32, height: h as i32 }, 96)
            .unwrap()
    }
    #[test]
    fn c2_lights_stay_inside_the_border_and_clear_of_panels() {
        for (w, h) in [(1920., 1080.), (800., 600.), (1080., 1920.)] {
            // 2.2.1: every Border outset the slider allows (6 to 48) has lights.
            for t in (6..=48).step_by(2).map(f64::from) {
                let l = lights(&field(w, h, t, vec![], &[]), 0);
                assert!(l.len() > 10, "{w}x{h} {t}: {}", l.len());
                for b in &l {
                    let d = [b.bulb[1], w as f32 - b.bulb[0], h as f32 - b.bulb[1]]
                        .into_iter()
                        .fold(f32::MAX, f32::min);
                    assert!(d - b.half[1] >= 0. && d + b.half[1] <= t as f32 && b.half[1] >= 2., "{b:?} {t}");
                    assert!(b.bulb[0] > t as f32, "none on the left edge");
                }
                let next = lights(&field(w, h, t, vec![], &[]), 1);
                for (a, b) in l.iter().zip(&next) {
                    assert_ne!(a.colour, b.colour);
                    assert_eq!(Light { colour: 0, ..*a }, Light { colour: 0, ..*b });
                }
            }
        }
        // The open top panel clears its stretch; closed, the string is whole.
        let whole = lights(&field(1920., 1080., 12., vec![], &[]), 0).len();
        let section = performance::section(1920., 1080.);
        let depth = section.depth;
        assert_eq!(lights(&field(1920., 1080., 12., vec![section.clone()], &[0.]), 0).len(), whole);
        let open = field(1920., 1080., 12., vec![section], &[depth]);
        let s = open.sections[0].bounds;
        let l = lights(&open, 0);
        assert!(l.len() < whole);
        for b in l.iter().filter(|b| b.inward == [0., 1.]) {
            assert!(b.bulb[0] < s[0] - s[2] || b.bulb[0] > s[0] + s[2]);
        }
    }
}
