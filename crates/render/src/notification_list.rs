//! Notification list drawing for the drawer's Notifications tab
//! (NOTIFICATION_ACCESS.md checkpoint 2). Geometry comes from
//! `awl_core::notification_list`; this file only paints it.
use super::*;
use awl_core::notification_list::ListView;

const CHEVRON_DOWN: u16 = 0xE70D;
const CHEVRON_UP: u16 = 0xE70E;
const CANCEL: u16 = 0xE711;

pub(super) struct ListBrushes<'a> {
    pub ink: &'a ID2D1SolidColorBrush,
    pub muted: &'a ID2D1SolidColorBrush,
    pub card: &'a ID2D1SolidColorBrush,
    pub raised: &'a ID2D1SolidColorBrush,
    pub hover: &'a ID2D1SolidColorBrush,
    pub accent: &'a ID2D1SolidColorBrush,
    pub on_accent: &'a ID2D1SolidColorBrush,
}

impl Renderer {
    fn list_format(&self, size: f32, wrap: bool) -> Result<IDWriteTextFormat> {
        unsafe {
            let format = self.text_factory.CreateTextFormat(
                self.fonts.ui(),
                self.fonts.ui_set(),
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!("en-US"),
            )?;
            format.SetParagraphAlignment(if wrap {
                DWRITE_PARAGRAPH_ALIGNMENT_NEAR
            } else {
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER
            })?;
            format.SetWordWrapping(if wrap {
                DWRITE_WORD_WRAPPING_WRAP
            } else {
                DWRITE_WORD_WRAPPING_NO_WRAP
            })?;
            let sign = self.text_factory.CreateEllipsisTrimmingSign(&format)?;
            format.SetTrimming(
                &DWRITE_TRIMMING {
                    granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                    ..Default::default()
                },
                &sign,
            )?;
            Ok(format)
        }
    }
    /// One line: `title` semibold in ink, then `body` muted, cut with an ellipsis.
    unsafe fn title_body_line(
        &self,
        title: &str,
        body: &str,
        r: [f32; 4],
        size: f32,
        ink: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        unsafe {
            let format = self.list_format(size, false)?;
            let title: Vec<u16> = title.encode_utf16().collect();
            let mut text = title.clone();
            if !body.is_empty() {
                text.extend("  ".encode_utf16());
                text.extend(body.encode_utf16());
            }
            let layout = self.text_factory.CreateTextLayout(
                &text,
                &format,
                (r[2] - r[0]).max(1.),
                (r[3] - r[1]).max(1.),
            )?;
            let all = DWRITE_TEXT_RANGE {
                startPosition: 0,
                length: text.len() as u32,
            };
            let head = DWRITE_TEXT_RANGE {
                startPosition: 0,
                length: title.len() as u32,
            };
            layout.SetDrawingEffect(muted, all)?;
            layout.SetDrawingEffect(ink, head)?;
            layout.SetFontWeight(DWRITE_FONT_WEIGHT_SEMI_BOLD, head)?;
            self.d2d.DrawTextLayout(
                Vector2 { X: r[0], Y: r[1] },
                &layout,
                ink,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
            );
            Ok(())
        }
    }
    /// Wrapped muted text, cut with an ellipsis where `r` ends.
    unsafe fn wrapped_text(
        &self,
        text: &str,
        r: [f32; 4],
        size: f32,
        brush: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        unsafe {
            let format = self.list_format(size, true)?;
            let wide: Vec<u16> = text.encode_utf16().collect();
            let layout = self.text_factory.CreateTextLayout(
                &wide,
                &format,
                (r[2] - r[0]).max(1.),
                (r[3] - r[1]).max(1.),
            )?;
            self.d2d.DrawTextLayout(
                Vector2 { X: r[0], Y: r[1] },
                &layout,
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
            );
            Ok(())
        }
    }
    pub(super) unsafe fn draw_notification_list(
        &self,
        list: &ListView,
        s: f32,
        b: &ListBrushes<'_>,
    ) -> Result<()> {
        use super::system_drawer::Align;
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
            let c = list.clip;
            self.d2d.PushAxisAlignedClip(
                &D2D_RECT_F {
                    left: c[0],
                    top: c[1],
                    right: c[2],
                    bottom: c[3],
                },
                D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
            let result = (|| -> Result<()> {
                self.drawer_text(
                    &list.header_text,
                    list.header,
                    13. * s,
                    false,
                    Align::Leading,
                    b.muted,
                    false,
                )?;
                // Swipe and fall offsets ride on the band transform; fades use
                // brush opacity (restored after the list).
                let mut base = Matrix3x2::default();
                self.d2d.GetTransform(&mut base);
                let shifted = |dx: f32, dy: f32| Matrix3x2 {
                    M31: dx * base.M11 + dy * base.M21 + base.M31,
                    M32: dx * base.M12 + dy * base.M22 + base.M32,
                    ..base
                };
                let fade = |alpha: f32| {
                    for brush in [b.card, b.raised, b.hover, b.ink, b.muted] {
                        brush.SetOpacity(alpha);
                    }
                };
                for card in &list.cards {
                    let [dx, dy] = card.offset;
                    if card.alpha <= 0.
                        || card.rect[3] + dy < c[1]
                        || card.rect[1] + dy > c[3]
                        || card.rect[0] + dx > c[2]
                    {
                        continue;
                    }
                    fade(card.alpha);
                    self.d2d.SetTransform(&shifted(dx, dy));
                    self.d2d.FillRoundedRectangle(
                        &rounded(
                            card.rect,
                            awl_core::notification_list::CARD_RADIUS as f32 * s,
                        ),
                        b.card,
                    );
                    let i = card.icon;
                    let circle = D2D1_ELLIPSE {
                        point: Vector2 {
                            X: (i[0] + i[2]) / 2.,
                            Y: (i[1] + i[3]) / 2.,
                        },
                        radiusX: (i[2] - i[0]) / 2.,
                        radiusY: (i[3] - i[1]) / 2.,
                    };
                    self.d2d.FillEllipse(&circle, b.raised);
                    match &card.logo {
                        Some(pixels) if !pixels.is_empty() => {
                            let size = ((pixels.len() / 4) as f64).sqrt() as u32;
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
                            let inset = 4. * s;
                            self.d2d.DrawBitmap(
                                &bitmap,
                                Some(&D2D_RECT_F {
                                    left: i[0] + inset,
                                    top: i[1] + inset,
                                    right: i[2] - inset,
                                    bottom: i[3] - inset,
                                }),
                                card.alpha,
                                D2D1_INTERPOLATION_MODE_LINEAR,
                                None,
                                None,
                            );
                        }
                        _ => {
                            let initial: String = card
                                .app
                                .chars()
                                .next()
                                .map(|c| c.to_uppercase().collect())
                                .unwrap_or_default();
                            self.drawer_text(
                                &initial,
                                i,
                                13. * s,
                                true,
                                Align::Center,
                                b.ink,
                                false,
                            )?;
                        }
                    }
                    self.drawer_text(
                        &card.app,
                        card.name,
                        13. * s,
                        false,
                        Align::Leading,
                        b.ink,
                        false,
                    )?;
                    self.drawer_text(
                        &card.time_text,
                        card.time,
                        12. * s,
                        false,
                        Align::Trailing,
                        b.muted,
                        false,
                    )?;
                    let badge = rounded(card.badge, (card.badge[3] - card.badge[1]) / 2.);
                    self.d2d.FillRoundedRectangle(&badge, b.raised);
                    if card.badge_hover {
                        self.glass(
                            card.badge,
                            (card.badge[3] - card.badge[1]) / 2.,
                            card.alpha,
                            s,
                        )?;
                    }
                    let mid = (card.badge[0] + card.badge[2]) / 2.;
                    self.drawer_text(
                        &card.count.to_string(),
                        [
                            card.badge[0] + 4. * s,
                            card.badge[1],
                            mid + 2. * s,
                            card.badge[3],
                        ],
                        12. * s,
                        false,
                        Align::Center,
                        b.ink,
                        false,
                    )?;
                    let chevron = String::from_utf16_lossy(&[if card.expanded {
                        CHEVRON_UP
                    } else {
                        CHEVRON_DOWN
                    }]);
                    self.drawer_text(
                        &chevron,
                        [mid, card.badge[1], card.badge[2] - 4. * s, card.badge[3]],
                        9. * s,
                        false,
                        Align::Center,
                        b.ink,
                        true,
                    )?;
                    for line in &card.lines {
                        if line.alpha <= 0. {
                            continue;
                        }
                        fade(card.alpha * line.alpha);
                        self.d2d.SetTransform(&shifted(dx + line.offset_x, dy));
                        if let Some(d) = line.delete {
                            // Small round delete button (expanded cards only).
                            let circle = D2D1_ELLIPSE {
                                point: Vector2 {
                                    X: (d[0] + d[2]) / 2.,
                                    Y: (d[1] + d[3]) / 2.,
                                },
                                radiusX: (d[2] - d[0]) / 2.,
                                radiusY: (d[3] - d[1]) / 2.,
                            };
                            self.d2d.FillEllipse(&circle, b.raised);
                            if line.delete_hover {
                                self.glass(d, (d[2] - d[0]) / 2., card.alpha * line.alpha, s)?;
                            }
                            let glyph = String::from_utf16_lossy(&[CANCEL]);
                            self.drawer_text(
                                &glyph,
                                d,
                                9. * s,
                                false,
                                Align::Center,
                                if line.delete_hover { b.ink } else { b.muted },
                                true,
                            )?;
                        }
                        match line.body_rect {
                            None => self.title_body_line(
                                &line.title,
                                &line.body,
                                line.title_rect,
                                13. * s,
                                b.ink,
                                b.muted,
                            )?,
                            Some(body) => {
                                self.title_body_line(
                                    &line.title,
                                    "",
                                    line.title_rect,
                                    13. * s,
                                    b.ink,
                                    b.muted,
                                )?;
                                self.wrapped_text(&line.body, body, 12. * s, b.muted)?;
                            }
                        }
                    }
                }
                self.d2d.SetTransform(&base);
                Ok(())
            })();
            self.d2d.PopAxisAlignedClip();
            result?;
            if let Some(r) = list.clear.filter(|_| list.clear_alpha > 0.) {
                for brush in [b.accent, b.hover, b.on_accent] {
                    brush.SetOpacity(list.clear_alpha);
                }
                // Floating "clear all" button above the list (owner design).
                let button = rounded(r, 14. * s);
                self.d2d.FillRoundedRectangle(&button, b.accent);
                if list.clear_hover {
                    self.glass(r, 14. * s, list.clear_alpha, s)?;
                }
                let (cx, cy) = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
                for (dy, from, to) in [(-6., -9., 5.), (0., -6., 8.), (6., -3., 11.)] {
                    self.d2d.DrawLine(
                        Vector2 {
                            X: cx + (from - 1.) * s,
                            Y: cy + dy * s,
                        },
                        Vector2 {
                            X: cx + (to - 1.) * s,
                            Y: cy + dy * s,
                        },
                        b.on_accent,
                        2. * s,
                        None,
                    );
                }
            }
            for brush in [
                b.card,
                b.raised,
                b.hover,
                b.ink,
                b.muted,
                b.accent,
                b.on_accent,
            ] {
                brush.SetOpacity(1.);
            }
            Ok(())
        }
    }
}
