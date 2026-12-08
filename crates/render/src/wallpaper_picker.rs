//! Paint-only wallpaper picker inside the widened app-search section
//! (WALLPAPER_PICKER.md): the card row, the selected title, and the add sheet.
use super::system_drawer::Align;
use super::*;
use awl_core::app_search::View;
use awl_core::wallpaper_picker::{PickerView, THUMB_H, THUMB_W, monitor_rect, title_rect};

const PLUS: u16 = 0xE710;
const PICTURE: u16 = 0xE91B;
const CLOSE: u16 = 0xE711;
const FOLDER: u16 = 0xE8E5;

impl Renderer {
    pub(super) fn draw_wallpaper_picker(&self, view: &View, picker: &PickerView) -> Result<()> {
        let s = view.scale;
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
            let b = view.bounds;
            self.d2d.PushAxisAlignedClip(
                &D2D_RECT_F {
                    left: b[0] + 10. * s,
                    top: b[1] + 10. * s,
                    right: b[2] - 10. * s,
                    bottom: b[3] - 4. * s,
                },
                D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
            for card in &picker.cards {
                let r = card.rect;
                let e = card.emphasis;
                let alpha = 0.55 + 0.45 * e;
                let shape = rounded(r, 12. * (1. + 0.3 * e));
                if e > 0. {
                    // The selected card's own frosted plate (WALLPAPER_DELETE.md).
                    let p = 8. * s;
                    // Taller downward so it also holds the name line
                    // (`title_rect`, 8..30 DIP under the card; owner 2026-12-03)
                    // and the monitor label (AWL_133.md, 30..48).
                    let applied = picker.entry(card.index).is_some()
                        && picker.entry(card.index) == picker.applied;
                    let below = p + (if applied { 44. } else { 26. }) * s * e;
                    self.glass(
                        [r[0] - p, r[1] - p, r[2] + p, r[3] + below],
                        (12. * (1. + 0.3 * e)) * s + p,
                        e,
                        s,
                    )?;
                }
                let Some(entry) = picker.entry(card.index) else {
                    self.d2d.FillRoundedRectangle(&shape, &brush(0.94, 0.07)?);
                    self.d2d.DrawRoundedRectangle(
                        &shape,
                        &brush(0.94, 0.3 * alpha)?,
                        1.5 * s,
                        None,
                    );
                    self.drawer_text(
                        &String::from_utf16_lossy(&[PLUS]),
                        r,
                        (26. + 8. * e) * s,
                        false,
                        Align::Center,
                        &brush(0.94, alpha)?,
                        true,
                    )?;
                    continue;
                };
                match self.wallpaper_thumbs.get(entry).cloned().flatten() {
                    Some(pixels) if pixels.len() == (THUMB_W * THUMB_H * 4) as usize => {
                        let bitmap = self.d2d.CreateBitmap(
                            D2D_SIZE_U {
                                width: THUMB_W,
                                height: THUMB_H,
                            },
                            Some(pixels.as_ptr().cast()),
                            THUMB_W * 4,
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
                            M11: (r[2] - r[0]) / THUMB_W as f32,
                            M12: 0.,
                            M21: 0.,
                            M22: (r[3] - r[1]) / THUMB_H as f32,
                            M31: r[0],
                            M32: r[1],
                        });
                        fill.SetOpacity(alpha);
                        self.d2d.FillRoundedRectangle(&shape, &fill);
                    }
                    _ => {
                        self.d2d.FillRoundedRectangle(&shape, &brush(0.94, 0.1)?);
                        self.drawer_text(
                            &String::from_utf16_lossy(&[PICTURE]),
                            r,
                            24. * s,
                            false,
                            Align::Center,
                            &brush(0.94, 0.6 * alpha)?,
                            true,
                        )?;
                    }
                }
            }
            // The middle card's name under it, or the name being edited.
            if let Some(mid) = picker.cards.last().filter(|c| c.emphasis > 0.5) {
                let entry = picker.entry(mid.index);
                let line = title_rect(mid.rect, s);
                let renaming = picker.renaming.as_ref().filter(|_| entry.is_some());
                if let Some(name) = renaming {
                    let field = self
                        .d2d
                        .CreateSolidColorBrush(&self.frost_color(0.13, 0, 0.), None)?;
                    let f = [line[0], line[1] - 3. * s, line[2], line[3] + 3. * s];
                    self.d2d.FillRoundedRectangle(&rounded(f, 8.), &field);
                    self.d2d.DrawRoundedRectangle(
                        &rounded(f, 8.),
                        &brush(0.94, 0.6)?,
                        1. * s,
                        None,
                    );
                    self.drawer_text(
                        &format!("{name}|"),
                        [f[0] + 10. * s, f[1], f[2] - 10. * s, f[3]],
                        13. * s,
                        true,
                        Align::Center,
                        &brush(0.94, 1.)?,
                        false,
                    )?;
                } else {
                    let title = match entry {
                        None if picker.shown.is_empty() && !picker.filter.trim().is_empty() => {
                            "No wallpaper matches · add one".to_owned()
                        }
                        None => "Add a wallpaper".to_owned(),
                        Some(e) => self.wallpaper_titles.get(e).cloned().unwrap_or_default(),
                    };
                    self.drawer_text(
                        &title,
                        line,
                        13. * s,
                        true,
                        Align::Center,
                        &brush(0.94, (mid.emphasis - 0.5) * 2.)?,
                        false,
                    )?;
                    // AWL_133.md: the monitor this wallpaper is on.
                    if entry.is_some() && entry == picker.applied && !picker.monitor.is_empty() {
                        self.drawer_text(
                            &picker.monitor,
                            monitor_rect(mid.rect, s),
                            12. * s,
                            false,
                            Align::Center,
                            &brush(0.94, (mid.emphasis - 0.5) * 1.2)?,
                            false,
                        )?;
                    }
                }
            }
            self.draw_picker_field(view, picker)?;
            if let Some(add) = &picker.adding {
                let l = add.layout;
                let mut dim = self.effective_theme().border;
                dim[3] = 0.6;
                let dim = self.d2d.CreateSolidColorBrush(
                    &D2D1_COLOR_F {
                        r: dim[0],
                        g: dim[1],
                        b: dim[2],
                        a: dim[3],
                    },
                    None,
                )?;
                self.d2d.FillRectangle(
                    &D2D_RECT_F {
                        left: b[0],
                        top: b[1],
                        right: b[2],
                        bottom: b[3],
                    },
                    &dim,
                );
                let sheet = self
                    .d2d
                    .CreateSolidColorBrush(&self.frost_color(0.13, 1, 0.), None)?;
                self.d2d
                    .FillRoundedRectangle(&rounded(l.sheet, 16.), &sheet);
                let text = brush(0.94, 1.)?;
                let muted = brush(0.94, 0.6)?;
                self.drawer_text(
                    "Add a wallpaper",
                    l.title,
                    15. * s,
                    true,
                    Align::Leading,
                    &text,
                    false,
                )?;
                self.drawer_text(
                    &String::from_utf16_lossy(&[CLOSE]),
                    l.close,
                    12. * s,
                    false,
                    Align::Center,
                    &muted,
                    true,
                )?;
                let button = self
                    .d2d
                    .CreateSolidColorBrush(&self.hover_color(0.6), None)?;
                self.d2d
                    .FillRoundedRectangle(&rounded(l.choose_file, 10.), &button);
                let c = l.choose_file;
                self.drawer_text(
                    "From a file",
                    [c[0] + 2. * s, l.title[3] + 8. * s, c[2], c[1] - 4. * s],
                    12. * s,
                    false,
                    Align::Leading,
                    &muted,
                    false,
                )?;
                self.drawer_text(
                    &String::from_utf16_lossy(&[FOLDER]),
                    [c[0] + 10. * s, c[1], c[0] + 34. * s, c[3]],
                    15. * s,
                    false,
                    Align::Center,
                    &text,
                    true,
                )?;
                self.drawer_text(
                    "Choose an image or project.json",
                    [c[0] + 40. * s, c[1], c[2] - 10. * s, c[3]],
                    13. * s,
                    false,
                    Align::Leading,
                    &text,
                    false,
                )?;
                self.drawer_text(
                    "Wallpaper Engine Workshop link (Ctrl+V)",
                    [
                        l.link[0] + 2. * s,
                        l.title[3] + 8. * s,
                        l.add_link[2],
                        l.link[1] - 4. * s,
                    ],
                    12. * s,
                    false,
                    Align::Leading,
                    &muted,
                    false,
                )?;
                let field = self
                    .d2d
                    .CreateSolidColorBrush(&self.frost_color(0.13, 0, 0.), None)?;
                self.d2d.FillRoundedRectangle(&rounded(l.link, 10.), &field);
                let f = l.link;
                let (value, value_brush) = if add.link.is_empty() {
                    ("steamcommunity.com/sharedfiles/filedetails/?id=…", &muted)
                } else {
                    (add.link.as_str(), &text)
                };
                self.drawer_text(
                    value,
                    [f[0] + 12. * s, f[1], f[2] - 10. * s, f[3]],
                    13. * s,
                    false,
                    Align::Leading,
                    value_brush,
                    false,
                )?;
                self.d2d
                    .FillRoundedRectangle(&rounded(l.add_link, 10.), &button);
                self.drawer_text(
                    "Add",
                    l.add_link,
                    13. * s,
                    true,
                    Align::Center,
                    &text,
                    false,
                )?;
                if let Some(error) = &add.error {
                    self.drawer_text(
                        error,
                        [
                            l.choose_file[0] + 2. * s,
                            l.link[3] + 4. * s,
                            l.add_link[2],
                            l.sheet[3] - 2. * s,
                        ],
                        12. * s,
                        false,
                        Align::Leading,
                        &text,
                        false,
                    )?;
                }
            }
            self.d2d.PopAxisAlignedClip();
        }
        Ok(())
    }
    /// The search field along the bottom (AWL_133.md): `>wallpaper` and the
    /// name filter, a steady caret, a muted hint or the error, and the X.
    fn draw_picker_field(&self, view: &View, picker: &PickerView) -> Result<()> {
        let s = view.scale;
        let f = picker.field;
        unsafe {
            let brush = |value: f32, alpha: f32| -> Result<ID2D1SolidColorBrush> {
                self.d2d
                    .CreateSolidColorBrush(&self.ui_color(value, alpha), None)
            };
            let fill = self.d2d.CreateSolidColorBrush(
                &if view.focused {
                    self.hover_color(0.48)
                } else {
                    self.frost_color(0.13, 0, 0.)
                },
                None,
            )?;
            self.d2d.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: f[0],
                        top: f[1],
                        right: f[2],
                        bottom: f[3],
                    },
                    radiusX: 12. * s,
                    radiusY: 12. * s,
                },
                &fill,
            );
            let white = brush(0.94, 1.)?;
            let muted = brush(0.94, 0.55)?;
            let (x, y) = (f[0] + 17. * s, (f[1] + f[3]) / 2.);
            self.d2d.DrawEllipse(
                &D2D1_ELLIPSE {
                    point: Vector2 {
                        X: x,
                        Y: y - 1. * s,
                    },
                    radiusX: 4.5 * s,
                    radiusY: 4.5 * s,
                },
                &muted,
                1.3 * s,
                None,
            );
            self.d2d.DrawLine(
                Vector2 {
                    X: x + 3. * s,
                    Y: y + 2. * s,
                },
                Vector2 {
                    X: x + 7. * s,
                    Y: y + 6. * s,
                },
                &muted,
                1.3 * s,
                None,
            );
            let clip = [f[0] + 34. * s, f[1], picker.clear[0] - 4. * s, f[3]];
            let value = format!(">wallpaper {}", picker.filter);
            let format = self.text_factory.CreateTextFormat(
                w!("Segoe UI"),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                14. * s,
                w!("en-US"),
            )?;
            format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            let wide: Vec<u16> = value.encode_utf16().collect();
            let layout = self.text_factory.CreateTextLayout(
                &wide,
                &format,
                32768. * s,
                clip[3] - clip[1],
            )?;
            let mut metrics = DWRITE_TEXT_METRICS::default();
            layout.GetMetrics(&mut metrics)?;
            let width = metrics.widthIncludingTrailingWhitespace;
            let room = clip[2] - clip[0];
            let scroll = (width - room + 4. * s).max(0.);
            let rect = D2D_RECT_F {
                left: clip[0],
                top: clip[1],
                right: clip[2],
                bottom: clip[3],
            };
            self.d2d
                .PushAxisAlignedClip(&rect, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            self.d2d.DrawTextLayout(
                Vector2 {
                    X: clip[0] - scroll,
                    Y: clip[1],
                },
                &layout,
                &white,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
            );
            let caret = (clip[0] + width - scroll + 1. * s).min(clip[2] - 1. * s);
            let typing = view.focused && picker.renaming.is_none() && picker.adding.is_none();
            if typing {
                // Steady insertion mark: no blink timer.
                self.d2d.DrawLine(
                    Vector2 {
                        X: caret,
                        Y: y - 9. * s,
                    },
                    Vector2 {
                        X: caret,
                        Y: y + 9. * s,
                    },
                    &white,
                    1. * s,
                    None,
                );
            }
            let note = match &view.error {
                Some(error) if picker.adding.is_none() => Some((error.as_str(), 0.9)),
                _ if picker.renaming.is_some() => Some((
                    "Type a name · Enter saves · Esc cancels · empty restores the default",
                    0.5,
                )),
                _ if picker.filter.is_empty() => {
                    Some(("type to filter · ← → browse · F2 rename · Del remove", 0.5))
                }
                _ => None,
            };
            if let Some((note, alpha)) = note {
                let left = caret + 14. * s;
                if left < clip[2] - 20. * s {
                    self.drawer_text(
                        note,
                        [left, f[1], clip[2], f[3]],
                        12. * s,
                        false,
                        Align::Leading,
                        &brush(0.94, alpha)?,
                        false,
                    )?;
                }
            }
            self.d2d.PopAxisAlignedClip();
            self.drawer_text(
                &String::from_utf16_lossy(&[CLOSE]),
                picker.clear,
                11. * s,
                false,
                Align::Center,
                &muted,
                true,
            )?;
        }
        Ok(())
    }
}
