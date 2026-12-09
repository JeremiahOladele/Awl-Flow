//! Quick Browse (AWL_147.md): the overview, results and image columns, and
//! the image viewer. Paint only; the layout comes from `awl_core::browse`.
use super::*;
use super::system_drawer::Align;
use awl_core::browse::{BrowseView, Hit, VIEWER_BUTTONS};

impl Renderer {
    /// Premultiplied BGRA `pixels` (`size`) drawn into `r` with round corners.
    unsafe fn browse_picture(&self, pixels: &[u8], size: [u32; 2], r: [f32; 4], radius: f32) -> Result<()> {
        let [w, h] = size;
        if w == 0 || h == 0 || pixels.len() != (w * h * 4) as usize || r[2] <= r[0] || r[3] <= r[1] {
            return Ok(());
        }
        unsafe {
            let bitmap = self.d2d.CreateBitmap(
                D2D_SIZE_U { width: w, height: h },
                Some(pixels.as_ptr().cast()),
                w * 4,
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
            let fill = self.d2d.CreateBitmapBrush(
                &bitmap,
                Some(&D2D1_BITMAP_BRUSH_PROPERTIES1 {
                    extendModeX: D2D1_EXTEND_MODE_CLAMP,
                    extendModeY: D2D1_EXTEND_MODE_CLAMP,
                    interpolationMode: D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC,
                }),
                None,
            )?;
            fill.SetTransform(&Matrix3x2 {
                M11: (r[2] - r[0]) / w as f32,
                M12: 0.,
                M21: 0.,
                M22: (r[3] - r[1]) / h as f32,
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
    /// Wrapped text from the top of `r`; lines that don't fit are trimmed
    /// with an ellipsis.
    unsafe fn browse_wrapped(&self, text: &str, r: [f32; 4], size: f32, brush: &ID2D1SolidColorBrush) -> Result<()> {
        if r[2] <= r[0] || r[3] <= r[1] {
            return Ok(());
        }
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
            format.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP)?;
            format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR)?;
            let sign = self.text_factory.CreateEllipsisTrimmingSign(&format)?;
            format.SetTrimming(
                &DWRITE_TRIMMING {
                    granularity: DWRITE_TRIMMING_GRANULARITY_WORD,
                    ..Default::default()
                },
                &sign,
            )?;
            let value: Vec<u16> = text.encode_utf16().collect();
            let layout = self.text_factory.CreateTextLayout(&value, &format, r[2] - r[0], r[3] - r[1])?;
            let clip = D2D_RECT_F { left: r[0], top: r[1], right: r[2], bottom: r[3] };
            self.d2d.PushAxisAlignedClip(&clip, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            self.d2d.DrawTextLayout(Vector2 { X: r[0], Y: r[1] }, &layout, brush, D2D1_DRAW_TEXT_OPTIONS_NONE);
            self.d2d.PopAxisAlignedClip();
        }
        Ok(())
    }
    pub(super) unsafe fn draw_browse(
        &self,
        view: &BrowseView,
        white: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        let s = view.scale;
        let rounded = |r: [f32; 4], radius: f32| D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F { left: r[0], top: r[1], right: r[2], bottom: r[3] },
            radiusX: radius * s,
            radiusY: radius * s,
        };
        let lit_hit = |h: Hit| view.hovered == Some(h) || view.pressed == Some(h);
        unsafe {
            let plain = self.d2d.CreateSolidColorBrush(&self.ui_color(0.94, 0.06), None)?;
            let lit = self.d2d.CreateSolidColorBrush(&self.ui_color(0.94, 0.16), None)?;
            let link = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F { r: 0.55, g: 0.78, b: 1., a: 1. },
                None,
            )?;
            if let Some(viewer) = &view.viewer {
                let p = &view.pictures[viewer.index];
                self.d2d.FillRoundedRectangle(&rounded(viewer.area, 12.), &plain);
                match (&view.full, &p.thumb) {
                    (Some(full), _) => {
                        self.browse_picture(&full.pixels, full.size, viewer.picture, 8. * s)?;
                    }
                    (None, Some(thumb)) => {
                        let px = awl_core::media_tab::ART_PX;
                        self.browse_picture(&thumb.pixels, [px, px], viewer.picture, 8. * s)?;
                    }
                    (None, None) => {}
                }
                if view.full.is_none() {
                    let a = viewer.area;
                    self.drawer_text(
                        "Loading the image…",
                        [a[0], a[3] - 30. * s, a[2], a[3] - 8. * s],
                        12. * s,
                        false,
                        Align::Center,
                        muted,
                        false,
                    )?;
                }
                if view.pictures.len() > 1 {
                    for (hit, r, glyph) in [(Hit::Prev, viewer.prev, 0xE76Bu16), (Hit::Next, viewer.next, 0xE76C)] {
                        self.d2d.FillRoundedRectangle(&rounded(r, 18.), if lit_hit(hit) { &lit } else { &plain });
                        let g = String::from_utf16_lossy(&[glyph]);
                        self.drawer_text(&g, r, 13. * s, false, Align::Center, white, true)?;
                    }
                }
                let info = viewer.info;
                let title = if p.title.is_empty() { "Image" } else { &p.title };
                self.drawer_text(title, [info[0], info[1], info[2], info[1] + 24. * s], 14. * s, true, Align::Leading, white, false)?;
                let site = format!("{} · {} of {}", p.site, viewer.index + 1, view.pictures.len());
                self.drawer_text(&site, [info[0], info[1] + 26. * s, info[2], info[1] + 46. * s], 12. * s, false, Align::Leading, muted, false)?;
                for ((hit, r), (_, label)) in viewer.buttons.iter().zip(VIEWER_BUTTONS.iter()) {
                    self.d2d.FillRoundedRectangle(&rounded(*r, 10.), if lit_hit(*hit) { &lit } else { &plain });
                    let glyph = match hit {
                        Hit::Copy => 0xE8C8u16,
                        Hit::Download => 0xE896,
                        Hit::Page => 0xE8A7,
                        _ => 0xE72B,
                    };
                    let g = String::from_utf16_lossy(&[glyph]);
                    self.drawer_text(&g, [r[0] + 12. * s, r[1], r[0] + 32. * s, r[3]], 13. * s, false, Align::Center, white, true)?;
                    self.drawer_text(label, [r[0] + 40. * s, r[1], r[2] - 10. * s, r[3]], 13.5 * s, false, Align::Leading, white, false)?;
                }
                if let Some(note) = &view.note {
                    self.drawer_text(note, viewer.note, 12. * s, false, Align::Leading, muted, false)?;
                }
                return Ok(());
            }
            // "Pass Google's check" (AWL_147): opens Google in Awl Web.
            let check_button = |label_brush: &ID2D1SolidColorBrush| -> Result<()> {
                if let Some(c) = view.check {
                    self.d2d.FillRoundedRectangle(&rounded(c, 10.), if lit_hit(Hit::Check) { &lit } else { &plain });
                    self.glass(c, 10. * s, 1., s)?;
                    self.drawer_text(awl_core::browse::CHECK_LABEL, c, 13.5 * s, true, Align::Center, label_brush, false)?;
                }
                Ok(())
            };
            if let Some(status) = view.status.as_ref().filter(|_| view.result_items.is_empty() && view.pictures.is_empty() && view.overview.is_none()) {
                let a = view.status_area;
                let mid = (a[1] + a[3]) / 2.;
                self.drawer_text(status, [a[0], mid - 14. * s, a[2], mid + 14. * s], 14. * s, false, Align::Center, muted, false)?;
                check_button(white)?;
                return Ok(());
            }
            // The AI Overview column.
            if let (Some(o), Some(h), Some(body)) = (&view.overview, view.overview_heading, view.overview_body) {
                self.drawer_text(&o.label, h, 13.5 * s, true, Align::Leading, white, false)?;
                self.d2d.FillRoundedRectangle(&rounded(body, 12.), &plain);
                let inner = [body[0] + 14. * s, body[1] + 10. * s, body[2] - 14. * s, body[3] - 10. * s];
                self.browse_wrapped(&o.text, inner, 13. * s, white)?;
            }
            // Web results.
            let h = view.results_heading;
            let heading = if view.searching && view.result_items.is_empty() { "Searching…" } else { "Results" };
            self.drawer_text(heading, h, 13.5 * s, true, Align::Leading, white, false)?;
            if !view.result_items.is_empty() || view.overview.is_some() {
                let l = view.search_link;
                if lit_hit(Hit::Search) {
                    self.d2d.FillRoundedRectangle(&rounded(l, 8.), &lit);
                }
                self.drawer_text("Google", [l[0], l[1], l[2] - 20. * s, l[3]], 12. * s, false, Align::Trailing, &link, false)?;
                let g = String::from_utf16_lossy(&[0xE8A7u16]);
                self.drawer_text(&g, [l[2] - 18. * s, l[1], l[2] - 2. * s, l[3]], 11. * s, false, Align::Center, &link, true)?;
            }
            for (n, r) in &view.results {
                let Some(item) = view.result_items.get(*n) else { continue };
                self.d2d.FillRoundedRectangle(&rounded(*r, 10.), if lit_hit(Hit::Result(*n)) { &lit } else { &plain });
                let x0 = r[0] + 12. * s;
                let x1 = r[2] - 12. * s;
                self.drawer_text(&item.site, [x0, r[1] + 3. * s, x1, r[1] + 18. * s], 11. * s, false, Align::Leading, muted, false)?;
                self.drawer_text(&item.title, [x0, r[1] + 16. * s, x1, r[1] + 35. * s], 14. * s, true, Align::Leading, &link, false)?;
                self.drawer_text(&item.snippet, [x0, r[1] + 34. * s, x1, r[3] - 2. * s], 12. * s, false, Align::Leading, muted, false)?;
            }
            if view.result_items.is_empty() && !view.searching {
                let a = [h[0], h[3] + 6. * s, view.search_link[2], h[3] + 34. * s];
                let note = view.web_error.as_deref().unwrap_or("No web results");
                self.drawer_text(note, a, 13. * s, false, Align::Leading, muted, false)?;
                check_button(white)?;
            }
            // Images.
            let ih = view.images_heading;
            let label = if view.searching && view.pictures.is_empty() { "Images…" } else { "Images" };
            self.drawer_text(label, ih, 13.5 * s, true, Align::Leading, white, false)?;
            for (n, r) in &view.images {
                let Some(p) = view.pictures.get(*n) else { continue };
                self.d2d.FillRoundedRectangle(&rounded(*r, 10.), &plain);
                if let Some(t) = &p.thumb {
                    let px = awl_core::media_tab::ART_PX;
                    self.browse_picture(&t.pixels, [px, px], *r, 10. * s)?;
                }
                if lit_hit(Hit::Image(*n)) {
                    self.d2d.FillRoundedRectangle(&rounded(*r, 10.), &lit);
                    self.glass(*r, 10. * s, 1., s)?;
                }
            }
            if view.pictures.is_empty() && !view.searching {
                let a = [ih[0], ih[3] + 6. * s, ih[2], ih[3] + 40. * s];
                self.drawer_text("No images", a, 13. * s, false, Align::Leading, muted, false)?;
            }
        }
        Ok(())
    }
}
