//! Top-edge Performance panel drawing (PERFORMANCE_PANEL.md). Geometry and
//! strings come from `awl_core::performance::View`; this file only paints.
use super::system_drawer::Align;
use super::*;
use awl_core::performance::{UsageView, View};

const GAUGE: u16 = 0xE9D9;
const CPU: u16 = 0xE950;
const GPU: u16 = 0xE7F4;
const BATTERY: u16 = 0xE83F;
const BOLT: u16 = 0xE945;
const NETWORK: u16 = 0xE968;
const MEMORY: u16 = 0xE964;
const DOWN: u16 = 0xE896;
const UP: u16 = 0xE898;
const TOTAL: u16 = 0xE81C;
const CHEVRON: u16 = 0xE70D;

fn glyph(c: u16) -> String {
    String::from_utf16_lossy(&[c])
}

impl Renderer {
    pub(super) fn performance_intersects(&self, band: Rect) -> bool {
        self.performance.as_ref().is_some_and(|v| {
            v.panel[0] < band.right() as f32
                && v.panel[2] > band.x as f32
                && 0. < band.bottom() as f32
                && v.panel[3] > band.y as f32
        })
    }
    /// The panel view when it shows in `band` (part of a strip's repaint key).
    pub(super) fn performance_for_band(&self, band: Rect) -> Option<View> {
        self.performance
            .as_ref()
            .filter(|_| self.performance_intersects(band))
            .cloned()
    }
    /// A 270° gauge (open at the bottom), polyline-approximated.
    unsafe fn gauge(
        &self,
        r: [f32; 4],
        fraction: f32,
        width: f32,
        track: &ID2D1SolidColorBrush,
        value: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        let (cx, cy) = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
        let radius = ((r[2] - r[0]).min(r[3] - r[1]) - width) / 2.;
        let arc = |from: f32, to: f32, brush: &ID2D1SolidColorBrush| -> Result<()> {
            if to <= from {
                return Ok(());
            }
            unsafe {
                let path = self.factory.CreatePathGeometry()?;
                let sink = path.Open()?;
                let point = |a: f32| Vector2 {
                    X: cx + radius * a.cos(),
                    Y: cy + radius * a.sin(),
                };
                sink.BeginFigure(point(from), D2D1_FIGURE_BEGIN_HOLLOW);
                let steps = (((to - from) / 0.06).ceil() as usize).max(2);
                for i in 1..=steps {
                    sink.AddLine(point(from + (to - from) * i as f32 / steps as f32));
                }
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
                sink.Close()?;
                let style = self.factory.CreateStrokeStyle(
                    &D2D1_STROKE_STYLE_PROPERTIES1 {
                        startCap: D2D1_CAP_STYLE_ROUND,
                        endCap: D2D1_CAP_STYLE_ROUND,
                        lineJoin: D2D1_LINE_JOIN_ROUND,
                        ..Default::default()
                    },
                    None,
                )?;
                self.d2d.DrawGeometry(&path, brush, width, &style);
                Ok(())
            }
        };
        let start = 0.75 * std::f32::consts::PI;
        let sweep = 1.5 * std::f32::consts::PI;
        arc(start, start + sweep, track)?;
        arc(start, start + sweep * fraction.clamp(0., 1.), value)
    }
    unsafe fn bar(
        &self,
        r: [f32; 4],
        fraction: f32,
        track: &ID2D1SolidColorBrush,
        value: &ID2D1SolidColorBrush,
    ) {
        let h = r[3] - r[1];
        let rr = |right: f32| D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: r[0],
                top: r[1],
                right,
                bottom: r[3],
            },
            radiusX: h / 2.,
            radiusY: h / 2.,
        };
        unsafe {
            self.d2d.FillRoundedRectangle(&rr(r[2]), track);
            let right = r[0] + (r[2] - r[0]) * fraction.clamp(0., 1.);
            if right > r[0] + h {
                self.d2d.FillRoundedRectangle(&rr(right), value);
            }
        }
    }
    pub(super) fn draw_performance(&self) -> Result<()> {
        let Some(view) = &self.performance else {
            return Ok(());
        };
        unsafe { self.paint_performance(view) }
    }
    unsafe fn paint_performance(&self, v: &View) -> Result<()> {
        let s = v.scale;
        unsafe {
            let brush = |value: f32, alpha: f32| {
                self.d2d
                    .CreateSolidColorBrush(&self.ui_color(value, alpha), None)
            };
            let ink = brush(0.94, 1.)?;
            let muted = brush(0.92, 0.6)?;
            let card = brush(0.92, 0.07)?;
            let raised = brush(0.92, 0.10)?;
            let accent = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 0.80,
                    g: 0.88,
                    b: 0.92,
                    a: 1.,
                },
                None,
            )?;
            let dark = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 0.10,
                    g: 0.13,
                    b: 0.15,
                    a: 1.,
                },
                None,
            )?;
            let rounded = |r: [f32; 4], radius: f32| D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: r[0],
                    top: r[1],
                    right: r[2],
                    bottom: r[3],
                },
                radiusX: radius,
                radiusY: radius,
            };
            let p = v.panel;
            self.d2d.PushAxisAlignedClip(
                &D2D_RECT_F {
                    left: p[0],
                    top: 0.,
                    right: p[2],
                    bottom: p[3],
                },
                D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
            let result = (|| -> Result<()> {
                // Tab row: the one Performance tab.
                let t = v.tab;
                let icon_w = 22. * s;
                self.drawer_text(
                    &glyph(GAUGE),
                    [t[0], t[1], t[0] + icon_w, t[3] - 6. * s],
                    14. * s,
                    false,
                    Align::Center,
                    &ink,
                    true,
                )?;
                self.drawer_text(
                    "Performance",
                    [t[0] + icon_w + 4. * s, t[1], t[2], t[3] - 6. * s],
                    13. * s,
                    true,
                    Align::Leading,
                    &ink,
                    false,
                )?;
                let cx = (t[0] + t[2]) / 2.;
                let half = (t[2] - t[0]) * 0.32;
                self.d2d.FillRoundedRectangle(
                    &rounded([cx - half, t[3] - 3. * s, cx + half, t[3] - 1. * s], 1. * s),
                    &accent,
                );
                // CPU and GPU.
                for (u, icon) in [(&v.cpu, CPU), (&v.gpu, GPU)] {
                    self.usage_card(u, icon, s, &ink, &muted, &card, &raised, &accent)?;
                }
                // Battery: a fill rising from the bottom by charge.
                let b = &v.battery;
                self.d2d
                    .FillRoundedRectangle(&rounded(b.card, 16. * s), &card);
                if b.charge > 0. {
                    // Water tank: the fill's top is a wave while it moves
                    // (flat once settled), clipped to the card's shape.
                    let f = b.fill;
                    let top = f[3] - (f[3] - f[1]) * b.charge;
                    let light = brush(0.92, 0.85)?;
                    let card_shape = self
                        .factory
                        .CreateRoundedRectangleGeometry(&rounded(b.card, 16. * s))?;
                    let water = self.factory.CreatePathGeometry()?;
                    let sink = water.Open()?;
                    sink.BeginFigure(Vector2 { X: f[0], Y: f[3] }, D2D1_FIGURE_BEGIN_FILLED);
                    let steps = 24;
                    for i in 0..=steps {
                        let t = i as f32 / steps as f32;
                        let x = f[0] + (f[2] - f[0]) * t;
                        let y = top + b.wave * (t * std::f32::consts::TAU * 1.5 + b.phase).sin();
                        sink.AddLine(Vector2 {
                            X: x,
                            Y: y.min(f[3]),
                        });
                    }
                    sink.AddLine(Vector2 { X: f[2], Y: f[3] });
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    sink.Close()?;
                    let clipped = self.factory.CreatePathGeometry()?;
                    let out = clipped.Open()?;
                    water.CombineWithGeometry(
                        &card_shape,
                        D2D1_COMBINE_MODE_INTERSECT,
                        None,
                        0.25,
                        &out,
                    )?;
                    out.Close()?;
                    self.d2d.FillGeometry(&clipped, &light, None);
                }
                self.drawer_text(
                    &glyph(BATTERY),
                    b.icon,
                    16. * s,
                    false,
                    Align::Leading,
                    &ink,
                    true,
                )?;
                self.drawer_text(
                    "Battery",
                    b.title,
                    14. * s,
                    true,
                    Align::Leading,
                    &ink,
                    false,
                )?;
                let over = |r: [f32; 4]| {
                    b.charge > 0.
                        && (r[1] + r[3]) / 2. > b.fill[3] - (b.fill[3] - b.fill[1]) * b.charge
                };
                let on_fill = |r: [f32; 4]| if over(r) { &dark } else { &ink };
                self.drawer_text(
                    &b.state.1,
                    b.state.0,
                    12. * s,
                    false,
                    Align::Trailing,
                    on_fill(b.state.0),
                    false,
                )?;
                let value = b.value.0;
                if b.charging {
                    self.drawer_text(
                        &glyph(BOLT),
                        [value[0], value[1], value[0] + 24. * s, value[3]],
                        18. * s,
                        false,
                        Align::Leading,
                        on_fill(value),
                        true,
                    )?;
                }
                self.drawer_text(
                    &b.value.1,
                    value,
                    26. * s,
                    true,
                    Align::Trailing,
                    on_fill(value),
                    false,
                )?;
                // Storage.
                let st = &v.storage;
                self.d2d
                    .FillRoundedRectangle(&rounded(st.card, 16. * s), &card);
                self.gauge(st.ring, st.fraction, 7. * s, &raised, &accent)?;
                let rc = st.ring;
                let mid = (rc[1] + rc[3]) / 2.;
                self.drawer_text(
                    &st.percent,
                    [rc[0], mid - 18. * s, rc[2], mid + 6. * s],
                    20. * s,
                    true,
                    Align::Center,
                    &ink,
                    false,
                )?;
                self.drawer_text(
                    "Used",
                    [rc[0], mid + 6. * s, rc[2], mid + 22. * s],
                    11. * s,
                    false,
                    Align::Center,
                    &muted,
                    false,
                )?;
                self.drawer_text(
                    "Storage",
                    st.title,
                    16. * s,
                    true,
                    Align::Leading,
                    &ink,
                    false,
                )?;
                self.drawer_text(
                    &st.amount.1,
                    st.amount.0,
                    13. * s,
                    false,
                    Align::Leading,
                    &ink,
                    false,
                )?;
                let pill = st.pill.0;
                self.d2d
                    .FillRoundedRectangle(&rounded(pill, (pill[3] - pill[1]) / 2.), &raised);
                if st.pill_hover {
                    self.glass(pill, (pill[3] - pill[1]) / 2., 1., s)?;
                }
                self.drawer_text(
                    &st.pill.1,
                    [pill[0] + 12. * s, pill[1], pill[2] - 28. * s, pill[3]],
                    12. * s,
                    false,
                    Align::Center,
                    &ink,
                    false,
                )?;
                self.drawer_text(
                    &glyph(CHEVRON),
                    [pill[2] - 28. * s, pill[1], pill[2] - 8. * s, pill[3]],
                    9. * s,
                    false,
                    Align::Center,
                    &muted,
                    true,
                )?;
                // Network.
                let n = &v.network;
                self.d2d
                    .FillRoundedRectangle(&rounded(n.card, 16. * s), &card);
                let title = n.title;
                self.drawer_text(
                    &glyph(NETWORK),
                    [title[0], title[1], title[0] + 20. * s, title[3]],
                    13. * s,
                    false,
                    Align::Leading,
                    &ink,
                    true,
                )?;
                self.drawer_text(
                    "Network",
                    [title[0] + 24. * s, title[1], title[2], title[3]],
                    15. * s,
                    true,
                    Align::Leading,
                    &ink,
                    false,
                )?;
                let g = n.graph;
                self.d2d.FillRoundedRectangle(&rounded(g, 6. * s), &raised);
                if n.history.len() >= 2 {
                    let step = (g[2] - g[0]) / (awl_core::performance::HISTORY - 1) as f32;
                    let x0 = g[2] - step * (n.history.len() - 1) as f32;
                    let y = |v: f32| g[3] - 3. * s - (g[3] - g[1] - 6. * s) * v.clamp(0., 1.);
                    let path = self.factory.CreatePathGeometry()?;
                    let sink = path.Open()?;
                    sink.BeginFigure(
                        Vector2 {
                            X: x0,
                            Y: y(n.history[0]),
                        },
                        D2D1_FIGURE_BEGIN_HOLLOW,
                    );
                    for (i, v) in n.history.iter().enumerate().skip(1) {
                        sink.AddLine(Vector2 {
                            X: x0 + step * i as f32,
                            Y: y(*v),
                        });
                    }
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    sink.Close()?;
                    self.d2d.DrawGeometry(&path, &accent, 1.5 * s, None);
                }
                for ((label_rect, label, value_rect, value), icon) in
                    n.rows.iter().zip([DOWN, UP, TOTAL])
                {
                    self.drawer_text(
                        &glyph(icon),
                        [
                            label_rect[0],
                            label_rect[1],
                            label_rect[0] + 18. * s,
                            label_rect[3],
                        ],
                        11. * s,
                        false,
                        Align::Leading,
                        &muted,
                        true,
                    )?;
                    self.drawer_text(
                        label,
                        [
                            label_rect[0] + 22. * s,
                            label_rect[1],
                            label_rect[2],
                            label_rect[3],
                        ],
                        12. * s,
                        false,
                        Align::Leading,
                        &muted,
                        false,
                    )?;
                    self.drawer_text(
                        value,
                        *value_rect,
                        12. * s,
                        false,
                        Align::Trailing,
                        &ink,
                        false,
                    )?;
                }
                // Memory.
                let m = &v.memory;
                self.d2d
                    .FillRoundedRectangle(&rounded(m.card, 16. * s), &card);
                let title = m.title;
                self.drawer_text(
                    &glyph(MEMORY),
                    [title[0], title[1], title[0] + 20. * s, title[3]],
                    13. * s,
                    false,
                    Align::Leading,
                    &ink,
                    true,
                )?;
                self.drawer_text(
                    "Memory",
                    [title[0] + 24. * s, title[1], title[2], title[3]],
                    15. * s,
                    true,
                    Align::Leading,
                    &ink,
                    false,
                )?;
                self.gauge(m.ring, m.fraction, 6. * s, &raised, &accent)?;
                let rc = m.ring;
                let mid = (rc[1] + rc[3]) / 2.;
                self.drawer_text(
                    &m.percent,
                    [rc[0], mid - 16. * s, rc[2], mid + 6. * s],
                    18. * s,
                    true,
                    Align::Center,
                    &ink,
                    false,
                )?;
                self.drawer_text(
                    "Used",
                    [rc[0], mid + 6. * s, rc[2], mid + 20. * s],
                    11. * s,
                    false,
                    Align::Center,
                    &muted,
                    false,
                )?;
                self.drawer_text(
                    &m.amount.1,
                    m.amount.0,
                    12. * s,
                    false,
                    Align::Center,
                    &ink,
                    false,
                )?;
                Ok(())
            })();
            self.d2d.PopAxisAlignedClip();
            result
        }
    }
    #[allow(clippy::too_many_arguments)]
    unsafe fn usage_card(
        &self,
        u: &UsageView,
        icon: u16,
        s: f32,
        ink: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
        card: &ID2D1SolidColorBrush,
        raised: &ID2D1SolidColorBrush,
        accent: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        unsafe {
            let rounded = |r: [f32; 4], radius: f32| D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: r[0],
                    top: r[1],
                    right: r[2],
                    bottom: r[3],
                },
                radiusX: radius,
                radiusY: radius,
            };
            self.d2d
                .FillRoundedRectangle(&rounded(u.card, 16. * s), card);
            let i = u.icon;
            self.d2d.FillEllipse(
                &D2D1_ELLIPSE {
                    point: Vector2 {
                        X: (i[0] + i[2]) / 2.,
                        Y: (i[1] + i[3]) / 2.,
                    },
                    radiusX: (i[2] - i[0]) / 2.,
                    radiusY: (i[3] - i[1]) / 2.,
                },
                raised,
            );
            self.drawer_text(&glyph(icon), i, 15. * s, false, Align::Center, ink, true)?;
            self.drawer_text(
                &u.title.1,
                u.title.0,
                16. * s,
                true,
                Align::Leading,
                ink,
                false,
            )?;
            self.drawer_text(
                &u.name.1,
                u.name.0,
                12. * s,
                false,
                Align::Leading,
                muted,
                false,
            )?;
            self.drawer_text(
                "Usage",
                u.label,
                12. * s,
                false,
                Align::Trailing,
                muted,
                false,
            )?;
            self.d2d
                .FillRoundedRectangle(&rounded(u.value.0, 12. * s), raised);
            self.drawer_text(
                &u.value.1,
                u.value.0,
                20. * s,
                true,
                Align::Center,
                ink,
                false,
            )?;
            if let Some((r, text)) = &u.temp {
                // A small vector thermometer, then the temperature.
                let (x, y) = (r[0] + 5. * s, (r[1] + r[3]) / 2.);
                self.d2d.DrawLine(
                    Vector2 {
                        X: x,
                        Y: y - 6. * s,
                    },
                    Vector2 {
                        X: x,
                        Y: y + 2. * s,
                    },
                    ink,
                    2. * s,
                    None,
                );
                self.d2d.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: Vector2 {
                            X: x,
                            Y: y + 4. * s,
                        },
                        radiusX: 3. * s,
                        radiusY: 3. * s,
                    },
                    ink,
                );
                self.drawer_text(
                    text,
                    [r[0] + 14. * s, r[1], r[2], r[3]],
                    14. * s,
                    false,
                    Align::Leading,
                    ink,
                    false,
                )?;
            }
            self.bar(u.bar, u.fraction, raised, accent);
            Ok(())
        }
    }
}
