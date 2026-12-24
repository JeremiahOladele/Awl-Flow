use super::*;
impl Renderer {
    pub(super) fn draw_detail_close(&self, bounds: [f32; 4], scale: f32) -> Result<()> {
        let Some(r) = awl_core::usage::close_rect(bounds.map(f64::from), f64::from(scale)) else {
            return Ok(());
        };
        unsafe {
            let red = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 0.95,
                    g: 0.20,
                    b: 0.22,
                    a: 1.,
                },
                None,
            )?;
            let x = ((r[0] + r[2]) / 2.) as f32;
            let y = ((r[1] + r[3]) / 2.) as f32;
            let d = 3. * scale;
            self.d2d.DrawLine(
                Vector2 { X: x - d, Y: y - d },
                Vector2 { X: x + d, Y: y + d },
                &red,
                scale,
                None,
            );
            self.d2d.DrawLine(
                Vector2 { X: x - d, Y: y + d },
                Vector2 { X: x + d, Y: y - d },
                &red,
                scale,
                None,
            );
        }
        Ok(())
    }

    /// Element contrast (CONFIG_SLIDERS.md): element shades below the text
    /// level move further from the border colour. Exactly unchanged at 1.0.
    fn contrasted(&self, value: f32) -> f32 {
        if self.contrast == 1. || value >= 0.8 {
            value
        } else {
            (value * self.contrast).clamp(0., 0.79)
        }
    }
    pub(super) fn ui_color(&self, value: f32, alpha: f32) -> D2D1_COLOR_F {
        let c = self.effective_theme().shade(self.contrasted(value));
        // Translucent element fills (cards, pills, highlights) scale with the
        // contrast; text (alpha >= 0.35) does not.
        let alpha = if self.contrast != 1. && alpha < 0.35 {
            (alpha * self.contrast).min(1.)
        } else {
            alpha
        };
        D2D1_COLOR_F {
            r: c[0],
            g: c[1],
            b: c[2],
            a: alpha,
        }
    }
    /// Section surface fill. Over a frost texture it lets the blurred backdrop
    /// through at `1 - section_tint` (nested `depth` levels keep half of their
    /// parent's frost); without frost it is the plain opaque shade.
    pub(super) fn frost_color(&self, value: f32, depth: u32, under: f32) -> D2D1_COLOR_F {
        use awl_core::wallpaper_blur::{nested_tint, section_fill};
        let value = self.contrasted(value);
        if self.section_tint >= 1. || self.current_wallpaper().is_none() {
            return self.ui_color(value, 1.);
        }
        let theme = self.effective_theme();
        let c = theme.shade(value);
        let (under, under_tint) = if depth == 0 {
            (theme.border, theme.border[3] * self.border_opacity)
        } else {
            (
                theme.shade(under),
                nested_tint(self.section_tint, depth - 1),
            )
        };
        let f = section_fill(
            [c[0], c[1], c[2]],
            nested_tint(self.section_tint, depth),
            [under[0], under[1], under[2]],
            under_tint,
        );
        D2D1_COLOR_F {
            r: f[0],
            g: f[1],
            b: f[2],
            a: f[3],
        }
    }
    pub(super) fn hover_color(&self, alpha: f32) -> D2D1_COLOR_F {
        let c = self.effective_theme().hover;
        D2D1_COLOR_F {
            r: c[0],
            g: c[1],
            b: c[2],
            a: alpha,
        }
    }
    fn draw_logo(&self, layout: &awl_core::home_dock::Layout) -> Result<()> {
        let (Some(mut r), Some(icon)) = (layout.logo, &self.logo) else {
            return Ok(());
        };
        r[0] += layout.logo_offset[0];
        r[2] += layout.logo_offset[0];
        r[1] += layout.logo_offset[1];
        r[3] += layout.logo_offset[1];
        unsafe {
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.,
                dpiY: 96.,
                ..Default::default()
            };
            let bitmap = self.d2d.CreateBitmap(
                D2D_SIZE_U {
                    width: icon.size,
                    height: icon.size,
                },
                Some(icon.pixels.as_ptr().cast()),
                icon.size * 4,
                &props,
            )?;
            self.d2d.DrawBitmap(
                &bitmap,
                Some(&D2D_RECT_F {
                    left: r[0],
                    top: r[1],
                    right: r[2],
                    bottom: r[3],
                }),
                1.,
                D2D1_INTERPOLATION_MODE_LINEAR,
                None,
                None,
            );
            // AWL_160: a Santa hat over the mark's top.
            if self.festive.is_some() {
                let w = r[2] - r[0];
                self.santa_hat(r[0] + w * 0.2, r[0] + w * 0.8, r[1] + w * 0.24)?;
            }
        }
        Ok(())
    }
    fn draw_system_hover(
        &self,
        layout: &awl_core::home_dock::Layout,
        clip: [f32; 4],
    ) -> Result<()> {
        let Some(mark) = layout.hover_mark else {
            return Ok(());
        };
        unsafe {
            self.d2d.PushAxisAlignedClip(
                &D2D_RECT_F {
                    left: clip[0],
                    top: clip[1],
                    right: clip[2],
                    bottom: clip[3],
                },
                D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
            let radius = (mark.rect[2] - mark.rect[0]) / 2.;
            let drawn = self.glass(mark.rect, radius, mark.opacity, layout.scale);
            self.d2d.PopAxisAlignedClip();
            drawn?;
        }
        Ok(())
    }
    fn draw_background(&self, layout: &awl_core::home_dock::Layout) -> Result<()> {
        let Some(panel) = &layout.background else {
            return Ok(());
        };
        let s = layout.scale;
        self.draw_system_hover(layout, panel.toggle)?;
        unsafe {
            let ink = self
                .d2d
                .CreateSolidColorBrush(&self.ui_color(0.9, 1.), None)?;
            let line = |a: [f32; 2], b: [f32; 2]| {
                self.d2d.DrawLine(
                    Vector2 { X: a[0], Y: a[1] },
                    Vector2 { X: b[0], Y: b[1] },
                    &ink,
                    1.5 * s,
                    None,
                )
            };
            let x = (panel.toggle[0] + panel.toggle[2]) / 2.;
            let y = (panel.toggle[1] + panel.toggle[3]) / 2.;
            let bend = (1. - 2. * panel.progress) * 3. * s;
            line([x - 5. * s, y + bend], [x, y - bend]);
            line([x, y - bend], [x + 5. * s, y + bend]);
            if panel.progress <= 0. {
                return Ok(());
            }
            if panel.grid && !panel.title.is_empty() {
                let format = self.text_factory.CreateTextFormat(
                    self.fonts.ui(),
                    self.fonts.ui_set(),
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    14. * s,
                    w!("en-US"),
                )?;
                format.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
                format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                let r = panel.header;
                self.d2d.DrawText(
                    &panel.title.encode_utf16().collect::<Vec<_>>(),
                    &format,
                    &D2D_RECT_F {
                        left: r[0] + 8. * s,
                        top: r[1],
                        right: r[2] - 8. * s,
                        bottom: r[3] - 3. * s,
                    },
                    &ink,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }
            let r = panel.bounds;
            let dy = (1. - panel.progress) * (r[3] - r[1]);
            self.d2d.PushAxisAlignedClip(
                &D2D_RECT_F {
                    left: r[0],
                    top: r[1] + dy,
                    right: r[2],
                    bottom: r[3],
                },
                D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
            let result = (|| -> Result<()> {
                self.draw_system_hover(layout, panel.bounds)?;
                for (index, rect) in &panel.items {
                    let Some(icon) = self.background_icons.get(*index) else {
                        continue;
                    };
                    let props = D2D1_BITMAP_PROPERTIES1 {
                        pixelFormat: D2D1_PIXEL_FORMAT {
                            format: DXGI_FORMAT_B8G8R8A8_UNORM,
                            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                        },
                        dpiX: 96.,
                        dpiY: 96.,
                        ..Default::default()
                    };
                    let bitmap = self.d2d.CreateBitmap(
                        D2D_SIZE_U {
                            width: icon.size,
                            height: icon.size,
                        },
                        Some(icon.pixels.as_ptr().cast()),
                        4 * icon.size,
                        &props,
                    )?;
                    let x = (rect[0] + rect[2]) / 2.;
                    let y = (rect[1] + rect[3]) / 2. + dy;
                    let size = 21. * s;
                    let dest = D2D_RECT_F {
                        left: x - size / 2.,
                        top: y - size / 2.,
                        right: x + size / 2.,
                        bottom: y + size / 2.,
                    };
                    self.d2d.DrawBitmap(
                        &bitmap,
                        Some(&dest),
                        panel.progress,
                        D2D1_INTERPOLATION_MODE_LINEAR,
                        None,
                        None,
                    );
                }
                if let Some(nav) = panel.navigation {
                    let y = (nav[1] + nav[3]) / 2.;
                    let left = nav[0] + 10. * s;
                    let right = nav[2] - 10. * s;
                    line([left + 3. * s, y - 3. * s], [left, y]);
                    line([left, y], [left + 3. * s, y + 3. * s]);
                    line([right - 3. * s, y - 3. * s], [right, y]);
                    line([right, y], [right - 3. * s, y + 3. * s]);
                }
                Ok(())
            })();
            self.d2d.PopAxisAlignedClip();
            result?;
        }
        Ok(())
    }
    /// Measure the same 14-DIP, single-line Segoe UI used for detail labels.
    pub fn fit_detail_text(&self, text: &str, available: f32) -> Result<(String, f32)> {
        unsafe {
            let format = self.text_factory.CreateTextFormat(
                self.fonts.ui(),
                self.fonts.ui_set(),
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                14.,
                w!("en-US"),
            )?;
            format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            let measure = |text: &str| -> Result<f32> {
                let wide: Vec<u16> = text.encode_utf16().collect();
                let layout = self
                    .text_factory
                    .CreateTextLayout(&wide, &format, 16384., 44.)?;
                let mut metrics = DWRITE_TEXT_METRICS::default();
                layout.GetMetrics(&mut metrics)?;
                Ok(metrics.widthIncludingTrailingWhitespace.ceil())
            };
            let clean: String = text.chars().filter(|c| !c.is_control()).collect();
            let mut fitted = clean.clone();
            while measure(&fitted)? > available.max(1.) {
                if fitted.ends_with('\u{2026}') {
                    fitted.pop();
                }
                if fitted.pop().is_none() {
                    return Ok((String::new(), 0.));
                }
                fitted.push('\u{2026}');
            }
            let width = measure(&fitted)?;
            Ok((fitted, width))
        }
    }
    pub(crate) fn home_intersects(&self, band: Rect) -> bool {
        if self.app_search.as_ref().is_some_and(|v| {
            v.bounds[0] < band.right() as f32
                && v.bounds[2] > band.x as f32
                && v.bounds[1] < band.bottom() as f32
                && v.bounds[3] > band.y as f32
        }) {
            return true;
        }
        if self.drawer_for_band(band).is_some()
            || self.performance_intersects(band)
            || self.status_intersects(band)
        {
            return true;
        }
        self.quick_controls.as_ref().is_some_and(|v| {
            v.bounds[0] < band.right() as f32
                && v.bounds[2] > band.x as f32
                && v.bounds[1] < band.bottom() as f32
                && v.bounds[3] > band.y as f32
        }) || self.home_dock.as_ref().is_some_and(|l| {
            l.logo.is_some_and(|r| {
                r[0] < band.right() as f32
                    && r[2] > band.x as f32
                    && r[1] < band.bottom() as f32
                    && r[3] > band.y as f32
            }) || l.background.as_ref().is_some_and(|p| {
                let intersects = |r: [f32; 4]| {
                    r[0] < band.right() as f32
                        && r[2] > band.x as f32
                        && r[1] < band.bottom() as f32
                        && r[3] > band.y as f32
                };
                intersects(p.toggle)
                    || (p.progress > 0.
                        && (intersects(p.bounds) || (!p.title.is_empty() && intersects(p.header))))
            }) || (l.outer[0] < band.right() as f32
                && l.outer[2] > band.x as f32
                && l.outer[1] < band.bottom() as f32
                && l.outer[3] > band.y as f32)
                || (l.power[0] < band.right() as f32
                    && l.power[2] > band.x as f32
                    && l.power[1] < band.bottom() as f32
                    && l.power[3] > band.y as f32)
                || l.status.is_some_and(|rows| {
                    rows.iter().any(|r| {
                        r[0] < band.right() as f32
                            && r[2] > band.x as f32
                            && r[1] < band.bottom() as f32
                            && r[3] > band.y as f32
                    })
                })
                || l.clock.is_some_and(|r| {
                    r[0] < band.right() as f32
                        && r[2] > band.x as f32
                        && r[1] < band.bottom() as f32
                        && r[3] > band.y as f32
                })
                || (l.power_progress > 0.
                    && l.power_actions.iter().any(|r| {
                        r[0] < band.right() as f32
                            && r[2] > band.x as f32
                            && r[1] < band.bottom() as f32
                            && r[3] > band.y as f32
                    }))
        })
    }
    pub fn invalidate_dock(&mut self) {
        self.dock_revision = self.dock_revision.wrapping_add(1);
    }
    pub(crate) fn draw_home_dock(&self) -> Result<()> {
        let Some(layout) = &self.home_dock else {
            return Ok(());
        };
        unsafe {
            let s = layout.scale;
            let brush = |v: f32| self.d2d.CreateSolidColorBrush(&self.ui_color(v, 1.), None);
            // Pills read clearly against the frame (owner, 2026-12-02).
            let frost = |v: f32, depth: u32, under: f32| {
                self.d2d
                    .CreateSolidColorBrush(&self.frost_color(v, depth, under), None)
            };
            let outer = frost(0.14, 0, 0.)?;
            let white = brush(0.9)?;
            let rim = brush(0.34)?;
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
            let circle = |r: [f32; 4], brush: &ID2D1SolidColorBrush| {
                let r = awl_core::home_dock::circle_rect(r);
                let radius = (r[2] - r[0]) / 2.;
                self.d2d.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: Vector2 {
                            X: (r[0] + r[2]) / 2.,
                            Y: (r[1] + r[3]) / 2.,
                        },
                        radiusX: radius,
                        radiusY: radius,
                    },
                    brush,
                );
            };
            let pill = rounded(layout.outer, (layout.outer[2] - layout.outer[0]) / 2.);
            self.d2d.FillRoundedRectangle(&pill, &outer);
            self.d2d.DrawRoundedRectangle(&pill, &rim, s * 0.65, None);
            for tab in &layout.tabs {
                // Category pills stand out from the outer pill (owner, 2026-12-02).
                let inner_shade = 0.25 + 0.08 * tab.selection;
                let inner = frost(inner_shade, 1, 0.14)?;
                let paint_bounds = tab.panel.map_or(tab.bounds, |p| {
                    [
                        p[0].min(tab.bounds[0]),
                        p[1].min(tab.bounds[1]),
                        p[2].max(tab.bounds[2]),
                        p[3].max(tab.bounds[3]),
                    ]
                });
                self.d2d.PushAxisAlignedClip(
                    &rounded(paint_bounds, 0.).rect,
                    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                );
                let tab_result: Result<()> = (|| {
                    self.d2d
                        .FillRoundedRectangle(&rounded(tab.bounds, 17.5 * s), &inner);
                    if let Some(panel) = tab.panel {
                        self.d2d
                            .FillRoundedRectangle(&rounded(panel, 12. * s), &inner);
                    }
                    // Foreground state under the single travelling hover marker.
                    let active = frost(0.36, 2, inner_shade)?;
                    for (row, r) in tab.items.iter().enumerate() {
                        if self
                            .dock_icons
                            .get(tab.slots[row])
                            .is_some_and(|e| e.active)
                        {
                            circle(*r, &active);
                        }
                    }
                    if let Some(mark) = layout.hover_mark {
                        self.glass(
                            mark.rect,
                            (mark.rect[2] - mark.rect[0]) / 2.,
                            mark.opacity,
                            s,
                        )?;
                    }
                    let cx = (tab.header[0] + tab.header[2]) / 2.;
                    let cy = (tab.header[1] + tab.header[3]) / 2.;
                    let line = |a: [f32; 2], b: [f32; 2]| {
                        self.d2d.DrawLine(
                            Vector2 { X: a[0], Y: a[1] },
                            Vector2 { X: b[0], Y: b[1] },
                            &white,
                            1.5 * s,
                            None,
                        )
                    };
                    self.draw_category_icon(tab.category, cx, cy, s * 0.9, &white);
                    if tab.selection > 0. && tab.bounds[3] > tab.header[3] + 4. * s {
                        let divider = self
                            .d2d
                            .CreateSolidColorBrush(&self.hover_color(0.45 * tab.selection), None)?;
                        self.d2d.DrawLine(
                            Vector2 {
                                X: tab.header[0] + 8. * s,
                                Y: tab.header[3] + 2. * s,
                            },
                            Vector2 {
                                X: tab.header[2] - 8. * s,
                                Y: tab.header[3] + 2. * s,
                            },
                            &divider,
                            s,
                            None,
                        );
                    }
                    let content_pill = rounded(
                        tab.panel.unwrap_or(tab.bounds),
                        if tab.panel.is_some() {
                            12. * s
                        } else {
                            17.5 * s
                        },
                    );
                    let clip = self.factory.CreateRoundedRectangleGeometry(&content_pill)?;
                    let mut mask = D2D1_LAYER_PARAMETERS1 {
                        contentBounds: content_pill.rect,
                        geometricMask: std::mem::ManuallyDrop::new(Some(clip.cast()?)),
                        maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                        maskTransform: Matrix3x2::identity(),
                        opacity: 1.,
                        ..Default::default()
                    };
                    self.d2d.PushLayer(&mask, None);
                    std::mem::ManuallyDrop::drop(&mut mask.geometricMask);
                    let content: Result<()> = (|| {
                        for (row, r) in tab.items.iter().enumerate() {
                            let Some(entry) = self.dock_icons.get(tab.slots[row]) else {
                                continue;
                            };
                            if !(1..=64).contains(&entry.size)
                                || entry.pixels.len() != (entry.size * entry.size * 4) as usize
                            {
                                return Err(Error::new(E_INVALIDARG, "invalid Home dock icon"));
                            }
                            let x = (r[0] + r[2]) / 2.;
                            let y = (r[1] + r[3]) / 2.;
                            let grow = tab.item_scale.get(row).copied().unwrap_or(1.);
                            if grow <= 0. {
                                continue;
                            }
                            let size = (r[2] - r[0] - 6. * s).min(21. * s) * grow;
                            let props = D2D1_BITMAP_PROPERTIES1 {
                                pixelFormat: D2D1_PIXEL_FORMAT {
                                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                                },
                                dpiX: 96.,
                                dpiY: 96.,
                                ..Default::default()
                            };
                            let bitmap = self.d2d.CreateBitmap(
                                D2D_SIZE_U {
                                    width: entry.size,
                                    height: entry.size,
                                },
                                Some(entry.pixels.as_ptr().cast()),
                                4 * entry.size,
                                &props,
                            )?;
                            let dest = D2D_RECT_F {
                                left: x - size / 2.,
                                top: y - size / 2.,
                                right: x + size / 2.,
                                bottom: y + size / 2.,
                            };
                            self.d2d.DrawBitmap(
                                &bitmap,
                                Some(&dest),
                                grow,
                                D2D1_INTERPOLATION_MODE_LINEAR,
                                None,
                                None,
                            );
                        }
                        if let Some(nav) = tab.navigation {
                            let y = (nav[1] + nav[3]) / 2.;
                            let middle = (nav[0] + nav[2]) / 2.;
                            let x = (nav[0] + middle) / 2.;
                            line([x - 3. * s, y + 2. * s], [x, y - 2. * s]);
                            line([x, y - 2. * s], [x + 3. * s, y + 2. * s]);
                            let x = (middle + nav[2]) / 2.;
                            line([x - 3. * s, y - 2. * s], [x, y + 2. * s]);
                            line([x, y + 2. * s], [x + 3. * s, y - 2. * s]);
                        }
                        Ok(())
                    })();
                    self.d2d.PopLayer();
                    content?;
                    Ok(())
                })();
                self.d2d.PopAxisAlignedClip();
                tab_result?;
            }
            self.draw_logo(layout)?;
            self.draw_background(layout)?;
            if let (Some(bounds), Some(time)) = (layout.clock, layout.clock_time) {
                let color = brush(0.9)?;
                let lines = time.lines();
                for (i, (top, bottom, size)) in [
                    // Only the weekday is smaller (owner, 2026-12-02).
                    (0., 20., 13.),
                    (20., 44., 15.),
                    (54., 76., 17.),
                    (72., 94., 17.),
                    (90., 112., 14.),
                ]
                .into_iter()
                .enumerate()
                {
                    let size = size * s * ((bounds[2] - bounds[0]) / (35. * s)).min(1.);
                    let mut formats = self.text_formats.borrow_mut();
                    let key = size.to_bits();
                    let format = if let Some((_, f)) = formats.iter().find(|(k, _)| *k == key) {
                        f.clone()
                    } else {
                        let f = self.text_factory.CreateTextFormat(
                            self.fonts.ui(),
                            self.fonts.ui_set(),
                            DWRITE_FONT_WEIGHT_NORMAL,
                            DWRITE_FONT_STYLE_NORMAL,
                            DWRITE_FONT_STRETCH_NORMAL,
                            size,
                            w!("en-US"),
                        )?;
                        if formats.len() >= 32 {
                            formats.remove(0);
                        }
                        formats.push((key, f.clone()));
                        f
                    };
                    drop(formats);
                    format.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
                    format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                    format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                    let rect = D2D_RECT_F {
                        left: bounds[0],
                        top: bounds[1] + top * s,
                        right: bounds[2],
                        bottom: bounds[1] + bottom * s,
                    };
                    let rolling = layout
                        .clock_from
                        .map(|from| from.lines()[i].clone())
                        .filter(|old| *old != lines[i] && layout.clock_roll < 1.);
                    let Some(old) = rolling else {
                        self.d2d.DrawText(
                            &lines[i].encode_utf16().collect::<Vec<_>>(),
                            &format,
                            &rect,
                            &color,
                            D2D1_DRAW_TEXT_OPTIONS_NONE,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                        continue;
                    };
                    // Rolling line: old value down and out, new value in from above.
                    let r = awl_core::system_status::roll(layout.clock_roll);
                    let line_h = rect.bottom - rect.top;
                    let cy = (rect.top + rect.bottom) / 2.;
                    let mut base = Matrix3x2::default();
                    self.d2d.GetTransform(&mut base);
                    self.d2d
                        .PushAxisAlignedClip(&rect, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                    for (text, dy, alpha, sy) in [
                        (&old, r.old_dy, r.old_alpha, r.old_scale),
                        (&lines[i], r.new_dy, r.new_alpha, r.new_scale),
                    ] {
                        if alpha <= 0. {
                            continue;
                        }
                        // Squash about the line centre, then shift; then the band transform.
                        let ty = cy - sy * cy + dy * line_h;
                        self.d2d.SetTransform(&Matrix3x2 {
                            M11: base.M11,
                            M12: base.M12,
                            M21: sy * base.M21,
                            M22: sy * base.M22,
                            M31: ty * base.M21 + base.M31,
                            M32: ty * base.M22 + base.M32,
                        });
                        color.SetOpacity(alpha);
                        self.d2d.DrawText(
                            &text.encode_utf16().collect::<Vec<_>>(),
                            &format,
                            &rect,
                            &color,
                            D2D1_DRAW_TEXT_OPTIONS_NONE,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                    }
                    color.SetOpacity(1.);
                    self.d2d.SetTransform(&base);
                    self.d2d.PopAxisAlignedClip();
                }
                self.d2d.DrawLine(
                    Vector2 {
                        X: bounds[0] + 3. * s,
                        Y: bounds[1] + 48. * s,
                    },
                    Vector2 {
                        X: bounds[2] - 3. * s,
                        Y: bounds[1] + 48. * s,
                    },
                    &brush(0.6)?,
                    1.0 * s,
                    None,
                );
            }
            if let Some(rows) = layout.status {
                let bounds = [
                    rows[0][0] - 3. * s,
                    rows[0][1] - 3. * s,
                    rows[2][2] + 3. * s,
                    rows[2][3] + 3. * s,
                ];
                self.d2d
                    .FillRoundedRectangle(&rounded(bounds, (bounds[2] - bounds[0]) / 2.), &outer);
                self.d2d.DrawRoundedRectangle(
                    &rounded(bounds, (bounds[2] - bounds[0]) / 2.),
                    &rim,
                    0.65 * s,
                    None,
                );
                self.draw_system_hover(layout, bounds)?;
                for (index, r) in rows.into_iter().enumerate() {
                    let s = s * 1.7 * ((r[2] - r[0]) / (35. * s)).min(1.);
                    let x = (r[0] + r[2]) / 2.;
                    let y = (r[1] + r[3]) / 2.;
                    use awl_core::system_panel::Setting;
                    use awl_core::system_status::{Battery, Radio, Wifi};
                    let state = &layout.status_values;
                    let setting = layout.status_slots[index];
                    // Slots follow the chosen setting; the three originals keep
                    // their drawn icons, every other setting uses its glyph.
                    let index = match setting {
                        Setting::Wifi => 0,
                        Setting::Bluetooth => 1,
                        Setting::Battery => 2,
                        other => {
                            // Live state for switchable slots: bright on, dim off/unknown.
                            let live = match other {
                                Setting::Hotspot => Some(state.hotspot),
                                Setting::Cellular => Some(state.cellular),
                                _ => None,
                            };
                            let glyph = brush(match live {
                                Some(Radio::On) | None => 0.9,
                                Some(Radio::Off) => 0.45,
                                Some(Radio::Unknown) => 0.35,
                            })?;
                            self.setting_glyph(
                                other,
                                [x - 7. * s, y - 7. * s, x + 7. * s, y + 7. * s],
                                9.5 * s,
                                &glyph,
                            )?;
                            continue;
                        }
                    };
                    let unavailable = match index {
                        0 => state.wifi == Wifi::Unknown,
                        1 => state.bluetooth == Radio::Unknown,
                        _ => matches!(state.battery, Battery::Unknown | Battery::Absent),
                    };
                    let off = (index == 0 && state.wifi == Wifi::Off)
                        || (index == 1 && state.bluetooth == Radio::Off);
                    let color = brush(if unavailable {
                        0.35
                    } else if off {
                        0.45
                    } else {
                        0.9
                    })?;
                    let line = |a: [f32; 2], b: [f32; 2]| {
                        self.d2d.DrawLine(
                            Vector2 {
                                X: x + a[0] * s,
                                Y: y + a[1] * s,
                            },
                            Vector2 {
                                X: x + b[0] * s,
                                Y: y + b[1] * s,
                            },
                            &color,
                            s,
                            None,
                        )
                    };
                    match index {
                        0 => {
                            // Compact filled Wi-Fi fan, like the owner reference.
                            let radius = 5.2f32;
                            let mut points = vec![Point {
                                x: x as f64,
                                y: (y + 3. * s) as f64,
                            }];
                            for j in 0..=16 {
                                let a = (-48. + j as f32 * 6.).to_radians();
                                points.push(Point {
                                    x: (x + radius * a.sin() * s) as f64,
                                    y: (y + (3. - radius * a.cos()) * s) as f64,
                                });
                            }
                            let path = self.factory.CreatePathGeometry()?;
                            let sink = path.Open()?;
                            add_polygon(&sink, &points);
                            sink.Close()?;
                            self.d2d.FillGeometry(&path, &color, None);
                            if state.wifi == Wifi::Off {
                                line([-4., 5.], [4., -4.]);
                            } else if state.wifi == Wifi::Disconnected {
                                line([2., 2.], [5., 5.]);
                                line([5., 2.], [2., 5.]);
                            } else if matches!(state.wifi, Wifi::Local | Wifi::Constrained) {
                                line([4.5, 0.], [4.5, 2.5]);
                                line([4.5, 4.], [4.5, 4.5]);
                                if state.wifi == Wifi::Constrained {
                                    line([-4.5, 4.], [-4.5, 4.5]);
                                }
                            }
                        }
                        1 => {
                            for (a, b) in [
                                ([0., -5.], [3., -2.]),
                                ([3., -2.], [-3., 3.]),
                                ([-3., -3.], [3., 2.]),
                                ([3., 2.], [0., 5.]),
                                ([0., 5.], [0., -5.]),
                            ] {
                                line(a, b);
                            }
                            if state.bluetooth == Radio::Off {
                                line([-4., 5.], [4., -4.]);
                            }
                        }
                        _ => {
                            self.d2d.DrawRoundedRectangle(
                                &rounded(
                                    [x - 2.5 * s, y - 4. * s, x + 2.5 * s, y + 3. * s],
                                    s * 0.6,
                                ),
                                &color,
                                s,
                                None,
                            );
                            line([-1., -5.], [1., -5.]);
                            if let Some(charge) = state.charge {
                                self.d2d.FillRectangle(
                                    &D2D_RECT_F {
                                        left: x - 1.5 * s,
                                        top: y + 2. * s - 5. * s * charge.min(100) as f32 / 100.,
                                        right: x + 1.5 * s,
                                        bottom: y + 2. * s,
                                    },
                                    &color,
                                );
                            }
                            if state.battery == Battery::Charging {
                                // Knock out the fill under the lightning bolt so it
                                // remains readable even at full charge.
                                let dark = brush(0.03)?;
                                for (a, b) in [
                                    ([1., -4.], [-1.5, 0.]),
                                    ([-1.5, 0.], [1.5, 0.]),
                                    ([1.5, 0.], [-1., 4.]),
                                ] {
                                    self.d2d.DrawLine(
                                        Vector2 {
                                            X: x + a[0] * s,
                                            Y: y + a[1] * s,
                                        },
                                        Vector2 {
                                            X: x + b[0] * s,
                                            Y: y + b[1] * s,
                                        },
                                        &dark,
                                        2.5 * s,
                                        None,
                                    );
                                }
                                line([1., -4.], [-1.5, 0.]);
                                line([-1.5, 0.], [1.5, 0.]);
                                line([1.5, 0.], [-1., 4.]);
                            } else if state.battery == Battery::PluggedIn {
                                line([-2., 4.], [2., 4.]);
                                line([-1., 3.], [-1., 5.]);
                                line([1., 3.], [1., 5.]);
                            } else if state.battery == Battery::Absent {
                                line([-4., 4.], [4., -4.]);
                            }
                        }
                    }
                    if unavailable && !(index == 2 && state.battery == Battery::Absent) {
                        // Small question mark denotes an unavailable reading.
                        line([3., -5.], [5., -5.]);
                        line([5., -5.], [5., -3.]);
                        line([5., -3.], [4., -2.]);
                        line([4., -1.], [4., -0.5]);
                    }
                }
            }
            if layout.power_progress > 0. {
                for (i, r) in layout.power_actions.iter().enumerate() {
                    let bg = frost(0.10, 0, 0.)?;
                    circle(*r, &bg);
                    if let Some(mark) = layout.hover_mark {
                        self.d2d.PushAxisAlignedClip(
                            &rounded(*r, 0.).rect,
                            D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                        );
                        let drawn = self.glass(
                            mark.rect,
                            (mark.rect[2] - mark.rect[0]) / 2.,
                            0.6 * mark.opacity,
                            s,
                        );
                        self.d2d.PopAxisAlignedClip();
                        drawn?;
                    }
                    self.draw_power_action(i, *r, s, layout.power_progress)?;
                }
            }
            // The button is above the sliding action visuals, covering their origin.
            let backing = frost(8. / 255., 0, 0.)?;
            circle(layout.power, &backing);
            if let Some(mark) = layout.hover_mark {
                self.d2d.PushAxisAlignedClip(
                    &rounded(layout.power, 0.).rect,
                    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                );
                let drawn = self.glass(
                    mark.rect,
                    (mark.rect[2] - mark.rect[0]) / 2.,
                    mark.opacity,
                    s,
                );
                self.d2d.PopAxisAlignedClip();
                drawn?;
            }
            let red = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 0.95,
                    g: 0.20,
                    b: 0.22,
                    a: 1.,
                },
                None,
            )?;
            let x = (layout.power[0] + layout.power[2]) / 2.;
            let y = (layout.power[1] + layout.power[3]) / 2.;
            for i in 0..24 {
                let a = (45. + i as f32 * 270. / 24.).to_radians();
                let b = (45. + (i + 1) as f32 * 270. / 24.).to_radians();
                self.d2d.DrawLine(
                    Vector2 {
                        X: x + a.sin() * 7. * s,
                        Y: y - a.cos() * 7. * s,
                    },
                    Vector2 {
                        X: x + b.sin() * 7. * s,
                        Y: y - b.cos() * 7. * s,
                    },
                    &red,
                    1.8 * s,
                    None,
                );
            }
            self.d2d.DrawLine(
                Vector2 {
                    X: x,
                    Y: y - 9. * s,
                },
                Vector2 { X: x, Y: y },
                &red,
                1.8 * s,
                None,
            );
            if let Some((target, progress)) = layout.hold {
                let ring = if matches!(target, awl_core::home_dock::Hit::Status(_)) {
                    brush(1.)?
                } else {
                    red.clone()
                };
                let r = match target {
                    awl_core::home_dock::Hit::PowerAction(i) => {
                        layout.power_actions.get(i).copied()
                    }
                    awl_core::home_dock::Hit::BackgroundApp(i) => {
                        layout.background.as_ref().and_then(|p| {
                            p.items
                                .iter()
                                .find(|(index, _)| *index == i)
                                .map(|(_, r)| *r)
                        })
                    }
                    awl_core::home_dock::Hit::Status(i) => {
                        layout.status.and_then(|rows| rows.get(i).copied())
                    }
                    _ => None,
                };
                if let Some(r) = r {
                    let cx = (r[0] + r[2]) / 2.;
                    let cy = (r[1] + r[3]) / 2.;
                    let radius = ((r[2] - r[0]).min(r[3] - r[1]) / 2. - s).max(s);
                    let track = brush(0.23)?;
                    self.d2d.DrawEllipse(
                        &D2D1_ELLIPSE {
                            point: Vector2 { X: cx, Y: cy },
                            radiusX: radius,
                            radiusY: radius,
                        },
                        &track,
                        s,
                        None,
                    );
                    let steps = (progress.clamp(0., 1.) * 90.).ceil() as usize;
                    for j in 0..steps {
                        let a = j as f32 / 90. * std::f32::consts::TAU;
                        let b = ((j + 1) as f32 / 90.).min(progress) * std::f32::consts::TAU;
                        self.d2d.DrawLine(
                            Vector2 {
                                X: cx + a.sin() * radius,
                                Y: cy - a.cos() * radius,
                            },
                            Vector2 {
                                X: cx + b.sin() * radius,
                                Y: cy - b.cos() * radius,
                            },
                            &ring,
                            1.5 * s,
                            None,
                        );
                    }
                }
            }
        }
        Ok(())
    }
    fn draw_category_icon(
        &self,
        category: awl_core::home_dock::Category,
        x: f32,
        y: f32,
        s: f32,
        brush: &ID2D1SolidColorBrush,
    ) {
        use awl_core::home_dock::Category;
        if category == Category::Favorites {
            let _ = self.draw_search_action(
                [x - 10. * s, y - 10. * s, x + 10. * s, y + 10. * s],
                true,
                1.,
                1.,
                0.,
                s,
            );
            return;
        }
        // Solid silhouettes with true transparent cutouts, independent of theme.
        let contours: &[&[[f32; 2]]] = match category {
            Category::Home => &[&[
                [-8., -1.],
                [0., -8.],
                [8., -1.],
                [6., -1.],
                [6., 7.],
                [2., 7.],
                [2., 2.],
                [-2., 2.],
                [-2., 7.],
                [-6., 7.],
                [-6., -1.],
            ]],
            Category::Media => &[
                &[[-8., -6.], [8., -6.], [8., 6.], [-8., 6.]],
                &[[-2., -4.], [4., 0.], [-2., 4.]],
            ],
            Category::Music => &[&[
                [-3., -6.],
                [6., -8.],
                [6., 5.],
                [3., 7.],
                [0., 5.],
                [1., 2.],
                [4., 2.],
                [4., -3.],
                [-1., -2.],
                [-1., 7.],
                [-4., 9.],
                [-7., 7.],
                [-6., 4.],
                [-3., 4.],
            ]],
            Category::Games => &[
                &[
                    [-7., -6.],
                    [7., -6.],
                    [10., 5.],
                    [7., 7.],
                    [3., 4.],
                    [-3., 4.],
                    [-7., 7.],
                    [-10., 5.],
                ],
                &[
                    [-7., -1.],
                    [-5., -1.],
                    [-5., -3.],
                    [-3., -3.],
                    [-3., -1.],
                    [-1., -1.],
                    [-1., 1.],
                    [-3., 1.],
                    [-3., 3.],
                    [-5., 3.],
                    [-5., 1.],
                    [-7., 1.],
                ],
                &[[3., -2.], [5., -2.], [5., 0.], [3., 0.]],
                &[[6., 1.], [8., 1.], [8., 3.], [6., 3.]],
            ],
            Category::Social => &[
                &[
                    [-8., -6.],
                    [8., -6.],
                    [8., 4.],
                    [0., 4.],
                    [-6., 8.],
                    [-5., 4.],
                    [-8., 4.],
                ],
                &[[-5., -2.], [5., -2.], [5., 0.], [-5., 0.]],
            ],
            Category::Pinned => &[&[
                [-5., -7.],
                [5., -7.],
                [5., -5.],
                [3., -5.],
                [3., 0.],
                [6., 3.],
                [6., 4.],
                [1., 4.],
                [0., 9.],
                [-1., 4.],
                [-6., 4.],
                [-6., 3.],
                [-3., 0.],
                [-3., -5.],
                [-5., -5.],
            ]],
            // A clock (AWL_110.md): a ring with the hands at three o'clock.
            Category::Recent => &[
                &[
                    [8., 0.],
                    [6.93, 4.],
                    [4., 6.93],
                    [0., 8.],
                    [-4., 6.93],
                    [-6.93, 4.],
                    [-8., 0.],
                    [-6.93, -4.],
                    [-4., -6.93],
                    [0., -8.],
                    [4., -6.93],
                    [6.93, -4.],
                ],
                &[
                    [6., 0.],
                    [5.2, 3.],
                    [3., 5.2],
                    [0., 6.],
                    [-3., 5.2],
                    [-5.2, 3.],
                    [-6., 0.],
                    [-5.2, -3.],
                    [-3., -5.2],
                    [0., -6.],
                    [3., -5.2],
                    [5.2, -3.],
                ],
                &[
                    [-0.9, -4.5],
                    [0.9, -4.5],
                    [0.9, -0.9],
                    [3.5, -0.9],
                    [3.5, 0.9],
                    [-0.9, 0.9],
                ],
            ],
            Category::Favorites => unreachable!(),
        };
        let draw = || -> Result<()> {
            unsafe {
                let path = self.factory.CreatePathGeometry()?;
                let sink = path.Open()?;
                sink.SetFillMode(D2D1_FILL_MODE_ALTERNATE);
                for contour in contours {
                    sink.BeginFigure(
                        Vector2 {
                            X: x + contour[0][0] * s,
                            Y: y + contour[0][1] * s,
                        },
                        D2D1_FIGURE_BEGIN_FILLED,
                    );
                    for p in &contour[1..] {
                        sink.AddLine(Vector2 {
                            X: x + p[0] * s,
                            Y: y + p[1] * s,
                        });
                    }
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                }
                sink.Close()?;
                self.d2d.FillGeometry(&path, brush, None);
                Ok(())
            }
        };
        let _ = draw();
    }
    pub(super) fn draw_usage_rings(
        &self,
        b: [f32; 4],
        s: f32,
        brush: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        let reading = self.detail_usage.unwrap_or_default();
        let phase = awl_core::usage::ring_phase(self.usage_reveal);
        unsafe {
            let track = self
                .d2d
                .CreateSolidColorBrush(&self.ui_color(0.28, 1.), None)?;
            let accent = self
                .d2d
                .CreateSolidColorBrush(&self.ui_color(0.90, 1.), None)?;
            let format = self.text_factory.CreateTextFormat(
                self.fonts.ui(),
                self.fonts.ui_set(),
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                8. * s,
                w!("en-US"),
            )?;
            format.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
            format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            let col = (b[2] - b[0]) / 3.;
            let radius = (col / 2. - 6. * s).min(14. * s).max(0.);
            for (i, (name, value)) in [
                ("CPU", reading.cpu),
                ("RAM", reading.ram),
                ("GPU", reading.gpu),
            ]
            .into_iter()
            .enumerate()
            {
                let x = b[0] + col * (i as f32 + 0.5);
                let y = b[1] + 49. * s;
                // Clockwise arc from 12 o'clock, drawn as short chords.
                let arc = |fraction: f32, brush: &ID2D1SolidColorBrush| {
                    for step in 0..(fraction * 90.).ceil() as usize {
                        let a = step as f32 / 90. * std::f32::consts::TAU;
                        let z = ((step + 1) as f32 / 90.).min(fraction) * std::f32::consts::TAU;
                        self.d2d.DrawLine(
                            Vector2 {
                                X: x + a.sin() * radius,
                                Y: y - a.cos() * radius,
                            },
                            Vector2 {
                                X: x + z.sin() * radius,
                                Y: y - z.cos() * radius,
                            },
                            brush,
                            1.5 * s,
                            None,
                        );
                    }
                };
                if phase.track >= 1. {
                    self.d2d.DrawEllipse(
                        &D2D1_ELLIPSE {
                            point: Vector2 { X: x, Y: y },
                            radiusX: radius,
                            radiusY: radius,
                        },
                        &track,
                        1.5 * s,
                        None,
                    );
                } else {
                    arc(phase.track, &track);
                }
                if let Some(value) = value {
                    let fraction = value as f32 / 1000. * phase.arc;
                    for step in 0..(fraction * 90.).ceil() as usize {
                        let a = step as f32 / 90. * std::f32::consts::TAU;
                        let z = ((step + 1) as f32 / 90.).min(fraction) * std::f32::consts::TAU;
                        self.d2d.DrawLine(
                            Vector2 {
                                X: x + a.sin() * radius,
                                Y: y - a.cos() * radius,
                            },
                            Vector2 {
                                X: x + z.sin() * radius,
                                Y: y - z.cos() * radius,
                            },
                            &accent,
                            1.5 * s,
                            None,
                        );
                    }
                }
                // Values (or N/A) only once the reveal completes.
                let text = if !phase.values {
                    String::new()
                } else {
                    value.map_or_else(
                        || "N/A".into(),
                        |v| {
                            if v == 1000 {
                                "100%".into()
                            } else {
                                format!("{:.1}%", v as f32 / 10.)
                            }
                        },
                    )
                };
                let rect = D2D_RECT_F {
                    left: x - col / 2.,
                    right: x + col / 2.,
                    top: y - 8. * s,
                    bottom: y + 8. * s,
                };
                self.d2d.DrawText(
                    &text.encode_utf16().collect::<Vec<_>>(),
                    &format,
                    &rect,
                    brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
                let text = if i == 1 {
                    reading
                        .mib
                        .map_or_else(|| name.into(), |v| format!("RAM {v} MiB"))
                } else {
                    name.into()
                };
                let rect = D2D_RECT_F {
                    left: x - col / 2.,
                    right: x + col / 2.,
                    top: y + 18. * s,
                    bottom: y + 35. * s,
                };
                brush.SetOpacity(phase.labels);
                self.d2d.DrawText(
                    &text.encode_utf16().collect::<Vec<_>>(),
                    &format,
                    &rect,
                    brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
                brush.SetOpacity(1.);
            }
        }
        Ok(())
    }
    fn draw_power_action(&self, index: usize, r: [f32; 4], s: f32, alpha: f32) -> Result<()> {
        unsafe {
            let (x, y) = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
            let brush = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: if index == 1 { 0.95 } else { 0.9 },
                    g: if index == 1 { 0.2 } else { 0.9 },
                    b: if index == 1 { 0.22 } else { 0.9 },
                    a: alpha,
                },
                None,
            )?;
            let line = |a: [f32; 2], b: [f32; 2]| {
                self.d2d.DrawLine(
                    Vector2 {
                        X: x + a[0] * s,
                        Y: y + a[1] * s,
                    },
                    Vector2 {
                        X: x + b[0] * s,
                        Y: y + b[1] * s,
                    },
                    &brush,
                    1.5 * s,
                    None,
                )
            };
            match index {
                0 => {
                    for (a, b) in [
                        ([-3., -7.], [-6., -3.]),
                        ([-6., -3.], [-5., 3.]),
                        ([-5., 3.], [0., 6.]),
                        ([0., 6.], [6., 4.]),
                        ([6., 4.], [1., 3.]),
                        ([1., 3.], [-2., -1.]),
                        ([-2., -1.], [-3., -7.]),
                    ] {
                        line(a, b);
                    }
                }
                1 => {
                    for j in 0..20 {
                        let a = (45. + j as f32 * 270. / 20.).to_radians();
                        let b = (45. + (j + 1) as f32 * 270. / 20.).to_radians();
                        line([a.sin() * 6., -a.cos() * 6.], [b.sin() * 6., -b.cos() * 6.]);
                    }
                    line([0., -8.], [0., 0.]);
                }
                _ => {
                    for j in 0..20 {
                        let a = (40. + j as f32 * 300. / 20.).to_radians();
                        let b = (40. + (j + 1) as f32 * 300. / 20.).to_radians();
                        line([a.sin() * 6., -a.cos() * 6.], [b.sin() * 6., -b.cos() * 6.]);
                    }
                    line([4., -7.], [5., -2.]);
                    line([5., -2.], [0., -3.]);
                }
            }
        }
        Ok(())
    }
}
