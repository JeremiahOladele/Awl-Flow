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
// AWL_120 D5: the Dashboard.
const DASHBOARD: u16 = 0xF246;
const LEFT: u16 = 0xE76B;
const RIGHT: u16 = 0xE76C;
const PREVIOUS: u16 = 0xE892;
const PLAY: u16 = 0xE768;
const PAUSE: u16 = 0xE769;
const NEXT: u16 = 0xE893;
const MUSIC: u16 = 0xEC4F;
const SUN: u16 = 0xE706;
const MOON: u16 = 0xE708;
const CLOUD: u16 = 0xE753;
const TIMER: u16 = 0xE916;
const STORAGE: u16 = 0xEDA2;
const PLACE: u16 = 0xE707;
// AWL_135: the Media tab.
const MEDIA_TAB: u16 = 0xE8D6;
const SHUFFLE: u16 = 0xE8B1;
const REPEAT_ONE: u16 = 0xE8ED;
const LYRICS: u16 = 0xE8D2;
const APP: u16 = 0xE737;
const SAD: u16 = 0xE76E;
const CHEVRON_UP: u16 = 0xE70E;
const CHEVRON_DOWN: u16 = 0xE70D;
const CHECK: u16 = 0xE73E;
const AUTOMATIC: u16 = 0xE895;
const DESKTOP: u16 = 0xE7F4;
// AWL_140: volume, minimise / restore, search, add, remove, loop modes.
const VOLUME: u16 = 0xE767;
const MUTE: u16 = 0xE74F;
const MINIMISE: u16 = 0xE921;
const RESTORE: u16 = 0xE923;
const SEARCH: u16 = 0xE721;
const ADD: u16 = 0xE710;
const REMOVE: u16 = 0xE711;
const REPEAT_ALL: u16 = 0xE8EE;
/// AWL_145: "play the queue once" (Segoe Fluent BulletedList).
const PLAY_QUEUE: u16 = 0xE8FD;
const DELETE: u16 = 0xE74D;
const VIDEO: u16 = 0xE714;
const KEY: u16 = 0xE8D7;
const GLOBE: u16 = 0xE774;
// AWL_153: saved songs and playlists.
const HEART: u16 = 0xEB51;
const HEART_FILL: u16 = 0xEB52;
const BACK: u16 = 0xE72B;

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
            // AWL_121: contents slide sideways; the band transform stays.
            let mut base = Matrix3x2::default();
            self.d2d.GetTransform(&mut base);
            let shift = |dx: f32| Matrix3x2 {
                M31: base.M31 + dx * base.M11,
                M32: base.M32 + dx * base.M12,
                ..base
            };
            let result = (|| -> Result<()> {
                // Tab row (AWL_120 D5, AWL_135): Dashboard, Media and
                // Performance; the open one is bright and underlined.
                use awl_core::dashboard::Tab;
                let icon_w = 22. * s;
                for (t, icon, label, open) in [
                    (v.dashboard_tab, DASHBOARD, "Dashboard", v.active == Tab::Dashboard),
                    (v.media_tab, MEDIA_TAB, "Media", v.active == Tab::Media),
                    (v.tab, GAUGE, "Performance", v.active == Tab::Performance),
                    (v.extensions_tab, 0xEA86, "Extensions", v.active == Tab::Extensions),
                    (v.terminal_tab, 0xE756, "Terminal", v.active == Tab::Terminal),
                ]
                .into_iter()
                .map(|(t, i, l, o)| (t, i, l.to_owned(), o))
                .chain(v.ext_tabs.iter().enumerate().map(|(k, (t, title))| {
                    // AWL_152: core extensions' tabs.
                    (*t, 0xEA86, title.clone(), v.active == Tab::Ext(k as u8))
                })) {
                    let label = label.as_str();
                    let brush = if open { &ink } else { &muted };
                    let text_w = 13. * s * 0.56 * label.len() as f32;
                    let x0 = (t[0] + t[2] - icon_w - 4. * s - text_w) / 2.;
                    self.drawer_text(
                        &glyph(icon),
                        [x0, t[1], x0 + icon_w, t[3] - 6. * s],
                        14. * s,
                        false,
                        Align::Center,
                        brush,
                        true,
                    )?;
                    self.drawer_text(
                        label,
                        [x0 + icon_w + 4. * s, t[1], t[2], t[3] - 6. * s],
                        13. * s,
                        true,
                        Align::Leading,
                        brush,
                        false,
                    )?;
                }
                // The underline glides between the tabs.
                {
                    let t = v.underline;
                    let cx = (t[0] + t[2]) / 2.;
                    let half = (t[2] - t[0]) * 0.32;
                    self.d2d.FillRoundedRectangle(
                        &rounded([cx - half, t[3] - 3. * s, cx + half, t[3] - 1. * s], 1. * s),
                        &accent,
                    );
                }
                if let (Some(d), Some(dx)) = (&v.dashboard, v.dash_dx) {
                    self.d2d.SetTransform(&shift(dx));
                    self.paint_dashboard(d, s, &ink, &muted, &card, &raised, &accent, &dark)?;
                }
                if let (Some((m, buttons)), Some(dx)) = (&v.media, v.media_dx) {
                    self.d2d.SetTransform(&shift(dx));
                    self.paint_media(m, buttons, s, &ink, &muted, &card, &raised, &accent, &dark)?;
                }
                // AWL_150: the Extensions tab.
                if let (Some(e), Some(dx)) = (&v.extensions, v.ext_dx) {
                    self.d2d.SetTransform(&shift(dx));
                    self.paint_ext_panel(e, s, &ink, &muted, &card, &raised, &accent, &dark)?;
                }
                // AWL_157: the Terminal tab.
                if let (Some(t), Some(dx)) = (&v.terminal, v.term_dx) {
                    self.d2d.SetTransform(&shift(dx));
                    self.paint_terminal(t, s, &ink, &muted, &card, &raised)?;
                }
                // AWL_152: core extensions' tabs.
                for (sv, dx) in &v.ext_sections {
                    self.d2d.SetTransform(&shift(*dx));
                    self.paint_ext_section(sv, &ink, &muted, &raised, &accent, &dark)?;
                }
                let Some(dx) = v.perf_dx else {
                    return Ok(());
                };
                self.d2d.SetTransform(&shift(dx));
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
                let over = |r: [f32; 4]| {
                    b.charge > 0.
                        && (r[1] + r[3]) / 2. > b.fill[3] - (b.fill[3] - b.fill[1]) * b.charge
                };
                let on_fill = |r: [f32; 4]| if over(r) { &dark } else { &ink };
                self.drawer_text(
                    &glyph(BATTERY),
                    b.icon,
                    16. * s,
                    false,
                    Align::Leading,
                    on_fill(b.icon),
                    true,
                )?;
                self.drawer_text(
                    "Battery",
                    b.title,
                    14. * s,
                    true,
                    Align::Leading,
                    on_fill(b.title),
                    false,
                )?;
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
            self.d2d.SetTransform(&base);
            self.d2d.PopAxisAlignedClip();
            result
        }
    }
    /// AWL_120 D5: the Dashboard's cards.
    #[allow(clippy::too_many_arguments)]
    unsafe fn paint_dashboard(
        &self,
        d: &awl_core::dashboard::View,
        s: f32,
        ink: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
        card: &ID2D1SolidColorBrush,
        raised: &ID2D1SolidColorBrush,
        accent: &ID2D1SolidColorBrush,
        dark: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        use awl_core::dashboard::{Sky, WeatherState, wmo};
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
            let text = |t: &str, r: [f32; 4], size: f32, bold: bool, align: Align, brush| {
                self.drawer_text(t, r, size * s, bold, align, brush, false)
            };
            let icon = |c: u16, r: [f32; 4], size: f32, brush| {
                self.drawer_text(&glyph(c), r, size * s, false, Align::Center, brush, true)
            };
            for r in [
                d.weather, d.uptime.0, d.clock, d.calendar, d.gauges, d.media,
            ] {
                self.d2d.FillRoundedRectangle(&rounded(r, 16. * s), card);
            }
            // Weather: a sky glyph, the temperature, the condition and place.
            let w = d.weather;
            let h = w[3] - w[1];
            let art = [
                w[0] + 14. * s,
                w[1] + (h - 64. * s) / 2.,
                w[0] + 78. * s,
                w[1] + (h + 64. * s) / 2.,
            ];
            let right = [art[2] + 10. * s, w[1], w[2] - 12. * s, w[3]];
            let mid = (w[1] + w[3]) / 2.;
            match &d.weather_state {
                WeatherState::Ready(r) => {
                    let (sky, label) = wmo(r.code);
                    let main = match sky {
                        Sky::Clear if r.day => SUN,
                        Sky::Clear => MOON,
                        _ => CLOUD,
                    };
                    icon(main, art, 44., ink)?;
                    // Rain, drizzle, snow and storms: marks under the cloud.
                    let marks = match sky {
                        Sky::Drizzle | Sky::Rain => Some(false),
                        Sky::Snow => Some(true),
                        _ => None,
                    };
                    let cx = (art[0] + art[2]) / 2.;
                    let base = art[3] - 8. * s;
                    if let Some(snow) = marks {
                        for k in [-1f32, 0., 1.] {
                            let x = cx + k * 11. * s;
                            if snow {
                                self.d2d.FillEllipse(
                                    &D2D1_ELLIPSE {
                                        point: Vector2 { X: x, Y: base },
                                        radiusX: 2. * s,
                                        radiusY: 2. * s,
                                    },
                                    ink,
                                );
                            } else {
                                self.d2d.DrawLine(
                                    Vector2 {
                                        X: x + 2. * s,
                                        Y: base - 5. * s,
                                    },
                                    Vector2 {
                                        X: x - 2. * s,
                                        Y: base + 4. * s,
                                    },
                                    ink,
                                    2. * s,
                                    None,
                                );
                            }
                        }
                    }
                    if sky == Sky::Storm {
                        icon(
                            BOLT,
                            [cx - 10. * s, base - 12. * s, cx + 10. * s, base + 8. * s],
                            16.,
                            ink,
                        )?;
                    }
                    text(
                        &r.temperature_text(),
                        [right[0], mid - 34. * s, right[2], mid + 4. * s],
                        30.,
                        true,
                        Align::Leading,
                        ink,
                    )?;
                    text(
                        label,
                        [right[0], mid + 4. * s, right[2], mid + 24. * s],
                        13.,
                        false,
                        Align::Leading,
                        ink,
                    )?;
                    text(
                        &r.place,
                        [right[0], mid + 24. * s, right[2], mid + 42. * s],
                        12.,
                        false,
                        Align::Leading,
                        muted,
                    )?;
                }
                other => {
                    icon(CLOUD, art, 44., muted)?;
                    let (first, second) = match other {
                        WeatherState::NoPlace => ("No weather place", "Set one in >Config"),
                        WeatherState::Loading(_) => ("Weather", "Loading…"),
                        WeatherState::Failed(e) => ("Weather", e.as_str()),
                        WeatherState::Ready(_) => unreachable!(),
                    };
                    text(
                        first,
                        [right[0], mid - 22. * s, right[2], mid],
                        14.,
                        true,
                        Align::Leading,
                        ink,
                    )?;
                    text(
                        second,
                        [right[0], mid, right[2], mid + 20. * s],
                        12.,
                        false,
                        Align::Leading,
                        muted,
                    )?;
                }
            }
            // Uptime.
            let u = d.uptime.0;
            let umid = (u[1] + u[3]) / 2.;
            let badge = [
                u[0] + 16. * s,
                umid - 24. * s,
                u[0] + 64. * s,
                umid + 24. * s,
            ];
            self.d2d.FillEllipse(
                &D2D1_ELLIPSE {
                    point: Vector2 {
                        X: (badge[0] + badge[2]) / 2.,
                        Y: umid,
                    },
                    radiusX: 24. * s,
                    radiusY: 24. * s,
                },
                raised,
            );
            icon(TIMER, badge, 20., ink)?;
            text(
                "Windows",
                [badge[2] + 14. * s, umid - 22. * s, u[2] - 14. * s, umid],
                13.,
                false,
                Align::Leading,
                muted,
            )?;
            text(
                &d.uptime.1,
                [
                    badge[2] + 14. * s,
                    umid - 2. * s,
                    u[2] - 14. * s,
                    umid + 24. * s,
                ],
                17.,
                true,
                Align::Leading,
                ink,
            )?;
            // Clock: hours, dots, minutes, AM/PM, stacked.
            let c = d.clock;
            let cx = (c[0] + c[2]) / 2.;
            let ch = c[3] - c[1];
            let row = |k: f32, n: f32| [c[0], c[1] + ch * k, c[2], c[1] + ch * n];
            text(&d.time.0, row(0.06, 0.36), 32., true, Align::Center, ink)?;
            text(&d.time.1, row(0.40, 0.70), 32., true, Align::Center, ink)?;
            for k in [-1f32, 0., 1.] {
                self.d2d.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: Vector2 {
                            X: cx + k * 7. * s,
                            Y: c[1] + ch * 0.38,
                        },
                        radiusX: 1.8 * s,
                        radiusY: 1.8 * s,
                    },
                    muted,
                );
            }
            text(d.time.2, row(0.72, 0.92), 14., true, Align::Center, muted)?;
            // Calendar.
            icon(LEFT, d.previous, 12., ink)?;
            icon(RIGHT, d.next, 12., ink)?;
            text(&d.title.1, d.title.0, 14., true, Align::Center, ink)?;
            for (k, r) in d.weekdays.iter().enumerate() {
                text(
                    awl_core::dashboard::WEEKDAYS[k],
                    *r,
                    11.,
                    true,
                    Align::Center,
                    muted,
                )?;
            }
            for (r, day) in &d.days {
                if day.today {
                    let (x, y) = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
                    let radius = ((r[3] - r[1]) / 2.).min((r[2] - r[0]) / 2.) + 1. * s;
                    self.d2d.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: Vector2 { X: x, Y: y },
                            radiusX: radius,
                            radiusY: radius,
                        },
                        accent,
                    );
                }
                let brush = if day.today {
                    dark
                } else if day.in_month {
                    ink
                } else {
                    muted
                };
                text(
                    &day.day.to_string(),
                    *r,
                    11.,
                    day.today,
                    Align::Center,
                    brush,
                )?;
            }
            // Gauges: CPU, memory, storage.
            for ((r, fraction), glyph_code) in d.rings.iter().zip([CPU, MEMORY, STORAGE]) {
                self.gauge(*r, fraction.unwrap_or(0.), 4. * s, raised, accent)?;
                icon(
                    glyph_code,
                    *r,
                    14.,
                    if fraction.is_some() { ink } else { muted },
                )?;
            }
            // Media.
            let m = d.media;
            let art = [
                (m[0] + m[2]) / 2. - 36. * s,
                m[1] + 16. * s,
                (m[0] + m[2]) / 2. + 36. * s,
                m[1] + 88. * s,
            ];
            self.d2d
                .FillRoundedRectangle(&rounded(art, 14. * s), raised);
            icon(
                MUSIC,
                art,
                30.,
                if d.now_playing.is_some() { ink } else { muted },
            )?;
            let line = |k: f32| {
                [
                    m[0] + 12. * s,
                    art[3] + k * s,
                    m[2] - 12. * s,
                    art[3] + (k + 22.) * s,
                ]
            };
            match &d.now_playing {
                Some(p) => {
                    text(&p.title, line(10.), 14., true, Align::Center, ink)?;
                    let artist = if p.artist.is_empty() {
                        "Unknown artist"
                    } else {
                        &p.artist
                    };
                    text(artist, line(32.), 12., false, Align::Center, muted)?;
                    let enabled = [p.can_previous, true, p.can_next];
                    for (k, (b, g)) in d
                        .buttons
                        .iter()
                        .zip([PREVIOUS, if p.playing { PAUSE } else { PLAY }, NEXT])
                        .enumerate()
                    {
                        if k == 1 {
                            self.d2d.FillEllipse(
                                &D2D1_ELLIPSE {
                                    point: Vector2 {
                                        X: (b[0] + b[2]) / 2.,
                                        Y: (b[1] + b[3]) / 2.,
                                    },
                                    radiusX: (b[2] - b[0]) / 2.,
                                    radiusY: (b[3] - b[1]) / 2.,
                                },
                                accent,
                            );
                        } else if d.hover == Some(k) {
                            self.glass(*b, (b[3] - b[1]) / 2., 1., s)?;
                        }
                        let brush = if k == 1 {
                            dark
                        } else if enabled[k] {
                            ink
                        } else {
                            muted
                        };
                        icon(g, *b, 16., brush)?;
                    }
                }
                None => {
                    text(
                        "Nothing playing",
                        line(18.),
                        13.,
                        false,
                        Align::Center,
                        muted,
                    )?;
                }
            }
            let _ = PLACE;
            Ok(())
        }
    }
    /// The Media tab (AWL_135, AWL_136 look): scalloped art with a dot
    /// visualizer, title, a wavy played track, plated controls, lyrics.
    #[allow(clippy::too_many_arguments)]
    unsafe fn paint_media(
        &self,
        m: &awl_core::media_tab::View,
        buttons: &[[f32; 4]; 5],
        s: f32,
        ink: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
        card: &ID2D1SolidColorBrush,
        raised: &ID2D1SolidColorBrush,
        accent: &ID2D1SolidColorBrush,
        dark: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        use awl_core::media_tab::part;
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
            let text = |t: &str, r: [f32; 4], size: f32, bold: bool, align: Align, brush| {
                self.drawer_text(t, r, size * s, bold, align, brush, false)
            };
            let icon = |c: u16, r: [f32; 4], size: f32, brush| {
                self.drawer_text(&glyph(c), r, size * s, false, Align::Center, brush, true)
            };
            let l = &m.layout;
            // AWL_140: the player minimised into the library.
            if let Some(lib) = &m.library {
                self.paint_library(lib, s, ink, muted, card, raised, accent, dark)?;
                return self.paint_picker(m, s, ink, muted, card, raised, accent);
            }
            // AWL_140: minimise into the library, and the volume.
            {
                let b = m.minimise;
                let radius = (b[3] - b[1]) / 2.;
                self.d2d.FillRoundedRectangle(&rounded(b, radius), raised);
                if m.hover == Some(awl_core::media_tab::HOVER_MINIMISE) {
                    self.glass(b, radius, 1., s)?;
                }
                icon(MINIMISE, b, 12., ink)?;
                // AWL_156: stop, while something plays or is paused.
                if m.media.is_some() {
                    let b = m.stop;
                    self.d2d.FillRoundedRectangle(&rounded(b, radius), raised);
                    if m.hover == Some(awl_core::media_tab::HOVER_STOP) {
                        self.glass(b, radius, 1., s)?;
                    }
                    icon(0xE711, b, 11., ink)?;
                }
                if let Some(level) = m.volume {
                    icon(if level <= 0. { MUTE } else { VOLUME }, m.volume_icon, 14., ink)?;
                    let v = m.volume_rect;
                    let cy = (v[1] + v[3]) / 2.;
                    let x = v[0] + (v[2] - v[0]) * level.clamp(0., 1.);
                    self.d2d.FillRoundedRectangle(
                        &rounded([v[0], cy - 2. * s, v[2], cy + 2. * s], 2. * s),
                        raised,
                    );
                    self.d2d.FillRoundedRectangle(
                        &rounded([v[0], cy - 2. * s, x.max(v[0] + 4. * s), cy + 2. * s], 2. * s),
                        accent,
                    );
                    self.d2d.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: Vector2 { X: x, Y: cy },
                            radiusX: 6. * s,
                            radiusY: 6. * s,
                        },
                        ink,
                    );
                }
            }
            // Lyrics header (no card, as in the reference).
            let lt = l[part::LYRICS_TITLE];
            icon(LYRICS, [lt[0], lt[1], lt[0] + 20. * s, lt[3]], 15., ink)?;
            text(
                "Lyrics",
                [lt[0] + 26. * s, lt[1], lt[2], lt[3]],
                16.,
                true,
                Align::Leading,
                ink,
            )?;
            // AWL_138: lyrics on the desktop (accent when on).
            if m.media.is_some() {
                let d = m.desktop;
                self.d2d.FillRoundedRectangle(&rounded(d, 9. * s), raised);
                icon(DESKTOP, d, 14., if m.desktop_on { accent } else { muted })?;
            }
            let Some(p) = &m.media else {
                let a = l[part::AREA];
                let lyr = l[part::LYRICS];
                let mid = (a[1] + a[3]) / 2.;
                icon(MUSIC, [a[0], a[1], lyr[0], mid], 34., muted)?;
                text(
                    "Nothing playing",
                    [a[0], mid, lyr[0], mid + 28. * s],
                    14.,
                    false,
                    Align::Center,
                    muted,
                )?;
                return Ok(());
            };
            // Visualizer dots around the art.
            for d in &m.dots {
                self.d2d.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: Vector2 { X: d[0], Y: d[1] },
                        radiusX: m.dot_r,
                        radiusY: m.dot_r,
                    },
                    ink,
                );
            }
            // The art in its scalloped outline.
            let outline = self.factory.CreatePathGeometry()?;
            {
                let sink = outline.Open()?;
                if let Some(first) = m.shape.first() {
                    sink.BeginFigure(
                        Vector2 {
                            X: first[0],
                            Y: first[1],
                        },
                        D2D1_FIGURE_BEGIN_FILLED,
                    );
                    for q in &m.shape[1..] {
                        sink.AddLine(Vector2 { X: q[0], Y: q[1] });
                    }
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                }
                sink.Close()?;
            }
            let art = l[part::ART];
            match &p.art {
                Some(a) => {
                    let px = awl_core::media_tab::ART_PX;
                    let bitmap = self.d2d.CreateBitmap(
                        D2D_SIZE_U {
                            width: px,
                            height: px,
                        },
                        Some(a.pixels.as_ptr().cast()),
                        px * 4,
                        &D2D1_BITMAP_PROPERTIES1 {
                            pixelFormat: D2D1_PIXEL_FORMAT {
                                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                            },
                            dpiX: 96.,
                            dpiY: 96.,
                            ..Default::default()
                        },
                    )?;
                    let fill = self.d2d.CreateBitmapBrush(&bitmap, None, None)?;
                    fill.SetTransform(&Matrix3x2 {
                        M11: (art[2] - art[0]) / px as f32,
                        M12: 0.,
                        M21: 0.,
                        M22: (art[3] - art[1]) / px as f32,
                        M31: art[0],
                        M32: art[1],
                    });
                    self.d2d.FillGeometry(&outline, &fill, None);
                }
                None => {
                    self.d2d.FillGeometry(&outline, raised, None);
                    icon(MUSIC, art, 44., muted)?;
                }
            }
            // Title, artist, album.
            text(&p.title, l[part::TITLE], 24., true, Align::Leading, ink)?;
            let artist = if p.artist.is_empty() {
                "Unknown artist"
            } else {
                &p.artist
            };
            text(artist, l[part::ARTIST], 15., false, Align::Leading, ink)?;
            let album = if p.album.is_empty() {
                "Unknown album"
            } else {
                &p.album
            };
            text(album, l[part::ALBUM], 14., false, Align::Leading, ink)?;
            // Track: a wave for the played part, a line for the rest.
            text(&m.elapsed, l[part::ELAPSED], 13., false, Align::Leading, ink)?;
            text(&m.total, l[part::TOTAL], 13., false, Align::Trailing, ink)?;
            let bar = l[part::BAR];
            let cy = (bar[1] + bar[3]) / 2.;
            let x = bar[0] + (bar[2] - bar[0]) * m.progress;
            let gap = 6. * s;
            if bar[2] - (x + gap) > 0. {
                self.d2d.FillRoundedRectangle(
                    &rounded([x + gap, cy - 2. * s, bar[2], cy + 2. * s], 2. * s),
                    raised,
                );
                self.d2d.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: Vector2 {
                            X: bar[2] - 2. * s,
                            Y: cy,
                        },
                        radiusX: 2. * s,
                        radiusY: 2. * s,
                    },
                    ink,
                );
            }
            if x - gap > bar[0] {
                let (amp, phase, len) = m.wave;
                let wave = self.factory.CreatePathGeometry()?;
                let sink = wave.Open()?;
                let k = std::f32::consts::TAU / len.max(1.);
                let y = |at: f32| cy + amp * (k * (at - bar[0]) - phase).sin();
                sink.BeginFigure(
                    Vector2 {
                        X: bar[0],
                        Y: y(bar[0]),
                    },
                    D2D1_FIGURE_BEGIN_HOLLOW,
                );
                let end = x - gap;
                let steps = (((end - bar[0]) / (1.5 * s)).ceil() as usize).max(2);
                for i in 1..=steps {
                    let at = bar[0] + (end - bar[0]) * i as f32 / steps as f32;
                    sink.AddLine(Vector2 { X: at, Y: y(at) });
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
                self.d2d.DrawGeometry(&wave, accent, 4. * s, &style);
            }
            if p.duration_ms > 0 {
                self.d2d.FillRoundedRectangle(
                    &rounded([x - 2. * s, cy - 12. * s, x + 2. * s, cy + 12. * s], 2. * s),
                    accent,
                );
            }
            // Controls on dim plates; play/pause is the wide accent pill.
            // AWL_139: the last button is the loop toggle (this song).
            let glyphs = [
                SHUFFLE,
                PREVIOUS,
                if p.playing { PAUSE } else { PLAY },
                NEXT,
                // AWL_153: the loop button shows its mode.
                match m.loop_mode {
                    awl_core::music_library::LoopMode::Track => REPEAT_ONE,
                    awl_core::music_library::LoopMode::Queue => PLAY_QUEUE,
                    awl_core::music_library::LoopMode::QueueLoop => REPEAT_ALL,
                },
            ];
            let shown = [
                p.shuffle.is_some(),
                true,
                true,
                true,
                awl_core::media_tab::loop_shown(p),
            ];
            let enabled = [true, p.can_previous, true, p.can_next, true];
            let on = [p.shuffle == Some(true), false, false, false, m.looping];
            for (k, b) in buttons.iter().enumerate() {
                if !shown[k] {
                    continue;
                }
                let radius = (b[3] - b[1]) / 2.;
                if k == 2 {
                    self.d2d.FillRoundedRectangle(&rounded(*b, radius), accent);
                } else {
                    self.d2d.FillRoundedRectangle(&rounded(*b, radius), raised);
                    if on[k] {
                        self.d2d.FillRoundedRectangle(&rounded(*b, radius), raised);
                    }
                    if m.hover == Some(k) {
                        self.glass(*b, radius, 1., s)?;
                    }
                }
                let brush = if k == 2 {
                    dark
                } else if !enabled[k] || (matches!(k, 0 | 4) && !on[k]) {
                    muted
                } else if k == 4 {
                    accent
                } else {
                    ink
                };
                icon(glyphs[k], *b, if k == 2 { 18. } else { 15. }, brush)?;
            }
            // Lyrics rows (current line bright), or a note under a face.
            // The open source picker covers them.
            let lines = l[part::LINES];
            match m.lyrics_note.filter(|_| m.menu.is_empty()) {
                Some(note) => {
                    let mid = (lines[1] + lines[3]) / 2.;
                    if note == "No lyrics found" {
                        icon(SAD, [lines[0], mid - 52. * s, lines[2], mid - 8. * s], 32., muted)?;
                    }
                    text(
                        note,
                        [lines[0], mid, lines[2], mid + 24. * s],
                        14.,
                        false,
                        Align::Center,
                        muted,
                    )?;
                }
                None if m.menu.is_empty() => {
                    // AWL_137: long lines wrap; each row is as tall as its
                    // wrapped text, and the current line stays in view.
                    let gap = 5. * s;
                    let mut laid = Vec::with_capacity(m.lines.len());
                    for (line, emphasis) in &m.lines {
                        let bold = *emphasis >= 1.;
                        let size = if bold { 14. } else { 13. } * s;
                        let layout = self.lyric_layout(line, lines[2] - lines[0], size, bold)?;
                        let mut metrics = DWRITE_TEXT_METRICS::default();
                        layout.GetMetrics(&mut metrics)?;
                        laid.push((layout, metrics.height, bold));
                    }
                    let room = lines[3] - lines[1];
                    let mut first = 0;
                    if let Some(c) = laid.iter().position(|l| l.2) {
                        while first < c && laid[first..=c].iter().map(|l| l.1 + gap).sum::<f32>() - gap > room {
                            first += 1;
                        }
                    }
                    let mut y = lines[1];
                    for (layout, height, bold) in &laid[first..] {
                        if y + height > lines[3] + 0.5 {
                            break;
                        }
                        self.d2d.DrawTextLayout(
                            Vector2 { X: lines[0], Y: y },
                            layout,
                            if *bold { ink } else { muted },
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        );
                        y += height + gap;
                    }
                }
                None => {}
            }
            self.paint_picker(m, s, ink, muted, card, raised, accent)
        }
    }
    /// AWL_140: the library: provider chips, search, results or the
    /// Spotify sign-in, the queue, and a small player.
    #[allow(clippy::too_many_arguments)]
    /// AWL_145: an album picture (ART_PX square BGRA) filling `r`, rounded.
    unsafe fn album_picture(&self, a: &awl_core::dashboard::Art, r: [f32; 4], radius: f32) -> Result<()> {
        let px = awl_core::media_tab::ART_PX;
        if a.pixels.len() != (px * px * 4) as usize {
            return Ok(());
        }
        unsafe {
            let bitmap = self.d2d.CreateBitmap(
                D2D_SIZE_U { width: px, height: px },
                Some(a.pixels.as_ptr().cast()),
                px * 4,
                &D2D1_BITMAP_PROPERTIES1 {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: 96.,
                    dpiY: 96.,
                    ..Default::default()
                },
            )?;
            let fill = self.d2d.CreateBitmapBrush(&bitmap, None, None)?;
            fill.SetTransform(&Matrix3x2 {
                M11: (r[2] - r[0]) / px as f32,
                M12: 0.,
                M21: 0.,
                M22: (r[3] - r[1]) / px as f32,
                M31: r[0],
                M32: r[1],
            });
            self.d2d.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: r[0], top: r[1], right: r[2], bottom: r[3] },
                    radiusX: radius,
                    radiusY: radius,
                },
                &fill,
            );
        }
        Ok(())
    }
    unsafe fn paint_library(
        &self,
        v: &awl_core::music_library::View,
        s: f32,
        ink: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
        card: &ID2D1SolidColorBrush,
        raised: &ID2D1SolidColorBrush,
        accent: &ID2D1SolidColorBrush,
        dark: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        use awl_core::music_library::{Field, Hit, LoopMode, Provider};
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
            let text = |t: &str, r: [f32; 4], size: f32, bold: bool, align: Align, brush| {
                self.drawer_text(t, r, size * s, bold, align, brush, false)
            };
            let icon = |c: u16, r: [f32; 4], size: f32, brush| {
                self.drawer_text(&glyph(c), r, size * s, false, Align::Center, brush, true)
            };
            let wrap = |t: &str, r: [f32; 4], size: f32, brush: &ID2D1SolidColorBrush| -> Result<f32> {
                let layout = self.lyric_layout(t, r[2] - r[0], size * s, false)?;
                let mut metrics = DWRITE_TEXT_METRICS::default();
                layout.GetMetrics(&mut metrics)?;
                if r[1] + metrics.height <= r[3] + 0.5 {
                    self.d2d.DrawTextLayout(
                        Vector2 { X: r[0], Y: r[1] },
                        &layout,
                        brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    );
                }
                Ok(metrics.height)
            };
            let pill = |r: [f32; 4], hover: bool| -> Result<()> {
                let radius = (r[3] - r[1]) / 2.;
                self.d2d.FillRoundedRectangle(&rounded(r, radius), raised);
                if hover {
                    self.glass(r, radius, 1., s)?;
                }
                Ok(())
            };
            // A one-line field: its text (the end shows when long), a
            // placeholder, and a caret and accent edge while it types.
            let field = |r: [f32; 4], glyph_code: u16, value: &str, placeholder: &str, focused: bool, mark: Option<awl_core::text_edit::Mark>| -> Result<()> {
                let radius = (r[3] - r[1]) / 2.;
                self.d2d.FillRoundedRectangle(&rounded(r, radius), raised);
                if focused {
                    self.d2d.DrawRoundedRectangle(&rounded(r, radius), accent, 1.5 * s, None);
                }
                icon(glyph_code, [r[0] + 6. * s, r[1], r[0] + 30. * s, r[3]], 13., muted)?;
                let tr = [r[0] + 36. * s, r[1], r[2] - 12. * s, r[3]];
                if value.is_empty() {
                    text(placeholder, tr, 14., false, Align::Leading, muted)?;
                    if focused {
                        let cy = (r[1] + r[3]) / 2.;
                        self.d2d.FillRectangle(
                            &D2D_RECT_F { left: tr[0], top: cy - 9. * s, right: tr[0] + 1.5 * s, bottom: cy + 9. * s },
                            ink,
                        );
                    }
                    return Ok(());
                }
                // AWL_148: the caret where it is, the selection lit.
                self.edit_line(value, mark.filter(|_| focused), tr, 14. * s, false, super::text_edit::EditAlign::Leading, ink, s)?;
                Ok(())
            };
            // Provider chips; the chosen one is lit.
            for (k, (p, g)) in [(Provider::Spotify, MUSIC), (Provider::YouTubeMusic, VIDEO)].into_iter().enumerate() {
                let r = v.chips[k];
                let radius = (r[3] - r[1]) / 2.;
                let on = v.provider == p;
                self.d2d.FillRoundedRectangle(&rounded(r, radius), if on { accent } else { raised });
                if !on && v.hover == Some(Hit::Provider(p)) {
                    self.glass(r, radius, 1., s)?;
                }
                let b = if on { dark } else { ink };
                icon(g, [r[0] + 6. * s, r[1], r[0] + 26. * s, r[3]], 12., b)?;
                text(p.name(), [r[0] + 28. * s, r[1], r[2] - 8. * s, r[3]], 12.5, true, Align::Leading, b)?;
            }
            pill(v.restore, v.hover == Some(Hit::Restore))?;
            icon(RESTORE, v.restore, 12., ink)?;
            // AWL_143: the Awl Web window (the web player).
            pill(v.web, v.hover == Some(Hit::ShowWeb))?;
            icon(GLOBE, v.web, 12., ink)?;
            if let Some(r) = v.sign_out {
                pill(r, v.hover == Some(Hit::SignOut))?;
                text("Sign out", r, 12., false, Align::Center, ink)?;
            }
            field(v.search, SEARCH, &v.query, v.placeholder, v.focus == Some(Field::Search), v.mark)?;
            // AWL_153: the Playlists button (lit while they show).
            if let Some((b, on)) = v.playlists {
                let radius = (b[3] - b[1]) / 2.;
                self.d2d.FillRoundedRectangle(&rounded(b, radius), if on { accent } else { raised });
                if v.hover == Some(Hit::Playlists) {
                    self.glass(b, radius, 1., s)?;
                }
                let fg = if on { dark } else { ink };
                icon(HEART, [b[0] + 8. * s, b[1], b[0] + 28. * s, b[3]], 12., fg)?;
                text("Playlists", [b[0] + 30. * s, b[1], b[2] - 6. * s, b[3]], 12.5, true, Align::Leading, fg)?;
            }
            // Results, or the Spotify sign-in.
            let list = v.list;
            if let Some(f) = &v.sign_in {
                field(f.client, KEY, &f.client_text, "Spotify Client ID", v.focus == Some(Field::ClientId), v.mark)?;
                let b = f.button;
                let radius = (b[3] - b[1]) / 2.;
                self.d2d.FillRoundedRectangle(&rounded(b, radius), if f.busy { raised } else { accent });
                if !f.busy && v.hover == Some(Hit::SignIn) {
                    self.glass(b, radius, 1., s)?;
                }
                text(if f.busy { "Waiting…" } else { "Sign in" }, b, 13., true, Align::Center, if f.busy { muted } else { dark })?;
                let mut y = f.help[1];
                for (k, line) in f.lines.iter().enumerate() {
                    let brush = if k == 0 && f.lines.len() > 4 { ink } else { muted };
                    y += wrap(line, [f.help[0], y, f.help[2], f.help[3]], 12., brush)? + 3. * s;
                }
            } else {
                // AWL_153: the playlists view's heading.
                if let Some(h) = &v.list_head {
                    let mut tl = h.rect[0] + 4. * s;
                    if let Some(b) = h.back {
                        pill(b, v.hover == Some(Hit::BackToLists))?;
                        icon(BACK, b, 11., ink)?;
                        tl = b[2] + 8. * s;
                    }
                    let tr = h.action.map_or(h.rect[2], |(a, _)| a[0] - 8. * s);
                    text(&h.title, [tl, h.rect[1], tr, h.rect[3]], 13., true, Align::Leading, ink)?;
                    if let Some((a, label)) = h.action {
                        let radius = (a[3] - a[1]) / 2.;
                        self.d2d.FillRoundedRectangle(&rounded(a, radius), accent);
                        if v.hover == Some(Hit::UseAsQueue) {
                            self.glass(a, radius, 1., s)?;
                        }
                        text(label, a, 12.5, true, Align::Center, dark)?;
                    }
                }
                let row_glyph = |b: awl_core::music_library::Button| {
                    use awl_core::music_library::Button as B;
                    match b {
                        B::Add => Some(ADD),
                        B::Remove => Some(REMOVE),
                        B::Heart(true) | B::Pick(true) => Some(HEART_FILL),
                        B::Heart(false) | B::Pick(false) => Some(HEART),
                        B::Delete => Some(DELETE),
                        B::None => None,
                    }
                };
                for row in &v.rows {
                    let r = row.rect;
                    let inner = [r[0], r[1] + 1. * s, r[2], r[3] - 1. * s];
                    // AWL_145: the album picture beside the song.
                    let pic = [r[0] + 3. * s, r[1] + 4. * s, r[0] + 3. * s + (r[3] - r[1] - 8. * s), r[3] - 4. * s];
                    if row.hover {
                        self.d2d.FillRoundedRectangle(&rounded(inner, 9. * s), raised);
                    }
                    match (&row.art, row.hover) {
                        (_, true) => icon(PLAY, pic, 11., accent)?,
                        (Some(a), false) => self.album_picture(a, pic, 5. * s)?,
                        (None, false) => {
                            self.d2d.FillRoundedRectangle(&rounded(pic, 5. * s), raised);
                            icon(MUSIC, pic, 10., muted)?;
                        }
                    }
                    let tx = pic[2] + 8. * s;
                    let right = row.second.map_or(row.button[0], |(b, ..)| b[0]) - 6. * s;
                    let mid = (r[1] + r[3]) / 2.;
                    text(&row.name, [tx, r[1] + 1. * s, right, mid + 2. * s], 13., true, Align::Leading, ink)?;
                    text(&row.detail, [tx, mid, right, r[3] - 1. * s], 11.5, false, Align::Leading, muted)?;
                    if let Some(g) = row_glyph(row.kind) {
                        pill(row.button, row.button_hover)?;
                        icon(g, row.button, 11., ink)?;
                    }
                    if let Some((b, kind, hover)) = row.second
                        && let Some(g) = row_glyph(kind)
                    {
                        pill(b, hover)?;
                        let lit = matches!(kind, awl_core::music_library::Button::Heart(true) | awl_core::music_library::Button::Pick(true));
                        icon(g, b, 11., if lit { accent } else { ink })?;
                    }
                }
            }
            if let Some(note) = &v.note {
                let top = if v.sign_in.is_some() {
                    list[3] - 20. * s
                } else if v.rows.is_empty() {
                    list[1] + 6. * s
                } else {
                    list[3] - 20. * s
                };
                if v.sign_in.is_none() || v.note.is_some() {
                    wrap(note, [list[0] + 4. * s, top, list[2], list[3]], 12.5, muted)?;
                }
            }
            // The queue, in the lyrics column.
            let qt = v.queue_title;
            let mode_glyph = match v.loop_mode {
                LoopMode::Track => REPEAT_ONE,
                LoopMode::Queue => PLAY_QUEUE,
                LoopMode::QueueLoop => REPEAT_ALL,
            };
            icon(mode_glyph, [qt[0], qt[1], qt[0] + 20. * s, qt[3]], 14., ink)?;
            text(v.queue_heading, [qt[0] + 26. * s, qt[1], qt[2], qt[3]], 16., true, Align::Leading, ink)?;
            if let Some(c) = v.clear {
                pill(c, v.hover == Some(Hit::Clear))?;
                icon(DELETE, c, 12., ink)?;
            }
            let mut bottom = qt[3] + 8. * s;
            for row in &v.queue {
                let r = row.rect;
                let inner = [r[0], r[1] + 1. * s, r[2], r[3] - 1. * s];
                if row.hover {
                    self.d2d.FillRoundedRectangle(&rounded(inner, 9. * s), raised);
                }
                if row.current {
                    self.d2d.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: Vector2 { X: r[0] + 6. * s, Y: (r[1] + r[3]) / 2. },
                            radiusX: 3. * s,
                            radiusY: 3. * s,
                        },
                        accent,
                    );
                }
                let tx = r[0] + 16. * s;
                let right = row.button[0] - 4. * s;
                let mid = (r[1] + r[3]) / 2.;
                text(&row.name, [tx, r[1] + 1. * s, right, mid + 2. * s], 12.5, true, Align::Leading, if row.current { accent } else { ink })?;
                text(&row.detail, [tx, mid, right, r[3] - 1. * s], 11., false, Align::Leading, muted)?;
                if row.hover || row.button_hover {
                    pill(row.button, row.button_hover)?;
                }
                icon(REMOVE, row.button, 10., if row.button_hover { ink } else { muted })?;
                bottom = r[3];
            }
            // AWL_145: the queue scrolls; say what is out of sight.
            if v.more > 0 || v.above > 0 {
                let line = match (v.above, v.more) {
                    (0, m) => format!("+{m} more · scroll"),
                    (a, 0) => format!("{a} above · scroll"),
                    (a, m) => format!("{a} above · {m} more"),
                };
                text(
                    &line,
                    [qt[0], bottom, qt[2], bottom + 18. * s],
                    11.5,
                    false,
                    Align::Leading,
                    muted,
                )?;
            }
            if let Some(note) = v.queue_note {
                wrap(note, [qt[0], qt[3] + 14. * s, qt[2], qt[3] + 90. * s], 12.5, muted)?;
            }
            // The small player.
            let mini = v.mini;
            self.d2d.FillRoundedRectangle(&rounded(mini, 14. * s), card);
            let art = v.art;
            match v.media.as_ref().and_then(|m| m.art.as_ref()) {
                Some(a) => self.album_picture(a, art, 10. * s)?,
                None => {
                    self.d2d.FillRoundedRectangle(&rounded(art, 10. * s), raised);
                    icon(MUSIC, art, 15., muted)?;
                }
            }
            let now = v.now;
            let mid = (now[1] + now[3]) / 2.;
            // AWL_153: ♥ the song playing.
            if let Some((b, saved, hover)) = v.now_heart {
                pill(b, hover)?;
                icon(if saved { HEART_FILL } else { HEART }, b, 13., if saved { accent } else { ink })?;
            }
            text(&v.title, [now[0], now[1] + 4. * s, now[2], mid + 2. * s], 13., true, Align::Leading, ink)?;
            text(&v.artist, [now[0], mid, now[2], now[3] - 4. * s], 11.5, false, Align::Leading, muted)?;
            let loop_glyph = match v.loop_mode {
                LoopMode::Track => REPEAT_ONE,
                LoopMode::Queue => PLAY_QUEUE,
                LoopMode::QueueLoop => REPEAT_ALL,
            };
            let glyphs = [PREVIOUS, if v.playing { PAUSE } else { PLAY }, NEXT, loop_glyph];
            let hits = [Hit::Previous, Hit::PlayPause, Hit::Next, Hit::Loop];
            for (k, b) in v.controls.iter().enumerate() {
                let radius = (b[3] - b[1]) / 2.;
                if k == 1 {
                    self.d2d.FillRoundedRectangle(&rounded(*b, radius), accent);
                } else {
                    pill(*b, v.hover == Some(hits[k]))?;
                }
                let brush = match k {
                    1 => dark,
                    3 if v.loop_mode == LoopMode::Queue => ink,
                    3 => accent,
                    _ => ink,
                };
                icon(glyphs[k], *b, if k == 1 { 15. } else { 13. }, brush)?;
            }
            Ok(())
        }
    }
    /// The source picker and the playing app's pill (player and library).
    #[allow(clippy::too_many_arguments)]
    unsafe fn paint_picker(
        &self,
        m: &awl_core::media_tab::View,
        s: f32,
        ink: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
        card: &ID2D1SolidColorBrush,
        raised: &ID2D1SolidColorBrush,
        accent: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        use awl_core::media_tab::part;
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
            let text = |t: &str, r: [f32; 4], size: f32, bold: bool, align: Align, brush| {
                self.drawer_text(t, r, size * s, bold, align, brush, false)
            };
            let icon = |c: u16, r: [f32; 4], size: f32, brush| {
                self.drawer_text(&glyph(c), r, size * s, false, Align::Center, brush, true)
            };
            let l = &m.layout;
            // AWL_137: the source picker, rising from the pill.
            if let (Some(top), Some(bottom)) = (m.menu.first(), m.menu.last()) {
                let first = m.providers.map_or(top.rect[1], |p| p[0][1]);
                let back = [top.rect[0], first - 4. * s, top.rect[2], bottom.rect[3] + 4. * s];
                self.d2d.FillRoundedRectangle(&rounded(back, 12. * s), card);
                // AWL_140: Spotify and YouTube Music open the library.
                if let Some(halves) = m.providers {
                    for (k, h) in halves.iter().enumerate() {
                        let r = [h[0] + 4. * s, h[1] + 2. * s, h[2] - 4. * s, h[3] - 2. * s];
                        if m.provider_hover == Some(k) {
                            self.d2d.FillRoundedRectangle(&rounded(r, 9. * s), raised);
                        }
                        let (g, name) = if k == 0 { (MUSIC, "Spotify") } else { (VIDEO, "YouTube Music") };
                        icon(g, [r[0] + 4. * s, r[1], r[0] + 24. * s, r[3]], 12., accent)?;
                        text(name, [r[0] + 28. * s, r[1], r[2] - 4. * s, r[3]], 12.5, true, Align::Leading, ink)?;
                    }
                }
                for (i, row) in m.menu.iter().enumerate() {
                    let r = [row.rect[0] + 4. * s, row.rect[1] + 2. * s, row.rect[2] - 4. * s, row.rect[3] - 2. * s];
                    if row.hover || row.selected {
                        self.d2d.FillRoundedRectangle(&rounded(r, 9. * s), raised);
                    }
                    let glyph_brush = if row.playing { accent } else { muted };
                    icon(
                        if i == 0 { AUTOMATIC } else { APP },
                        [r[0] + 4. * s, r[1], r[0] + 26. * s, r[3]],
                        13.,
                        glyph_brush,
                    )?;
                    let tx = r[0] + 32. * s;
                    let right = r[2] - if row.selected { 26. * s } else { 8. * s };
                    let mid = (r[1] + r[3]) / 2.;
                    text(&row.name, [tx, r[1] + 2. * s, right, mid + 1. * s], 13., true, Align::Leading, ink)?;
                    text(&row.detail, [tx, mid, right, r[3] - 2. * s], 11.5, false, Align::Leading, muted)?;
                    if row.selected {
                        icon(CHECK, [r[2] - 24. * s, r[1], r[2] - 4. * s, r[3]], 12., accent)?;
                    }
                }
            }
            // The playing app, on a dim pill.
            if let Some(p) = m.media.as_ref().filter(|p| !p.source.is_empty()) {
                let r = l[part::SOURCE];
                self.d2d
                    .FillRoundedRectangle(&rounded(r, (r[3] - r[1]) / 2.), raised);
                let arrow = if m.chevron { 20. * s } else { 0. };
                let w = (r[2] - r[0])
                    .min(13. * s * 0.56 * p.source.chars().count() as f32 + 34. * s + arrow);
                let x0 = (r[0] + r[2] - w) / 2.;
                icon(APP, [x0, r[1], x0 + 18. * s, r[3]], 12., ink)?;
                text(
                    &p.source,
                    [x0 + 24. * s, r[1], (x0 + w - arrow).min(r[2] - 10. * s), r[3]],
                    13.,
                    false,
                    Align::Leading,
                    ink,
                )?;
                if m.chevron {
                    let up = m.menu.is_empty();
                    icon(
                        if up { CHEVRON_UP } else { CHEVRON_DOWN },
                        [x0 + w - arrow - 4. * s, r[1], x0 + w - 4. * s, r[3]],
                        10.,
                        ink,
                    )?;
                }
            }
            let _ = muted;
            Ok(())
        }
    }
    /// A lyric line laid out to wrap at `width` (pixels).
    unsafe fn lyric_layout(
        &self,
        text: &str,
        width: f32,
        size: f32,
        bold: bool,
    ) -> Result<IDWriteTextLayout> {
        unsafe {
            let format = self.text_factory.CreateTextFormat(
                self.fonts.ui(),
                self.fonts.ui_set(),
                if bold {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_NORMAL
                },
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!("en-US"),
            )?;
            format.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP)?;
            format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR)?;
            let wide: Vec<u16> = text.encode_utf16().collect();
            self.text_factory
                .CreateTextLayout(&wide, &format, width.max(1.), 4096.)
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
