//! Christmas touches (AWL_160.md): string lights along the border, the Santa
//! hat, and Awl Runner's presents and baubles. All drawn from shapes.
use super::*;
use awl_core::festive::{COLOURS, Light, lights};

const BULBS: [[f32; 3]; COLOURS] = [
    [0.96, 0.26, 0.24],
    [1.00, 0.78, 0.30],
    [0.25, 0.80, 0.42],
    [0.36, 0.62, 1.00],
    [1.00, 0.95, 0.84],
];
fn v(p: [f32; 2]) -> Vector2 {
    Vector2 { X: p[0], Y: p[1] }
}
fn oval(c: [f32; 2], rx: f32, ry: f32) -> D2D1_ELLIPSE {
    D2D1_ELLIPSE { point: v(c), radiusX: rx, radiusY: ry }
}

impl Renderer {
    /// The lights touching `band` (also this strip's repaint key).
    pub(super) fn lights_for_band(&self, field: &ShaderField, band: Rect) -> Vec<Light> {
        let Some(f) = self.festive else {
            return Vec::new();
        };
        let s = field.dpi as f32 / 96.;
        let reach = awl_core::festive::SPACING * s;
        let mut l = lights(field, f.phase);
        l.retain(|l| {
            let x = field.outer.x as f32 + l.bulb[0] * s;
            let y = field.outer.y as f32 + l.bulb[1] * s;
            x + reach > band.x as f32
                && x - reach < band.right() as f32
                && y + reach > band.y as f32
                && y - reach < band.bottom() as f32
        });
        l
    }
    pub(super) fn draw_lights(&self, field: &ShaderField, band: Rect) -> Result<()> {
        let lights = self.lights_for_band(field, band);
        if lights.is_empty() {
            return Ok(());
        }
        let s = field.dpi as f32 / 96.;
        let at = |p: [f32; 2]| [field.outer.x as f32 + p[0] * s, field.outer.y as f32 + p[1] * s];
        let wire = self.solid(0.16, 0.36, 0.22, 1.)?;
        let cap = self.solid(0.70, 0.62, 0.40, 1.)?;
        let shine = self.solid(1., 1., 1., 0.75)?;
        let mut inks = Vec::new();
        for [r, g, b] in BULBS {
            inks.push([
                self.solid(r, g, b, 0.10)?,
                self.solid(r, g, b, 0.22)?,
                self.solid(r, g, b, 1.)?,
            ]);
        }
        unsafe {
            // One path for the whole string.
            let path = self.factory.CreatePathGeometry()?;
            let sink = path.Open()?;
            for l in &lights {
                sink.BeginFigure(v(at(l.from)), D2D1_FIGURE_BEGIN_HOLLOW);
                sink.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT {
                    point1: v(at(l.sag)),
                    point2: v(at(l.to)),
                });
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
            }
            sink.Close()?;
            self.d2d.DrawGeometry(&path, &wire, 1.1 * s, None);
            for l in &lights {
                let c = at(l.bulb);
                let k = l.size * s;
                let [halo, glow, ink] = &inks[l.colour % COLOURS];
                self.d2d.FillEllipse(&oval(c, 10. * k, 10. * k), halo);
                self.d2d.FillEllipse(&oval(c, 6. * k, 6. * k), glow);
                let n = l.inward;
                let (along, across) = (l.half[0] * s, l.half[1] * s);
                // The cap: towards the wire, or at one end of a bulb that
                // lies along a thin border.
                let base = if along > across {
                    [c[0] - n[1].abs() * along, c[1] - n[0].abs() * along]
                } else {
                    [c[0] - n[0] * across, c[1] - n[1] * across]
                };
                self.d2d.FillEllipse(&oval(base, 1.3 * k, 1.3 * k), &cap);
                let (rx, ry) = if n[0] == 0. { (along, across) } else { (across, along) };
                self.d2d.FillEllipse(&oval(c, rx, ry), ink);
                self.d2d.FillEllipse(&oval([c[0] - 0.6 * k, c[1] - 0.8 * k], 0.6 * k, 0.8 * k), &shine);
            }
        }
        Ok(())
    }
    /// A Santa hat whose brim spans `x0..x1` with its bottom at `y`.
    pub(super) unsafe fn santa_hat(&self, x0: f32, x1: f32, y: f32) -> Result<()> {
        let w = x1 - x0;
        let red = self.solid(0.86, 0.16, 0.17, 1.)?;
        let fold = self.solid(0.66, 0.09, 0.11, 1.)?;
        let fur = self.solid(0.98, 0.98, 0.97, 1.)?;
        let brim = w * 0.26;
        let p = |fx: f32, fy: f32| v([x0 + w * fx, y - brim * 0.5 - w * fy]);
        unsafe {
            let shape = |points: [Vector2; 7]| -> Result<ID2D1PathGeometry1> {
                let path = self.factory.CreatePathGeometry()?;
                let sink = path.Open()?;
                sink.BeginFigure(points[0], D2D1_FIGURE_BEGIN_FILLED);
                for c in points[1..].chunks_exact(3) {
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: c[0], point2: c[1], point3: c[2] });
                }
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                sink.Close()?;
                Ok(path)
            };
            // The cone leans right and its tip falls over the side.
            let cone = shape([
                p(0.06, 0.),
                p(0.14, 0.42),
                p(0.42, 0.78),
                p(1.02, 0.30),
                p(0.86, 0.42),
                p(0.84, 0.30),
                p(0.94, 0.),
            ])?;
            self.d2d.FillGeometry(&cone, &red, None);
            let crease = shape([
                p(1.02, 0.30),
                p(0.86, 0.46),
                p(0.70, 0.44),
                p(0.60, 0.34),
                p(0.76, 0.38),
                p(0.86, 0.36),
                p(1.02, 0.30),
            ])?;
            self.d2d.FillGeometry(&crease, &fold, None);
            self.d2d.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: x0, top: y - brim, right: x1, bottom: y },
                    radiusX: brim / 2.,
                    radiusY: brim / 2.,
                },
                &fur,
            );
            let tip = p(1.02, 0.26);
            self.d2d.FillEllipse(&oval([tip.X, tip.Y], w * 0.13, w * 0.13), &fur);
        }
        Ok(())
    }
    /// A wrapped present filling `o` (Awl Runner's rocks).
    pub(super) unsafe fn present(&self, o: [f32; 4]) -> Result<()> {
        let (w, h) = (o[2] - o[0], o[3] - o[1]);
        // The size picks the paper, so each present keeps its colour.
        let paper = if (h / 10.) as i32 % 2 == 0 { [0.80, 0.18, 0.20] } else { [0.16, 0.56, 0.32] };
        let box_ink = self.solid(paper[0], paper[1], paper[2], 1.)?;
        let lid = self.solid(paper[0] * 0.8, paper[1] * 0.8, paper[2] * 0.8, 1.)?;
        let ribbon = self.solid(1., 0.84, 0.42, 1.)?;
        let r = |a: f32, b: f32, c: f32, d: f32| D2D_RECT_F {
            left: o[0] + w * a,
            top: o[1] + h * b,
            right: o[0] + w * c,
            bottom: o[1] + h * d,
        };
        unsafe {
            self.d2d.FillRectangle(&r(0.06, 0.34, 0.94, 1.), &box_ink);
            self.d2d.FillRectangle(&r(0., 0.2, 1., 0.4), &lid);
            self.d2d.FillRectangle(&r(0.42, 0.2, 0.58, 1.), &ribbon);
            for x in [0.34, 0.66] {
                self.d2d.DrawEllipse(
                    &oval([o[0] + w * x, o[1] + h * 0.11], w * 0.14, h * 0.08),
                    &ribbon,
                    (w * 0.07).max(1.),
                    None,
                );
            }
        }
        Ok(())
    }
    /// A tree bauble filling `o` (Awl Runner's drifting shapes).
    pub(super) unsafe fn bauble(&self, o: [f32; 4]) -> Result<()> {
        let (w, h) = (o[2] - o[0], o[3] - o[1]);
        let c = [(o[0] + o[2]) / 2., o[1] + h * 0.56];
        let ball = self.solid(0.86, 0.22, 0.26, 1.)?;
        let gold = self.solid(1., 0.84, 0.42, 1.)?;
        let shine = self.solid(1., 1., 1., 0.7)?;
        unsafe {
            self.d2d.FillRectangle(
                &D2D_RECT_F { left: c[0] - w * 0.12, top: o[1], right: c[0] + w * 0.12, bottom: o[1] + h * 0.2 },
                &gold,
            );
            self.d2d.FillEllipse(&oval(c, w * 0.46, h * 0.44), &ball);
            self.d2d.FillRectangle(
                &D2D_RECT_F { left: c[0] - w * 0.43, top: c[1] - h * 0.05, right: c[0] + w * 0.43, bottom: c[1] + h * 0.07 },
                &gold,
            );
            self.d2d.FillEllipse(&oval([c[0] - w * 0.18, c[1] - h * 0.2], w * 0.08, h * 0.08), &shine);
        }
        Ok(())
    }
}
