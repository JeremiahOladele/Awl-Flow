//! Frosted-glass hover shared by every hover site (GLASS_HOVER_AND_UPDATE.md):
//! a denser, lighter pane than the section frost, with a sheen and a rim.
use super::*;

/// Fill alpha at full strength (more opaque than the section's frost).
const FILL: f32 = 0.55;
const SHEEN_TOP: f32 = 0.16;
const SHEEN_BOTTOM: f32 = 0.02;
const RIM: f32 = 0.22;
/// How far the hover colour is mixed toward white.
const LIGHTEN: f32 = 0.35;

impl Renderer {
    /// Draw the frosted hover in `r` (pixels) with corner `radius` at
    /// `strength` 0..1 (the site's hover fade); `s` is the DPI scale.
    pub(super) unsafe fn glass(
        &self,
        r: [f32; 4],
        radius: f32,
        strength: f32,
        s: f32,
    ) -> Result<()> {
        let a = strength.min(1.);
        if a <= 0. || r[2] <= r[0] || r[3] <= r[1] {
            return Ok(());
        }
        unsafe {
            let h = self.effective_theme().hover;
            let light = |i: usize| h[i] + (1. - h[i]) * LIGHTEN;
            let shape = |inset: f32| D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: r[0] + inset,
                    top: r[1] + inset,
                    right: r[2] - inset,
                    bottom: r[3] - inset,
                },
                radiusX: (radius - inset).max(0.),
                radiusY: (radius - inset).max(0.),
            };
            let fill = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: light(0),
                    g: light(1),
                    b: light(2),
                    a: FILL * a,
                },
                None,
            )?;
            self.d2d.FillRoundedRectangle(&shape(0.), &fill);
            let white = |alpha: f32| D2D1_COLOR_F {
                r: 1.,
                g: 1.,
                b: 1.,
                a: alpha,
            };
            let stops = [
                D2D1_GRADIENT_STOP {
                    position: 0.,
                    color: white(SHEEN_TOP * a),
                },
                D2D1_GRADIENT_STOP {
                    position: 1.,
                    color: white(SHEEN_BOTTOM * a),
                },
            ];
            let collection = self.d2d.CreateGradientStopCollection(
                &stops,
                D2D1_COLOR_SPACE_SRGB,
                D2D1_COLOR_SPACE_SRGB,
                D2D1_BUFFER_PRECISION_8BPC_UNORM,
                D2D1_EXTEND_MODE_CLAMP,
                D2D1_COLOR_INTERPOLATION_MODE_STRAIGHT,
            )?;
            let sheen = self.d2d.CreateLinearGradientBrush(
                &D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                    startPoint: Vector2 { X: r[0], Y: r[1] },
                    endPoint: Vector2 { X: r[0], Y: r[3] },
                },
                None,
                &collection.cast::<ID2D1GradientStopCollection>()?,
            )?;
            self.d2d.FillRoundedRectangle(&shape(0.), &sheen);
            let rim = self.d2d.CreateSolidColorBrush(&white(RIM * a), None)?;
            self.d2d
                .DrawRoundedRectangle(&shape(0.5 * s), &rim, s, None);
        }
        Ok(())
    }
}
