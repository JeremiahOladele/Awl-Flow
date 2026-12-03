//! Quantized read-only process readings. None is unavailable, never an invented zero.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub cpu: Option<u16>, // tenths of a percent of machine capacity
    pub ram: Option<u16>, // tenths of physical RAM percent
    pub mib: Option<u64>,
    pub gpu: Option<u16>, // busiest engine, tenths of percent
}
/// Usage ring reveal (owner, 2026-12-02): tracks draw in, labels fade in,
/// value arcs sweep, and numbers (or N/A) appear only when it completes, so the
/// first sample has time to arrive instead of flashing "N/A".
pub const RINGS_SECONDS: f64 = 0.6;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingPhase {
    /// Fraction of each ring's track drawn (clockwise from 12 o'clock).
    pub track: f32,
    /// Label opacity.
    pub labels: f32,
    /// Fraction of each value arc drawn.
    pub arc: f32,
    /// Values (or N/A) are shown only once the reveal completes.
    pub values: bool,
}
pub fn ring_phase(reveal: f32) -> RingPhase {
    let r = reveal.clamp(0., 1.);
    let ease = |t: f32| 1. - (1. - t.clamp(0., 1.)).powi(3);
    RingPhase {
        track: ease(r / 0.5),
        labels: ((r - 0.2) / 0.4).clamp(0., 1.),
        arc: ease((r - 0.35) / 0.65),
        values: r >= 1.,
    }
}
pub fn percent(value: f64) -> Option<u16> {
    value
        .is_finite()
        .then(|| (value.clamp(0., 100.) * 10.).round() as u16)
}
pub fn cpu(delta: u64, seconds: f64, processors: u32) -> Option<u16> {
    if seconds <= 0. || processors == 0 {
        return None;
    }
    percent(delta as f64 / 100_000. / seconds / f64::from(processors))
}
pub const HEIGHT: f64 = 94.;
pub const DEPTH: f64 = 236.;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rings_grow_then_values_appear_only_at_the_end() {
        let start = ring_phase(0.);
        assert_eq!(
            (start.track, start.labels, start.arc, start.values),
            (0., 0., 0., false)
        );
        let mut last = start;
        for i in 1..=20 {
            let p = ring_phase(i as f32 / 20.);
            assert!(p.track >= last.track && p.labels >= last.labels && p.arc >= last.arc);
            assert_eq!(p.values, i == 20, "values only once complete");
            last = p;
        }
        assert_eq!((last.track, last.labels, last.arc), (1., 1., 1.));
        assert!(
            ring_phase(0.3).track > ring_phase(0.3).arc,
            "tracks lead the arcs"
        );
    }
    #[test]
    fn normalization_and_unknown() {
        assert_eq!(cpu(10_000_000, 1., 4), Some(250));
        assert_eq!(cpu(0, 1., 4), Some(0));
        assert_eq!(cpu(1, 0., 4), None);
        assert_eq!(cpu(1, 1., 0), None);
        assert_eq!(percent(f64::NAN), None);
        assert_eq!(percent(150.), Some(1000));
        assert_eq!(Reading::default().cpu, None);
    }
}

/// Header action geometry in the same label coordinate space used by paint/input.
pub fn close_rect(b: [f64; 4], scale: f64) -> Option<[f64; 4]> {
    if b[2] - b[0] < 24. * scale || b[3] - b[1] < 24. * scale {
        return None;
    }
    let y = b[1]
        + if b[3] - b[1] > 60. * scale {
            14. * scale
        } else {
            (b[3] - b[1]) / 2.
        };
    Some([b[2] - 18. * scale, y - 9. * scale, b[2], y + 9. * scale])
}

#[cfg(test)]
mod close_geometry_tests {
    use super::*;
    #[test]
    fn close_target_scales_with_shared_header_and_stays_inside() {
        for scale in [1., 1.25, 1.5, 2.] {
            for height in [44., 55., 61., 80., 94.] {
                let b = [56.8, 100., 226., 100. + height];
                let a = close_rect(b, 1.).unwrap();
                let r = close_rect(b.map(|v| v * scale), scale).unwrap();
                for i in 0..4 {
                    assert!((r[i] - a[i] * scale).abs() < 0.00001);
                }
                assert!(a[0] >= b[0] && a[2] <= b[2] && a[1] >= b[1] && a[3] <= b[3]);
                assert_eq!(a[2] - a[0], 18.);
            }
        }
        assert_eq!(close_rect([0., 0., 20., 44.], 1.), None);
    }
}
