//! Bottom-right status window drawing (AWL_133.md). Geometry and strings come
//! from `awl_core::status_window::View`; this file only paints.
use super::system_drawer::Align;
use super::*;
use awl_core::status_window::{Hit, View};

const MODE: u16 = 0xE7FC; // Game
const CUP: u16 = 0xEC32; // Coffee
const RECORD: u16 = 0xE7C8;
const PAUSE: u16 = 0xE769;
const PLAY: u16 = 0xE768;
const STOP: u16 = 0xE71A;

fn glyph(c: u16) -> String {
    String::from_utf16_lossy(&[c])
}

impl Renderer {
    pub(super) fn status_intersects(&self, band: Rect) -> bool {
        self.status_window.as_ref().is_some_and(|v| {
            v.panel[0] < band.right() as f32
                && v.panel[2] > band.x as f32
                && v.panel[1] < band.bottom() as f32
                && v.panel[3] > band.y as f32
        })
    }
    /// The window's view when it shows in `band` (part of a strip's repaint key).
    pub(super) fn status_for_band(&self, band: Rect) -> Option<View> {
        self.status_window
            .as_ref()
            .filter(|_| self.status_intersects(band))
            .cloned()
    }
    pub(super) fn draw_status_window(&self) -> Result<()> {
        let Some(v) = &self.status_window else {
            return Ok(());
        };
        let s = v.scale;
        unsafe {
            let rounded = |r: [f32; 4], radius: f32| D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: r[0],
                    top: r[1],
                    right: r[2],
                    bottom: r[3],
                },
                radiusX: radius * s,
                radiusY: radius * s,
            };
            let brush = |value: f32, alpha: f32| -> Result<ID2D1SolidColorBrush> {
                self.d2d
                    .CreateSolidColorBrush(&self.ui_color(value, alpha), None)
            };
            let color = |r: f32, g: f32, b: f32, a: f32| -> Result<ID2D1SolidColorBrush> {
                self.d2d
                    .CreateSolidColorBrush(&D2D1_COLOR_F { r, g, b, a }, None)
            };
            let accent = color(0.53, 0.65, 0.69, 1.)?;
            let on_accent = color(0.043, 0.07, 0.08, 1.)?;
            let red = color(0.86, 0.33, 0.33, 1.)?;
            let ink = brush(0.94, 1.)?;
            let muted = brush(0.94, 0.6)?;
            let card = self
                .d2d
                .CreateSolidColorBrush(&self.frost_color(0.13, 1, 0.), None)?;
            let soft = brush(0.94, 0.08)?;
            let hover = self
                .d2d
                .CreateSolidColorBrush(&self.hover_color(0.6), None)?;
            // Only the opened part of the window shows.
            let p = v.panel;
            self.d2d.PushAxisAlignedClip(
                &D2D_RECT_F {
                    left: p[0],
                    top: p[1],
                    right: p[2],
                    bottom: p[3],
                },
                D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
            let lit = |hit: Hit| v.hover == Some(hit) || v.pressed == Some(hit);
            // Icon, title and detail on the left of a card.
            let head =
                |r: [f32; 4], icon: u16, title: &str, detail: &str, right: f32| -> Result<()> {
                    let top = r[1] + 10. * s;
                    self.drawer_text(
                        &glyph(icon),
                        [r[0] + 10. * s, top, r[0] + 42. * s, top + 32. * s],
                        18. * s,
                        false,
                        Align::Center,
                        &ink,
                        true,
                    )?;
                    self.drawer_text(
                        title,
                        [r[0] + 52. * s, top, right, top + 18. * s],
                        14. * s,
                        true,
                        Align::Leading,
                        &ink,
                        false,
                    )?;
                    self.drawer_text(
                        detail,
                        [r[0] + 52. * s, top + 18. * s, right, top + 34. * s],
                        12. * s,
                        false,
                        Align::Leading,
                        &muted,
                        false,
                    )
                };
            // Mode: Regular | Gaming.
            self.d2d.FillRoundedRectangle(&rounded(v.mode, 14.), &card);
            head(v.mode, MODE, "Mode", "Regular", v.regular[0] - 8. * s)?;
            let seg = [v.regular[0], v.regular[1], v.gaming[2], v.gaming[3]];
            self.d2d.FillRoundedRectangle(&rounded(seg, 10.), &soft);
            self.d2d
                .FillRoundedRectangle(&rounded(v.regular, 10.), &accent);
            self.drawer_text(
                "Regular",
                v.regular,
                12. * s,
                true,
                Align::Center,
                &on_accent,
                false,
            )?;
            if lit(Hit::Gaming) {
                self.d2d
                    .FillRoundedRectangle(&rounded(v.gaming, 10.), &hover);
            }
            self.drawer_text(
                "Gaming",
                v.gaming,
                12. * s,
                false,
                Align::Center,
                &ink,
                false,
            )?;
            self.drawer_text(
                "Gaming hides Awl · Ctrl+Alt+Shift+G brings it back",
                [
                    v.mode[0] + 14. * s,
                    v.mode[3] - 30. * s,
                    v.mode[2] - 12. * s,
                    v.mode[3] - 10. * s,
                ],
                11. * s,
                false,
                Align::Leading,
                &muted,
                false,
            )?;
            // Keep awake: the whole card is the switch.
            self.d2d.FillRoundedRectangle(&rounded(v.awake, 14.), &card);
            if lit(Hit::KeepAwake) {
                self.d2d.FillRoundedRectangle(&rounded(v.awake, 14.), &soft);
            }
            head(
                v.awake,
                CUP,
                "Keep awake",
                v.awake_detail,
                v.toggle[0] - 8. * s,
            )?;
            let t = v.toggle;
            let knob = t[3] - t[1] - 6. * s;
            if v.keep_awake {
                self.d2d.FillRoundedRectangle(&rounded(t, 11.), &accent);
            } else {
                self.d2d
                    .DrawRoundedRectangle(&rounded(t, 11.), &muted, 1.2 * s, None);
            }
            let kx = if v.keep_awake {
                t[2] - 3. * s - knob / 2.
            } else {
                t[0] + 3. * s + knob / 2.
            };
            self.d2d.FillEllipse(
                &D2D1_ELLIPSE {
                    point: Vector2 {
                        X: kx,
                        Y: (t[1] + t[3]) / 2.,
                    },
                    radiusX: knob / 2.,
                    radiusY: knob / 2.,
                },
                if v.keep_awake { &on_accent } else { &muted },
            );
            // Screen recording, only while Awl Capture records.
            if let Some(r) = &v.recording {
                self.d2d.FillRoundedRectangle(&rounded(r.card, 14.), &card);
                head(
                    r.card,
                    RECORD,
                    "Screen recording",
                    if r.paused { "Paused" } else { "Running…" },
                    r.card[2] - 12. * s,
                )?;
                self.d2d.FillRoundedRectangle(&rounded(r.badge, 8.), &red);
                self.drawer_text(
                    "REC",
                    r.badge,
                    11. * s,
                    true,
                    Align::Center,
                    &on_accent,
                    false,
                )?;
                self.drawer_text(&r.text, r.time, 13. * s, false, Align::Leading, &ink, false)?;
                for (rect, hit, icon, fill) in [
                    (
                        r.pause,
                        Hit::Pause,
                        if r.paused { PLAY } else { PAUSE },
                        &soft,
                    ),
                    (r.stop, Hit::Stop, STOP, &red),
                ] {
                    self.d2d.FillRoundedRectangle(&rounded(rect, 17.), fill);
                    if lit(hit) {
                        self.d2d.FillRoundedRectangle(&rounded(rect, 17.), &hover);
                    }
                    self.drawer_text(
                        &glyph(icon),
                        rect,
                        14. * s,
                        false,
                        Align::Center,
                        if hit == Hit::Stop { &on_accent } else { &ink },
                        true,
                    )?;
                }
            }
            self.d2d.PopAxisAlignedClip();
        }
        Ok(())
    }
}
