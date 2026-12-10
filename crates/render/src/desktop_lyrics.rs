//! Desktop lyrics pixels (AWL_138): the drum's rows drawn off screen into
//! premultiplied BGRA for the desktop layer window. White text with a soft
//! dark shadow so it reads on any wallpaper.
use super::*;
use awl_core::desktop_lyrics::{Align, View};

impl Renderer {
    pub fn paint_desktop_lyrics(&self, v: &View) -> Result<Vec<u8>> {
        unsafe {
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.,
                dpiY: 96.,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                ..Default::default()
            };
            let size = D2D_SIZE_U {
                width: v.width,
                height: v.height,
            };
            let target = self.d2d.CreateBitmap(size, None, 0, &props)?;
            let previous = self.d2d.GetTarget().ok();
            let previous_aa = self.d2d.GetTextAntialiasMode();
            self.d2d.SetTarget(&target);
            self.d2d.BeginDraw();
            self.d2d.SetTransform(&Matrix3x2::identity());
            self.d2d.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            self.d2d.Clear(Some(&D2D1_COLOR_F::default()));
            let drawn = (|| -> Result<()> {
                let white = self.d2d.CreateSolidColorBrush(
                    &D2D1_COLOR_F {
                        r: 1.,
                        g: 1.,
                        b: 1.,
                        a: 1.,
                    },
                    None,
                )?;
                let shadow = self.d2d.CreateSolidColorBrush(
                    &D2D1_COLOR_F {
                        r: 0.,
                        g: 0.,
                        b: 0.,
                        a: 1.,
                    },
                    None,
                )?;
                // AWL_154: the backgrounds go under every line's text, so
                // first measure each line.
                let mut formats = Vec::new();
                let mut widths = Vec::new();
                for row in &v.rows {
                    let format = self.text_factory.CreateTextFormat(
                        self.fonts.ui(),
                        self.fonts.ui_set(),
                        if row.bold {
                            DWRITE_FONT_WEIGHT_SEMI_BOLD
                        } else {
                            DWRITE_FONT_WEIGHT_NORMAL
                        },
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        row.size,
                        w!("en-US"),
                    )?;
                    format.SetTextAlignment(match v.align {
                        Align::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
                        Align::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
                        Align::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
                    })?;
                    format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                    format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                    let sign = self.text_factory.CreateEllipsisTrimmingSign(&format)?;
                    format.SetTrimming(
                        &DWRITE_TRIMMING {
                            granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                            ..Default::default()
                        },
                        &sign,
                    )?;
                    let wide: Vec<u16> = row.text.encode_utf16().collect();
                    let layout = self.text_factory.CreateTextLayout(
                        &wide,
                        &format,
                        (v.x1 - v.x0).max(1.),
                        row.size * 2.,
                    )?;
                    let mut metrics = DWRITE_TEXT_METRICS::default();
                    layout.GetMetrics(&mut metrics)?;
                    widths.push(metrics.width);
                    formats.push((format, wide));
                }
                let back = self.d2d.CreateSolidColorBrush(
                    &D2D1_COLOR_F { r: v.back_color[0], g: v.back_color[1], b: v.back_color[2], a: v.back_color[3] },
                    None,
                )?;
                for r in v.backgrounds(&widths) {
                    let radius = ((r[3] - r[1]) / 2.).min(24. * v.x0 / 48.);
                    self.d2d.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: r[0], top: r[1], right: r[2], bottom: r[3] },
                            radiusX: radius,
                            radiusY: radius,
                        },
                        &back,
                    );
                }
                for ((row, (format, wide)), width) in v.rows.iter().zip(&formats).zip(&widths) {
                    // The drum's turn squashes the line around its centre.
                    let cx = match v.align {
                        Align::Left => v.x0 + width / 2.,
                        Align::Center => (v.x0 + v.x1) / 2.,
                        Align::Right => v.x1 - width / 2.,
                    };
                    self.d2d.SetTransform(&Matrix3x2 {
                        M11: 1.,
                        M12: 0.,
                        M21: 0.,
                        M22: row.squash.max(0.05),
                        M31: 0.,
                        M32: row.y * (1. - row.squash.max(0.05)),
                    });
                    let rect = |dx: f32, dy: f32| D2D_RECT_F {
                        left: v.x0 + dx,
                        top: row.y - row.size + dy,
                        right: v.x1 + dx,
                        bottom: row.y + row.size + dy,
                    };
                    // AWL_139: a faint pad behind the text takes the drag and
                    // the wheel; clear pixels let clicks through.
                    let half = (width / 2. + row.size * 0.6).min((v.x1 - v.x0) / 2.);
                    shadow.SetOpacity(0.012);
                    self.d2d.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                left: cx - half,
                                top: row.y - row.size * 0.75,
                                right: cx + half,
                                bottom: row.y + row.size * 0.75,
                            },
                            radiusX: row.size * 0.5,
                            radiusY: row.size * 0.5,
                        },
                        &shadow,
                    );
                    let lift = (row.size / 18.).max(1.);
                    let shadows: &[(f32, f32, f32)] = if v.shadow {
                        &[(0., lift, 0.35), (0., lift * 0.5, 0.25), (lift * 0.5, lift, 0.15)]
                    } else {
                        &[]
                    };
                    for &(dx, dy, a) in shadows {
                        shadow.SetOpacity(a * row.alpha);
                        self.d2d.DrawText(
                            wide,
                            format,
                            &rect(dx, dy),
                            &shadow,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                    }
                    // AWL_154: the line's colour.
                    white.SetColor(&D2D1_COLOR_F { r: row.color[0], g: row.color[1], b: row.color[2], a: 1. });
                    white.SetOpacity(row.alpha);
                    self.d2d.DrawText(
                        wide,
                        format,
                        &rect(0., 0.),
                        &white,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                }
                Ok(())
            })();
            let ended = self.d2d.EndDraw(None, None);
            self.d2d.SetTransform(&Matrix3x2::identity());
            self.d2d.SetTextAntialiasMode(previous_aa);
            match &previous {
                Some(t) => self.d2d.SetTarget(t),
                None => self.d2d.SetTarget(None),
            }
            drawn?;
            ended?;
            let read_props = D2D1_BITMAP_PROPERTIES1 {
                bitmapOptions: D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                ..props
            };
            let read = self.d2d.CreateBitmap(size, None, 0, &read_props)?;
            read.CopyFromBitmap(None, &target, None)?;
            let mapped = read.Map(D2D1_MAP_OPTIONS_READ)?;
            let row_bytes = v.width as usize * 4;
            let mut out = vec![0u8; row_bytes * v.height as usize];
            for y in 0..v.height as usize {
                // SAFETY: Map gives pitch*height bytes until Unmap.
                let src = std::slice::from_raw_parts(mapped.bits.add(y * mapped.pitch as usize), row_bytes);
                out[y * row_bytes..(y + 1) * row_bytes].copy_from_slice(src);
            }
            read.Unmap()?;
            Ok(out)
        }
    }
}
