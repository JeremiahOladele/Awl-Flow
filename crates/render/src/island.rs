//! The island's contents (AWL_138). Its pill is the field's own free
//! section; this file paints the icon, the buttons or the app's name from
//! `awl_core::island::View`.
use super::system_drawer::Align;
use super::*;
use awl_core::island::{Button, Content, View};

const PREVIOUS: u16 = 0xE892;
const PLAY: u16 = 0xE768;
const PAUSE: u16 = 0xE769;
const NEXT: u16 = 0xE893;
const MUSIC: u16 = 0xEC4F;
const BELL: u16 = 0xEA8F;

fn glyph(c: u16) -> String {
    String::from_utf16_lossy(&[c])
}

impl Renderer {
    fn island_intersects(&self, band: Rect) -> bool {
        self.island.as_ref().is_some_and(|v| {
            v.pill[0] < band.right() as f32
                && v.pill[2] > band.x as f32
                && v.pill[1] < band.bottom() as f32
                && v.pill[3] > band.y as f32
        })
    }
    /// The island's view when it shows in `band` (part of a strip's repaint key).
    pub(super) fn island_for_band(&self, band: Rect) -> Option<View> {
        self.island
            .as_ref()
            .filter(|_| self.island_intersects(band))
            .cloned()
    }
    /// A square BGRA picture filling the circle `r`.
    unsafe fn circle_picture(&self, pixels: &[u8], r: [f32; 4], alpha: f32) -> Result<()> {
        let size = ((pixels.len() / 4) as f64).sqrt() as u32;
        if size == 0 || (size * size * 4) as usize != pixels.len() {
            return Ok(());
        }
        unsafe {
            let bitmap = self.d2d.CreateBitmap(
                D2D_SIZE_U {
                    width: size,
                    height: size,
                },
                Some(pixels.as_ptr().cast()),
                size * 4,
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
                M11: (r[2] - r[0]) / size as f32,
                M12: 0.,
                M21: 0.,
                M22: (r[3] - r[1]) / size as f32,
                M31: r[0],
                M32: r[1],
            });
            fill.SetOpacity(alpha);
            self.d2d.FillEllipse(
                &D2D1_ELLIPSE {
                    point: Vector2 {
                        X: (r[0] + r[2]) / 2.,
                        Y: (r[1] + r[3]) / 2.,
                    },
                    radiusX: (r[2] - r[0]) / 2.,
                    radiusY: (r[3] - r[1]) / 2.,
                },
                &fill,
            );
            Ok(())
        }
    }
    pub(super) fn draw_island(&self) -> Result<()> {
        let Some(v) = &self.island else {
            return Ok(());
        };
        let s = v.scale;
        unsafe {
            let brush = |value: f32, alpha: f32| -> Result<ID2D1SolidColorBrush> {
                self.d2d
                    .CreateSolidColorBrush(&self.ui_color(value, alpha), None)
            };
            let text = |t: &str, r: [f32; 4], size: f32, bold: bool, align: Align, b: &ID2D1SolidColorBrush| {
                self.drawer_text(t, r, size * s, bold, align, b, false)
            };
            let icon = |c: u16, r: [f32; 4], size: f32, b: &ID2D1SolidColorBrush| {
                self.drawer_text(&glyph(c), r, size * s, false, Align::Center, b, true)
            };
            let p = v.pill;
            self.d2d.PushAxisAlignedClip(
                &D2D_RECT_F {
                    left: p[0],
                    top: p[1],
                    right: p[2],
                    bottom: p[3],
                },
                D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
            let result = (|| -> Result<()> {
                let i = v.icon;
                let plate = brush(0.94, 0.12 * v.icon_alpha)?;
                let circle = D2D1_ELLIPSE {
                    point: Vector2 {
                        X: (i[0] + i[2]) / 2.,
                        Y: (i[1] + i[3]) / 2.,
                    },
                    radiusX: (i[2] - i[0]) / 2.,
                    radiusY: (i[3] - i[1]) / 2.,
                };
                let ink = brush(0.94, v.icon_alpha)?;
                let icon_size = 15. * ((i[2] - i[0]) / (34. * s)).clamp(0., 1.);
                match &v.content {
                    Content::Media { art: Some(a), .. } => {
                        self.circle_picture(&a.pixels, i, v.icon_alpha)?;
                    }
                    Content::Notice(n) if n.logo.as_ref().is_some_and(|l| !l.is_empty()) => {
                        self.d2d.FillEllipse(&circle, &plate);
                        let inset = (i[2] - i[0]) * 0.14;
                        self.circle_picture(
                            n.logo.as_ref().unwrap(),
                            [i[0] + inset, i[1] + inset, i[2] - inset, i[3] - inset],
                            v.icon_alpha,
                        )?;
                    }
                    Content::Notice(_) => {
                        self.d2d.FillEllipse(&circle, &plate);
                        icon(BELL, i, icon_size, &ink)?;
                    }
                    _ => {
                        self.d2d.FillEllipse(&circle, &plate);
                        icon(MUSIC, i, icon_size, &ink)?;
                    }
                }
                let a = v.content_alpha;
                if a <= 0. {
                    return Ok(());
                }
                match &v.content {
                    Content::Media { title, .. } if v.art_hover => {
                        // AWL_140: the song's name in place of the buttons.
                        let on = brush(0.94, a)?;
                        let name = if title.is_empty() { "Now playing" } else { title };
                        let r = [v.name[0], v.name[1], v.pill[2] - 14. * s, v.name[3]];
                        text(name, r, 14., true, Align::Leading, &on)?;
                    }
                    Content::Media {
                        playing,
                        can_previous,
                        can_next,
                        ..
                    } => {
                        let on = brush(0.94, a)?;
                        let off = brush(0.94, 0.35 * a)?;
                        let enabled = [*can_previous, true, *can_next];
                        let glyphs = [PREVIOUS, if *playing { PAUSE } else { PLAY }, NEXT];
                        for (k, b) in v.buttons.iter().enumerate() {
                            if v.hover == Some(awl_core::island::BUTTONS[k]) && enabled[k] {
                                self.glass(*b, (b[3] - b[1]) / 2., a, s)?;
                            }
                            let size = if awl_core::island::BUTTONS[k] == Button::PlayPause { 16. } else { 13. };
                            icon(glyphs[k], *b, size, if enabled[k] { &on } else { &off })?;
                        }
                    }
                    Content::Notice(n) if v.upright => {
                        // AWL_153: upright: the app's first letters, level.
                        let on = brush(0.94, a)?;
                        let short: String = n.app.chars().take(4).collect();
                        text(&short, v.name, 11., true, Align::Center, &on)?;
                    }
                    Content::Notice(n) => {
                        let on = brush(0.94, a)?;
                        text(&n.app, v.name, 14., true, Align::Leading, &on)?;
                    }
                    Content::Idle => {}
                }
                Ok(())
            })();
            self.d2d.PopAxisAlignedClip();
            result
        }
    }
}
