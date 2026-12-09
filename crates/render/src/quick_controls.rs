use super::*;
impl Renderer {
    pub(super) fn draw_quick_controls(&self) -> Result<()> {
        let Some(view) = &self.quick_controls else {
            return Ok(());
        };
        unsafe {
            let s = view.scale;
            let track = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 0.9,
                    g: 0.94,
                    b: 0.97,
                    a: 0.22,
                },
                None,
            )?;
            let fill = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 0.53,
                    g: 0.65,
                    b: 0.69,
                    a: 0.96,
                },
                None,
            )?;
            let ink = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 0.12,
                    g: 0.16,
                    b: 0.18,
                    a: 1.,
                },
                None,
            )?;
            for lane in 0..2 {
                let r = view.tracks[lane];
                let rect = D2D_RECT_F {
                    left: r[0],
                    top: r[1],
                    right: r[2],
                    bottom: r[3],
                };
                self.d2d.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect,
                        radiusX: 13. * s,
                        radiusY: 13. * s,
                    },
                    &track,
                );
                let center = view.thumb(lane);
                let [x, y] = center;
                if view.values[lane].is_some() {
                    self.d2d.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                top: y - 13. * s,
                                ..rect
                            },
                            radiusX: 13. * s,
                            radiusY: 13. * s,
                        },
                        &fill,
                    );
                }
                let emphasis = view.emphasis[lane];
                let knob = self.d2d.CreateSolidColorBrush(
                    &D2D1_COLOR_F {
                        r: 0.94 - 0.12 * emphasis,
                        g: 0.97 + 0.02 * emphasis,
                        b: 0.99,
                        a: 1.,
                    },
                    None,
                )?;
                let radius = (13. + 2. * emphasis) * s;
                self.d2d.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: Vector2 { X: x, Y: y },
                        radiusX: radius,
                        radiusY: radius,
                    },
                    &knob,
                );
                if view.held == Some(lane) {
                    let text: Vec<u16> = view.values[lane]
                        .unwrap_or(0)
                        .to_string()
                        .encode_utf16()
                        .collect();
                    let format = self.text_factory.CreateTextFormat(
                        self.fonts.ui(),
                        self.fonts.ui_set(),
                        DWRITE_FONT_WEIGHT_SEMI_BOLD,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        11. * s,
                        w!("en-US"),
                    )?;
                    format.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
                    format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                    self.d2d.DrawText(
                        &text,
                        &format,
                        &D2D_RECT_F {
                            left: x - 13. * s,
                            top: y - 13. * s,
                            right: x + 13. * s,
                            bottom: y + 13. * s,
                        },
                        &ink,
                        D2D1_DRAW_TEXT_OPTIONS_NONE,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                } else if lane == 0 {
                    // Speaker with 0-3 waves for the level, a cross at 0%
                    // (QUICK_BROWSE_AND_SLIDER_ICONS.md). Shifted left as
                    // waves are added so the icon stays centred.
                    let waves = awl_core::quick_controls::volume_waves(view.values[lane]);
                    let shift = match waves {
                        Some(0) | Some(3) => -2.,
                        _ => 0.,
                    };
                    let x = x + shift * s;
                    let points = [
                        Point {
                            x: (x - 7. * s) as f64,
                            y: (y - 3. * s) as f64,
                        },
                        Point {
                            x: (x - 3. * s) as f64,
                            y: (y - 3. * s) as f64,
                        },
                        Point {
                            x: (x + 1. * s) as f64,
                            y: (y - 7. * s) as f64,
                        },
                        Point {
                            x: (x + 1. * s) as f64,
                            y: (y + 7. * s) as f64,
                        },
                        Point {
                            x: (x - 3. * s) as f64,
                            y: (y + 3. * s) as f64,
                        },
                        Point {
                            x: (x - 7. * s) as f64,
                            y: (y + 3. * s) as f64,
                        },
                    ];
                    let path = self.factory.CreatePathGeometry()?;
                    let sink = path.Open()?;
                    add_polygon(&sink, &points);
                    sink.Close()?;
                    self.d2d.FillGeometry(&path, &ink, None);
                    let offsets: &[f32] = match waves {
                        Some(1) => &[4.],
                        Some(3) => &[4., 7., 10.],
                        Some(0) => &[],
                        _ => &[4., 7.],
                    };
                    if waves == Some(0) {
                        for (a, b) in [(-3., 3.), (3., -3.)] {
                            self.d2d.DrawLine(
                                Vector2 {
                                    X: x + 5. * s,
                                    Y: y + a * s,
                                },
                                Vector2 {
                                    X: x + 11. * s,
                                    Y: y + b * s,
                                },
                                &ink,
                                1.4 * s,
                                None,
                            );
                        }
                    }
                    for &offset in offsets {
                        self.d2d.DrawLine(
                            Vector2 {
                                X: x + offset * s,
                                Y: y - 4. * s,
                            },
                            Vector2 {
                                X: x + (offset + 1.) * s,
                                Y: y,
                            },
                            &ink,
                            1.3 * s,
                            None,
                        );
                        self.d2d.DrawLine(
                            Vector2 {
                                X: x + (offset + 1.) * s,
                                Y: y,
                            },
                            Vector2 {
                                X: x + offset * s,
                                Y: y + 4. * s,
                            },
                            &ink,
                            1.3 * s,
                            None,
                        );
                    }
                } else {
                    self.d2d.DrawEllipse(
                        &D2D1_ELLIPSE {
                            point: Vector2 { X: x, Y: y },
                            radiusX: 3.5 * s,
                            radiusY: 3.5 * s,
                        },
                        &ink,
                        1.4 * s,
                        None,
                    );
                    // Rays grow with the level, none at 0%.
                    let ray = awl_core::quick_controls::sun_ray(view.values[lane].unwrap_or(0));
                    for i in (0..8).filter(|_| ray > 0.) {
                        let a = i as f32 * std::f32::consts::TAU / 8.;
                        self.d2d.DrawLine(
                            Vector2 {
                                X: x + a.cos() * 6. * s,
                                Y: y + a.sin() * 6. * s,
                            },
                            Vector2 {
                                X: x + a.cos() * (6. + ray) * s,
                                Y: y + a.sin() * (6. + ray) * s,
                            },
                            &ink,
                            1.4 * s,
                            None,
                        );
                    }
                }
                if let (Some(v), true) = (view.values[lane], view.label_alpha > 0.) {
                    let format = self.text_factory.CreateTextFormat(
                        self.fonts.ui(),
                        self.fonts.ui_set(),
                        DWRITE_FONT_WEIGHT_NORMAL,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        11. * s,
                        w!("en-US"),
                    )?;
                    format.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
                    format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                    let label = self.d2d.CreateSolidColorBrush(
                        &D2D1_COLOR_F {
                            r: 0.6,
                            g: 0.64,
                            b: 0.66,
                            a: view.label_alpha,
                        },
                        None,
                    )?;
                    let text: Vec<u16> = format!("{v}%").encode_utf16().collect();
                    let l = view.labels[lane];
                    self.d2d.DrawText(
                        &text,
                        &format,
                        &D2D_RECT_F {
                            left: l[0],
                            top: l[1],
                            right: l[2],
                            bottom: l[3],
                        },
                        &label,
                        D2D1_DRAW_TEXT_OPTIONS_NONE,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                }
                if view.values[lane].is_none() {
                    self.d2d.DrawLine(
                        Vector2 {
                            X: x - 7. * s,
                            Y: y + 8. * s,
                        },
                        Vector2 {
                            X: x + 7. * s,
                            Y: y - 8. * s,
                        },
                        &ink,
                        1.5 * s,
                        None,
                    );
                }
            }
        }
        Ok(())
    }
}
